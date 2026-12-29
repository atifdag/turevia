//! Düğmenin altında açılan menü.
//! The menu that opens under a button.

use std::rc::Rc;

use accesskit::Role;
use iced::advanced::widget::{Id, Tree};
use iced::advanced::{Widget, layout};
use iced::keyboard::key::Named;
use iced::widget::{Column, container};
use iced::{Element, Length, Size, Theme};
use turevia_shell::{Menu, MenuKey, Shortcut};
use turevia_theme::{ButtonKind, Icon, size};

use crate::Button;
use crate::choice::Line;
use crate::local::{Local, Wish};
use crate::part::Part;
use crate::popup::Popup;
use crate::short::Short;
use crate::ui::{Ui, paint};
use crate::watch::Watch;
use crate::wrap::passes;

/// Menünün en dar ve en geniş hâli.
/// The narrowest and the widest a menu gets.
const WIDTH: [f32; 2] = [192.0, 384.0];

/// Menünün kenar boşluğu.
/// The space at the edge of the menu.
const EDGE: f32 = size::GAP / 2.0;

/// Menünün satırı.
/// A row of a menu.
///
/// ```
/// use turevia_desktop::MenuItem;
/// use turevia_shell::Shortcut;
/// use turevia_theme::Icon;
///
/// let copy = MenuItem::new("Kopyala")
///     .icon(Icon::Copy)
///     .shortcut(Shortcut::command("C"))
///     .on_press("kopyala");
/// ```
#[derive(Debug, Clone)]
pub struct MenuItem<Message> {
    label: String,
    icon: Option<Icon>,
    shortcut: Option<Shortcut>,
    checked: Option<bool>,
    danger: bool,
    line: bool,
    message: Option<Message>,
}

impl<Message> MenuItem<Message> {
    /// Yazısı. İleti verilmezse satır görünür ama basılamaz.
    /// Its text. If no message is given the row is seen but cannot be pressed.
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            shortcut: None,
            checked: None,
            danger: false,
            line: false,
            message: None,
        }
    }

    /// Seçilince gönderilecek ileti.
    /// The message to send when it is chosen.
    #[must_use]
    pub fn on_press(mut self, message: Message) -> Self {
        self.message = Some(message);
        self
    }

    /// Başındaki simge.
    /// The icon at its start.
    #[must_use]
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sonunda yazan kısayol. Tuşu uygulama dinler.
    /// The shortcut written at its end. The app listens to the keys.
    #[must_use]
    pub fn shortcut(mut self, shortcut: Shortcut) -> Self {
        self.shortcut = Some(shortcut);
        self
    }

    /// Biri seçili olan satırlardan; seçiliyse sonunda işaret durur.
    /// One of the rows of which one is chosen; if it is the chosen one, it has a mark at its end.
    #[must_use]
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = Some(checked);
        self
    }

    /// Silen iş; kırmızı yazılır.
    /// An action that deletes; it is written in red.
    #[must_use]
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    /// Öncekilerden bir çizgiyle ayrılır.
    /// It is separated from the previous ones with a line.
    #[must_use]
    pub fn separated(mut self) -> Self {
        self.line = true;
        self
    }
}

/// Basınca altında menü açan düğme. Oklar, Home, End ve harflerle gezilir; Esc ve seçim odağı
/// düğmeye döndürür.
/// A button that opens a menu under it when pressed. It is walked through with the arrows, Home,
/// End and letters; Esc and choosing return the focus to the button.
pub struct MenuButton<Message> {
    ui: Ui,
    label: String,
    icon: Option<Icon>,
    only_icon: bool,
    kind: ButtonKind,
    told: Option<String>,
    items: Vec<MenuItem<Message>>,
}

impl<Message> MenuButton<Message> {
    /// Yazısının sonunda aşağı ok duran düğme.
    /// A button with a down arrow at the end of its text.
    pub fn new(ui: &Ui, label: impl Into<String>, items: Vec<MenuItem<Message>>) -> Self {
        Self {
            ui: *ui,
            label: label.into(),
            icon: None,
            only_icon: false,
            kind: ButtonKind::default(),
            told: None,
            items,
        }
    }

    /// Yalnız simgesi görünen düğme. `label` ekran okuyucuda okunur ve ipucu olur.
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

    /// Yazının başındaki simge.
    /// The icon at the start of the text.
    #[must_use]
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Düğmenin görünüşü.
    /// How the button looks.
    #[must_use]
    pub fn kind(mut self, kind: ButtonKind) -> Self {
        self.kind = kind;
        self
    }

    /// Ekran okuyucuda yazısının yerine okunan ad.
    /// The name read by the screen reader instead of its text.
    pub(crate) fn told(mut self, name: String) -> Self {
        self.told = Some(name);
        self
    }

