use std::time::Duration;

use leptos::ev::{KeyboardEvent, MouseEvent};
use leptos::html::Div;
use leptos::leptos_dom::helpers::{TimeoutHandle, set_timeout_with_handle};
use leptos::prelude::*;
use turevia_messages::Words;
use turevia_shell::{
    Command, FrameLayout, NavItem, Navigation, PaneLook, Panel, Region, Room, Shortcut, initials,
    places,
};
use turevia_theme::Icon;

use crate::app_panes::{FramePane, ShrinkButton, words};
use crate::css::{Css, css};
use crate::edge::{Edge, Side};
use crate::keep::keep;
use crate::menu::is_apple;
use crate::popup::{Popup, focus_first, focus_soon};
use crate::search_list::left;
use crate::{CommandPalette, IconButton, IconView, text, use_locale, use_shortcuts};

/// Panellerin kaymasından biraz uzun süre.\
/// A time a little longer than the sliding of the panes.
const SLIDE: Duration = Duration::from_millis(300);

/// Uygulamanın çerçevesi: üst çubuk, başta gezinme paneli, ortada çalışma alanı, istenirse sonda
/// ayrıntı paneli ve altta alt panel, en altta durum çubuğu.\
/// The frame of the app: the title bar, the navigation pane at the start, the workspace in the
/// middle, a details pane at the end and a bottom pane below if wanted, and the status bar at the
/// very bottom.
///
/// Üç panel aynı hareketleri tanır: üst çubuktaki düğmesiyle gösterilip gizlenir, kendi düğmesiyle
/// incelir, kenarından boyutlanır. Dar ekranda yan paneller sayfanın üstünde birer birer açılır.
/// Kısayolları Ctrl+B, Ctrl+Alt+B ve Ctrl+J'dir; Ctrl+K komut aramasını açar. Apple'da Ctrl yerine
/// Cmd basılır.\
/// The three panes know the same moves: they are shown and hidden with their button in the title
/// bar, shrunk with their own button and resized by their edge. On a narrow screen the side panes
/// open over the page, one at a time. Their shortcuts are Ctrl+B, Ctrl+Alt+B and Ctrl+J; Ctrl+K
/// opens the command search. On Apple Cmd is pressed instead of Ctrl.
#[component]
pub fn AppFrame(
    /// Uygulamanın adı.\
    /// The name of the app.
    #[prop(into)]
    name: Signal<String>,
    /// Adın önünde duran logo. Yüksekliği sabittir, eni kendi biçimine göre büyür; `svg` öğesine
    /// `viewBox` yazın.\
    /// The logo in front of the name. Its height is fixed and its width grows with its own shape;
    /// write a `viewBox` on the `svg` element.
    #[prop(optional, into)]
    logo: Option<ViewFn>,
    /// Gezinme menüsü. Yerin kısa adı sayfanın adresidir.\
    /// The navigation menu. The short name of a place is the address of the page.
    #[prop(into)]
    items: Signal<Vec<NavItem>>,
    /// Menünün en altında duran yerler, örneğin Ayarlar.\
    /// The places at the very bottom of the menu, for example Settings.
    #[prop(optional, into)]
    pinned: Signal<Vec<NavItem>>,
    /// Üst düzeydeki satırın simgesi; satırın kısa adını alır.\
    /// The icon of a top level row; takes the short name of the row.
    #[prop(into)]
    icon: Callback<String, Icon>,
    /// Bulunulan yerin kısa adı.\
    /// The short name of the current place.
    #[prop(into)]
    current: Signal<String>,
    /// Yere gidiş. Verilirse sayfa yeniden yüklenmez, uygulama kendisi geçer.\
    /// Going to a place. If it is given the page is not loaded again and the app moves by itself.
    #[prop(optional, into)]
    on_go: Option<Callback<String>>,
    /// Aramada çıkan başka işler. Menüdeki yerler kendiliğinden bulunur.\
    /// Other actions found by the search. The places in the menu are found by themselves.
    #[prop(optional, into)]
    commands: Signal<Vec<Command>>,
    /// Aramada seçilen işin kısa adını alır.\
    /// Takes the short name of the action chosen in the search.
    #[prop(optional, into)]
    on_command: Option<Callback<String>>,
    /// Adın yanında, aramanın önünde duran seçim menüsü; kurum, şube veya çalışma alanı seçtirir.
    /// İçine [`MenuButton`](crate::MenuButton) konur; yeri yetmezse yalnız simgesi kalır.\
    /// The choice menu beside the name, before the search; it lets the user choose an organization,
    /// a branch or a workspace. A [`MenuButton`](crate::MenuButton) is put in it; if there is not
    /// enough room only its icon is left.
    #[prop(optional, into)]
    switcher: Option<ViewFn>,
    /// Üst çubuğun sonundaki düğmeler.\
    /// The buttons at the end of the top bar.
    #[prop(optional, into)]
    tools: Option<ViewFn>,
    /// Durum çubuğunun içi. Çocukları başa, ortaya ve sona dizilir.\
    /// The inside of the status bar. Its children are laid out at the start, middle and end.
    #[prop(optional, into)]
    status: Option<ViewFn>,
    /// Çalışma alanının sonundaki ayrıntı paneli: seçili kaydın bilgileri.\
    /// The details pane at the end of the workspace: the information of the chosen record.
    #[prop(optional, into)]
    details: MaybeProp<FramePane>,
    /// Çalışma alanının altındaki alt panel: yapılan işin sonucu. Kullanıcının başlattığı iş
    /// bitince paneli uygulama açar.\
    /// The bottom pane below the workspace: the result of the work done. When work started by the
    /// user ends, the app opens the pane.
    #[prop(optional, into)]
    bottom: MaybeProp<FramePane>,
    /// Gezinme panelinin boyutunun ve hâlinin tarayıcıda saklanacağı ad.\
    /// The name under which the size and the state of the navigation pane are kept in the browser.
    #[prop(optional, into)]
    remember: Option<String>,
    /// Sayfa.\
    /// The page.
    children: Children,
) -> impl IntoView {
    let navigation = RwSignal::new(Panel::NAVIGATION);
    if let Some(remember) = remember {
        keep(remember, navigation, Panel::layout, Panel::set_layout);
    }
    let searching = RwSignal::new(false);
    let search_label = text(|w: &Words| w.search_commands);
    let search_key = Shortcut::command("k");
    let apple = RwSignal::new(false);
    Effect::new(move |_| apple.set(is_apple()));
    let node = NodeRef::<Div>::new();
    let moves = FrameMoves::new(node, navigation, details, bottom);
    let go = Callback::new(move |id: String| {
        moves.over.set(None);
        if let Some(on_go) = on_go {
            on_go.run(id);
        } else {
            let _ = window().location().set_href(&id);
        }
    });
    use_shortcuts([(search_key, Callback::new(move |()| searching.set(true)))]);
    let there = Memo::new(move |_| {
        let frame = moves.frame.get();
        Region::PANES.map(|region| frame.panel(region).is_some())
    });
    // Olmayan panelin kısayolu tarayıcıya kalır.
    // The shortcut of a pane that does not exist is left to the browser.
    Effect::new(move |_| {
        let there = Region::PANES.into_iter().zip(there.get());
        let there = there.filter_map(|(region, there)| there.then_some(region));
        use_shortcuts(there.filter_map(move |region| {
            let toggle = Callback::new(move |()| moves.toggle(region));
            Some((region.shortcut()?, toggle))
        }));
    });
    let locale = use_locale();
    let all = Signal::derive(move || {
        let mut all = Vec::new();
        for list in [items, pinned] {
            list.with(|list| all.extend(places(list)));
        }
        commands.with(|commands| all.extend(commands.iter().cloned()));
        all.extend(moves.frame.get().commands(Words::of(&locale.get())));
        all
    });
    let run = move |id: String| {
        if let Some(region) = FrameLayout::region_of(&id) {
            moves.toggle(region);
            return;
        }
        let own = commands.with_untracked(|all| all.iter().any(|command| command.id == id));
        match (own, on_command) {
            (true, Some(on_command)) => on_command.run(id),
            (true, None) => {}
            (false, _) => go.run(id),
        }
    };
    let switch = move |region: Region| {
        let shown = Signal::derive(move || moves.look(region) != PaneLook::Hidden);
        let icon = match region {
            Region::Bottom => Icon::PanelBottom,
            Region::Details => Icon::PanelEnd,
            _ => Icon::PanelStart,
        };
        let keys = move || region.shortcut().map(|keys| keys.label(apple.get()));
        view! {
            <IconButton
                icon
                label=words(move |words| region.toggle_name(words, shown.get()))
                shortcut=Signal::derive(keys)
                on_press=move || moves.toggle(region)
                attr:aria-expanded=move || if shown.get() { "true" } else { "false" }
                attr:data-toggle=region.id()
            />
        }
    };
    let switches = move || {
        let [_, details, bottom] = there.get();
        let all = [(Region::Bottom, bottom), (Region::Details, details)].into_iter();
        let all = all.filter_map(|(region, there)| there.then_some(region));
        all.map(switch).collect_view()
    };
    let covered = move || moves.over.with(Option::is_some);
    let own_pane = move |region: Region, pane: MaybeProp<FramePane>| {
        move || {
            let pane = pane.get()?;
            Some(view! { <OwnPane region pane moves /> })
        }
    };
    view! {
        <div
            class=move || moves.class()
            style=move || css(moves.style())
            node_ref=node
            on:keydown=move |event| {
                if event.key() == "Escape" && !event.default_prevented() {
                    moves.uncover();
                }
            }
        >
            // Adres değişmez; yoksa yolunu `#/…` ile yazan uygulama başka sayfaya geçerdi.
            // The address does not change; otherwise an app that writes its route as `#/…` would go
            // to another page.
            <a
                class="tv-skip"
                href="#tv-page"
                on:click=move |event| {
                    event.prevent_default();
                    focus_first(node.get_untracked().as_deref(), "#tv-page");
                }
            >
                {text(|w: &Words| w.skip_to_page)}
            </a>
            <header
                class="tv-top tv-glass"
                data-region=Region::TitleBar.id()
                aria-label=text(|w: &Words| w.title_bar)
            >
                <div class="tv-top-start">
                    {switch(Region::Navigation)}
                    <span class="tv-brand">
                        {logo.map(|logo| logo.run())} <span dir="auto">{move || name.get()}</span>
                    </span>
                    {switcher
                        .map(|switcher| {
                            view! { <div class="tv-switcher">{switcher.run()}</div> }
                        })}
                </div>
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
                <div class="tv-top-end">
                    <div class="tv-tools tv-pane-tools">{switches}</div>
                    <div class="tv-tools">{tools.map(|tools| tools.run())}</div>
                </div>
            </header>
            <div class="tv-nav" inert=move || moves.is_behind(Region::Navigation)>
                <NavView items pinned icon current go moves />
                <Show when=move || moves.has_edge(Region::Navigation)>
                    <Edge
                        side=Side::Start
                        label=text(|w: &Words| w.navigation_pane)
                        panel=navigation
                        scales=true
                        held=moves.held
                    />
                </Show>
            </div>
            <main
                class="tv-page"
                id="tv-page"
                tabindex="-1"
                data-region=Region::Workspace.id()
                inert=covered
            >
                {children()}
            </main>
            {own_pane(Region::Bottom, bottom)}
            {own_pane(Region::Details, details)}
            <div class="tv-shade" on:click=move |_| moves.uncover()></div>
            {status
                .map(|status| {
                    view! {
                        <footer
                            class="tv-status"
                            data-region=Region::StatusBar.id()
                            aria-label=text(|w: &Words| w.status_bar)
                            inert=covered
                        >
                            {status.run()}
                        </footer>
                    }
                })}
            <CommandPalette open=searching commands=all on_run=run />
        </div>
    }
    .into_any()
}

