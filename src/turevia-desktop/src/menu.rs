//! Düğmenin altında ve basılan yerde açılan menü.\
//! The menu that opens under a button and where it was pressed.

use std::rc::Rc;

use accesskit::Role;
use iced::advanced::text::Paragraph as _;
use iced::advanced::widget::{Id, Tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout};
use iced::border::Radius;
use iced::keyboard::{self, Key, key::Named};
use iced::widget::{Column, container, space};
use iced::{Element, Length, Rectangle, Size, Theme, Vector, mouse};
use turevia_messages::Words;
use turevia_shell::{Menu, MenuKey, Shortcut};
use turevia_theme::{ButtonKind, Color, Icon, size};

use crate::Button;
use crate::choice::Line;
use crate::focus::Where;
use crate::local::{Local, Once, Wish};
use crate::part::Part;
use crate::popup::Popup;
use crate::short::{Short, write};
use crate::ui::{Ui, paint};
use crate::watch::Watch;
use crate::wrap::passes;

/// Menünün en dar ve en geniş hâli.\
/// The narrowest and the widest a menu gets.
const WIDTH: [f32; 2] = [192.0, 384.0];

/// Menünün kenar boşluğu.\
/// The space at the edge of the menu.
const EDGE: f32 = size::GAP / 2.0;

/// Menünün satırı.\
/// A row of a menu.
///
/// ```
/// use turevia_desktop::MenuItem;
/// use turevia_locale::Locale;
/// use turevia_messages::Words;
/// use turevia_shell::Shortcut;
/// use turevia_theme::Icon;
///
/// let copy = MenuItem::new(Words::of(&Locale::TURKISH).copy)
///     .icon(Icon::Copy)
///     .shortcut(Shortcut::command("C"))
///     .on_press("copy");
/// ```
#[derive(Debug, Clone)]
pub struct MenuItem<Message> {
    label: String,
    detail: Option<String>,
    heading: bool,
    icon: Option<Icon>,
    shortcut: Option<Shortcut>,
    checked: Option<bool>,
    swatch: Option<Color>,
    danger: bool,
    line: bool,
    message: Option<Message>,
}

impl<Message> MenuItem<Message> {
    /// Yazısı. İleti verilmezse satır görünür ama basılamaz.\
    /// Its text. If no message is given the row is seen but cannot be pressed.
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            detail: None,
            heading: false,
            icon: None,
            shortcut: None,
            checked: None,
            swatch: None,
            danger: false,
            line: false,
            message: None,
        }
    }

    /// Basılamayan başlık; hesap menüsünün üstündeki ad için kullanılır.\
    /// A heading that cannot be pressed; it is used for the name at the top of an account menu.
    ///
    /// ```
    /// use turevia_desktop::MenuItem;
    ///
    /// let person = MenuItem::<()>::heading("Ada Brook").detail("ada@example.com");
    /// ```
    #[must_use]
    pub fn heading(label: impl Into<String>) -> Self {
        Self {
            heading: true,
            ..Self::new(label)
        }
    }

    /// Yazının altındaki küçük satır.\
    /// The small line below the text.
    #[must_use]
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// Ekran okuyucunun okuduğu yazı.\
    /// The text the screen reader reads.
    fn told(&self) -> String {
        match &self.detail {
            Some(detail) => format!("{}, {detail}", self.label),
            None => self.label.clone(),
        }
    }

    /// Seçilince gönderilecek ileti.\
    /// The message to send when it is chosen.
    #[must_use]
    pub fn on_press(mut self, message: Message) -> Self {
        self.message = Some(message);
        self
    }

    /// Başındaki simge.\
    /// The icon at its start.
    #[must_use]
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Başında temanın ana renginden bir daire durur; tema seçilen satır içindir.\
    /// A disc in the accent color of the theme stands at its start; it is for a row that chooses a
    /// theme.
    #[must_use]
    pub fn swatch(mut self, ui: &Ui, theme: &turevia_theme::Theme) -> Self {
        self.swatch = Some(theme.colors(ui.dark).accent);
        self
    }

    /// Sonunda yazan kısayol. Tuşu uygulama dinler.\
    /// The shortcut written at its end. The app listens to the keys.
    #[must_use]
    pub fn shortcut(mut self, shortcut: Shortcut) -> Self {
        self.shortcut = Some(shortcut);
        self
    }

    /// Biri seçili olan satırlardan; seçiliyse sonunda işaret durur.\
    /// One of the rows of which one is chosen; if it is the chosen one, it has a mark at its end.
    #[must_use]
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// Silen iş; kırmızı yazılır.\
    /// An action that deletes; it is written in red.
    #[must_use]
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    /// Öncekilerden bir çizgiyle ayrılır.\
    /// It is separated from the previous ones with a line.
    #[must_use]
    pub fn separated(mut self) -> Self {
        self.line = true;
        self
    }
}

