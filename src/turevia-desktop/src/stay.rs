//! Sonu görünürken yeni gelenle birlikte sona kayan alan.\
//! An area that, while its end is seen, scrolls to the end together with what arrives.

use iced::advanced::widget::operation::Scrollable;
use iced::advanced::widget::operation::scrollable::AbsoluteOffset;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget};
use iced::{Element, Event, Rectangle, Size, Theme, Vector, mouse, window};

use crate::wrap::passes;

/// Alan, sonuna bu kadar kala da sonunda sayılır.\
/// The area counts as being at its end even this far from it.
const NEAR: f32 = 40.0;

/// Kayan alanı sarar. Kullanıcı yukarı kaydırdıysa okuduğu yer durur; baştan silinen satırların
/// boyu `removed` ile verilirse okunan satır yine yerinde kalır.\
/// Wraps a scrolling area. If the user has scrolled up, the place being read stays; if the height
/// of the lines removed from the start is given with `removed`, the line being read still stays in
/// its place.
pub(crate) struct Stay<'a, Message> {
    content: Element<'a, Message>,
    removed: f32,
}

impl<'a, Message> Stay<'a, Message> {
    pub(crate) fn new(content: impl Into<Element<'a, Message>>) -> Self {
        Self {
            content: content.into(),
            removed: 0.0,
        }
    }

    /// Şimdiye kadar baştan silinenlerin toplam boyu.\
    /// The total height of what has been removed from the start so far.
    pub(crate) fn removed(mut self, removed: f32) -> Self {
        self.removed = removed;
        self
    }
}

struct State {
    sizes: (Size, Size),
    at_end: bool,
    removed: f32,
}

/// Dıştaki kayan alanın yerini okuyan ve onu kaydıran iş.\
/// The operation that reads the place of the outer scrolling area and scrolls it.
struct Follow<'s> {
    state: &'s mut State,
    removed: f32,
    done: bool,
}

impl Operation for Follow<'_> {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        if !self.done {
            operate(self);
        }
    }

    fn scrollable(
        &mut self,
        _id: Option<&iced::advanced::widget::Id>,
        bounds: Rectangle,
        content: Rectangle,
        translation: Vector,
        area: &mut dyn Scrollable,
    ) {
        if self.done {
            return;
        }
        self.done = true;
        let sizes = (bounds.size(), content.size());
        let left = content.height - bounds.height - translation.y;
        let gone = self.removed - self.state.removed;
        let changed = sizes != self.state.sizes || gone != 0.0;
        let y = match (changed, self.state.at_end) {
            (true, true) => left,
            (true, false) => -gone,
            _ => 0.0,
        };
        if y != 0.0 {
            area.scroll_by(AbsoluteOffset { x: 0.0, y }, bounds, content);
        }
        if !changed {
            self.state.at_end = left < NEAR;
        }
        (self.state.sizes, self.state.removed) = (sizes, self.removed);
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Stay<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            sizes: (Size::ZERO, Size::ZERO),
            at_end: true,
            removed: self.removed,
        })
    }

    passes!(content: children size layout operate mouse draw overlay);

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
        let content = self.content.as_widget_mut();
        let inner = &mut tree.children[0];
        if matches!(event, Event::Window(window::Event::RedrawRequested(_))) {
            let mut follow = Follow {
                state: tree.state.downcast_mut(),
                removed: self.removed,
                done: false,
            };
            content.operate(inner, layout, renderer, &mut follow);
        }
        content.update(
            inner, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
    }
}

impl<'a, Message: 'a> From<Stay<'a, Message>> for Element<'a, Message> {
    fn from(own: Stay<'a, Message>) -> Self {
        Element::new(own)
    }
}