/// Çerçevenin panellerinin hâli ve hareketleri. Kuralları [`FrameLayout`] verir; burada yalnız
/// sayfaya işlenir.\
/// The state and the moves of the panes of the frame. [`FrameLayout`] gives the rules; here they are
/// only applied to the page.
#[derive(Clone, Copy)]
struct FrameMoves {
    node: NodeRef<Div>,
    navigation: RwSignal<Panel>,
    details: MaybeProp<FramePane>,
    bottom: MaybeProp<FramePane>,
    /// Sayfanın üstünde açık duran panel.\
    /// The pane open over the page.
    over: RwSignal<Option<Region>>,
    /// Kenar tutuluyor mu?\
    /// Is an edge held?
    held: RwSignal<bool>,
    /// Paneller kayarak mı değişiyor?\
    /// Do the panes slide as they change?
    moving: RwSignal<bool>,
    /// Kaymanın bitmesini bekleyen süre.\
    /// The time that waits for the sliding to end.
    slide: StoredValue<Option<TimeoutHandle>, LocalStorage>,
    frame: Memo<FrameLayout>,
}

impl FrameMoves {
    fn new(
        node: NodeRef<Div>,
        navigation: RwSignal<Panel>,
        details: MaybeProp<FramePane>,
        bottom: MaybeProp<FramePane>,
    ) -> Self {
        let (room, over) = (RwSignal::new(Room::Wide), RwSignal::new(None));
        let panel = |pane: MaybeProp<FramePane>| pane.get().map(|pane| pane.panel.get());
        let frame = Memo::new(move |_| {
            FrameLayout::new(navigation.get(), panel(details), panel(bottom))
                .with(room.get(), over.get())
        });
        let measure = move || {
            let is = |query| {
                let found = window().match_media(query).ok().flatten();
                found.is_some_and(|found| found.matches())
            };
            let now = if is("(max-width: 56rem)") {
                Room::Narrow
            } else if is("(max-width: 70rem)") {
                Room::Medium
            } else {
                Room::Wide
            };
            if now != room.get_untracked() {
                room.set(now);
                over.set(None);
            }
        };
        Effect::new(move |_| {
            measure();
            let resized = window_event_listener(leptos::ev::resize, move |_| measure());
            on_cleanup(move || resized.remove());
        });
        // Başka sayfaya geçince kalkan panel sayfanın üstünde açık kalmaz.
        // A pane that goes away with its page does not stay open over the next one.
        Effect::new(move |_| {
            let frame = frame.get();
            if frame
                .over()
                .is_some_and(|region| frame.panel(region).is_none())
            {
                over.set(None);
            }
        });
        Self {
            node,
            navigation,
            details,
            bottom,
            over,
            held: RwSignal::new(false),
            moving: RwSignal::new(false),
            slide: StoredValue::new_local(None),
            frame,
        }
    }

