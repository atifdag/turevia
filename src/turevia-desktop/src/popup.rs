//! Kutunun altında açılan küçük pencere.
//! The small window that opens under a box.

use iced::advanced::widget::{Operation, Tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, overlay, renderer};
use iced::keyboard::{self, Key, key::Named};
use iced::widget::container;
use iced::{
    Border, Color, Element, Event, Length, Point, Rectangle, Shadow, Size, Theme, Vector, mouse,
    touch,
};
use turevia_theme::size;

use crate::ui::{Ui, paint};
use crate::watch::Inside;

/// Kutu ile pencere arasındaki boşluk.
/// The space between the box and the window.
const SPACE: f32 = size::GAP / 2.0;

/// İçeriğin altında, yer yoksa üstünde açılan pencere. Dışına basınca ve Esc ile kapanır.
/// The window that opens under the content, or above it if there is no room. It closes with a press
/// outside and with Esc.
pub(crate) struct Popup<'a, Message> {
    content: Element<'a, Message>,
    panel: Option<Element<'a, Message>>,
    /// Pencere kutuyla aynı ende mi?
    /// Is the window as wide as the box?
    fit: bool,
    rtl: bool,
    on_close: Message,
    on_away: Option<Message>,
    on_blank: Option<Message>,
}

impl<'a, Message: Clone + 'a> Popup<'a, Message> {
    pub(crate) fn new(
        ui: &Ui,
        content: impl Into<Element<'a, Message>>,
        panel: Option<Element<'a, Message>>,
        on_close: Message,
    ) -> Self {
        let colors = *ui.colors();
        let panel = panel.map(|panel| {
            container(panel)
                .padding(1)
                .clip(true)
                .style(move |_| container::Style {
                    background: Some(paint(colors.surface).into()),
                    border: Border {
                        color: paint(colors.line),
                        width: 1.0,
                        radius: size::CONTROL_RADIUS.into(),
                    },
                    shadow: Shadow {
                        color: Color::from_rgba(0.0, 0.0, 0.0, 0.18),
                        offset: Vector::new(0.0, 8.0),
                        blur_radius: 24.0,
                    },
                    ..container::Style::default()
                })
                .into()
        });
        Self {
            content: content.into(),
            panel,
            fit: false,
            rtl: ui.rtl(),
            on_close,
            on_away: None,
            on_blank: None,
        }
    }

    /// Pencere kutuyla aynı ende açılır.
    /// The window opens as wide as the box.
    pub(crate) fn fit(mut self) -> Self {
        self.fit = true;
        self
    }

    /// Pencerenin dışına basılınca `on_close` yerine gönderilecek ileti; odak basılan yerde kalır.
    /// The message to send instead of `on_close` when outside the window is pressed; the focus
    /// stays where it was pressed.
    pub(crate) fn on_away(mut self, message: Message) -> Self {
        self.on_away = Some(message);
        self
    }

    /// Pencerenin boş yerine basılıp odak kaybolunca gönderilecek ileti.
    /// The message to send when an empty place of the window is pressed and the focus is lost.
    pub(crate) fn on_blank(mut self, message: Message) -> Self {
        self.on_blank = Some(message);
        self
    }
}

impl<Message: Clone> Widget<Message, Theme, iced::Renderer> for Popup<'_, Message> {
    fn children(&self) -> Vec<Tree> {
        let mut all = vec![Tree::new(&self.content)];
        all.extend(self.panel.as_ref().map(Tree::new));
        all
    }

    fn diff(&self, tree: &mut Tree) {
        let mut all = vec![&self.content];
        all.extend(&self.panel);
        tree.diff_children(&all);
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let content = self.content.as_widget_mut();
        content.layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let content = self.content.as_widget_mut();
        content.operate(&mut tree.children[0], layout, renderer, operation);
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
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let content = self.content.as_widget();
        content.mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer)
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
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        let (first, rest) = tree.children.split_at_mut(1);
        let content = self.content.as_widget_mut();
        let inner = content.overlay(&mut first[0], layout, renderer, viewport, translation);
        let panel = self.panel.as_mut().zip(rest.first_mut());
        let panel = panel.map(|(panel, tree)| {
            overlay::Element::new(Box::new(Open {
                panel,
                tree,
                owner: layout.bounds() + translation,
                fit: self.fit,
                rtl: self.rtl,
                on_close: &self.on_close,
                on_away: self.on_away.as_ref().unwrap_or(&self.on_close),
                on_blank: self.on_blank.as_ref(),
            }))
        });
        match (inner, panel) {
            (Some(inner), Some(panel)) => {
                Some(overlay::Group::with_children(vec![inner, panel]).overlay())
            }
            (inner, panel) => inner.or(panel),
        }
    }
}

struct Open<'a, 'b, Message> {
    panel: &'b mut Element<'a, Message>,
    tree: &'b mut Tree,
    owner: Rectangle,
    fit: bool,
    rtl: bool,
    on_close: &'b Message,
    on_away: &'b Message,
    on_blank: Option<&'b Message>,
}

