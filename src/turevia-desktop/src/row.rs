use iced::advanced::layout::{self, flex};
use iced::advanced::widget::{Operation, Tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, overlay, renderer};
use iced::{
    Alignment, Element, Event, Length, Padding, Point, Rectangle, Size, Theme, Vector, mouse,
};
use turevia_theme::size;

/// Okuma yönünde dizilen satır. Sağdan sola dilde öğelerin yalnız yeri aynalanır; Tab ve ekran
/// okuyucu verilen sırayı izler.\
/// A row laid out in the reading direction. In a right-to-left language only the places of the
/// items are mirrored; Tab and the screen reader follow the given order.
pub struct Row<'a, Message> {
    items: Vec<Element<'a, Message>>,
    rtl: bool,
    wrap: bool,
    hug: bool,
    apart: bool,
    tall: bool,
    /// Öğeler ortalanmaz, üstten hizalanır.\
    /// The items are aligned to the top instead of the middle.
    top: bool,
    spacing: f32,
}

impl<'a, Message> Row<'a, Message> {
    pub(crate) fn new(items: Vec<Element<'a, Message>>, rtl: bool) -> Self {
        Self {
            items,
            rtl,
            wrap: false,
            hug: false,
            apart: false,
            tall: false,
            top: false,
            spacing: size::GAP,
        }
    }

    /// Sığmayan öğeler alt satıra geçer.\
    /// Items that do not fit move to the next line.
    #[must_use]
    pub fn wrap(mut self) -> Self {
        self.wrap = true;
        self
    }

    /// Sığmayan öğe alt satıra geçer; son öğe satırın sonunda durur.\
    /// An item that does not fit moves to the next line; the last item stands at the end of the
    /// line.
    pub(crate) fn apart(mut self) -> Self {
        (self.wrap, self.apart) = (true, true);
        self
    }

    /// İlk öğe ötekilerden kalan yere sığar; yer artarsa satır içeriği kadar kalır.\
    /// The first item fits into the room left by the others; if there is room to spare the row
    /// stays as wide as its content.
    pub(crate) fn hug(mut self) -> Self {
        self.hug = true;
        self
    }

    /// Verilen yüksekliğin tamamını kaplar; öğeler de o kadar uzar.\
    /// It takes the whole height it is given, and the items grow as tall.
    pub(crate) fn tall(mut self) -> Self {
        self.tall = true;
        self
    }

    /// Öğeleri üstten hizalar.\
    /// Aligns the items to the top.
    #[must_use]
    pub fn top(mut self) -> Self {
        self.top = true;
        self
    }

    fn height(&self) -> Length {
        if self.tall {
            Length::Fill
        } else {
            Length::Shrink
        }
    }

    /// Öğelerin arasındaki boşluk.\
    /// The space between the items.
    #[must_use]
    pub fn spacing(mut self, spacing: impl Into<iced::Pixels>) -> Self {
        self.spacing = spacing.into().0;
        self
    }

    fn lines(
        &mut self,
        trees: &mut [Tree],
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let room = limits.max().width;
        let loose = layout::Limits::new(Size::ZERO, limits.max());
        let (mut nodes, mut start) = (Vec::<layout::Node>::new(), 0);
        let (mut x, mut y, mut width, mut height) = (0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32);
        for (item, tree) in self.items.iter_mut().zip(trees) {
            let node = item.as_widget_mut().layout(tree, renderer, &loose);
            let size = node.size();
            if x > 0.0 && x + size.width > room {
                if !self.top {
                    center(&mut nodes[start..], height);
                }
                start = nodes.len();
                y += height + self.spacing;
                (x, height) = (0.0, 0.0);
            }
            nodes.push(node.move_to(Point::new(x, y)));
            width = width.max(x + size.width);
            height = height.max(size.height);
            x += size.width + self.spacing;
        }
        if !self.top {
            center(&mut nodes[start..], height);
        }
        if self.apart && room.is_finite() {
            if let [_, .., last] = &mut nodes[start..] {
                last.translate_mut(Vector::new(room - (x - self.spacing), 0.0));
            }
            width = room;
        }
        // Aynalanan satırların ortak kenarı, alanın tamamı kullanılınca belli olur.
        // The shared edge of the mirrored lines is known only when the whole width is used.
        if y > 0.0 && room.is_finite() {
            width = room;
        }
        layout::Node::with_children(Size::new(width, y + height), nodes)
    }

