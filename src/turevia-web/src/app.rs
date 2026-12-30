use leptos::ev::{KeyboardEvent, MouseEvent, PointerEvent};
use leptos::html::Div;
use leptos::prelude::*;
use turevia_messages::Words;
use turevia_shell::{Command, NavItem, NavWidth, Navigation, Panel, Shortcut, initials, places};
use turevia_theme::Icon;
use web_sys::Element;

use crate::keep::keep;
use crate::menu::is_apple;
use crate::popup::{Popup, focus_first, focus_soon};
use crate::search_list::left;
use crate::{CommandPalette, IconButton, IconView, text, use_locale, use_shortcuts};

/// Klavyeyle bir basışta değişen panel boyutu.
/// The panel size changed by one key press.
const STEP: u32 = 16;

/// Uygulamanın çerçevesi: üstte çubuk, başta gezinme menüsü, ortada sayfa, altta durum çubuğu.
/// The frame of the app: a bar on top, the navigation menu at the start, the page in the middle
/// and the status bar at the bottom.
///
/// Dar ekranda gezinme menüsü çubuktaki düğmeyle sayfanın üstünde açılır. Ctrl+B menüyü değiştirir,
/// Ctrl+K komut aramasını açar; Apple'da Ctrl yerine Cmd basılır.
/// On a narrow screen the navigation menu opens over the page with the button in the bar. Ctrl+B
/// changes the menu and Ctrl+K opens the command search; on Apple Cmd is pressed instead of Ctrl.
#[component]
pub fn AppFrame(
    /// Uygulamanın adı.
    /// The name of the app.
    #[prop(into)]
    name: Signal<String>,
    /// Adın önünde duran logo.
    /// The logo in front of the name.
    #[prop(optional, into)]
    logo: Option<ViewFn>,
    /// Gezinme menüsü. Yerin kısa adı sayfanın adresidir.
    /// The navigation menu. The short name of a place is the address of the page.
    #[prop(into)]
    items: Signal<Vec<NavItem>>,
    /// Menünün en altında duran yerler, örneğin Ayarlar.
    /// The places at the very bottom of the menu, for example Settings.
    #[prop(optional, into)]
    pinned: Signal<Vec<NavItem>>,
    /// Üst düzeydeki satırın simgesi; satırın kısa adını alır.
    /// The icon of a top level row; takes the short name of the row.
    #[prop(into)]
    icon: Callback<String, Icon>,
    /// Bulunulan yerin kısa adı.
    /// The short name of the current place.
    #[prop(into)]
    current: Signal<String>,
    /// Yere gidiş. Verilirse sayfa yeniden yüklenmez, uygulama kendisi geçer.
    /// Going to a place. If it is given the page is not loaded again and the app moves by itself.
    #[prop(optional, into)]
    on_go: Option<Callback<String>>,
    /// Aramada çıkan başka işler. Menüdeki yerler kendiliğinden bulunur.
    /// Other actions found by the search. The places in the menu are found by themselves.
    #[prop(optional, into)]
    commands: Signal<Vec<Command>>,
    /// Aramada seçilen işin kısa adını alır.
    /// Takes the short name of the action chosen in the search.
    #[prop(optional, into)]
    on_command: Option<Callback<String>>,
    /// Üst çubuğun sonundaki düğmeler.
    /// The buttons at the end of the top bar.
    #[prop(optional, into)]
    tools: Option<ViewFn>,
    /// Durum çubuğunun içi. Çocukları başa, ortaya ve sona dizilir.
    /// The inside of the status bar. Its children are laid out at the start, middle and end.
    #[prop(optional, into)]
    status: Option<ViewFn>,
    /// Menünün genişliğinin tarayıcıda saklanacağı ad.
    /// The name under which the width of the menu is kept in the browser.
    #[prop(optional, into)]
    remember: Option<String>,
    /// Sayfa.
    /// The page.
    children: Children,
) -> impl IntoView {
    let width = RwSignal::new(NavWidth::Wide);
    if let Some(remember) = remember {
        let read = |width: &mut NavWidth, text: &str| {
            *width = NavWidth::from_id(text).unwrap_or(*width);
        };
        keep(remember, width, |width| width.id().to_owned(), read);
    }
    let drawer = RwSignal::new(false);
    let searching = RwSignal::new(false);
    let search_label = text(|w: &Words| w.search_commands);
    let search_key = Shortcut::command("k");
    let apple = RwSignal::new(false);
    Effect::new(move |_| apple.set(is_apple()));
    let node = NodeRef::<Div>::new();
    let toggle = move || {
        let narrow = window().match_media("(max-width: 56rem)").ok().flatten();
        if narrow.is_some_and(|narrow| narrow.matches()) {
            drawer.update(|open| *open = !*open);
            if drawer.get_untracked() {
                focus_soon(node, ".tv-nav input, .tv-nav a");
            }
        } else {
            width.update(|width| *width = width.next());
        }
    };
    let go = Callback::new(move |id: String| {
        drawer.set(false);
        if let Some(on_go) = on_go {
            on_go.run(id);
        } else {
            let _ = window().location().set_href(&id);
        }
    });
    use_shortcuts([
        (Shortcut::command("b"), Callback::new(move |()| toggle())),
        (search_key, Callback::new(move |()| searching.set(true))),
    ]);
    let all = Signal::derive(move || {
        let mut all = Vec::new();
        for list in [items, pinned] {
            list.with(|list| all.extend(places(list)));
        }
        commands.with(|commands| all.extend(commands.iter().cloned()));
        all
    });
    let run = move |id: String| {
        let own = commands.with_untracked(|all| all.iter().any(|command| command.id == id));
        match (own, on_command) {
            (true, Some(on_command)) => on_command.run(id),
            (true, None) => {}
            (false, _) => go.run(id),
        }
    };
    let slim = Signal::derive(move || width.get() == NavWidth::Slim && !drawer.get());
    let class = move || {
        let open = if drawer.get() { " tv-nav-open" } else { "" };
        format!("tv-app tv-nav-{}{open}", width.get().id())
    };
    view! {
        <div class=class node_ref=node>
            <a class="tv-skip" href="#tv-page">
                {text(|w: &Words| w.skip_to_page)}
            </a>
            <header class="tv-top tv-glass">
                <IconButton
                    icon=Icon::Menu
                    label=text(|w: &Words| w.menu)
                    on_press=toggle
                    attr:aria-expanded=move || {
                        if drawer.get() || width.get() != NavWidth::Hidden { "true" } else { "false" }
                    }
                />
                <span class="tv-brand">
                    {logo.map(|logo| logo.run())} <span dir="auto">{move || name.get()}</span>
                </span>
                <button
                    type="button"
                    class="tv-button tv-command-trigger"
                    aria-label=move || search_label.get()
                    aria-haspopup="dialog"
                    on:click=move |_| searching.set(true)
                >
                    <IconView icon=Icon::Search />
                    <span dir="auto">{move || search_label.get()}</span>
                    <kbd dir="ltr" aria-hidden="true">{move || search_key.label(apple.get())}</kbd>
                </button>
                <div class="tv-tools">{tools.map(|tools| tools.run())}</div>
            </header>
            <div
                class="tv-nav"
                on:keydown=move |event| {
                    if event.key() == "Escape" && drawer.get_untracked() {
                        drawer.set(false);
                        focus_first(node.get_untracked().as_deref(), ".tv-top button");
                    }
                }
            >
                <NavView items pinned icon current go slim on_widen=move || width.set(NavWidth::Wide) />
            </div>
            <div class="tv-nav-shade" on:click=move |_| drawer.set(false)></div>
            <main class="tv-page" id="tv-page" tabindex="-1">
                {children()}
            </main>
            {status.map(|status| view! { <footer class="tv-status">{status.run()}</footer> })}
            <CommandPalette open=searching commands=all on_run=run />
        </div>
    }
    .into_any()
}