/// Menüde olan. Satırları olan her parça bunu [`Rows::step`] ile işler.\
/// What happens in a menu. Every part that has rows works it in with [`Rows::step`].
#[derive(Debug, Clone, Copy)]
pub(crate) enum Step {
    Key(MenuKey),
    Hover(usize),
    Pick(Option<usize>),
}

impl Step {
    /// Tuşun menüdeki işi.\
    /// What the key does in a menu.
    pub(crate) const fn of(key: Named) -> Option<Self> {
        Some(match key {
            Named::ArrowUp => Self::Key(MenuKey::Up),
            Named::ArrowDown => Self::Key(MenuKey::Down),
            Named::Home => Self::Key(MenuKey::First),
            Named::End => Self::Key(MenuKey::Last),
            Named::Enter | Named::Space => Self::Pick(None),
            _ => return None,
        })
    }
}

/// Açılan menünün satırları.\
/// The rows of a menu that opens.
#[derive(Clone)]
pub(crate) struct Rows<Message> {
    ui: Ui,
    label: String,
    items: Vec<MenuItem<Message>>,
}

impl<Message: Clone> Rows<Message> {
    pub(crate) fn new(ui: &Ui, label: String, items: Vec<MenuItem<Message>>) -> Self {
        Self {
            ui: *ui,
            label,
            items,
        }
    }

    fn names(&self) -> Vec<(&str, bool)> {
        let rows = self.items.iter();
        let name = |item: &'_ MenuItem<Message>| item.message.is_some() && !item.heading;
        rows.map(|item| (item.label.as_str(), name(item))).collect()
    }

    /// Yeni açılan menü.\
    /// A menu that has just opened.
    pub(crate) fn open(&self) -> Menu {
        Menu::new(&self.names())
    }

    /// Menünün içi; klavye odağını `id` ile alır.\
    /// The inside of the menu; it takes the keyboard focus with `id`.
    pub(crate) fn panel<'a>(&self, menu: Menu, id: Id) -> Element<'a, Step> {
        let ui = &self.ui;
        let mut rows = Vec::new();
        for (at, item) in self.items.iter().enumerate() {
            if item.line {
                rows.push(container(ui.separator()).padding([EDGE, 0.0]).into());
            }
            rows.push(self.row(at, item, menu.at() == at));
        }
        let rows = container(Column::with_children(rows)).padding(EDGE);
        let content = Snug {
            content: ui.bare_scroll(rows).width(Length::Fill).into(),
            width: self.width(),
        };
        Part::new(Role::Menu, self.label.clone(), Element::new(content))
            .keys(ui, Step::of)
            .letters(|letter| Some(Step::Key(MenuKey::Letter(letter))))
            .without_ring()
            .id(id)
            .into()
    }

