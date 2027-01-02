//! Tablonun başlıkları ve satırları: sütunların eni, satırların zemini, sürükleme.\
//! The headings and the rows of a table: the width of the columns, the ground of the rows, and
//! dragging.

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

use accesskit::Role;
use iced::advanced::mouse::{Click, click};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Renderer as _, Shell, Widget, layout, overlay, renderer};
use iced::keyboard::{self, Key, key::Named};
use iced::{Border, Element, Event, Length, Point, Rectangle, Size, Theme, Vector, mouse, touch};
use turevia_theme::{Color, HOVER, size};

use crate::part::{Facts, Talk};
use crate::table::OnMove;
use crate::ui::{Ui, paint};
use crate::watch::Inside;
use crate::wrap::passes;

/// Satırın yüksekliği.\
/// The height of a row.
pub(crate) const ROW: f32 = size::ROW + size::GAP / 2.0;

/// Sütunun en küçük eni ile kendiliğinden alabileceği en büyük en.\
/// The smallest width of a column and the largest one it can take by itself.
const WIDTH: [f32; 2] = [64.0, 352.0];

/// Sütun tutamacının eni.\
/// The width of the handle of a column.
const EDGE: f32 = 12.0;

/// Tek sıradaki satırların zeminindeki yazı renginin payı.\
/// The share of the text color in the ground of the odd rows.
const STRIPE: f32 = 0.02;

/// Seçili satırın başındaki çizginin eni.\
/// The width of the line at the start of a chosen row.
const PICKED: f32 = 3.0;

/// Sütunun yer alma biçimi.\
/// How a column takes its place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Kind {
    /// Tutamaç, işaret kutusu veya satır düğmeleri kadar.\
    /// As wide as a handle, a tick box or the row buttons.
    Narrow,
    /// Değerler; `width` kullanıcının verdiği en, `end` sayı sütunudur.\
    /// Values; `width` is the one the user gave, `end` is for a column of numbers.
    Data { width: Option<f32>, end: bool },
}

/// Sütunun başlığı.\
/// The heading of a column.
pub(crate) struct Head<'a, Message> {
    pub kind: Kind,
    pub facts: Facts,
    pub content: Element<'a, Message>,
    pub edge: Option<Edge<'a, Message>>,
}

/// Sütunun enini değiştiren tutamaç.\
/// The handle that changes the width of a column.
pub(crate) struct Edge<'a, Message> {
    pub content: Element<'a, Message>,
    /// Sütunun ekrandaki eni; klavye bunun üstüne ekler.\
    /// The width of the column on the screen; the keyboard adds to it.
    pub now: Rc<Cell<f32>>,
    /// Yeni eni alır; `None` ilk hâline döndürür.\
    /// Takes the new width; `None` returns it to the first one.
    pub on_width: Rc<dyn Fn(Option<f32>) -> Message + 'a>,
}

/// Bir satır.\
/// A row.
pub(crate) struct Line<'a, Message> {
    /// Satırın kısa adı; yeri değişen satır odağını ve durumunu bununla korur.\
    /// The short name of the row; a row whose place changes keeps its focus and state by it.
    pub key: String,
    pub picked: bool,
    pub cells: Vec<Element<'a, Message>>,
    pub on_open: Option<Message>,
}

pub(crate) struct Cells<'a, Message> {
    pub ui: Ui,
    pub heads: Vec<Head<'a, Message>>,
    pub lines: Vec<Line<'a, Message>>,
    /// Verilirse ilk sütun satırın tutamacıdır.\
    /// If it is given, the first column is the handle of the row.
    pub on_move: Option<OnMove<'a, Message>>,
    /// Son sütun, yalnız satırla uğraşılırken görünen düğmeler mi?\
    /// Is the last column buttons that are seen only while the row is being dealt with?
    pub actions: bool,
}