/// Gezinme menüsü: başında araması, sonunda sabit yerleri.
/// The navigation menu: its search at the start and its fixed places at the end.
#[component]
fn NavView(
    items: Signal<Vec<NavItem>>,
    pinned: Signal<Vec<NavItem>>,
    icon: Callback<String, Icon>,
    current: Signal<String>,
    go: Callback<String>,
    /// Yalnız simgeler mi görünür?
    /// Are only the icons seen?
    slim: Signal<bool>,
    #[prop(into)] on_widen: Callback<()>,
) -> impl IntoView {
    let node = NodeRef::<Div>::new();
    let navigation = RwSignal::new(untrack(move || {
        items.with(|items| current.with(|current| Navigation::at(items, current)))
    }));
    Effect::new(move |before: Option<String>| {
        let current = current.get();
        // Yer aynı kaldıysa elle açılan bölümlere dokunulmaz.
        // If the place stayed the same, the sections opened by hand are left alone.
        if before.is_some_and(|before| before != current) {
            items.with_untracked(|items| navigation.update(|now| now.show(items, &current)));
            // Üstteki bölüm kapanınca satır yukarı kayıp görünmez olabilir.
            // When a section above closes, the row moves up and may go out of view.
            request_animation_frame(move || {
                let host = node.try_get_untracked().flatten();
                let row = host.and_then(|host| host.query_selector("a[aria-current]").ok()?);
                if let Some(row) = row {
                    let quietly = web_sys::ScrollIntoViewOptions::new();
                    quietly.set_block(web_sys::ScrollLogicalPosition::Nearest);
                    row.scroll_into_view_with_scroll_into_view_options(&quietly);
                }
            });
        }
        current
    });
    // İnce menüde yalnız üst düzey görünür; arama da yapılmaz.
    // In the slim menu only the top level is seen and there is no search.
    let rows = Memo::new(move |_| {
        items.with(|items| {
            if slim.get() {
                return Navigation::default()
                    .rows(items)
                    .iter()
                    .map(Line::of)
                    .collect();
            }
            navigation.with(|navigation| navigation.rows(items).iter().map(Line::of).collect())
        })
    });
    let fixed = Memo::new(move |_| {
        pinned.with(|items| {
            Navigation::default()
                .rows(items)
                .iter()
                .map(Line::of)
                .collect::<Vec<_>>()
        })
    });
    let label = text(|w: &Words| w.search_menu);
    let widen = move || {
        on_widen.run(());
        focus_soon(node, "input");
    };
    // Menü yerleri arasında yukarı ve aşağı okla da gezilir.
    // The up and down arrows also walk between the places of the menu.
    let walk = move |event: KeyboardEvent| {
        let step: i32 = match event.key().as_str() {
            "ArrowUp" => -1,
            "ArrowDown" => 1,
            _ => return,
        };
        let Some(host) = node.get_untracked() else {
            return;
        };
        let Ok(all) = host.query_selector_all("input, .tv-place") else {
            return;
        };
        let active = document().active_element();
        let count = i32::try_from(all.length()).unwrap_or_default();
        let is_active = |at: &i32| {
            all.item(at.unsigned_abs()).is_some_and(|one| {
                active
                    .as_ref()
                    .is_some_and(|active| active.is_same_node(Some(&one)))
            })
        };
        let Some(at) = (0..count).find(is_active) else {
            return;
        };
        let next = (at + step).clamp(0, count - 1);
        let next = all.item(next.unsigned_abs());
        if let Some(next) = next.and_then(|one| {
            leptos::wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlElement>(one).ok()
        }) {
            event.prevent_default();
            let _ = next.focus();
        }
    };
    let line = move |line: Line| {
        view! { <NavLine line items navigation icon current go slim /> }
    };
    view! {
        <nav aria-label=text(|w: &Words| w.menu) on:keydown=walk>
            <div node_ref=node class="tv-nav-inside">
                {move || {
                    if slim.get() {
                        view! { <IconButton icon=Icon::Search label on_press=widen /> }.into_any()
                    } else {
                        view! {
                            <div class="tv-nav-search">
                                <IconView icon=Icon::Search />
                                <input
                                    type="search"
                                    dir="auto"
                                    aria-label=move || label.get()
                                    placeholder=move || label.get()
                                    prop:value=move || {
                                        navigation.with(|now| now.query().to_owned())
                                    }
                                    on:input=move |event| {
                                        navigation
                                            .update(|now| now.search(event_target_value(&event)));
                                    }
                                />
                            </div>
                        }
                            .into_any()
                    }
                }}
                <div class="tv-places">
                    <For each=move || rows.get() key=Clone::clone children=line />
                    <p class="tv-none" role="status">
                        {move || {
                            rows.with(Vec::is_empty).then(|| text(|w: &Words| w.no_results).get())
                        }}
                    </p>
                </div>
                <div class="tv-places tv-pinned">
                    <For each=move || fixed.get() key=Clone::clone children=line />
                </div>
            </div>
        </nav>
    }
    .into_any()
}