    fn look(self, region: Region) -> PaneLook {
        self.frame.with(|frame| frame.look(region))
    }

    fn is_held(self, region: Region) -> bool {
        self.frame.with(|frame| frame.is_held(region))
    }

    /// Panelin kenarı duruyor mu? Sürüklenerek kapatılan panelin kenarı fare bırakılana kadar
    /// kalkmaz; kalksaydı sürükleme biter, panel geri çekilince açılmazdı.\
    /// Is the edge of the pane there? The edge of a pane closed by dragging stays until the mouse is
    /// let go; if it went away the dragging would end and pulling it back would not open the pane.
    fn has_edge(self, region: Region) -> bool {
        self.is_held(region) || (self.held.get() && self.look(region) == PaneLook::Hidden)
    }

    /// Bölge, sayfanın üstünde açılan başka bir panelin arkasında mı?\
    /// Is the region behind another pane that opened over the page?
    fn is_behind(self, region: Region) -> bool {
        self.over.get().is_some_and(|over| over != region)
    }

    fn class(self) -> String {
        let mut class = String::from("tv-app");
        for region in Region::PANES {
            let look = match self.look(region) {
                PaneLook::Hidden => "hidden",
                PaneLook::Strip => "strip",
                PaneLook::Open => "open",
                PaneLook::Over => "over",
            };
            class += &format!(" tv-{}-{look}", region.id());
        }
        for (name, on) in [
            ("tv-covered", self.over.with(Option::is_some)),
            ("tv-gliding", self.moving.get() && !self.held.get()),
        ] {
            if on {
                class += " ";
                class += name;
            }
        }
        class
    }