/// Sürüklenen şey.\
/// What is being dragged.
#[derive(Debug, Clone, PartialEq)]
enum Drag {
    /// Sütunun sırası, basılan yer ve o andaki en.\
    /// The order of the column, the pressed place and the width at that moment.
    Edge { at: usize, x: f32, width: f32 },
    /// Satırın kısa adı, basılan yer ve satırların başına uzaklığı.\
    /// The short name of the row, the pressed place and its distance from the top of the rows.
    Line { key: String, y: f32, top: f32 },
}

#[derive(Default)]
struct State {
    keys: Vec<String>,
    drag: Option<Drag>,
    /// Farenin veya parmağın penceredeki yeri.\
    /// The place of the mouse or the finger in the window.
    mouse: Point,
    /// Farenin üstünde durduğu ve odağın içinde olduğu satır.\
    /// The row the mouse is on and the one the focus is in.
    over: Option<usize>,
    inside: Option<usize>,
    /// Ekran parmakla mı kullanılıyor?\
    /// Is the screen used with a finger?
    touched: bool,
    click: Option<Click>,
}

fn group<Message>(items: &[&Element<'_, Message>]) -> Tree {
    let mut tree = Tree::empty();
    tree.children = items.iter().map(|item| Tree::new(*item)).collect();
    tree
}

/// Artan yeri, genişleyebilen sütunlara enleri oranında dağıtır.\
/// Shares the room left over among the columns that can grow, in proportion to their widths.
pub(crate) fn spread(all: &mut [f32], room: f32, loose: impl Fn(usize) -> bool) {
    let left = room - all.iter().sum::<f32>();
    let own = all.iter().enumerate().filter(|(at, _)| loose(*at));
    let share: f32 = own.map(|(_, width)| width).sum();
    if left > 0.0 && share > 0.0 {
        for (at, width) in all.iter_mut().enumerate() {
            if loose(at) {
                *width += left * *width / share;
            }
        }
    }
}

/// Okuma yönüne göre aynalanmış yer.\
/// The place mirrored for the reading direction.
pub(crate) fn mirrored(rtl: bool, total: f32, x: f32, width: f32) -> f32 {
    if rtl { total - x - width } else { x }
}

impl<'a, Message: Clone + 'a> Cells<'a, Message> {
    fn contents(&self) -> Vec<&Element<'a, Message>> {
        self.heads.iter().map(|head| &head.content).collect()
    }

    fn edges(&self) -> Vec<&Element<'a, Message>> {
        let edges = self.heads.iter().filter_map(|head| head.edge.as_ref());
        edges.map(|edge| &edge.content).collect()
    }

    /// Hücrenin başındaki ve sonundaki boşluk.\
    /// The space at the start and at the end of a cell.
    fn sides(&self, at: usize) -> [f32; 2] {
        let start = if at == 0 { 2.0 } else { 1.5 };
        let end = match self.heads[at].kind {
            Kind::Data { .. } => 1.5,
            Kind::Narrow if at + 1 == self.heads.len() => 1.0,
            Kind::Narrow => 0.0,
        };
        [start * size::GAP, end * size::GAP]
    }

    fn widths(&mut self, tree: &mut Tree, renderer: &iced::Renderer, room: f32) -> Vec<f32> {
        let most = Size::new(f32::INFINITY, ROW);
        let free = layout::Limits::with_compression(Size::ZERO, most, Size::new(true, true));
        let mut all = Vec::with_capacity(self.heads.len());
        for at in 0..self.heads.len() {
            if let Kind::Data {
                width: Some(width), ..
            } = self.heads[at].kind
            {
                all.push(width.max(WIDTH[0]));
                continue;
            }
            let measure = |content: &mut Element<'a, Message>, tree: &mut Tree| {
                let node = content.as_widget_mut().layout(tree, renderer, &free);
                node.size().width
            };
            let head = &mut self.heads[at].content;
            let mut widest = measure(head, &mut tree.children[0].children[at]);
            for (line, tree) in self.lines.iter_mut().zip(&mut tree.children[2..]) {
                widest = widest.max(measure(&mut line.cells[at], &mut tree.children[at]));
            }
            let width = widest + self.sides(at).iter().sum::<f32>();
            all.push(match self.heads[at].kind {
                Kind::Narrow => width,
                Kind::Data { .. } => width.clamp(WIDTH[0], WIDTH[1]),
            });
        }
        // Artan yer, enini kullanıcının vermediği sütunlara kalır.
        // The room left over goes to the columns the user gave no width to.
        let loose = |at: usize| matches!(self.heads[at].kind, Kind::Data { width: None, .. });
        spread(&mut all, room, loose);
        all
    }

    fn on_edge(&self, layout: Layout<'_>, cursor: mouse::Cursor) -> Option<usize> {
        let mut edges = layout.children().nth(1)?.children();
        let found = edges.position(|edge| cursor.is_over(edge.bounds()))?;
        let with = self.heads.iter().enumerate();
        let mut with = with.filter(|(_, head)| head.edge.is_some());
        with.nth(found).map(|(at, _)| at)
    }

    /// Farenin üstünde durduğu satır.\
    /// The row the mouse is on.
    fn on_line(&self, layout: Layout<'_>, cursor: mouse::Cursor) -> Option<usize> {
        let mut lines = layout.children().skip(2);
        lines.position(|line| cursor.is_over(line.bounds()))
    }

    fn on_grip(&self, layout: Layout<'_>, cursor: mouse::Cursor) -> Option<usize> {
        self.on_move.as_ref()?;
        let at = self.on_line(layout, cursor)?;
        let grip = layout.children().nth(at + 2)?.children().next()?;
        cursor.is_over(grip.bounds()).then_some(at)
    }

    /// Sürüklenen satırın şimdiki ve bırakılınca geçeceği yer.\
    /// Where the dragged row is and where it goes when it is let go.
    fn moving(&self, state: &State) -> Option<(usize, usize)> {
        let Some(Drag::Line { key, y, top }) = &state.drag else {
            return None;
        };
        let from = self.lines.iter().position(|line| line.key == *key)?;
        let to = ((top + state.mouse.y - y) / ROW).max(0.0) as usize;
        Some((from, to.min(self.lines.len() - 1)))
    }

    /// Süren sürüklemeyi ilerletir. Olay onunsa `true` verir.\
    /// Carries on the dragging. It gives `true` if the event belongs to it.
    fn drag(&self, state: &mut State, event: &Event, shell: &mut Shell<'_, Message>) -> bool {
        let Some(drag) = &state.drag else {
            return false;
        };
        match event {
            Event::Mouse(mouse::Event::CursorMoved { .. })
            | Event::Touch(touch::Event::FingerMoved { .. }) => {
                if let Drag::Edge { at, x, width } = drag
                    && let Some(edge) = self.heads.get(*at).and_then(|head| head.edge.as_ref())
                {
                    let by = state.mouse.x - x;
                    let by = if self.ui.rtl() { -by } else { by };
                    shell.publish((edge.on_width)(Some((width + by).max(WIDTH[0]))));
                }
                shell.request_redraw();
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. }) => {
                if let Some((from, to)) = self.moving(state).filter(|(from, to)| from != to)
                    && let Some(on_move) = &self.on_move
                {
                    shell.publish(on_move(&self.lines[from].key, &self.lines[to].key));
                }
                state.drag = None;
                shell.request_redraw();
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(Named::Escape),
                ..
            })
            | Event::Touch(touch::Event::FingerLost { .. }) => {
                state.drag = None;
                shell.request_redraw();
            }
            _ => return false,
        }
        shell.capture_event();
        true
    }

    /// Basılan yerde tutamaç varsa sürükleme, satır varsa çift tıklama başlar.\
    /// If there is a handle at the pressed place dragging begins, if there is a row a double click
    /// does.
    fn grab(
        &self,
        state: &mut State,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        shell: &mut Shell<'_, Message>,
    ) {
        let Some(place) = cursor.position() else {
            return;
        };
        let click = Click::new(place, mouse::Button::Left, state.click);
        let twice = click.kind() == click::Kind::Double;
        state.click = Some(click);
        if let Some(at) = self.on_edge(layout, cursor)
            && let Some(edge) = &self.heads[at].edge
        {
            if twice {
                shell.publish((edge.on_width)(None));
            } else {
                let (x, width) = (state.mouse.x, edge.now.get());
                state.drag = Some(Drag::Edge { at, x, width });
            }
            shell.capture_event();
        } else if let Some(at) = self.on_grip(layout, cursor) {
            let top = place.y - layout.bounds().y - ROW;
            let (key, y) = (self.lines[at].key.clone(), state.mouse.y);
            state.drag = Some(Drag::Line { key, y, top });
            shell.capture_event();
        } else if let Some(at) = self.on_line(layout, cursor).filter(|_| twice)
            && let Some(message) = &self.lines[at].on_open
        {
            shell.publish(message.clone());
            shell.capture_event();
        }
    }
}

