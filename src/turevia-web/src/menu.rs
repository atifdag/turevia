use std::time::Duration;

use leptos::ev::{KeyboardEvent, MouseEvent, PointerEvent};
use leptos::html::Div;
use leptos::leptos_dom::helpers::{TimeoutHandle, set_timeout_with_handle};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use turevia_messages::Words;
use turevia_shell::{Menu, MenuKey, Shortcut};
use turevia_theme::{ButtonKind, Icon, Theme};
use web_sys::{Element, HtmlElement};

use crate::css::css;
use crate::popup::{Popup, focus_first};
use crate::search_list::left;
use crate::{Button, IconButton, IconView, text};

/// Menünün satırı.\
/// A row of a menu.
///
/// ```
/// use turevia_locale::Locale;
/// use turevia_messages::Words;
/// use turevia_shell::Shortcut;
/// use turevia_theme::Icon;
/// use turevia_web::MenuItem;
///
/// let copy = MenuItem::new(Words::of(&Locale::TURKISH).copy, || ())
///     .icon(Icon::Copy)
///     .shortcut(Shortcut::command("C"));
/// ```
#[derive(Clone, Debug)]
pub struct MenuItem {
    label: String,
    detail: Option<String>,
    heading: bool,
    icon: Option<Icon>,
    swatch: Option<Theme>,
    shortcut: Option<Shortcut>,
    checked: Option<bool>,
    danger: bool,
    disabled: bool,
    line: bool,
    run: Callback<()>,
}

impl MenuItem {
    /// Yazısı ve basılınca yapılacak iş.\
    /// Its text and what to do when it is pressed.
    #[must_use]
    pub fn new(label: impl Into<String>, run: impl Fn() + Send + Sync + 'static) -> Self {
        Self {
            label: label.into(),
            detail: None,
            heading: false,
            icon: None,
            swatch: None,
            shortcut: None,
            checked: None,
            danger: false,
            disabled: false,
            line: false,
            run: Callback::new(move |()| run()),
        }
    }

    /// Basılamayan başlık; ardındaki satırlar onun bölümüdür. Hesap menüsünün üstündeki ad için
    /// kullanılır.\
    /// A heading that cannot be pressed; the rows after it are its section. It is used for the name
    /// at the top of an account menu.
    ///
    /// ```
    /// use turevia_web::MenuItem;
    ///
    /// let person = MenuItem::heading("Ada Brook").detail("ada@example.com");
    /// ```
    #[must_use]
    pub fn heading(label: impl Into<String>) -> Self {
        Self {
            heading: true,
            ..Self::new(label, || ())
        }
    }

    /// Yazının altındaki küçük satır.\
    /// The small line below the text.
    #[must_use]
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// Başındaki simge.\
    /// The icon at its start.
    #[must_use]
    pub const fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Başında, simgenin yerinde temanın renk noktası.\
    /// The color dot of the theme at its start, in place of the icon.
    #[must_use]
    pub const fn swatch(mut self, theme: Theme) -> Self {
        self.swatch = Some(theme);
        self
    }

    /// Sonunda yazan kısayol. Kısayolu çalıştırmak için `use_shortcuts` da çağrılır.\
    /// The shortcut written at its end. To make the shortcut work `use_shortcuts` is called too.
    #[must_use]
    pub const fn shortcut(mut self, shortcut: Shortcut) -> Self {
        self.shortcut = Some(shortcut);
        self
    }

    /// Biri seçili olan satırlardan; seçiliyse sonunda işaret durur.\
    /// One of the rows of which one is chosen; if it is the chosen one, it has a mark at its end.
    #[must_use]
    pub const fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// Silen iş; kırmızı yazılır.\
    /// An action that deletes; it is written in red.
    #[must_use]
    pub const fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    /// Basılamaz mı?\
    /// Can it not be pressed?
    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Öncekilerden bir çizgiyle ayrılır.\
    /// It is separated from the previous ones with a line.
    #[must_use]
    pub const fn separated(mut self) -> Self {
        self.line = true;
        self
    }
}

/// Kısayollar Apple'daki gibi mi yazılsın?\
/// Should the shortcuts be written as on Apple?
pub(crate) fn is_apple() -> bool {
    let platform = window().navigator().platform().unwrap_or_default();
    platform.starts_with("Mac") || platform.starts_with("iP")
}