    /// En geniş satırın, kenar boşluklarıyla birlikte eni.\
    /// The width of the widest row, together with the space at the edges.
    fn width(&self) -> f32 {
        let long = |words: &str, size| write(words, self.ui.font(), size).min_width().ceil();
        let rows = self.items.iter().map(|item| {
            let icons = [
                item.swatch.is_some(),
                item.icon.is_some(),
                item.checked == Some(true),
            ];
            let icons = icons.into_iter().filter(|&on| on).count();
            let shortcut = item.shortcut.as_ref().map_or(0.0, |shortcut| {
                let words = shortcut.label(cfg!(target_os = "macos"));
                long(&words, size::SMALL_TEXT) + size::GAP
            });
            let icons = icons as f32 * (size::ICON + size::GAP);
            let detail = item.detail.as_ref();
            let detail = detail.map_or(0.0, |detail| long(detail, size::SMALL_TEXT));
            long(&item.label, size::TEXT).max(detail) + shortcut + icons
        });
        rows.fold(0.0, f32::max) + (size::GAP + EDGE) * 2.0
    }

    fn row<'a>(&self, at: usize, item: &MenuItem<Message>, current: bool) -> Element<'a, Step> {
        let (ui, colors) = (&self.ui, self.ui.colors());
        let words = |label: Short<'a, Step>| -> Element<'a, Step> {
            let detail = item.detail.as_ref();
            let detail = detail.map(|one| Short::new(ui, one.clone()).color(colors.muted).small());
            match detail {
                Some(detail) => Column::new().push(label).push(detail).into(),
                None => label.into(),
            }
        };
        let label = Short::new(ui, item.label.clone());
        if item.heading {
            return container(words(label.strong()))
                .padding([EDGE, size::GAP])
                .into();
        }
        let on = item.message.is_some();
        let ink = if item.danger {
            colors.danger
        } else {
            colors.text
        };
        let ink = paint(ink).scale_alpha(if on { 1.0 } else { 0.5 });
        let mut content = Vec::new();
        content.extend(item.swatch.map(swatch));
        content.extend(item.icon.map(|icon| ui.painted_icon(icon, ink)));
        content.push(words(label.ink(ink)));
        if let Some(shortcut) = &item.shortcut {
            let words = shortcut.label(cfg!(target_os = "macos"));
            content.push(ui.muted(words).size(size::SMALL_TEXT).into());
        }
        if item.checked == Some(true) {
            content.push(ui.icon(Icon::Check, colors.accent));
        }
        let pick = on.then_some(Step::Pick(Some(at)));
        let line = Line {
            content: ui.row(content).into(),
            chosen: false,
            current: current && on,
            message: pick,
        };
        let role = if item.checked.is_some() {
            Role::MenuItemRadio
        } else {
            Role::MenuItem
        };
        let mut part = Part::new(role, item.told(), line.draw(ui));
        part.facts.checked = item.checked;
        part.facts.current = current;
        part.facts.disabled = !on;
        if on && !current {
            part = part.on_hover(Step::Hover(at));
        }
        match pick {
            Some(pick) => part.on_press(pick).into(),
            None => part.into(),
        }
    }

    /// Olanı menüye işler; satır seçildiyse iletisini verir.\
    /// Works what happened into the menu; if a row was chosen it gives its message.
    pub(crate) fn step(&self, menu: &mut Menu, step: Step) -> Option<Message> {
        match step {
            Step::Key(key) => menu.press(key, &self.names()),
            Step::Hover(at) => menu.point(at),
            Step::Pick(at) => return self.items.get(at.unwrap_or(menu.at()))?.message.clone(),
        }
        None
    }
}

/// Temanın ana renginden küçük bir daire.\
/// A small disc in the accent color of the theme.
fn swatch<'a, Message: 'a>(color: Color) -> Element<'a, Message> {
    let side = size::GAP * 2.0;
    let disc = container(space()).width(side).height(side);
    let disc = disc.style(move |_| {
        container::background(paint(color)).border(iced::border::rounded(side / 2.0))
    });
    container(disc)
        .padding([0.0, (size::ICON - side) / 2.0])
        .into()
}

/// Basınca altında menü açan düğme. Oklar, Home, End ve harflerle gezilir; Esc ve seçim odağı
/// düğmeye döndürür.\
/// A button that opens a menu under it when pressed. It is walked through with the arrows, Home,
/// End and letters; Esc and choosing return the focus to the button.
#[derive(Clone)]
pub struct MenuButton<Message> {
    rows: Rows<Message>,
    icon: Option<Icon>,
    only_icon: bool,
    /// Düğme yerine kişinin baş harfleri durur.\
    /// The initials of the person stand in place of the button.
    person: bool,
    kind: ButtonKind,
    told: Option<String>,
    ink: Option<Color>,
    corners: Radius,
    lit: bool,
    beside: bool,
    disabled: bool,
    id: Option<Id>,
}