impl<'a, Message: Clone + 'a> Widget<Message, Theme, iced::Renderer> for Cells<'a, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            keys: self.lines.iter().map(|line| line.key.clone()).collect(),
            ..State::default()
        })
    }

    fn children(&self) -> Vec<Tree> {
        let mut all = vec![group(&self.contents()), group(&self.edges())];
        let lines = self.lines.iter();
        all.extend(lines.map(|line| group(&line.cells.iter().collect::<Vec<_>>())));
        all
    }

    fn diff(&self, tree: &mut Tree) {
        let state: &mut State = tree.state.downcast_mut();
        let keys = self.lines.iter().map(|line| line.key.clone()).collect();
        let was = std::mem::replace(&mut state.keys, keys);
        let mut old: HashMap<_, _> = was.into_iter().zip(tree.children.drain(2..)).collect();
        tree.children[0].diff_children(&self.contents());
        tree.children[1].diff_children(&self.edges());
        for line in &self.lines {
            let mut own = old.remove(&line.key).unwrap_or_else(Tree::empty);
            own.diff_children(&line.cells);
            tree.children.push(own);
        }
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
        let room = limits.min().width;
        let widths = self.widths(tree, renderer, room);
        let total = widths.iter().sum::<f32>().max(room);
        let rtl = self.ui.rtl();
        // Sütunların başı, sonundaki boşluklar ve yaslandığı yan.
        // The start of the columns, the spaces at their ends and the side they lean on.
        let mut places = Vec::with_capacity(widths.len());
        let mut x = 0.0;
        for (at, width) in widths.iter().enumerate() {
            let [start, end] = self.sides(at);
            let ends = matches!(self.heads[at].kind, Kind::Data { end: true, .. });
            places.push((x + start, (width - start - end).max(0.0), ends));
            x += width;
        }
        let lay = |at: usize, content: &mut Element<'a, Message>, tree: &mut Tree| {
            let (x, room, end) = places[at];
            let limits = layout::Limits::new(Size::ZERO, Size::new(room, ROW));
            let node = content.as_widget_mut().layout(tree, renderer, &limits);
            let own = node.size();
            let x = if end { x + room - own.width } else { x };
            let x = mirrored(rtl, total, x, own.width);
            node.move_to(Point::new(x, (ROW - own.height) / 2.0))
        };
        let line = |y: f32, nodes| {
            layout::Node::with_children(Size::new(total, ROW), nodes).move_to(Point::new(0.0, y))
        };
        let (heads, rest) = tree.children.split_at_mut(1);
        let (edges, lines) = rest.split_at_mut(1);
        let mut nodes = Vec::with_capacity(self.lines.len() + 2);
        let (mut names, mut handles, mut x) = (Vec::new(), Vec::new(), 0.0);
        let trees = heads[0].children.iter_mut();
        for ((at, head), tree) in self.heads.iter_mut().enumerate().zip(trees) {
            names.push(lay(at, &mut head.content, tree));
            x += widths[at];
            if let Some(edge) = &mut head.edge {
                edge.now.set(widths[at]);
                let tree = &mut edges[0].children[handles.len()];
                let own = Size::new(EDGE, ROW - size::GAP * 2.5);
                let limits = layout::Limits::new(own, own);
                let node = edge.content.as_widget_mut().layout(tree, renderer, &limits);
                let x = mirrored(rtl, total, x - EDGE, EDGE);
                handles.push(node.move_to(Point::new(x, size::GAP * 1.25)));
            }
        }
        nodes.push(line(0.0, names));
        nodes.push(line(0.0, handles));
        let mut y = ROW;
        for (own, tree) in self.lines.iter_mut().zip(lines) {
            let cells = own.cells.iter_mut().zip(&mut tree.children).enumerate();
            let cells = cells.map(|(at, (cell, tree))| lay(at, cell, tree));
            nodes.push(line(y, cells.collect()));
            y += ROW;
        }
        layout::Node::with_children(Size::new(total, y), nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let facts = |role, name: &str| Facts {
            role,
            name: name.to_owned(),
            ..Facts::default()
        };
        let told = |facts| Talk {
            facts,
            ..Talk::default()
        };
        let mut groups = layout.children();
        let (Some(heads), Some(edges)) = (groups.next(), groups.next()) else {
            return;
        };
        let (names, rest) = tree.children.split_at_mut(1);
        let (handles, lines) = rest.split_at_mut(1);
        let columns: Vec<String> = self
            .heads
            .iter()
            .map(|one| one.facts.name.clone())
            .collect();
        let mut row = told(facts(Role::Row, ""));
        operation.custom(None, heads.bounds(), &mut row);
        operation.traverse(&mut |operation| {
            let mut handles = handles[0].children.iter_mut().zip(edges.children());
            let places = names[0].children.iter_mut().zip(heads.children());
            for (head, (tree, layout)) in self.heads.iter_mut().zip(places) {
                let mut talk = told(head.facts.clone());
                operation.custom(None, layout.bounds(), &mut talk);
                operation.traverse(&mut |operation| {
                    let content = head.content.as_widget_mut();
                    content.operate(tree, layout, renderer, operation);
                    if let Some(edge) = &mut head.edge
                        && let Some((tree, layout)) = handles.next()
                    {
                        let content = edge.content.as_widget_mut();
                        content.operate(tree, layout, renderer, operation);
                    }
                });
            }
        });
        for (line, (tree, layout)) in self.lines.iter_mut().zip(lines.iter_mut().zip(groups)) {
            let mut row = facts(Role::Row, "");
            row.selected = Some(line.picked);
            operation.custom(None, layout.bounds(), &mut told(row));
            operation.traverse(&mut |operation| {
                let places = tree.children.iter_mut().zip(layout.children());
                for (at, (cell, (tree, layout))) in line.cells.iter_mut().zip(places).enumerate() {
                    let first = matches!(self.heads[at].kind, Kind::Data { .. })
                        && !columns[..at].iter().any(|name| !name.is_empty());
                    let role = if first { Role::RowHeader } else { Role::Cell };
                    let mut talk = told(facts(role, &columns[at]));
                    operation.custom(None, layout.bounds(), &mut talk);
                    operation.traverse(&mut |operation| {
                        let content = cell.as_widget_mut();
                        content.operate(tree, layout, renderer, operation);
                    });
                }
            });
        }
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
        let seen = cursor.is_over(*viewport);
        let over = self.on_line(layout, cursor).filter(|_| seen);
        let state: &mut State = tree.state.downcast_mut();
        match event {
            Event::Mouse(mouse::Event::CursorMoved { position }) => {
                (state.mouse, state.touched) = (*position, false);
            }
            Event::Touch(
                touch::Event::FingerPressed { position, .. }
                | touch::Event::FingerMoved { position, .. },
            ) => (state.mouse, state.touched) = (*position, true),
            _ => {}
        }
        if state.over != over {
            state.over = over;
            shell.request_redraw();
        }
        if self.drag(state, event, shell) {
            return;
        }
        let (heads, rest) = tree.children.split_at_mut(1);
        let (edges, lines) = rest.split_at_mut(1);
        let mut inside = None;
        let looks = self.actions
            && matches!(
                event,
                Event::Window(iced::window::Event::RedrawRequested(_))
            );
        for (at, (group, layout)) in heads
            .iter_mut()
            .chain(edges)
            .chain(lines)
            .zip(layout.children())
            .enumerate()
        {
            let items: Vec<&mut Element<'a, Message>> = match at {
                0 => self.heads.iter_mut().map(|one| &mut one.content).collect(),
                1 => {
                    let edges = self.heads.iter_mut().filter_map(|one| one.edge.as_mut());
                    edges.map(|edge| &mut edge.content).collect()
                }
                _ => self.lines[at - 2].cells.iter_mut().collect(),
            };
            let mut found = Inside::default();
            for (item, (tree, layout)) in items
                .into_iter()
                .zip(group.children.iter_mut().zip(layout.children()))
            {
                let item = item.as_widget_mut();
                item.update(
                    tree, event, layout, cursor, renderer, clipboard, shell, viewport,
                );
                if looks && at > 1 {
                    item.operate(tree, layout, renderer, &mut found);
                }
            }
            if found.0 {
                inside = Some(at - 2);
            }
        }
        let state: &mut State = tree.state.downcast_mut();
        if looks && state.inside != inside {
            state.inside = inside;
            shell.request_redraw();
        }
        let pressed = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerPressed { .. })
        );
        if pressed && seen && !shell.is_event_captured() {
            self.grab(state, layout, cursor, shell);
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
        match &tree.state.downcast_ref::<State>().drag {
            Some(Drag::Edge { .. }) => return mouse::Interaction::ResizingHorizontally,
            Some(Drag::Line { .. }) => return mouse::Interaction::Grabbing,
            None => {}
        }
        if self.on_edge(layout, cursor).is_some() {
            return mouse::Interaction::ResizingHorizontally;
        }
        if self.on_grip(layout, cursor).is_some() {
            return mouse::Interaction::Grab;
        }
        let mut best = mouse::Interaction::None;
        for (at, (group, layout)) in tree.children.iter().zip(layout.children()).enumerate() {
            let items: Vec<&Element<'a, Message>> = match at {
                0 => self.contents(),
                1 => continue,
                _ => self.lines[at - 2].cells.iter().collect(),
            };
            let places = group.children.iter().zip(layout.children());
            for (item, (tree, layout)) in items.into_iter().zip(places) {
                let item = item.as_widget();
                best = best.max(item.mouse_interaction(tree, layout, cursor, viewport, renderer));
            }
        }
        best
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
        let state: &State = tree.state.downcast_ref();
        let (colors, rtl) = (*self.ui.colors(), self.ui.rtl());
        let fill = |renderer: &mut iced::Renderer, bounds: Rectangle, color: Color| {
            if let Some(bounds) = bounds.intersection(viewport) {
                let quad = renderer::Quad {
                    bounds,
                    border: Border::default(),
                    ..renderer::Quad::default()
                };
                renderer.fill_quad(quad, paint(color));
            }
        };
        let count = self.lines.len();
        for (at, (group, layout)) in tree.children.iter().zip(layout.children()).enumerate() {
            let bounds = layout.bounds();
            if !bounds.intersects(viewport) {
                continue;
            }
            let foot = Rectangle {
                y: bounds.y + bounds.height - 1.0,
                height: 1.0,
                ..bounds
            };
            if at == 1 {
                for (edge, place) in self.on_edges(state).zip(layout.children()) {
                    let own = place.bounds();
                    let held = edge || cursor.is_over(own) && state.drag.is_none();
                    let width = if held { size::FOCUS } else { 1.0 };
                    let x = if rtl {
                        own.x
                    } else {
                        own.x + own.width - width
                    };
                    let color = if held { colors.accent } else { colors.line };
                    fill(renderer, Rectangle { x, width, ..own }, color);
                }
            }
            let items: Vec<&Element<'a, Message>> = match at {
                0 => {
                    fill(renderer, bounds, colors.selected);
                    fill(renderer, foot, colors.line);
                    self.contents()
                }
                1 => self.edges(),
                _ => {
                    let (row, line) = (at - 2, &self.lines[at - 2]);
                    let ground = if line.picked {
                        colors.selected
                    } else if state.over == Some(row) {
                        colors.surface.mix(colors.text, HOVER)
                    } else if row % 2 == 0 {
                        colors.surface.mix(colors.text, STRIPE)
                    } else {
                        colors.surface
                    };
                    fill(renderer, bounds, ground);
                    if at - 1 < count {
                        fill(renderer, foot, colors.line);
                    }
                    if line.picked {
                        let x = mirrored(rtl, bounds.width, 0.0, PICKED) + bounds.x;
                        let width = PICKED;
                        fill(renderer, Rectangle { x, width, ..bounds }, colors.accent);
                    }
                    line.cells.iter().collect()
                }
            };
            let hides = |cell: usize| {
                let row = at.checked_sub(2);
                let near = state.touched || state.over == row || state.inside == row;
                self.actions && row.is_some() && cell + 1 == self.heads.len() && !near
            };
            let places = group.children.iter().zip(layout.children());
            for (cell, (item, (tree, layout))) in items.into_iter().zip(places).enumerate() {
                if layout.bounds().intersects(viewport) && !hides(cell) {
                    let item = item.as_widget();
                    item.draw(tree, renderer, theme, style, layout, cursor, viewport);
                }
            }
        }
        if let Some((from, to)) = self.moving(state).filter(|(from, to)| from != to)
            && let Some(row) = layout.children().nth(to + 2)
        {
            let own = row.bounds();
            let y = if to > from {
                own.y + own.height - size::FOCUS
            } else {
                own.y
            };
            let height = size::FOCUS;
            fill(renderer, Rectangle { y, height, ..own }, colors.accent);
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
        let mut items = Vec::new();
        let (mut heads, mut edges) = (Vec::new(), Vec::new());
        for head in &mut self.heads {
            heads.push(&mut head.content);
            edges.extend(head.edge.as_mut().map(|edge| &mut edge.content));
        }
        items.push(heads);
        items.push(edges);
        let lines = self.lines.iter_mut();
        items.extend(lines.map(|line| line.cells.iter_mut().collect()));
        let groups = tree.children.iter_mut().zip(layout.children());
        let mut open = Vec::new();
        for (items, (group, layout)) in items.into_iter().zip(groups) {
            let places = group.children.iter_mut().zip(layout.children());
            for (item, (tree, layout)) in items.into_iter().zip(places) {
                let item = item.as_widget_mut();
                open.extend(item.overlay(tree, layout, renderer, viewport, translation));
            }
        }
        (!open.is_empty()).then(|| overlay::Group::with_children(open).overlay())
    }
}