    /// Panellerin yanda kapladığı yer ve kendi boyutları. Ölçüler `rem` ile yazılır; kullanıcı
    /// yazıyı büyütünce paneller de büyür.\
    /// The room the panes take beside the page and their own sizes. The measures are written in
    /// `rem`; when the user enlarges the text, the panes grow too.
    fn style(self) -> String {
        let frame = self.frame.get();
        let own = |region: Region| {
            let panel = frame.panel(region)?;
            let own = if panel.is_thin() || frame.look(region) == PaneLook::Strip {
                panel.strip()
            } else {
                panel.size()
            };
            let (beside, own) = (f64::from(frame.beside(region)), f64::from(own));
            let id = region.id();
            Some(format!(
                "--{id}:{}rem;--{id}-own:{}rem",
                beside / 16.0,
                own / 16.0
            ))
        };
        let all: Vec<_> = Region::PANES.into_iter().filter_map(own).collect();
        all.join(";")
    }

    /// Yeni hâli işler; odağı görünmeyen yerde bırakmaz.\
    /// Applies the new state and does not leave the focus where it is not seen.
    fn settle(self, frame: &FrameLayout) {
        let set = |signal: RwSignal<Panel>, region| {
            if let Some(panel) = frame.panel(region)
                && signal.get_untracked() != panel
            {
                signal.set(panel);
            }
        };
        // Hızla geri dönen panelde tarayıcı hareketin bittiğini bildirmez; bitiş süreyle bulunur.
        // When a pane turns back quickly the browser does not tell that the movement has ended; the
        // end is found by time.
        if let Some(slide) = self.slide.try_update_value(Option::take).flatten() {
            slide.clear();
        }
        let end = move || {
            let _ = self.moving.try_set(false);
        };
        self.slide
            .set_value(set_timeout_with_handle(end, SLIDE).ok());
        self.moving.set(true);
        self.over.set(frame.over());
        set(self.navigation, Region::Navigation);
        for (pane, region) in [
            (self.details, Region::Details),
            (self.bottom, Region::Bottom),
        ] {
            if let Some(pane) = pane.get_untracked() {
                set(pane.panel, region);
            }
        }
    }