/// Menünün çizilecek satırı.
/// A row of the menu to draw.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Line {
    item: NavItem,
    level: usize,
    open: bool,
}

impl Line {
    fn of(row: &turevia_shell::NavRow<'_>) -> Self {
        Self {
            item: row.item.clone(),
            level: row.level,
            open: row.open,
        }
    }
}

#[component]
fn NavLine(
    line: Line,
    items: Signal<Vec<NavItem>>,
    navigation: RwSignal<Navigation>,
    icon: Callback<String, Icon>,
    current: Signal<String>,
    go: Callback<String>,
    slim: Signal<bool>,
) -> impl IntoView {
    let Line { item, level, open } = line;
    let style = format!("--level: {level}");
    let front = (level == 0).then(|| view! { <IconView icon=icon.run(item.id.clone()) /> });
    if !item.is_section() {
        return view! { <Place item current go front=front.into_any() style /> }.into_any();
    }
    let flying = RwSignal::new(false);
    let node = NodeRef::<leptos::html::Span>::new();
    let id = StoredValue::new(item.id.clone());
    let label = item.label.clone();
    let inside = StoredValue::new(item.clone());
    let holds = Memo::new(move |_| inside.with_value(|item| current.with(|id| item.holds(id))));
    let press = move |_| {
        if slim.get_untracked() {
            flying.update(|open| *open = !*open);
            focus_soon(node, ".tv-popup a");
        } else {
            // Arama sürerken bütün bölümler açıktır.
            // All sections are open while searching.
            id.with_value(|id| navigation.update(|now| now.toggle(id)));
        }
    };
    let places = move || {
        let mut all = Vec::new();
        items.with_untracked(|_| inside.with_value(|item| places_of(item, &mut all)));
        let place = |item: NavItem| {
            let go = Callback::new(move |id| {
                flying.set(false);
                go.run(id);
            });
            view! { <Place item current go front=().into_any() style=String::new() /> }
        };
        all.into_iter().map(place).collect_view()
    };
    view! {
        <span
            class="tv-anchor tv-section"
            node_ref=node
            on:focusout=move |event| {
                if left(&event) {
                    flying.set(false);
                }
            }
            on:keydown=move |event| {
                if event.key() == "Escape" && flying.get_untracked() {
                    event.stop_propagation();
                    flying.set(false);
                    focus_first(node.get_untracked().as_deref(), "button");
                }
            }
        >
            <button
                type="button"
                class=move || {
                    // Kapalı bölümde kalan yer, bölümün satırında belli olur.
                    // A place left in a closed section is shown on the row of the section.
                    let here = holds.get() && (slim.get() || !open);
                    if here { "tv-place tv-here" } else { "tv-place" }
                }
                style=style
                aria-expanded=move || {
                    if if slim.get() { flying.get() } else { open } { "true" } else { "false" }
                }
                title=label.clone()
                on:click=press
            >
                {front}
                <span class="tv-place-label" dir="auto">{label.clone()}</span>
                <IconView icon=if open { Icon::ChevronUp } else { Icon::ChevronDown } />
            </button>
            <Popup open=flying class="tv-fly">
                {move || {
                    flying.get().then(|| view! { <div class="tv-places">{places()}</div> })
                }}
            </Popup>
        </span>
    }
    .into_any()
}