impl<Message> Cells<'_, Message> {
    /// Tutamaçların hangisi sürükleniyor?\
    /// Which of the handles is being dragged?
    fn on_edges(&self, state: &State) -> impl Iterator<Item = bool> {
        let dragged = match state.drag {
            Some(Drag::Edge { at, .. }) => Some(at),
            _ => None,
        };
        let heads = self.heads.iter().enumerate();
        let with = heads.filter(|(_, head)| head.edge.is_some());
        with.map(move |(at, _)| dragged == Some(at))
    }
}

impl<'a, Message: Clone + 'a> From<Cells<'a, Message>> for Element<'a, Message> {
    fn from(own: Cells<'a, Message>) -> Self {
        Element::new(own)
    }
}

/// Yana kayan alanın içeriğine en az alan kadar yer verir.\
/// Gives the content of an area that scrolls sideways at least the room of the area.
pub(crate) struct Roomy<'a, Message>(pub Element<'a, Message>);

impl<Message> Widget<Message, Theme, iced::Renderer> for Roomy<'_, Message> {
    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let limits = limits.min_width(limits.max().width);
        let content = self.0.as_widget_mut();
        content.layout(&mut tree.children[0], renderer, &limits)
    }

    passes!(0: children size operate update mouse draw overlay);
}

impl<'a, Message: 'a> From<Roomy<'a, Message>> for Element<'a, Message> {
    fn from(own: Roomy<'a, Message>) -> Self {
        Element::new(own)
    }
}