    /// Paneli gösterir veya gizler.\
    /// Shows or hides the pane.
    fn toggle(self, region: Region) {
        let mut frame = self.frame.get_untracked();
        let before = frame.over();
        let had = self.has_focus(region);
        frame.toggle(region);
        self.settle(&frame);
        match (before, frame.over()) {
            (_, Some(Region::Navigation)) => focus_soon(self.node, ".tv-nav input, .tv-nav a"),
            (_, Some(region)) => self.focus("shrink", region),
            (Some(region), None) => self.focus("toggle", region),
            (None, None) if had => self.focus("toggle", region),
            (None, None) => {}
        }
    }

    /// Paneli inceltir veya genişletir.\
    /// Shrinks or widens the pane.
    fn shrink(self, region: Region) {
        let mut frame = self.frame.get_untracked();
        frame.shrink(region);
        self.settle(&frame);
        let hidden = frame.look(region) == PaneLook::Hidden;
        self.focus(if hidden { "toggle" } else { "shrink" }, region);
    }

    /// Sayfanın üstündeki paneli kapatır.\
    /// Closes the pane over the page.
    fn uncover(self) {
        if let Some(region) = self.over.get_untracked() {
            self.toggle(region);
        }
    }

    fn focus(self, button: &str, region: Region) {
        focus_soon(self.node, format!("[data-{button}={}]", region.id()));
    }

