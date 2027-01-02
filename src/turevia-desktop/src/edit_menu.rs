//! Yazı kutusunun sağ tık menüsü: kes, kopyala, yapıştır ve tümünü seç.\
//! The right-click menu of a text box: cut, copy, paste and select all.

use std::any::Any;
use std::rc::Rc;

use accesskit::Role;
use iced::advanced::widget::operation::Focusable;
use iced::advanced::widget::{Id, Operation, Tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget};
use iced::keyboard::key::{Code, Named, Physical};
use iced::keyboard::{self, Key, Location, Modifiers};
use iced::{Element, Event, Rectangle, Theme, Vector, mouse, window};
use turevia_messages::Words;
use turevia_shell::{Menu, MenuKey, Shortcut};

use crate::local::{Local, Once, Wish};
use crate::menu::{MenuItem, Rows, Step};
use crate::part::Talk;
use crate::popup::Popup;
use crate::ui::Ui;
use crate::wrap::passes;

/// Kutuya yaptırılan iş. Kutu bu işi klavyeden zaten bildiği için ona o tuş gönderilir.\
/// What the box is told to do. The box already knows it from the keyboard, so that key is sent to
/// it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Edit {
    Cut,
    Copy,
    Paste,
    All,
}

impl Edit {
    const fn key(self) -> (&'static str, Code) {
        match self {
            Self::Cut => ("x", Code::KeyX),
            Self::Copy => ("c", Code::KeyC),
            Self::Paste => ("v", Code::KeyV),
            Self::All => ("a", Code::KeyA),
        }
    }

    /// İşin klavyedeki olayları: tuşlara basılması ve bırakılması.\
    /// The keyboard events of the work: the keys pressed and let go.
    fn events(self) -> [Event; 4] {
        let (letter, code) = self.key();
        let (key, physical_key) = (Key::Character(letter.into()), Physical::Code(code));
        let location = Location::Standard;
        [
            keyboard::Event::ModifiersChanged(Modifiers::COMMAND),
            keyboard::Event::KeyPressed {
                key: key.clone(),
                modified_key: key.clone(),
                physical_key,
                location,
                modifiers: Modifiers::COMMAND,
                text: None,
                repeat: false,
            },
            keyboard::Event::KeyReleased {
                key: key.clone(),
                modified_key: key,
                physical_key,
                location,
                modifiers: Modifiers::COMMAND,
            },
            keyboard::Event::ModifiersChanged(Modifiers::empty()),
        ]
        .map(Event::Keyboard)
    }
}

/// Kutunun o anda yapabildikleri.\
/// What the box can do at that moment.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Offer {
    copy: bool,
    write: bool,
    all: bool,
}

impl Offer {
    fn rows(self, ui: &Ui) -> Rows<Edit> {
        let words = Words::of(&ui.locale);
        let row = |label: &str, key, edit, on| {
            let item = MenuItem::new(label).shortcut(Shortcut::command(key));
            if on { item.on_press(edit) } else { item }
        };
        let items = vec![
            row(words.cut, "X", Edit::Cut, self.copy && self.write),
            row(words.copy, "C", Edit::Copy, self.copy),
            row(words.paste, "V", Edit::Paste, self.write),
            row(words.select_all, "A", Edit::All, self.all).separated(),
        ];
        Rows::new(ui, words.options.to_owned(), items)
    }
}