/// Pencerenin yeri: altta, alta sığmıyorsa ve üstte daha çok yer varsa üstte.
/// The place of the window: below, or above if it does not fit below and there is more room above.
fn place(owner: Rectangle, open: Size, window: Size, rtl: bool) -> Point {
    let bottom = owner.y + owner.height;
    let fits = bottom + SPACE + open.height <= window.height;
    let y = if fits || window.height - bottom >= owner.y {
        bottom + SPACE
    } else {
        owner.y - SPACE - open.height
    };
    // Dar kutunun penceresi, düğmesinin bulunduğu sona yaslanır.
    // The window of a narrow box leans on the end, where its button is.
    let x = if rtl {
        owner.x
    } else {
        owner.x + owner.width - open.width
    };
    Point::new(x.min(window.width - open.width).max(0.0), y.max(0.0))
}

impl<Message: Clone> overlay::Overlay<Message, Theme, iced::Renderer> for Open<'_, '_, Message> {
    fn layout(&mut self, renderer: &iced::Renderer, window: Size) -> layout::Node {
        let below = window.height - self.owner.y - self.owner.height;
        let height = (below.max(self.owner.y) - SPACE * 2.0).max(0.0);
        let (least, most) = if self.fit {
            (self.owner.width, self.owner.width)
        } else {
            (0.0, window.width)
        };
        let limits = layout::Limits::new(Size::new(least, 0.0), Size::new(most, height));
        let panel = self.panel.as_widget_mut();
        let node = panel.layout(self.tree, renderer, &limits);
        let place = place(self.owner, node.size(), window, self.rtl);
        node.move_to(place)
    }

    fn draw(
        &self,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        let panel = self.panel.as_widget();
        panel.draw(
            self.tree,
            renderer,
            theme,
            style,
            layout,
            cursor,
            &layout.bounds(),
        );
    }

    fn operate(
        &mut self,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let panel = self.panel.as_widget_mut();
        panel.operate(self.tree, layout, renderer, operation);
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let panel = self.panel.as_widget_mut();
        panel.update(
            self.tree,
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            &layout.bounds(),
        );
        let over = cursor.is_over(layout.bounds());
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(_))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                if over {
                    // Alttaki kutu basışı görmez ve odağını bırakmaz.
                    // The box below does not see the press and does not let go of the focus.
                    shell.capture_event();
                    let mut inside = Inside::default();
                    panel.operate(self.tree, layout, renderer, &mut inside);
                    if let Some(message) = self.on_blank.filter(|_| !inside.0) {
                        shell.publish(message.clone());
                    }
                } else if !cursor.is_over(self.owner) {
                    // Kutunun kendisine basılınca ne olacağına kutu karar verir.
                    // The box decides what happens when the box itself is pressed.
                    shell.publish(self.on_away.clone());
                }
            }
            Event::Mouse(mouse::Event::WheelScrolled { .. }) if over => shell.capture_event(),
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(Named::Escape),
                ..
            }) if !shell.is_event_captured() => {
                shell.publish(self.on_close.clone());
                shell.capture_event();
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        if !cursor.is_over(layout.bounds()) {
            return mouse::Interaction::None;
        }
        let panel = self.panel.as_widget();
        let own = panel.mouse_interaction(self.tree, layout, cursor, &layout.bounds(), renderer);
        // Pencerenin altındaki öğe farenin üstünde olduğunu sanmaz.
        // The item under the window does not think the mouse is over it.
        own.max(mouse::Interaction::Idle)
    }

    fn overlay<'c>(
        &'c mut self,
        layout: Layout<'c>,
        renderer: &iced::Renderer,
    ) -> Option<overlay::Element<'c, Message, Theme, iced::Renderer>> {
        let bounds = layout.bounds();
        let panel = self.panel.as_widget_mut();
        panel.overlay(self.tree, layout, renderer, &bounds, Vector::ZERO)
    }
}

impl<'a, Message: Clone + 'a> From<Popup<'a, Message>> for Element<'a, Message> {
    fn from(own: Popup<'a, Message>) -> Self {
        Element::new(own)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Takvim ve liste, kutu pencerenin neresinde olursa olsun görünmeli. Üstteki, alttaki ve
    /// kenardaki kutunun penceresi iki yazı yönünde yerleştirilir.
    /// The calendar and the list must be seen wherever the box is in the window. The window of a
    /// box at the top, at the bottom and at the edge is placed in both writing directions.
    #[test]
    fn the_window_opens_where_there_is_room() {
        let (window, open) = (Size::new(400.0, 300.0), Size::new(200.0, 150.0));
        let at = |x, y| Rectangle::new(Point::new(x, y), Size::new(120.0, 48.0));
        let top = place(at(100.0, 10.0), open, window, false);
        assert_eq!(top, Point::new(20.0, 62.0));
        let bottom = place(at(200.0, 240.0), open, window, false);
        assert_eq!(bottom, Point::new(120.0, 86.0));
        let edge = place(at(280.0, 10.0), open, window, true);
        assert_eq!(edge, Point::new(200.0, 62.0));
    }
}