    fn rows(&self) -> Vec<(&str, bool)> {
        let row = |item: &'_ MenuItem<Message>| item.message.is_some();
        let rows = self.items.iter();
        rows.map(|item| (item.label.as_str(), row(item))).collect()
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
    Key(MenuKey),
    Hover(usize),
    Pick(Option<usize>),
    Close,
    Away,
    Blank,
    Focus(bool),
}

impl<'a, Message: Clone + 'a> MenuButton<Message> {
    fn view(&self, state: &State) -> Element<'a, Event> {
        let ui = &self.ui;
        let button = match self.icon.filter(|_| self.only_icon) {
            Some(icon) => Button::only_icon(ui, icon, self.label.clone()),
            None => {
                let button = Button::new(ui, self.label.clone()).tail(Icon::ChevronDown);
                match self.icon {
                    Some(icon) => button.icon(icon),
                    None => button,
                }
            }
        };
        let button = match &self.told {
            Some(name) => button.told(name.clone()),
            None => button,
        };
        let button = button
            .kind(self.kind)
            .expanded(state.menu.is_some())
            .on_press(Event::Toggle)
            .id(state.button.clone());
        let panel = state.menu.map(|menu| self.panel(menu, state));
        let popup = Popup::new(ui, button, panel, Event::Close)
            .on_away(Event::Away)
            .on_blank(Event::Blank);
        Watch::new(state.button.clone(), popup, Event::Focus).into()
    }

    fn panel(&self, menu: Menu, state: &State) -> Element<'a, Event> {
        let ui = &self.ui;
        let mut rows = Vec::new();
        for (at, item) in self.items.iter().enumerate() {
            if item.line {
                rows.push(container(ui.separator()).padding([EDGE, 0.0]).into());
            }
            rows.push(self.row(at, item, menu.at() == at));
        }
        let rows = container(Column::with_children(rows)).padding(EDGE);
        let keys = |key| {
            Some(match key {
                Named::ArrowUp => Event::Key(MenuKey::Up),
                Named::ArrowDown => Event::Key(MenuKey::Down),
                Named::Home => Event::Key(MenuKey::First),
                Named::End => Event::Key(MenuKey::Last),
                Named::Enter | Named::Space => Event::Pick(None),
                _ => return None,
            })
        };
        let content = Snug(ui.bare_scroll(rows).width(Length::Fill).into());
        Part::new(Role::Menu, self.label.clone(), Element::new(content))
            .keys(ui, keys)
            .letters(|letter| Some(Event::Key(MenuKey::Letter(letter))))
            .without_ring()
            .id(state.panel.clone())
            .into()
    }

    fn row(&self, at: usize, item: &MenuItem<Message>, current: bool) -> Element<'a, Event> {
        let (ui, colors) = (&self.ui, self.ui.colors());
        let on = item.message.is_some();
        let ink = if item.danger {
            colors.danger
        } else {
            colors.text
        };
        let ink = paint(ink).scale_alpha(if on { 1.0 } else { 0.5 });
        let mut content = Vec::new();
        content.extend(item.icon.map(|icon| ui.painted_icon(icon, ink)));
        content.push(Short::new(ui, item.label.clone()).ink(ink).into());
        if let Some(shortcut) = &item.shortcut {
            let words = shortcut.label(cfg!(target_os = "macos"));
            content.push(ui.muted(words).size(size::SMALL_TEXT).into());
        }
        if item.checked == Some(true) {
            content.push(ui.icon(Icon::Check, colors.accent));
        }
        let pick = on.then_some(Event::Pick(Some(at)));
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
        let mut part = Part::new(role, item.label.clone(), line.draw(ui));
        part.facts.checked = item.checked;
        part.facts.current = current;
        part.facts.disabled = !on;
        if on && !current {
            part = part.on_hover(Event::Hover(at));
        }
        match pick {
            Some(pick) => part.on_press(pick).into(),
            None => part.into(),
        }
    }

    fn update(&self, state: &mut State, event: Event, out: &mut Vec<Message>) -> Wish {
        let panel = Wish::focus(state.panel.clone());
        let button = Wish::focus(state.button.clone());
        match event {
            Event::Toggle if state.menu.is_none() => {
                state.menu = Some(Menu::new(&self.rows()));
                return panel;
            }
            Event::Toggle | Event::Close => {
                state.menu = None;
                return button;
            }
            Event::Away | Event::Focus(false) => state.menu = None,
            Event::Focus(true) => {}
            Event::Blank => return panel,
            Event::Key(key) => {
                if let Some(menu) = &mut state.menu {
                    menu.press(key, &self.rows());
                }
            }
            Event::Hover(at) => {
                if let Some(menu) = &mut state.menu {
                    menu.point(at);
                }
            }
            Event::Pick(at) => {
                let at = at.or(state.menu.map(Menu::at));
                let item = at.and_then(|at| self.items.get(at));
                if let Some(message) = item.and_then(|item| item.message.clone()) {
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
        let start = || State {
            button: Id::unique(),
            panel: Id::unique(),
            menu: None,
        };
        let shown = Rc::clone(&own);
        let view = move |state: &State| shown.view(state);
        let update =
            move |state: &mut State, event, out: &mut Vec<Message>| own.update(state, event, out);
        Local::new(None, start, view, update).hug().into()
    }
}

/// En geniş satır kadar geniş olan ve öteki satırları da o ene uzatan sarmal.
/// A wrapper as wide as the widest row that also stretches the other rows to that width.
struct Snug<'a, Message>(Element<'a, Message>);

impl<Message> Widget<Message, Theme, iced::Renderer> for Snug<'_, Message> {
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.0)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[&self.0]);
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
        let content = self.0.as_widget_mut();
        let mut lay =
            |limits: &layout::Limits| content.layout(&mut tree.children[0], renderer, limits);
        let free = limits.max_width(most).width(Length::Shrink);
        let width = lay(&free).size().width.clamp(least.min(most), most);
        let fixed = Size::new(width, limits.max().height);
        lay(&layout::Limits::new(Size::new(width, 0.0), fixed))
    }

    passes!(0: operate update mouse draw overlay);
}