impl<Message: Clone> MenuButton<Message> {
    /// Yazısının sonunda aşağı ok duran düğme.\
    /// A button with a down arrow at the end of its text.
    pub fn new(ui: &Ui, label: impl Into<String>, items: Vec<MenuItem<Message>>) -> Self {
        Self {
            rows: Rows::new(ui, label.into(), items),
            icon: None,
            only_icon: false,
            person: false,
            kind: ButtonKind::default(),
            told: None,
            ink: None,
            corners: size::CONTROL_RADIUS.into(),
            lit: false,
            beside: false,
            disabled: false,
            id: None,
        }
    }

    /// Yalnız simgesi görünen düğme. `label` ekran okuyucuda okunur ve ipucu olur.\
    /// A button that shows only its icon. `label` is read by the screen reader and becomes the
    /// tooltip.
    pub fn only_icon(
        ui: &Ui,
        icon: Icon,
        label: impl Into<String>,
        items: Vec<MenuItem<Message>>,
    ) -> Self {
        Self {
            only_icon: true,
            kind: ButtonKind::Quiet,
            ..Self::new(ui, label, items).icon(icon)
        }
    }

    /// Kullanıcının kendi menüsü: düğme, adının baş harfleridir.\
    /// The user's own menu: the button is the initials of the name.
    pub fn person(ui: &Ui, name: impl Into<String>, items: Vec<MenuItem<Message>>) -> Self {
        Self {
            person: true,
            kind: ButtonKind::Quiet,
            ..Self::new(ui, name, items)
        }
    }

    /// Yazının başındaki simge.\
    /// The icon at the start of the text.
    #[must_use]
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Düğmenin görünüşü.\
    /// How the button looks.
    #[must_use]
    pub fn kind(mut self, kind: ButtonKind) -> Self {
        self.kind = kind;
        self
    }

    /// Ekran okuyucuda yazısının yerine okunan ad.\
    /// The name read by the screen reader instead of its text.
    pub(crate) fn told(mut self, name: String) -> Self {
        self.told = Some(name);
        self
    }

    /// Dolu renkli zeminin üstünde durur.\
    /// It stands on a ground filled with a color.
    pub(crate) fn ink(mut self, color: Color) -> Self {
        self.ink = Some(color);
        self
    }

    pub(crate) fn corners(mut self, corners: Radius) -> Self {
        self.corners = corners;
        self
    }

    pub(crate) fn lit(mut self, lit: bool) -> Self {
        self.lit = lit;
        self
    }

    /// Menü düğmenin yanında açılır.\
    /// The menu opens beside the button.
    pub(crate) fn beside(mut self) -> Self {
        self.beside = true;
        self
    }

    pub(crate) fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub(crate) fn id(mut self, id: Id) -> Self {
        self.id = Some(id);
        self
    }

    pub(crate) fn map<Other: Clone>(self, change: impl Fn(Message) -> Other) -> MenuButton<Other> {
        let items = self.rows.items.into_iter().map(|item| MenuItem {
            label: item.label,
            detail: item.detail,
            heading: item.heading,
            icon: item.icon,
            shortcut: item.shortcut,
            checked: item.checked,
            swatch: item.swatch,
            danger: item.danger,
            line: item.line,
            message: item.message.map(&change),
        });
        MenuButton {
            rows: Rows::new(&self.rows.ui, self.rows.label, items.collect()),
            icon: self.icon,
            only_icon: self.only_icon,
            person: self.person,
            kind: self.kind,
            told: self.told,
            ink: self.ink,
            corners: self.corners,
            lit: self.lit,
            beside: self.beside,
            disabled: self.disabled,
            id: self.id,
        }
    }

