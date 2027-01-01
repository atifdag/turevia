use iced::advanced::widget::{Operation, Tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, overlay, renderer};
use iced::{Element, Event, Length, Point, Rectangle, Size, Theme, Vector, mouse};
use turevia_theme::size;

use crate::ui::Ui;

/// Öğeleri genişliğe göre eşit sütunlara dizer. Formda sütunlar bir ile dört arasındadır; geniş
/// öğe bütün satırı kaplar.\
/// Lays the items out in equal columns that depend on the width. In a form there are one to four
/// columns; a wide item takes the whole row.
pub struct Grid<'a, Message> {
    items: Vec<Element<'a, Message>>,
    wide: Vec<bool>,
    least: f32,
    most: usize,
    down: f32,
    across: f32,
    rtl: bool,
    middle: bool,
    foot: f32,
}

impl<'a, Message> Grid<'a, Message> {
    /// Öğeleri formdaki aralıklarla dizer.\
    /// Lays the items out with the spaces of a form.
    #[must_use]
    pub fn new(ui: &Ui, items: Vec<Element<'a, Message>>) -> Self {
        Self {
            wide: vec![false; items.len()],
            items,
            least: 240.0,
            most: 4,
            down: size::GAP * 3.5,
            across: size::GAP * 2.0,
            rtl: ui.rtl(),
            middle: false,
            foot: 0.0,
        }
    }

    /// Boş ızgara; öğeler [`push`](Self::push) ile eklenir.\
    /// An empty grid; items are added with [`push`](Self::push).
    #[must_use]
    pub fn empty(ui: &Ui) -> Self {
        Self::new(ui, Vec::new())
    }

    /// Bir sütunluk öğe ekler.\
    /// Adds an item of one column.
    #[must_use]
    pub fn push(self, item: impl Into<Element<'a, Message>>) -> Self {
        self.add(item, false)
    }

    /// Bütün satırı kaplayan öğe ekler.\
    /// Adds an item that takes the whole row.
    #[must_use]
    pub fn wide(self, item: impl Into<Element<'a, Message>>) -> Self {
        self.add(item, true)
    }

    pub(crate) fn add(mut self, item: impl Into<Element<'a, Message>>, wide: bool) -> Self {
        self.items.push(item.into());
        self.wide.push(wide);
        self
    }

    /// Bir sütunun en dar hâli.\
    /// The narrowest a column gets.
    #[must_use]
    pub fn least(mut self, width: f32) -> Self {
        self.least = width;
        self
    }

    /// En çok kaç sütun olacağı.\
    /// The largest number of columns.
    #[must_use]
    pub fn most(mut self, columns: usize) -> Self {
        self.most = columns.max(1);
        self
    }

    /// Satırların ve sütunların arasındaki boşluk.\
    /// The space between the rows and between the columns.
    #[must_use]
    pub fn spacing(mut self, down: f32, across: f32) -> Self {
        (self.down, self.across) = (down, across);
        self
    }

    /// Son satırın altında, tek satırlık hata için bırakılan boşluk.\
    /// The space left under the last row for an error of one line.
    pub(crate) fn foot(mut self, height: f32) -> Self {
        self.foot = height;
        self
    }

    /// Üç öğeden ortadaki kendi eninde kalır, ötekiler kalan yeri paylaşır. Yer yoksa üçü alt alta
    /// durur.\
    /// Of three items the middle one keeps its own width and the others share the rest. If there
    /// is no room, the three stand one under the other.
    pub(crate) fn middle(mut self) -> Self {
        self.middle = true;
        self
    }

    fn beside(
        &mut self,
        trees: &mut [Tree],
        renderer: &iced::Renderer,
        width: f32,
    ) -> layout::Node {
        let mut lay = |index: usize, width: f32| {
            let item: &mut Element<'a, Message> = &mut self.items[index];
            let room = layout::Limits::new(Size::ZERO, Size::new(width, f32::INFINITY));
            let item = item.as_widget_mut();
            item.layout(&mut trees[index], renderer, &room)
        };
        let middle = lay(1, width);
        let one = (width - middle.size().width - self.across * 2.0) / 2.0;
        let beside = one >= self.least;
        let one = if beside { one } else { width };
        let (first, last) = (lay(0, one), lay(2, one));
        let size = middle.size();
        if beside {
            let height = first.size().height.max(last.size().height);
            let (left, right) = if self.rtl {
                (last, first)
            } else {
                (first, last)
            };
            let far = one + self.across * 2.0 + size.width;
            let place = Point::new(one + self.across, (height - size.height) / 2.0);
            let (left, right) = (left, right.move_to(Point::new(far, 0.0)));
            let (first, last) = if self.rtl {
                (right, left)
            } else {
                (left, right)
            };
            let nodes = vec![first, middle.move_to(place), last];
            return layout::Node::with_children(Size::new(width, height), nodes);
        }
        let below = first.size().height + self.down;
        let middle = middle.move_to(Point::new((width - size.width) / 2.0, below));
        let below = below + size.height + self.down;
        let height = below + last.size().height;
        let nodes = vec![first, middle, last.move_to(Point::new(0.0, below))];
        layout::Node::with_children(Size::new(width, height), nodes)
    }

    fn columns(&self, width: f32) -> usize {
        let fits = ((width + self.across) / (self.least + self.across)).floor();
        (fits.max(1.0) as usize).min(self.most)
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Grid<'_, Message> {
    fn children(&self) -> Vec<Tree> {
        self.items.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.items);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let width = limits.max().width;
        if self.middle {
            return self.beside(&mut tree.children, renderer, width);
        }
        let columns = self.columns(width);
        let one = (width - self.across * (columns - 1) as f32) / columns as f32;
        let (mut nodes, mut column) = (Vec::with_capacity(self.items.len()), 0);
        let (mut y, mut height) = (0.0_f32, 0.0_f32);
        for ((item, wide), tree) in self
            .items
            .iter_mut()
            .zip(&self.wide)
            .zip(&mut tree.children)
        {
            if column == columns || (*wide && column > 0) {
                y += height + self.down;
                (column, height) = (0, 0.0);
            }
            let own = if *wide { width } else { one };
            let room = layout::Limits::new(Size::ZERO, Size::new(own, f32::INFINITY));
            let node = item.as_widget_mut().layout(tree, renderer, &room);
            let x = column as f32 * (one + self.across);
            let x = if self.rtl {
                width - x - node.size().width
            } else {
                x
            };
            height = height.max(node.size().height);
            nodes.push(node.move_to(Point::new(x, y)));
            column = if *wide { columns } else { column + 1 };
        }
        layout::Node::with_children(Size::new(width, y + height + self.foot), nodes)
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
                let item = item.as_widget_mut();
                item.operate(tree, layout, renderer, operation);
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
        let each = self.items.iter().zip(places).map(|(item, one)| {
            let (tree, layout) = one;
            let item = item.as_widget();
            item.mouse_interaction(tree, layout, cursor, viewport, renderer)
        });
        each.max().unwrap_or_default()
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
            // Alanın altına taşan hata yazısı da görünsün.
            // Let the error text that hangs under the field be seen too.
            if layout.bounds().expand(self.down).intersects(viewport) {
                let item = item.as_widget();
                item.draw(tree, renderer, theme, style, layout, cursor, viewport);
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

impl<'a, Message: 'a> From<Grid<'a, Message>> for Element<'a, Message> {
    fn from(grid: Grid<'a, Message>) -> Self {
        Element::new(grid)
    }
}