fn places_of(item: &NavItem, all: &mut Vec<NavItem>) {
    for one in &item.items {
        if one.is_section() {
            places_of(one, all);
        } else {
            all.push(one.clone());
        }
    }
}

#[component]
fn Place(
    item: NavItem,
    current: Signal<String>,
    go: Callback<String>,
    front: AnyView,
    style: String,
) -> impl IntoView {
    let id = StoredValue::new(item.id.clone());
    let title = item.label.clone();
    let press = move |event: MouseEvent| {
        // Yeni sekmede açmak tarayıcıya kalır.
        // Opening in a new tab is left to the browser.
        let own =
            event.button() == 0 && !event.ctrl_key() && !event.meta_key() && !event.shift_key();
        if own {
            event.prevent_default();
            go.run(id.get_value());
        }
    };
    view! {
        <a
            class="tv-place"
            href=item.id
            style=style
            title=title
            aria-current=move || {
                id.with_value(|id| current.with(|current| current == id)).then_some("page")
            }
            on:click=press
        >
            {front}
            <span class="tv-place-label" dir="auto">{item.label}</span>
        </a>
    }
}

/// Sayfanın başlığı, altında kısa açıklaması ve sonunda sayfanın düğmeleri.
/// The heading of the page with its short explanation below and the buttons of the page at its end.
#[component]
pub fn PageHeader(
    /// Başlık.
    /// The heading.
    #[prop(into)]
    title: Signal<String>,
    /// Kısa açıklama.
    /// The short explanation.
    #[prop(optional, into)]
    detail: MaybeProp<String>,
    /// Sayfanın düğmeleri.
    /// The buttons of the page.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    view! {
        <header class="tv-page-head">
            <div>
                <h1 dir="auto">{move || title.get()}</h1>
                {move || detail.get().map(|detail| view! { <p dir="auto">{detail}</p> })}
            </div>
            {children.map(|children| view! { <div class="tv-page-actions">{children()}</div> })}
        </header>
    }
}