    /// Simgesi olan düğmenin yazısı kalkar; dar yer içindir.\
    /// The text of a button with an icon goes away; it is for a narrow place.
    pub(crate) fn short(mut self) -> Self {
        self.only_icon = self.icon.is_some();
        self
    }
}

struct State {
    button: Id,
    panel: Id,
    menu: Option<Menu>,
}

#[derive(Debug, Clone, Copy)]
enum Event {
    Toggle,
    Step(Step),
    Close,
    Away,
    Blank,
    Focus(bool),
}

impl<'a, Message: Clone + 'a> MenuButton<Message> {
    fn view(&self, state: &State) -> Element<'a, Event> {
        let (ui, label) = (&self.rows.ui, self.rows.label.clone());
        let mut button = match self.icon.filter(|_| self.only_icon) {
            Some(icon) => Button::only_icon(ui, icon, label),
            None if self.person => Button::new(ui, label.clone()).face(ui.face(&label)),
            None => {
                let button = Button::new(ui, label).tail(Icon::ChevronDown);
                match self.icon {
                    Some(icon) => button.icon(icon),
                    None => button,
                }
            }
        };
        if let Some(name) = &self.told {
            button = button.told(name.clone());
        }
        if let Some(ink) = self.ink {
            button = button.ink(ink);
        }
        if !self.disabled {
            button = button.on_press(Event::Toggle);
        }
        let corners = if self.person {
            size::BUTTON.into()
        } else {
            self.corners
        };
        let button = button
            .kind(self.kind)
            .corners(corners)
            .lit(self.lit)
            .expanded(state.menu.is_some())
            .id(state.button.clone());
        let panel = state.menu.map(|menu| {
            let panel = self.rows.panel(menu, state.panel.clone());
            panel.map(Event::Step)
        });
        let mut popup = Popup::new(ui, button, panel, Event::Close)
            .on_away(Event::Away)
            .on_blank(Event::Blank);
        if self.beside {
            popup = popup.beside();
        }
        Watch::new(state.button.clone(), popup, Event::Focus).into()
    }

    fn update(&self, state: &mut State, event: Event, out: &mut Vec<Message>) -> Wish {
        let panel = Wish::focus(state.panel.clone());
        let button = Wish::focus(state.button.clone());
        match event {
            Event::Toggle if state.menu.is_none() => {
                state.menu = Some(self.rows.open());
                return panel;
            }
            Event::Toggle | Event::Close => {
                state.menu = None;
                return button;
            }
            Event::Away | Event::Focus(false) => state.menu = None,
            Event::Focus(true) => {}
            Event::Blank => return panel,
            Event::Step(step) => {
                let menu = state.menu.as_mut();
                if let Some(message) = menu.and_then(|menu| self.rows.step(menu, step)) {
                    out.push(message);
                    state.menu = None;
                    return button;
                }
            }
        }
        Wish::NONE
    }
}

impl<'a, Message: Clone + 'a> From<MenuButton<Message>> for Element<'a, Message> {
    fn from(own: MenuButton<Message>) -> Self {
        let own = Rc::new(own);
        let id = own.id.clone();
        let button = id.clone();
        let start = move || State {
            button: button.clone().unwrap_or_else(Id::unique),
            panel: Id::unique(),
            menu: None,
        };
        let shown = Rc::clone(&own);
        let view = move |state: &State| shown.view(state);
        let update =
            move |state: &mut State, event, out: &mut Vec<Message>| own.update(state, event, out);
        Local::new(id, start, view, update).hug().into()
    }
}

/// Asıl işi yapan düğme ve yanında öteki seçenekleri açan ok.\
/// The button that does the main action and the arrow beside it that opens the other options.
///
/// ```
/// use turevia_desktop::{Button, MenuItem, SplitButton, Ui};
/// use turevia_messages::Words;
/// use turevia_theme::{ButtonKind, Icon};
///
/// fn save<'a>(ui: &Ui) -> iced::Element<'a, &'static str> {
///     let words = Words::of(&ui.locale);
///     let button = Button::new(ui, words.save).icon(Icon::Save).on_press("save");
///     let others = vec![MenuItem::new(words.export).on_press("export")];
///     SplitButton::new(ui, button.kind(ButtonKind::Primary), others).into()
/// }
/// ```
pub struct SplitButton<'a, Message> {
    ui: Ui,
    button: Button<'a, Message>,
    items: Vec<MenuItem<Message>>,
}

