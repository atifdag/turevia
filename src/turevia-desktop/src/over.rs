//! Bir içeriğin üstünde duran küçük içerik.\
//! A small content that stands over another one.

use iced::advanced::widget::{Operation, Tree};
use iced::advanced::{Clipboard, Layout, Renderer as _, Shell, Widget, layout, overlay, renderer};
use iced::{Element, Event, Length, Rectangle, Size, Theme, Vector, mouse};

/// Üsttekini alttakinin boyuna göre yerine koyar.\
/// Puts the upper one in its place by the size of the lower one.
type Place = Box<dyn Fn(Size, layout::Node, bool) -> layout::Node>;

/// Üstteki, alttakinin boyunu değiştirmez ve dışına taşabilir. Farenin altında üstteki varsa
/// alttaki fareyi görmez.\
/// The upper one does not change the size of the lower one and can go outside it. If the upper one
/// is under the mouse, the lower one does not see the mouse.
pub(crate) struct Over<'a, Message> {
    below: Element<'a, Message>,
    above: Element<'a, Message>,
    /// Üsttekinin en çok boyu, alttakinin boyundan.\
    /// The largest size of the upper one, from the size of the lower one.
    room: fn(Size) -> Size,
    place: Place,
    rtl: bool,
}

impl<'a, Message> Over<'a, Message> {
    pub(crate) fn new(
        below: impl Into<Element<'a, Message>>,
        above: impl Into<Element<'a, Message>>,
        room: fn(Size) -> Size,
        place: impl Fn(Size, layout::Node, bool) -> layout::Node + 'static,
        rtl: bool,
    ) -> Self {
        Self {
            below: below.into(),
            above: above.into(),
            room,
            place: Box::new(place),
            rtl,
        }
    }
}

/// İki içeriğin yerleri.\
/// The places of the two contents.
fn two(layout: Layout<'_>) -> (Layout<'_>, Layout<'_>) {
    let mut children = layout.children();
    let below = children.next().expect("alttaki");
    (below, children.next().expect("üstteki"))
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Over<'_, Message> {
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.below), Tree::new(&self.above)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[&self.below, &self.above]);
    }

    fn size(&self) -> Size<Length> {
        self.below.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.below.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let (first, rest) = tree.children.split_at_mut(1);
        let below = self.below.as_widget_mut();
        let below = below.layout(&mut first[0], renderer, limits);
        let size = below.size();
        let limits = layout::Limits::new(Size::ZERO, (self.room)(size));
        let above = self.above.as_widget_mut();
        let above = above.layout(&mut rest[0], renderer, &limits);
        let above = (self.place)(size, above, self.rtl);
        layout::Node::with_children(size, vec![below, above])
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let (below, above) = two(layout);
        operation.traverse(&mut |operation| {
            let (first, rest) = tree.children.split_at_mut(1);
            let content = self.below.as_widget_mut();
            content.operate(&mut first[0], below, renderer, operation);
            let content = self.above.as_widget_mut();
            content.operate(&mut rest[0], above, renderer, operation);
        });
    }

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
        let (below, above) = two(layout);
        let (first, rest) = tree.children.split_at_mut(1);
        self.above.as_widget_mut().update(
            &mut rest[0],
            event,
            above,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        if shell.is_event_captured() {
            return;
        }
        let cursor = self.free(&rest[0], above, cursor, viewport, renderer);
        self.below.as_widget_mut().update(
            &mut first[0],
            event,
            below,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let (below, above) = two(layout);
        let content = self.above.as_widget();
        let own = content.mouse_interaction(&tree.children[1], above, cursor, viewport, renderer);
        if own != mouse::Interaction::None {
            return own;
        }
        let content = self.below.as_widget();
        content.mouse_interaction(&tree.children[0], below, cursor, viewport, renderer)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let (below, above) = two(layout);
        let free = self.free(&tree.children[1], above, cursor, viewport, renderer);
        let content = self.below.as_widget();
        content.draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            below,
            free,
            viewport,
        );
        renderer.with_layer(*viewport, |renderer| {
            let (content, tree) = (self.above.as_widget(), &tree.children[1]);
            content.draw(tree, renderer, theme, style, above, cursor, viewport);
        });
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        let (below, above) = two(layout);
        let (first, rest) = tree.children.split_at_mut(1);
        let content = self.below.as_widget_mut();
        let below = content.overlay(&mut first[0], below, renderer, viewport, translation);
        let content = self.above.as_widget_mut();
        let above = content.overlay(&mut rest[0], above, renderer, viewport, translation);
        match (below, above) {
            (Some(below), Some(above)) => {
                Some(overlay::Group::with_children(vec![below, above]).overlay())
            }
            (below, above) => below.or(above),
        }
    }
}

impl<Message> Over<'_, Message> {
    /// Alttakinin gördüğü fare.\
    /// The mouse the lower one sees.
    fn free(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Cursor {
        let content = self.above.as_widget();
        match content.mouse_interaction(tree, layout, cursor, viewport, renderer) {
            mouse::Interaction::None => cursor,
            _ => cursor.levitate(),
        }
    }
}

impl<'a, Message: 'a> From<Over<'a, Message>> for Element<'a, Message> {
    fn from(own: Over<'a, Message>) -> Self {
        Element::new(own)
    }
}