/// Kutuya sağ tık menüsü ekler. Menü, basılan yerde veya klavyenin menü tuşuyla kutunun üstünde
/// açılır. Odak ve seçili yazı kutuda kalır. `pressed` doğruysa kutunun basışa verdiği iletiler
/// uygulanır; basınca liste açan kutuda yanlıştır.\
/// Adds the right-click menu to a box. The menu opens where it was pressed, or over the box with
/// the menu key of the keyboard. The focus and the selected text stay in the box. If `pressed` is
/// true, the messages the box gives for a press are applied; it is false for a box that opens a
/// list when pressed.
pub(crate) fn edited<'a, Message: Clone + 'a>(
    ui: &Ui,
    id: Option<Id>,
    content: impl Into<Element<'a, Message>>,
    pressed: bool,
) -> Element<'a, Message> {
    let ui = *ui;
    let content = Rc::new(Once::new(content.into()));
    let width = content.width();
    let start = || State {
        panel: Id::unique(),
        open: None,
        act: None,
    };
    let view = move |state: &State| {
        let host = Host {
            content: content.take().map(Call::Own),
            on_ask: Call::Menu,
            open: state.open.is_some(),
            act: state.act,
            pressed,
        };
        let (point, panel) = match state.open {
            Some((menu, point, offer)) => {
                let panel = offer.rows(&ui).panel(menu, state.panel.clone());
                (point, Some(panel.map(|step| Call::Menu(Ask::Step(step)))))
            }
            None => (Vector::ZERO, None),
        };
        Popup::new(&ui, Element::new(host), panel, Call::Menu(Ask::Close))
            .at(point)
            .into()
    };
    let update = move |state: &mut State, call, out: &mut Vec<Message>| {
        let ask = match call {
            Call::Own(message) => {
                out.push(message);
                return Wish::NONE;
            }
            Call::Menu(ask) => ask,
        };
        match ask {
            Ask::Open(point, offer) => state.open = Some((offer.rows(&ui).open(), point, offer)),
            Ask::Close => state.open = None,
            Ask::Done => state.act = None,
            Ask::Step(step) => {
                if let Some((menu, _, offer)) = &mut state.open
                    && let Some(edit) = offer.rows(&ui).step(menu, step)
                {
                    (state.open, state.act) = (None, Some(edit));
                }
            }
        }
        Wish::NONE
    };
    Local::new(id, start, view, update).width(width).into()
}

struct State {
    panel: Id,
    /// Açık menü, içerikteki yeri ve sundukları.\
    /// The open menu, its place in the content and what it offers.
    open: Option<(Menu, Vector, Offer)>,
    /// Seçilen iş; kutu onu bir sonraki çizimde yapar.\
    /// The chosen work; the box does it in the next drawing.
    act: Option<Edit>,
}

#[derive(Debug, Clone)]
enum Call<Message> {
    Own(Message),
    Menu(Ask),
}

/// Menüde olan.\
/// What happens in the menu.
#[derive(Debug, Clone, Copy)]
enum Ask {
    Open(Vector, Offer),
    Step(Step),
    Close,
    Done,
}

/// Menüsü olan kutu.\
/// A box that has a menu.
struct Host<'a, Message> {
    content: Element<'a, Message>,
    on_ask: fn(Ask) -> Message,
    open: bool,
    act: Option<Edit>,
    pressed: bool,
}

/// Kutuyu ve odağın onda olup olmadığını arayan iş.\
/// The operation that looks for the box and whether the focus is on it.
#[derive(Default)]
struct Look {
    offer: Option<Offer>,
    focused: Option<bool>,
}

impl Operation for Look {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        // Kutunun kendisi, yanındaki düğmelerden önce gelir.
        // The box itself comes before the buttons beside it.
        if self.offer.is_some() {
            self.focused.get_or_insert(state.is_focused());
        }
    }

    fn custom(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Any) {
        let Some(talk) = state
            .downcast_ref::<Talk>()
            .filter(|_| self.offer.is_none())
        else {
            return;
        };
        let facts = &talk.facts;
        let secret = facts.role == Role::PasswordInput;
        let filled = facts.value.as_ref().is_some_and(|text| !text.is_empty());
        self.offer = Some(Offer {
            copy: !secret && facts.caret.is_some_and(|[start, end]| start != end),
            write: !facts.read_only,
            all: secret || filled,
        });
    }
}

/// Kutunun ekrandaki yeri ve olayların geldiği ortam.\
/// The place of the box on the screen and what the events come with.
struct Scene<'s> {
    layout: Layout<'s>,
    cursor: mouse::Cursor,
    renderer: &'s iced::Renderer,
    viewport: &'s Rectangle,
}