impl<'a, Message: Clone + 'a> SplitButton<'a, Message> {
    /// Asıl düğme ve ok basılınca açılan satırlar. Düğme pasifse veya bekliyorsa ok da pasiftir.\
    /// The main button and the rows that open when the arrow is pressed. If the button is disabled
    /// or waiting, the arrow is disabled too.
    pub fn new(ui: &Ui, button: Button<'a, Message>, items: Vec<MenuItem<Message>>) -> Self {
        Self {
            ui: *ui,
            button,
            items,
        }
    }
}

impl<'a, Message: Clone + 'a> From<SplitButton<'a, Message>> for Element<'a, Message> {
    fn from(own: SplitButton<'a, Message>) -> Self {
        let ui = own.ui;
        let round = size::CONTROL_RADIUS;
        let (left, right) = (iced::border::left(round), iced::border::right(round));
        let (start, end) = if ui.rtl() {
            (right, left)
        } else {
            (left, right)
        };
        let (kind, name) = (own.button.look(), own.button.name().to_owned());
        let disabled = own.button.is_disabled() || own.button.is_busy();
        let more = Words::of(&ui.locale).more;
        let menu = MenuButton::only_icon(&ui, Icon::ChevronDown, more, own.items)
            .kind(kind)
            .corners(end)
            .disabled(disabled);
        let row = ui.row(vec![own.button.corners(start).into(), menu.into()]);
        Part::new(Role::Group, name, row.spacing(1)).into()
    }
}

/// İçeriğe sağ tıklanınca basılan yerde, klavyenin menü tuşuyla odaktaki öğenin üstünde açılan
/// menü. Kapanınca odak eski yerine döner.\
/// The menu that opens where the content is right-clicked, or over the focused item with the menu
/// key of the keyboard. When it closes the focus returns to its old place.
///
/// ```
/// use turevia_desktop::{ContextMenu, MenuItem, Ui};
/// use turevia_messages::Words;
///
/// fn file<'a>(ui: &Ui, row: iced::Element<'a, &'static str>) -> iced::Element<'a, &'static str> {
///     let words = Words::of(&ui.locale);
///     let items = vec![MenuItem::new(words.open).on_press("open")];
///     ContextMenu::new(ui, words.options, items, row).into()
/// }
/// ```
pub struct ContextMenu<'a, Message> {
    rows: Rows<Message>,
    content: Once<Element<'a, Message>>,
}

impl<'a, Message: Clone + 'a> ContextMenu<'a, Message> {
    /// `label` menünün ekran okuyucuda okunan adıdır.\
    /// `label` is the name of the menu read by the screen reader.
    pub fn new(
        ui: &Ui,
        label: impl Into<String>,
        items: Vec<MenuItem<Message>>,
        content: impl Into<Element<'a, Message>>,
    ) -> Self {
        Self {
            rows: Rows::new(ui, label.into(), items),
            content: Once::new(content.into()),
        }
    }

    fn view(&self, state: &Called) -> Element<'a, Call<Message>> {
        let content = self.content.take().map(Call::Own);
        let content = Element::new(Caller {
            content,
            on_call: |point, back| Call::Open(point, back),
        });
        let (menu, point) = state.open.unzip();
        let panel = menu.map(|menu| {
            let panel = self.rows.panel(menu, state.panel.clone());
            Watch::new(state.panel.clone(), panel.map(Call::Step), Call::Focus).into()
        });
        Popup::new(&self.rows.ui, content, panel, Call::Close)
            .on_away(Call::Away)
            .on_blank(Call::Blank)
            .at(point.unwrap_or_default())
            .into()
    }

    fn update(&self, state: &mut Called, call: Call<Message>, out: &mut Vec<Message>) -> Wish {
        let panel = Wish::focus(state.panel.clone());
        match call {
            Call::Own(message) => out.push(message),
            Call::Open(point, back) => {
                state.open = Some((self.rows.open(), point));
                state.back = back;
                return panel;
            }
            Call::Close => {
                state.open = None;
                return Wish::back(state.back);
            }
            Call::Away | Call::Focus(false) => state.open = None,
            Call::Focus(true) => {}
            Call::Blank => return panel,
            Call::Step(step) => {
                let menu = state.open.as_mut();
                if let Some(message) = menu.and_then(|(menu, _)| self.rows.step(menu, step)) {
                    out.push(message);
                    state.open = None;
                    return Wish::back(state.back);
                }
            }
        }
        Wish::NONE
    }
}

