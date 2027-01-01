//! Odağın bir alana girdiğini ve alandan çıktığını izler.\
//! Follows the focus entering a field and leaving it.

use iced::advanced::widget::operation::Focusable;
use iced::advanced::widget::{Id, Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, overlay};
use iced::{Element, Event, Rectangle, Theme, Vector, mouse, window};

use crate::wrap::passes;

type OnChange<'a, Message> = Box<dyn Fn(bool) -> Message + 'a>;

/// Odak içeriğe veya onun açtığı pencereye girince ve ikisinden de çıkınca haber verir. Kimliği
/// değişen içerik baştan kurulur; aynı yere gelen başka alan öncekinin odağını devralmaz.\
/// Tells when the focus enters the content or the window it opened, and when it leaves both. A
/// content whose identity changes is set up from the start; another field that comes to the same
/// place does not take over the focus of the one before.
pub(crate) struct Watch<'a, Message> {
    id: Id,
    content: Element<'a, Message>,
    on_change: OnChange<'a, Message>,
}

impl<'a, Message> Watch<'a, Message> {
    pub(crate) fn new(
        id: Id,
        content: impl Into<Element<'a, Message>>,
        on_change: impl Fn(bool) -> Message + 'a,
    ) -> Self {
        Self {
            id,
            content: content.into(),
            on_change: Box::new(on_change),
        }
    }
}

struct State {
    id: Id,
    inside: bool,
}

/// Odaktaki öğeyi arayan iş.\
/// The operation that looks for the focused item.
#[derive(Default)]
pub(crate) struct Inside(pub bool);

impl Operation for Inside {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        if !self.0 {
            operate(self);
        }
    }

    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        self.0 |= state.is_focused();
    }
}

/// İşi içerikte ve onun üstünde açılan yüzeylerde çalıştırır.\
/// Runs the operation in the content and in the surfaces open above it.
pub(crate) fn walk<Message>(
    content: &mut Element<'_, Message>,
    tree: &mut Tree,
    layout: Layout<'_>,
    renderer: &iced::Renderer,
    viewport: &Rectangle,
    operation: &mut dyn Operation,
) {
    let content = content.as_widget_mut();
    content.operate(tree, layout, renderer, operation);
    if let Some(open) = content.overlay(tree, layout, renderer, viewport, Vector::ZERO) {
        let mut open = overlay::Nested::new(open);
        let node = open.layout(renderer, viewport.size());
        open.operate(Layout::new(&node), renderer, operation);
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Watch<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            id: self.id.clone(),
            inside: false,
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        let state: &mut State = tree.state.downcast_mut();
        if state.id == self.id {
            tree.children[0].diff(&self.content);
        } else {
            *state = State {
                id: self.id.clone(),
                inside: false,
            };
            tree.children[0] = Tree::new(&self.content);
        }
    }

    passes!(content: size layout operate mouse draw overlay);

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
        if !matches!(event, Event::Window(window::Event::RedrawRequested(_))) {
            return;
        }
        let mut inside = Inside::default();
        walk(
            &mut self.content,
            &mut tree.children[0],
            layout,
            renderer,
            viewport,
            &mut inside,
        );
        let state: &mut State = tree.state.downcast_mut();
        if state.inside != inside.0 {
            state.inside = inside.0;
            shell.publish((self.on_change)(inside.0));
        }
    }
}

impl<'a, Message: 'a> From<Watch<'a, Message>> for Element<'a, Message> {
    fn from(own: Watch<'a, Message>) -> Self {
        Element::new(own)
    }
}