    fn has_focus(self, region: Region) -> bool {
        let host = self.node.get_untracked();
        let place = format!("[data-region={}]", region.id());
        let pane = host.and_then(|host| host.query_selector(&place).ok()?);
        pane.is_some_and(|pane| pane.contains(document().active_element().as_deref()))
    }
}

/// Ayrıntı paneli veya alt panel: başlığı, inceltme düğmesi, kenarı ve içi.\
/// The details pane or the bottom pane: its heading, its shrink button, its edge and its inside.
#[component]
fn OwnPane(region: Region, pane: FramePane, moves: FrameMoves) -> impl IntoView {
    let FramePane {
        panel,
        content,
        remember,
    } = pane;
    if let Some(remember) = remember {
        keep(remember, panel, Panel::layout, Panel::set_layout);
    }
    let name = words(move |words| region.name(words));
    let side = if region == Region::Bottom {
        Side::Below
    } else {
        Side::End
    };
    let look = Signal::derive(move || moves.look(region));
    view! {
        <div class=format!("tv-side-{}", region.id()) inert=move || moves.is_behind(region)>
            <section
                class="tv-own-pane"
                data-region=region.id()
                aria-label=move || name.get()
            >
                <div class="tv-own-pane-head">
                    <h2 dir="auto">{move || name.get()}</h2>
                    <ShrinkButton region look on_press=move || moves.shrink(region) />
                </div>
                <div class="tv-own-pane-inside">{content.run()}</div>
            </section>
            <Show when=move || moves.has_edge(region)>
                <Edge side label=name panel scales=true held=moves.held />
            </Show>
        </div>
    }
    .into_any()
}

/// Gezinme menüsü: başında araması, sonunda sabit yerleri.\
/// The navigation menu: its search at the start and its fixed places at the end.
#[component]
fn NavView(
    items: Signal<Vec<NavItem>>,
    pinned: Signal<Vec<NavItem>>,
    icon: Callback<String, Icon>,
    current: Signal<String>,
    go: Callback<String>,
    moves: FrameMoves,
) -> impl IntoView {
    let look = Signal::derive(move || moves.look(Region::Navigation));
    // İnce panelde yalnız simgeler görünür.
    // Only the icons are seen in a thin pane.
    let slim = Memo::new(move |_| look.get() == PaneLook::Strip);
    let slim = Signal::from(slim);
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
        moves.shrink(Region::Navigation);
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
        <nav
            aria-label=text(|w: &Words| w.navigation_pane)
            data-region=Region::Navigation.id()
            on:keydown=walk
        >
            <div node_ref=node class="tv-nav-inside">
                <div class="tv-nav-top">
                    {move || {
                        if slim.get() {
                            view! { <IconButton icon=Icon::Search label on_press=widen /> }
                                .into_any()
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
                                                .update(|now| {
                                                    now.search(event_target_value(&event))
                                                });
                                        }
                                    />
                                </div>
                            }
                                .into_any()
                        }
                    }}
                    <ShrinkButton
                        region=Region::Navigation
                        look
                        on_press=move || moves.shrink(Region::Navigation)
                    />
                </div>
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

/// Menünün çizilecek satırı.\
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
    let style = css(format!("--level: {level}"));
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
            view! { <Place item current go front=().into_any() style=Css::default() /> }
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
    style: Css,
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

