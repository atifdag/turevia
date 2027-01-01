//! İçinde kutu ve düğme bulunan küçük pencereyi açan düğme.\
//! The button that opens a small window with boxes and buttons in it.

use std::rc::Rc;

use accesskit::Role;
use iced::Element;
use iced::advanced::widget::Id;
use iced::keyboard::key::Named;
use iced::widget::container;
use turevia_theme::{ButtonKind, Icon, size};

use crate::Button;
use crate::choice::Line;
use crate::local::{Local, Wish};
use crate::part::Part;
use crate::popup::Popup;
use crate::short::Short;
use crate::ui::Ui;
use crate::watch::Watch;

/// Açılan pencerenin eni ve en çok yüksekliği.\
/// The width and the largest height of the window that opens.
const PANEL: [f32; 2] = [300.0, 400.0];

type Draw<'a, Message> = Box<dyn Fn() -> Element<'a, Message> + 'a>;

/// Menüden farkı, içinde basmanın pencereyi kapatmamasıdır.\
/// It differs from a menu in that a press inside does not close the window.
pub(crate) struct Opener<'a, Message> {
    ui: Ui,
    icon: Option<Icon>,
    label: String,
    /// Simgenin yanında yazısı da görünür mü?\
    /// Is the text seen too, next to the icon?
    labeled: bool,
    on: bool,
    width: f32,
    panel: Draw<'a, Message>,
    id: Option<Id>,
    open: Option<Id>,
}

impl<'a, Message: Clone + 'a> Opener<'a, Message> {
    /// Simgesi verilen düğmenin yazısı ipucunda görünür.\
    /// The text of a button with a given icon is seen in the tooltip.
    pub(crate) fn new(
        ui: &Ui,
        icon: Option<Icon>,
        label: impl Into<String>,
        panel: impl Fn() -> Element<'a, Message> + 'a,
    ) -> Self {
        Self {
            ui: *ui,
            icon,
            label: label.into(),
            labeled: false,
            on: true,
            width: PANEL[0],
            panel: Box::new(panel),
            id: None,
            open: None,
        }
    }

    /// Düğmenin kimliği. Aynı yere gelen başka düğme öncekinin açık penceresini devralmaz.\
    /// The identity of the button. Another button that comes to the same place does not take over
    /// the open window of the one before.
    pub(crate) fn id(mut self, id: Id) -> Self {
        self.id = Some(id);
        self
    }

    /// Simgenin yanında yazı, sonunda aşağı ok durur.\
    /// The text stands next to the icon and a down arrow at the end.
    pub(crate) fn labeled(mut self) -> Self {
        self.labeled = true;
        self
    }

    /// `false` ise düğmeye basılamaz.\
    /// If it is `false` the button cannot be pressed.
    pub(crate) fn enabled(mut self, on: bool) -> Self {
        self.on = on;
        self
    }

    /// Pencerenin eni.\
    /// The width of the window.
    pub(crate) fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// İlk kez görününce penceresi açıktır; pencere verilen kimliği alır.\
    /// Its window is open when it is first seen; the window takes the given identity.
    pub(crate) fn open(mut self, panel: Option<Id>) -> Self {
        self.open = panel;
        self
    }

    fn view(&self, state: &State) -> Element<'a, Event<Message>> {
        let ui = &self.ui;
        let button = match self.icon {
            Some(icon) if self.labeled => {
                let button = Button::new(ui, self.label.clone()).icon(icon);
                button.tail(Icon::ChevronDown)
            }
            Some(icon) => Button::only_icon(ui, icon, self.label.clone()),
            None => {
                let button = Button::new(ui, self.label.clone());
                button.kind(ButtonKind::Quiet).tight()
            }
        };
        let button = button.expanded(state.open).id(state.button.clone());
        let button = if self.on {
            button.on_press(Event::Toggle)
        } else {
            button
        };
        let panel = state.open.then(|| {
            let content = container((self.panel)()).padding(size::GAP * 1.5);
            let content = container(ui.bare_scroll(content));
            let content = content.width(self.width).max_height(PANEL[1]);
            let part = Part::new(Role::Dialog, self.label.clone(), content);
            let part: Element<'a, Message> = part
                .keys(ui, |_| None)
                .without_ring()
                .id(state.panel.clone())
                .into();
            part.map(Event::Own)
        });
        let popup = Popup::new(ui, button, panel, Event::Close)
            .on_away(Event::Away)
            .on_blank(Event::Blank);
        Watch::new(state.button.clone(), popup, Event::Focus).into()
    }

    fn update(state: &mut State, event: Event<Message>, out: &mut Vec<Message>) -> Wish {
        match event {
            Event::Own(message) => out.push(message),
            Event::Toggle if !state.open => {
                state.open = true;
                return Wish::focus(state.panel.clone());
            }
            Event::Toggle | Event::Close => {
                state.open = false;
                return Wish::focus(state.button.clone());
            }
            Event::Away | Event::Focus(false) => state.open = false,
            Event::Focus(true) => {}
            Event::Blank => return Wish::focus(state.panel.clone()),
        }
        Wish::NONE
    }
}

struct State {
    button: Id,
    panel: Id,
    open: bool,
}

#[derive(Debug, Clone)]
enum Event<Message> {
    Own(Message),
    Toggle,
    Close,
    Away,
    Blank,
    Focus(bool),
}

impl<'a, Message: Clone + 'a> From<Opener<'a, Message>> for Element<'a, Message> {
    fn from(own: Opener<'a, Message>) -> Self {
        let (id, open) = (own.id.clone(), own.open.clone());
        let button = id.clone();
        let start = move || State {
            button: button.clone().unwrap_or_else(Id::unique),
            open: open.is_some(),
            panel: open.clone().unwrap_or_else(Id::unique),
        };
        let own = Rc::new(own);
        let view = move |state: &State| own.view(state);
        Local::new(id, start, view, Opener::<'a, Message>::update)
            .hug()
            .into()
    }
}

/// Pencerenin, basınca işini yapan satırı. `tail` sonunda duran işaretlerdir.\
/// A row of the window that does its work when pressed. `tail` is the marks at its end.
pub(crate) fn line<'a, Message: Clone + 'a>(
    ui: &Ui,
    label: impl Into<String>,
    tail: Vec<Element<'a, Message>>,
    message: Message,
) -> Part<'a, Message> {
    let label = label.into();
    let mut content = vec![Short::new(ui, label.clone()).into()];
    content.extend(tail);
    let row = Line {
        content: ui.row(content).into(),
        chosen: false,
        current: false,
        message: Some(message.clone()),
    };
    let press = message.clone();
    Part::new(Role::Button, label, row.draw(ui))
        .keys(ui, move |key| {
            matches!(key, Named::Enter | Named::Space).then(|| press.clone())
        })
        .on_press(message)
}