/// Bir sayfanın bölümleri arasında geçiş; altında seçili bölüm durur. Ok tuşları komşu sekmeye
/// geçer.
/// Switches between the parts of a page; the chosen part is below. The arrow keys move to the
/// neighbor tab.
#[component]
pub fn Tabs<T>(
    /// Parçanın sayfada tek olan kimliği.
    /// The identity of the part, unique on the page.
    #[prop(into)]
    id: String,
    /// Ekran okuyucuda okunan adı.
    /// The name read by the screen reader.
    #[prop(into)]
    label: Signal<String>,
    /// Bölümler ve adları.
    /// The parts and their names.
    #[prop(into)]
    options: Signal<Vec<(T, String)>>,
    /// Seçili bölüm.
    /// The chosen part.
    #[prop(into)]
    selected: Signal<T>,
    /// Başka bir bölüm seçilince yapılacak iş.
    /// What to do when another part is chosen.
    #[prop(into)]
    on_select: Callback<T>,
    /// Seçili bölümün içeriği.
    /// The content of the chosen part.
    children: Children,
) -> impl IntoView
where
    T: Clone + PartialEq + Send + Sync + 'static,
{
    let locale = use_locale();
    let node = NodeRef::<Div>::new();
    let id = StoredValue::new(id);
    let at = Memo::new(move |_| {
        options.with(|all| selected.with(|now| all.iter().position(|(one, _)| one == now)))
    });
    let choose = move |index: usize| {
        let value = options.with_untracked(|all| all.get(index).map(|(value, _)| value.clone()));
        if let Some(value) = value {
            on_select.run(value);
        }
    };
    let press = move |event: KeyboardEvent| {
        let count = options.with_untracked(Vec::len);
        let at = at.get_untracked().unwrap_or_default();
        let rtl = locale.get_untracked().direction == turevia_locale::Direction::RightToLeft;
        let next = match event.key().as_str() {
            "Home" => 0,
            "End" => count.saturating_sub(1),
            "ArrowLeft" if rtl => (at + 1) % count.max(1),
            "ArrowRight" if rtl => (at + count.max(1) - 1) % count.max(1),
            "ArrowRight" => (at + 1) % count.max(1),
            "ArrowLeft" => (at + count.max(1) - 1) % count.max(1),
            _ => return,
        };
        event.prevent_default();
        choose(next);
        focus_soon(node, "[aria-selected=true]");
    };
    let tab = move |index: usize| {
        let chosen = move || at.get() == Some(index);
        view! {
            <button
                type="button"
                class="tv-tab"
                role="tab"
                id=id.with_value(|id| format!("{id}-{index}"))
                aria-controls=id.with_value(|id| format!("{id}-panel"))
                aria-selected=move || if chosen() { "true" } else { "false" }
                tabindex=move || if chosen() { "0" } else { "-1" }
                on:click=move |_| choose(index)
            >
                <span dir="auto">
                    {move || options.with(|all| all.get(index).map(|(_, label)| label.clone()))}
                </span>
            </button>
        }
    };
    view! {
        <div class="tv-tab-set">
            <div
                node_ref=node
                class="tv-tabs"
                role="tablist"
                aria-label=move || label.get()
                on:keydown=press
            >
                <For each=move || 0..options.with(Vec::len) key=|index| *index children=tab />
            </div>
            <div
                class="tv-tab-panel"
                role="tabpanel"
                id=id.with_value(|id| format!("{id}-panel"))
                aria-labelledby=move || {
                    at.get().map(|at| id.with_value(|id| format!("{id}-{at}")))
                }
                tabindex="0"
            >
                {children()}
            </div>
        </div>
    }
    .into_any()
}