impl<Message> Host<'_, Message> {
    fn look(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &iced::Renderer) -> Look {
        let mut look = Look::default();
        let content = self.content.as_widget_mut();
        content.operate(&mut tree.children[0], layout, renderer, &mut look);
        look
    }

    /// Kutuya, kullanıcı yapmış gibi olaylar gönderir.\
    /// Sends events to the box as if the user had made them.
    fn send(
        &mut self,
        events: &[Event],
        tree: &mut Tree,
        scene: &Scene<'_>,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let mut found = Vec::new();
        for event in events {
            let content = self.content.as_widget_mut();
            content.update(
                &mut tree.children[0],
                event,
                scene.layout,
                scene.cursor,
                scene.renderer,
                clipboard,
                &mut Shell::new(&mut found),
                scene.viewport,
            );
        }
        let presses = matches!(events.first(), Some(Event::Mouse(_)));
        if !presses || self.pressed {
            for message in found {
                shell.publish(message);
            }
        }
        shell.invalidate_layout();
        shell.request_redraw();
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Host<'_, Message> {
    passes!(content: children size layout operate mouse draw);

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let scene = Scene {
            layout,
            cursor,
            renderer,
            viewport,
        };
        let draws = matches!(event, Event::Window(window::Event::RedrawRequested(_)));
        // Odak başka yere verildiyse menünün sahibi kalmaz.
        // If the focus was given to another place the menu has no owner left.
        if draws && self.open && self.look(tree, layout, renderer).focused != Some(true) {
            self.open = false;
            shell.publish((self.on_ask)(Ask::Close));
        }
        if self.open
            && !shell.is_event_captured()
            && let Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event
        {
            let step = match key {
                // Tab menüyü kapatır ve odağı ilerletir; onu pencere yapar.
                // Tab closes the menu and moves the focus on; the window does it.
                Key::Named(Named::Tab) => {
                    shell.publish((self.on_ask)(Ask::Close));
                    return;
                }
                Key::Named(key) => Step::of(*key),
                Key::Character(letters) if modifiers.is_empty() => {
                    let letter = letters.chars().next();
                    letter.map(|letter| Step::Key(MenuKey::Letter(letter)))
                }
                _ => None,
            };
            if let Some(step) = step {
                shell.publish((self.on_ask)(Ask::Step(step)));
            }
            shell.capture_event();
            return;
        }
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        // Iced, yazısı değişip daha dizilmemiş kutuyu çizerken durur; iş çizimden sonra yapılır.
        // Iced stops while drawing a box whose text has changed and is not laid out yet; the work is
        // done after the drawing.
        if draws && let Some(edit) = self.act.take() {
            shell.publish((self.on_ask)(Ask::Done));
            self.send(&edit.events(), tree, &scene, clipboard, shell);
        }
        if shell.is_event_captured() {
            return;
        }
        let bounds = layout.bounds();
        let seen = bounds.intersection(viewport).unwrap_or_default();
        let (point, look) = match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)) => {
                let Some(place) = cursor.position_over(seen) else {
                    return;
                };
                let mut look = self.look(tree, layout, renderer);
                let chosen = look.offer.is_some_and(|offer| offer.copy);
                // Seçili yazıya dokunulmaz; seçim yoksa imleç basılan yere gider.
                // The selected text is left alone; if there is none the caret goes where it was
                // pressed.
                if !(chosen && look.focused == Some(true)) {
                    let press = [
                        mouse::Event::ButtonPressed(mouse::Button::Left),
                        mouse::Event::ButtonReleased(mouse::Button::Left),
                    ];
                    let press = press.map(Event::Mouse);
                    self.send(&press, tree, &scene, clipboard, shell);
                    look = self.look(tree, layout, renderer);
                    if let Some(offer) = &mut look.offer {
                        offer.copy = false;
                    }
                }
                (place - bounds.position(), look)
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(key),
                modifiers,
                ..
            }) if *key == Named::ContextMenu || *key == Named::F10 && modifiers.shift() => {
                let point = Vector::new(seen.center_x() - bounds.x, seen.center_y() - bounds.y);
                (point, self.look(tree, layout, renderer))
            }
            _ => return,
        };
        if let (Some(offer), Some(true)) = (look.offer, look.focused) {
            shell.publish((self.on_ask)(Ask::Open(point, offer)));
            shell.capture_event();
        }
    }

    passes!(content: overlay);
}