    fn hugged(
        &mut self,
        trees: &mut [Tree],
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let mut room = limits.max();
        let mut nodes = Vec::with_capacity(self.items.len());
        for (item, tree) in self.items.iter_mut().zip(trees).rev() {
            let limits = layout::Limits::new(Size::ZERO, room);
            let node = item.as_widget_mut().layout(tree, renderer, &limits);
            room.width = (room.width - node.size().width - self.spacing).max(0.0);
            nodes.push(node);
        }
        nodes.reverse();
        let (mut x, mut height) = (0.0_f32, 0.0_f32);
        for node in &mut nodes {
            node.move_to_mut(Point::new(x, 0.0));
            x += node.size().width + self.spacing;
            height = height.max(node.size().height);
        }
        if !self.top {
            center(&mut nodes, height);
        }
        layout::Node::with_children(Size::new((x - self.spacing).max(0.0), height), nodes)
    }
}

/// Bir satırın öğelerini yükseklikçe ortalar.\
/// Centers the items of a line by height.
fn center(line: &mut [layout::Node], height: f32) {
    for node in line {
        let down = (height - node.size().height) / 2.0;
        node.translate_mut(Vector::new(0.0, down));
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Row<'_, Message> {
    fn children(&self) -> Vec<Tree> {
        self.items.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.items);
    }

    fn size(&self) -> Size<Length> {
        let fills = self
            .items
            .iter()
            .any(|item| item.as_widget().size_hint().width.is_fill());
        let width = if fills && !self.wrap && !self.hug {
            Length::Fill
        } else {
            Length::Shrink
        };
        Size::new(width, self.height())
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let node = if self.wrap {
            self.lines(&mut tree.children, renderer, limits)
        } else if self.hug {
            self.hugged(&mut tree.children, renderer, limits)
        } else {
            let width = Widget::<Message, Theme, iced::Renderer>::size(self).width;
            flex::resolve(
                flex::Axis::Horizontal,
                renderer,
                limits,
                width,
                self.height(),
                Padding::ZERO,
                self.spacing,
                if self.top {
                    Alignment::Start
                } else {
                    Alignment::Center
                },
                &mut self.items,
                &mut tree.children,
            )
        };
        if !self.rtl {
            return node;
        }
        let size = node.size();
        let mirrored = node.children().iter().map(|child| {
            let bounds = child.bounds();
            let x = size.width - bounds.x - bounds.width;
            child.clone().move_to(Point::new(x, bounds.y))
        });
        layout::Node::with_children(size, mirrored.collect())
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            let places = tree.children.iter_mut().zip(layout.children());
            for (item, (tree, layout)) in self.items.iter_mut().zip(places) {
                item.as_widget_mut()
                    .operate(tree, layout, renderer, operation);
            }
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
        let places = tree.children.iter_mut().zip(layout.children());
        for (item, (tree, layout)) in self.items.iter_mut().zip(places) {
            item.as_widget_mut().update(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let places = tree.children.iter().zip(layout.children());
        self.items
            .iter()
            .zip(places)
            .map(|(item, (tree, layout))| {
                item.as_widget()
                    .mouse_interaction(tree, layout, cursor, viewport, renderer)
            })
            .max()
            .unwrap_or_default()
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
        let places = tree.children.iter().zip(layout.children());
        for (item, (tree, layout)) in self.items.iter().zip(places) {
            if layout.bounds().intersects(viewport) {
                item.as_widget()
                    .draw(tree, renderer, theme, style, layout, cursor, viewport);
            }
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        overlay::from_children(
            &mut self.items,
            tree,
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

impl<'a, Message: 'a> From<Row<'a, Message>> for Element<'a, Message> {
    fn from(row: Row<'a, Message>) -> Self {
        Element::new(row)
    }
}