/// Başlığına basınca açılıp kapanan bölüm. Betik kapalıyken de çalışır.
/// A section that opens and closes when its heading is pressed. It works with scripts off too.
#[component]
pub fn Collapse(
    /// Başlığı.
    /// Its heading.
    #[prop(into)]
    label: Signal<String>,
    /// Açık mı başlasın?
    /// Should it start open?
    #[prop(optional)]
    open: bool,
    /// İçeriği.
    /// Its content.
    children: Children,
) -> impl IntoView {
    view! {
        <details class="tv-fold" open=open>
            <summary>
                <span class="tv-row-text" dir="auto">{move || label.get()}</span>
                <IconView icon=Icon::ChevronDown />
            </summary>
            <div class="tv-fold-inside">{children()}</div>
        </details>
    }
}

/// Sayfanın yanında veya altında duran, kenarından sürüklenen panel. Kenar oklarla da taşınır;
/// çift tıklayınca ilk boyutuna döner. Çok daraltılınca kapanır.
/// A panel beside or below the page whose edge is dragged. The edge also moves with the arrows, a
/// double click restores its first size, and it closes when it is made very narrow.
#[component]
pub fn PanelView(
    /// Başlığı.
    /// Its heading.
    #[prop(into)]
    label: Signal<String>,
    /// Boyutu ve açık olduğu, piksel olarak.
    /// Its size and whether it is open, in pixels.
    panel: RwSignal<Panel>,
    /// Sayfanın altında mı durur? Verilmezse yanındadır.
    /// Is it below the page? Beside it if not given.
    #[prop(optional)]
    below: bool,
    /// Boyutunun tarayıcıda saklanacağı ad.
    /// The name under which its size is kept in the browser.
    #[prop(optional, into)]
    remember: Option<String>,
    /// Panelin yanındaki sayfa.
    /// The page beside the panel.
    #[prop(into)]
    page: ViewFn,
    /// Panelin içi.
    /// The inside of the panel.
    children: Children,
) -> impl IntoView {
    let locale = use_locale();
    if let Some(remember) = remember {
        keep(remember, panel, Panel::layout, Panel::set_layout);
    }
    let node = NodeRef::<Div>::new();
    let dragging = RwSignal::new(false);
    let rtl = move || locale.get_untracked().direction == turevia_locale::Direction::RightToLeft;
    let drag = move |event: PointerEvent| {
        if !dragging.get_untracked() {
            return;
        }
        let Some(node) = node.get_untracked() else {
            return;
        };
        let own = node.get_bounding_client_rect();
        let size = match (below, rtl()) {
            (true, _) => own.bottom() - f64::from(event.client_y()),
            (false, false) => own.right() - f64::from(event.client_x()),
            (false, true) => f64::from(event.client_x()) - own.left(),
        };
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "ekran boyutu u32'ye sığar, eksi değer sıfır olur"
        )]
        panel.update(|panel| panel.resize(size.max(0.0) as u32));
        if !panel.with_untracked(Panel::is_open) {
            dragging.set(false);
        }
    };
    let press = move |event: KeyboardEvent| {
        let grow = match (event.key().as_str(), below, rtl()) {
            ("ArrowUp", true, _) | ("ArrowLeft", false, false) | ("ArrowRight", false, true) => {
                true
            }
            ("ArrowDown", true, _) | ("ArrowRight", false, false) | ("ArrowLeft", false, true) => {
                false
            }
            ("Enter", ..) => {
                event.prevent_default();
                panel.update(Panel::toggle);
                return;
            }
            _ => return,
        };
        event.prevent_default();
        panel.update(|panel| {
            let (least, _) = panel.limits();
            let size = panel.size();
            let next = if grow {
                size + STEP
            } else {
                size.saturating_sub(STEP)
            };
            panel.resize(next.max(least));
        });
    };
    let open = Memo::new(move |_| panel.with(Panel::is_open));
    let class = if below {
        "tv-panes tv-below"
    } else {
        "tv-panes"
    };
    view! {
        <div class=class node_ref=node style=move || format!("--size: {}px", panel.get().size())>
            <div class="tv-pane-page">{page.run()}</div>
            <section
                class="tv-pane"
                aria-label=move || label.get()
                hidden=move || !open.get()
            >
                <div
                    class="tv-pane-edge"
                    role="separator"
                    tabindex="0"
                    aria-label=text(|w: &Words| w.panel_size)
                    aria-orientation=if below { "horizontal" } else { "vertical" }
                    aria-valuenow=move || panel.get().size().to_string()
                    aria-valuemin=move || panel.get().limits().0.to_string()
                    aria-valuemax=move || panel.get().limits().1.to_string()
                    on:pointerdown=move |event| {
                        event.prevent_default();
                        let edge = event_target::<Element>(&event);
                        let _ = edge.set_pointer_capture(event.pointer_id());
                        dragging.set(true);
                    }
                    on:pointermove=drag
                    on:pointerup=move |_| dragging.set(false)
                    on:pointercancel=move |_| dragging.set(false)
                    on:dblclick=move |_| panel.update(Panel::reset)
                    on:keydown=press
                ></div>
                <div class="tv-pane-head">
                    <h2 dir="auto">{move || label.get()}</h2>
                    <IconButton
                        icon=Icon::Close
                        label=text(|w: &Words| w.close)
                        on_press=move || panel.update(Panel::toggle)
                    />
                </div>
                <div class="tv-pane-inside">{children()}</div>
            </section>
        </div>
    }
    .into_any()
}

/// Kişinin resmi, yoksa adının baş harfleri.
/// The picture of a person, or the initials of the name if there is none.
#[component]
pub fn Avatar(
    /// Kişinin adı.
    /// The name of the person.
    #[prop(into)]
    name: String,
    /// Resmin adresi.
    /// The address of the picture.
    #[prop(optional, into)]
    picture: Option<String>,
) -> impl IntoView {
    match picture {
        Some(picture) => view! { <img class="tv-avatar" src=picture alt=name /> }.into_any(),
        None => {
            let letters = initials(&name);
            view! { <span class="tv-avatar" role="img" aria-label=name>{letters}</span> }.into_any()
        }
    }
}