struct Called {
    panel: Id,
    /// Açık menü ve içerikteki yeri.\
    /// The open menu and its place in the content.
    open: Option<(Menu, Vector)>,
    /// Menü açılmadan önce odağın içerikteki sırası.\
    /// The order of the focus in the content before the menu opened.
    back: Option<usize>,
}

#[derive(Debug, Clone)]
enum Call<Message> {
    Own(Message),
    Open(Vector, Option<usize>),
    Step(Step),
    Close,
    Away,
    Blank,
    Focus(bool),
}

impl<'a, Message: Clone + 'a> From<ContextMenu<'a, Message>> for Element<'a, Message> {
    fn from(own: ContextMenu<'a, Message>) -> Self {
        let size = own.content.width();
        let own = Rc::new(own);
        let start = || Called {
            panel: Id::unique(),
            open: None,
            back: None,
        };
        let shown = Rc::clone(&own);
        let view = move |state: &Called| shown.view(state);
        let update =
            move |state: &mut Called, call, out: &mut Vec<Message>| own.update(state, call, out);
        Local::new(None, start, view, update).width(size).into()
    }
}

/// Menüsünün istendiği yeri bildiren içerik.\
/// Content that tells where its menu was asked for.
struct Caller<'a, Message> {
    content: Element<'a, Message>,
    on_call: fn(Vector, Option<usize>) -> Message,
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Caller<'_, Message> {
    passes!(content: children size layout operate mouse draw overlay);

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &iced::Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let content = self.content.as_widget_mut();
        content.update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        if shell.is_event_captured() {
            return;
        }
        let bounds = layout.bounds();
        let seen = bounds.intersection(viewport).unwrap_or_default();
        let mut focus = Where::default();
        match event {
            iced::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)) => {
                let Some(place) = cursor.position_over(seen) else {
                    return;
                };
                content.operate(&mut tree.children[0], layout, renderer, &mut focus);
                let order = focus.found.map(|(order, _)| order);
                shell.publish((self.on_call)(place - bounds.position(), order));
            }
            iced::Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(key),
                modifiers,
                ..
            }) if *key == Named::ContextMenu || *key == Named::F10 && modifiers.shift() => {
                content.operate(&mut tree.children[0], layout, renderer, &mut focus);
                let Some((order, place)) = focus.found else {
                    return;
                };
                let point = Vector::new(place.center_x() - bounds.x, place.center_y() - bounds.y);
                shell.publish((self.on_call)(point, Some(order)));
            }
            _ => return,
        }
        shell.capture_event();
    }
}

/// İçeriği istenen ende tutan sarmal; en, menünün sınırlarına ve pencereye sığdırılır.\
/// A wrapper that keeps the content at the wanted width; the width is fitted into the limits of the
/// menu and into the window.
struct Snug<'a, Message> {
    content: Element<'a, Message>,
    width: f32,
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Snug<'_, Message> {
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[&self.content]);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let [least, most] = WIDTH;
        let most = most.min(limits.max().width);
        let width = self.width.clamp(least.min(most), most);
        let fixed = Size::new(width, limits.max().height);
        let limits = layout::Limits::new(Size::new(width, 0.0), fixed);
        let content = self.content.as_widget_mut();
        content.layout(&mut tree.children[0], renderer, &limits)
    }

    passes!(content: operate update mouse draw overlay);
}