/// Sayfanın başlığı, altında kısa açıklaması ve sonunda sayfanın düğmeleri.\
/// The heading of the page with its short explanation below and the buttons of the page at its end.
#[component]
pub fn PageHeader(
    /// Başlık.\
    /// The heading.
    #[prop(into)]
    title: Signal<String>,
    /// Kısa açıklama.\
    /// The short explanation.
    #[prop(optional, into)]
    detail: MaybeProp<String>,
    /// Sayfanın düğmeleri.\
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
/// geçer.\
/// Switches between the parts of a page; the chosen part is below. The arrow keys move to the
/// neighbor tab.
#[component]
pub fn Tabs<T>(
    /// Parçanın sayfada tek olan kimliği.\
    /// The identity of the part, unique on the page.
    #[prop(into)]
    id: String,
    /// Ekran okuyucuda okunan adı.\
    /// The name read by the screen reader.
    #[prop(into)]
    label: Signal<String>,
    /// Bölümler ve adları.\
    /// The parts and their names.
    #[prop(into)]
    options: Signal<Vec<(T, String)>>,
    /// Seçili bölüm.\
    /// The chosen part.
    #[prop(into)]
    selected: Signal<T>,
    /// Başka bir bölüm seçilince yapılacak iş.\
    /// What to do when another part is chosen.
    #[prop(into)]
    on_select: Callback<T>,
    /// Seçili bölümün içeriği.\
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

/// Başlığına basınca açılıp kapanan bölüm. Betik kapalıyken de çalışır.\
/// A section that opens and closes when its heading is pressed. It works with scripts off too.
#[component]
pub fn Collapse(
    /// Başlığı.\
    /// Its heading.
    #[prop(into)]
    label: Signal<String>,
    /// Açık mı başlasın?\
    /// Should it start open?
    #[prop(optional)]
    open: bool,
    /// İçeriği.\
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
/// çift tıklayınca ilk boyutuna döner. Çok daraltılınca kapanır.\
/// A panel beside or below the page whose edge is dragged. The edge also moves with the arrows, a
/// double click restores its first size, and it closes when it is made very narrow.
#[component]
pub fn PanelView(
    /// Başlığı.\
    /// Its heading.
    #[prop(into)]
    label: Signal<String>,
    /// Boyutu ve açık olduğu, piksel olarak.\
    /// Its size and whether it is open, in pixels.
    panel: RwSignal<Panel>,
    /// Sayfanın altında mı durur? Verilmezse yanındadır.\
    /// Is it below the page? Beside it if not given.
    #[prop(optional)]
    below: bool,
    /// Boyutunun tarayıcıda saklanacağı ad.\
    /// The name under which its size is kept in the browser.
    #[prop(optional, into)]
    remember: Option<String>,
    /// Panelin yanındaki sayfa.\
    /// The page beside the panel.
    #[prop(into)]
    page: ViewFn,
    /// Panelin içi.\
    /// The inside of the panel.
    children: Children,
) -> impl IntoView {
    if let Some(remember) = remember {
        keep(remember, panel, Panel::layout, Panel::set_layout);
    }
    let open = Memo::new(move |_| panel.with(Panel::is_open));
    let class = if below {
        "tv-panes tv-below"
    } else {
        "tv-panes"
    };
    view! {
        <div class=class style=move || css(format!("--size: {}px", panel.get().size()))>
            <div class="tv-pane-page">{page.run()}</div>
            <section
                class="tv-pane"
                aria-label=move || label.get()
                hidden=move || !open.get()
            >
                <Edge
                    side=if below { Side::Below } else { Side::End }
                    label
                    panel
                />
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

/// Kişinin resmi, yoksa adının baş harfleri.\
/// The picture of a person, or the initials of the name if there is none.
#[component]
pub fn Avatar(
    /// Kişinin adı.\
    /// The name of the person.
    #[prop(into)]
    name: String,
    /// Resmin adresi.\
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