/// Satırların yazısı ve basılıp basılamadığı.\
/// The text of the rows and whether they can be pressed.
type Rows<'a> = &'a [(&'a str, bool)];

/// Satırlar ve menüdeki sıraları.\
/// The rows and their places in the menu.
type Numbered = Vec<(usize, MenuItem)>;

/// Menünün satırları. Açılınca basılabilen ilk satıra odaklanır.\
/// The rows of the menu. On opening it focuses the first row that can be pressed.
#[component]
fn MenuList(
    label: Signal<String>,
    items: Vec<MenuItem>,
    /// Menüyü kapatır; `true` ise odak açana döner.\
    /// Closes the menu; if `true` the focus returns to what opened it.
    close: Callback<bool>,
) -> impl IntoView {
    let node = NodeRef::<Div>::new();
    let rows: Vec<_> = items
        .iter()
        .map(|item| (item.label.clone(), !item.disabled && !item.heading))
        .collect();
    let with_rows = move |work: &dyn Fn(Rows<'_>) -> Menu| {
        let rows: Vec<_> = rows.iter().map(|(text, on)| (text.as_str(), *on)).collect();
        work(&rows)
    };
    let menu = RwSignal::new(with_rows(&|rows| Menu::new(rows)));
    // Odak beklemeden taşınır; yoksa ok tuşunun ardından basılan Enter önceki satırı seçerdi.
    // The focus moves at once; otherwise Enter pressed after an arrow key would choose the previous
    // row.
    let go = move || {
        if let Some(menu) = menu.try_get_untracked() {
            let at = menu.at();
            focus_first(
                node.try_get_untracked().flatten(),
                &format!("[data-at='{at}']"),
            );
        }
    };
    // Yeni açılan menü ancak çizilince odaklanabilir. O zamana kadar başka satıra geçildiyse odak
    // orada kalır.
    // A menu that has just opened can get the focus only when it is drawn. If another row was
    // reached by then, the focus stays there.
    Effect::new(move |_| request_animation_frame(go));
    let press = move |event: KeyboardEvent| {
        let key = match event.key().as_str() {
            "ArrowUp" => MenuKey::Up,
            "ArrowDown" => MenuKey::Down,
            "Home" => MenuKey::First,
            "End" => MenuKey::Last,
            "Escape" => {
                event.prevent_default();
                event.stop_propagation();
                close.run(true);
                return;
            }
            "Tab" => {
                close.run(true);
                return;
            }
            key => {
                let mut letters = key.chars();
                let (Some(letter), None) = (letters.next(), letters.next()) else {
                    return;
                };
                if letter == ' ' || event.ctrl_key() || event.meta_key() || event.alt_key() {
                    return;
                }
                MenuKey::Letter(letter)
            }
        };
        event.prevent_default();
        event.stop_propagation();
        let now = with_rows(&|rows| {
            let mut now = menu.get_untracked();
            now.press(key, rows);
            now
        });
        menu.set(now);
        go();
    };
    let apple = is_apple();
    let row = move |(at, item): (usize, MenuItem)| {
        let detail = item
            .detail
            .map(|detail| view! { <small dir="auto">{detail}</small> });
        if item.heading {
            return view! {
                {item.line.then(|| view! { <hr class="tv-separator" /> })}
                <div class="tv-menu-heading">
                    <span dir="auto">{item.label}</span>
                    {detail}
                </div>
            }
            .into_any();
        }
        let run = item.run;
        let class = if item.danger {
            "tv-row tv-menu-danger"
        } else {
            "tv-row"
        };
        let role = if item.checked.is_some() {
            "menuitemradio"
        } else {
            "menuitem"
        };
        let checked = item.checked.map(|on| if on { "true" } else { "false" });
        let front = match (item.swatch, item.icon) {
            (Some(theme), _) => {
                let color = turevia_theme::output::swatch(&theme);
                view! { <span class="tv-swatch" style=css(color)></span> }.into_any()
            }
            (None, Some(icon)) => view! { <IconView icon /> }.into_any(),
            (None, None) => view! { <span class="tv-icon"></span> }.into_any(),
        };
        let mark = (item.checked == Some(true)).then(|| view! { <IconView icon=Icon::Check /> });
        let shortcut = item.shortcut.map(|shortcut| {
            view! { <kbd dir="ltr">{shortcut.label(apple)}</kbd> }
        });
        view! {
            {item.line.then(|| view! { <hr class="tv-separator" /> })}
            <button
                type="button"
                class=class
                role=role
                aria-checked=checked
                tabindex="-1"
                data-at=at.to_string()
                disabled=item.disabled
                on:pointermove=move |_| {
                    if menu.get_untracked().at() != at {
                        menu.update(|menu| menu.point(at));
                        go();
                    }
                }
                on:focus=move |_| {
                    if menu.get_untracked().at() != at {
                        menu.update(|menu| menu.point(at));
                    }
                }
                on:click=move |_| {
                    close.run(true);
                    run.run(());
                }
            >
                {front}
                <span class="tv-row-text" dir="auto">{item.label}{detail}</span>
                {shortcut}
                {mark}
            </button>
        }
        .into_any()
    };
    let bare = items
        .iter()
        .all(|item| item.icon.is_none() && item.swatch.is_none());
    // Başlık ile ardındaki satırlar bir bölümdür; ekran okuyucu bölüme girerken adını okur.
    // A heading and the rows after it are a section; the screen reader reads its name on entering.
    let mut all: Vec<(Option<String>, Numbered)> = Vec::new();
    for (at, item) in items.into_iter().enumerate() {
        if item.heading || all.is_empty() {
            let name = [Some(item.label.as_str()), item.detail.as_deref()];
            let name = name.into_iter().flatten().collect::<Vec<_>>().join(", ");
            all.push((item.heading.then_some(name), Vec::new()));
        }
        if let Some((_, rows)) = all.last_mut() {
            rows.push((at, item));
        }
    }
    let sections = all.into_iter().map(|(name, rows)| {
        let rows = rows.into_iter().map(row).collect_view();
        match name {
            Some(name) => view! { <div role="group" aria-label=name>{rows}</div> }.into_any(),
            None => rows.into_any(),
        }
    });
    let sections = sections.collect_view();
    view! {
        <div
            node_ref=node
            class=if bare { "tv-menu tv-bare-menu" } else { "tv-menu" }
            role="menu"
            aria-label=move || label.get()
            on:keydown=press
        >
            {sections}
        </div>
    }
    .into_any()
}

/// Basınca altında menü açılan düğme.\
/// A button that opens a menu below it.
#[component]
pub fn MenuButton(
    /// Yazısı; yalnız simge veya resim görünüyorsa adı.\
    /// Its text, or its name if only an icon or a picture is seen.
    #[prop(into)]
    label: Signal<String>,
    /// Düğmede adının yerine görünen yazı; adı bu yazıyı da içermelidir.\
    /// The text seen on the button instead of its name; the name should contain this text too.
    #[prop(optional, into)]
    shown: MaybeProp<String>,
    /// Menünün satırları; her açılışta yeniden okunur.\
    /// The rows of the menu; they are read again on every opening.
    #[prop(into)]
    items: Signal<Vec<MenuItem>>,
    /// Simgesi.\
    /// Its icon.
    #[prop(optional, into)]
    icon: MaybeProp<Icon>,
    /// Yalnız simge mi görünsün?\
    /// Should only the icon be seen?
    #[prop(optional)]
    only_icon: bool,
    /// Türü.\
    /// Its kind.
    #[prop(default = ButtonKind::Quiet)]
    kind: ButtonKind,
    /// Basılamaz mı?\
    /// Can it not be pressed?
    #[prop(optional, into)]
    disabled: Signal<bool>,
    /// Simge ve yazı yerine görünecek olan, örneğin kişinin resmi.\
    /// What is seen instead of the icon and the text, for example the picture of a person.
    #[prop(optional, into)]
    face: Option<ViewFn>,
) -> impl IntoView {
    let open = RwSignal::new(false);
    let node = NodeRef::<leptos::html::Span>::new();
    let close = Callback::new(move |back: bool| {
        open.set(false);
        if back {
            focus_first(node.get_untracked().as_deref(), "button");
        }
    });
    let press = move || open.update(|open| *open = !*open);
    let expanded = move || if open.get() { "true" } else { "false" };
    let button = match face {
        Some(face) => view! {
            <button
                type="button"
                class="tv-face-button"
                aria-label=move || label.get()
                aria-haspopup="menu"
                aria-expanded=expanded
                disabled=move || disabled.get()
                on:click=move |_| press()
            >
                {face.run()}
            </button>
        }
        .into_any(),
        None if only_icon => view! {
            <IconButton
                icon=Signal::derive(move || icon.get().unwrap_or(Icon::More))
                label
                kind
                disabled
                on_press=press
                attr:aria-haspopup="menu"
                attr:aria-expanded=expanded
            />
        }
        .into_any(),
        None => view! {
            <Button
                icon
                end_icon=Icon::ChevronDown
                label=Signal::derive(move || shown.get().unwrap_or_else(|| label.get()))
                kind
                disabled
                on_press=press
                attr:aria-label=move || shown.get().map(|_| label.get())
                attr:aria-haspopup="menu"
                attr:aria-expanded=expanded
            />
        }
        .into_any(),
    };
    view! {
        <span
            class="tv-anchor"
            node_ref=node
            on:focusout=move |event| {
                if left(&event) {
                    open.set(false);
                }
            }
            on:keydown=move |event: KeyboardEvent| {
                if event.key() == "ArrowDown" && !open.get_untracked() && !disabled.get_untracked() {
                    event.prevent_default();
                    open.set(true);
                }
            }
        >
            {button}
            <Popup open>
                {move || {
                    open.get()
                        .then(|| {
                            view! { <MenuList label items=items.get_untracked() close /> }
                        })
                }}
            </Popup>
        </span>
    }
    .into_any()
}

/// Asıl işi yapan düğme ile yanında öteki seçenekleri açan ok.\
/// A button that does the main action with an arrow next to it that opens the other options.
#[component]
pub fn SplitButton(
    /// Asıl işin yazısı.\
    /// The text of the main action.
    #[prop(into)]
    label: Signal<String>,
    /// Asıl iş.\
    /// The main action.
    #[prop(into)]
    on_press: Callback<()>,
    /// Öteki seçenekler.\
    /// The other options.
    #[prop(into)]
    items: Signal<Vec<MenuItem>>,
    /// Türü.\
    /// Its kind.
    #[prop(default = ButtonKind::Primary)]
    kind: ButtonKind,
    /// Simgesi.\
    /// Its icon.
    #[prop(optional, into)]
    icon: MaybeProp<Icon>,
    /// Asıl iş sürüyor mu?\
    /// Is the main action going on?
    #[prop(optional, into)]
    busy: Signal<bool>,
    /// Basılamaz mı?\
    /// Can it not be pressed?
    #[prop(optional, into)]
    disabled: Signal<bool>,
) -> impl IntoView {
    let closed = Signal::derive(move || disabled.get() || busy.get());
    view! {
        <span class="tv-split" role="group" aria-label=move || label.get()>
            <Button label kind icon busy disabled on_press />
            <MenuButton
                label=text(|w: &Words| w.more)
                items
                icon=Icon::ChevronDown
                only_icon=true
                kind
                disabled=closed
            />
        </span>
    }
    .into_any()
}

/// Basılı tutma süresi.\
/// How long to hold for a long press.
const HOLD: Duration = Duration::from_millis(500);

/// Sağ tıklayınca, menü tuşuna basınca veya dokunmatik ekranda basılı tutunca içeriğin üstünde
/// menü açar.\
/// Opens a menu over its content on a right click, on the menu key or on a long press on a touch
/// screen.
#[component]
pub fn ContextMenu(
    /// Menünün ekran okuyucuda okunan adı.\
    /// The name of the menu read by the screen reader.
    #[prop(into)]
    label: Signal<String>,
    /// Menünün satırları; her açılışta yeniden okunur. Boşsa tarayıcının kendi menüsü açılır.\
    /// The rows of the menu; they are read again on every opening. If it is empty the browser's own
    /// menu opens.
    #[prop(into)]
    items: Signal<Vec<MenuItem>>,
    /// İçeriği.\
    /// Its content.
    children: Children,
) -> impl IntoView {
    let node = NodeRef::<Div>::new();
    let open = RwSignal::new(false);
    let place = RwSignal::new((0, 0));
    let from = StoredValue::new_local(None::<HtmlElement>);
    let timer = StoredValue::new_local(None::<TimeoutHandle>);
    // Basılı tutunca parmak kalkarken gelen tıklama içeriğe gitmez.
    // The click that comes when the finger is lifted after a long press does not reach the content.
    let held = StoredValue::new(false);
    let close = Callback::new(move |back: bool| {
        open.set(false);
        if let (true, Some(from)) = (back, from.get_value()) {
            let _ = from.focus();
        }
    });
    let show = move |x: i32, y: i32| {
        let active = document().active_element();
        from.set_value(active.and_then(|one| one.dyn_into().ok()));
        place.set((x, y));
        open.set(true);
    };
    // Menü pencereye sığacağı yere kayar; sağdan sola dilde noktanın soluna açılır.
    // The menu moves to where it fits in the window; in a right-to-left language it opens to the
    // left of the point.
    Effect::new(move |_| {
        let (true, (x, y)) = (open.get(), place.get()) else {
            return;
        };
        let Some(node) = node.get() else { return };
        let _ = node.show_popover();
        let size = |value: Result<leptos::wasm_bindgen::JsValue, _>| {
            value
                .ok()
                .and_then(|size| size.as_f64())
                .unwrap_or_default()
        };
        let (wide, tall) = (size(window().inner_width()), size(window().inner_height()));
        let own = node.get_bounding_client_rect();
        let rtl = node.matches(":dir(rtl)").unwrap_or_default();
        let x = f64::from(x) - if rtl { own.width() } else { 0.0 };
        let x = x.min(wide - own.width()).max(0.0);
        let y = f64::from(y).min(tall - own.height()).max(0.0);
        web_sys::HtmlElement::style(&node).set_css_text(&format!("left: {x}px; top: {y}px"));
    });
    Effect::new(move |_| {
        if !open.get()
            && let Some(node) = node.get()
        {
            let _ = node.hide_popover();
        }
    });
    Effect::new(move |_| {
        let outside = window_event_listener(leptos::ev::pointerdown, move |event| {
            let inside = node.get_untracked().is_some_and(|node| {
                node.contains(event.target().and_then(|at| at.dyn_into().ok()).as_ref())
            });
            if open.get_untracked() && !inside {
                close.run(false);
            }
        });
        on_cleanup(move || outside.remove());
    });
    let menu = move |event: MouseEvent| {
        if items.with_untracked(Vec::is_empty) {
            return;
        }
        event.prevent_default();
        event.stop_propagation();
        if event.button() == 2 || held.get_value() {
            show(event.client_x(), event.client_y());
        } else {
            // Klavyeden: odaktaki öğenin altında açılır.
            // From the keyboard: it opens below the focused item.
            let own = event_target::<Element>(&event).get_bounding_client_rect();
            #[expect(
                clippy::cast_possible_truncation,
                reason = "ekran koordinatı i32'ye sığar"
            )]
            show(own.left() as i32, own.bottom() as i32);
        }
    };
    let stop = move || {
        if let Some(timer) = timer.try_update_value(Option::take).flatten() {
            timer.clear();
        }
    };
    on_cleanup(stop);
    let hold = move |event: PointerEvent| {
        held.set_value(false);
        if event.pointer_type() != "touch" || items.with_untracked(Vec::is_empty) {
            return;
        }
        let (x, y) = (event.client_x(), event.client_y());
        let ring = move || {
            held.set_value(true);
            show(x, y);
        };
        timer.set_value(set_timeout_with_handle(ring, HOLD).ok());
    };
    view! {
        <div
            class="tv-context"
            on:contextmenu=menu
            on:pointerdown=hold
            on:pointerup=move |_| stop()
            on:pointercancel=move |_| stop()
            on:pointermove=move |event| {
                if event.movement_x().abs() + event.movement_y().abs() > 4 {
                    stop();
                }
            }
            on:click:capture=move |event| {
                if held.get_value() {
                    held.set_value(false);
                    event.prevent_default();
                    event.stop_propagation();
                }
            }
        >
            {children()}
        </div>
        <div
            node_ref=node
            class="tv-popup tv-at-point"
            popover="manual"
            on:focusout=move |event| {
                if left(&event) {
                    open.set(false);
                }
            }
        >
            {move || {
                open.get().then(|| view! { <MenuList label items=items.get_untracked() close /> })
            }}
        </div>
    }
    .into_any()
}
