//! Panonun kutuları: yerleri, sürüklenmeleri ve yeni yerlerine kaymaları.
//! The boxes of a board: their places, how they are dragged and how they glide to new places.

use std::collections::HashMap;
use std::time::Instant;

use accesskit::Role;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Renderer as _, Shell, Widget, layout, overlay, renderer};
use iced::keyboard::{self, Key, key::Named};
use iced::{
    Border, Color, Element, Event, Length, Point, Rectangle, Shadow, Size, Theme, Vector, mouse,
    touch, window,
};
use turevia_data::{BOARD_COLUMNS, Board, TileEdges, TileGrip};
use turevia_theme::size;

use crate::board::Event as Act;
use crate::part::{Facts, Talk};
use crate::ui::{Ui, paint};

/// Kutuların arası.
/// The space between the boxes.
const SPACE: f32 = size::GAP * 2.0;

/// Panonun bir satırı ve kutunun başlığı.
/// One row of the board, and the title of a box.
const ROW: f32 = 48.0;

/// Bundan dar yerde kutular alt alta iner.
/// In a place narrower than this the boxes go below each other.
const NARROW: f32 = 640.0;

/// Başlığın başındaki tutma işaretinin eni ve kenar boşluğu.
/// The width of the grip at the start of the title, and the space at the edge.
const GRIP: f32 = size::GAP * 3.0;
const EDGE: f32 = size::GAP / 2.0;

/// Kenarın, köşenin ve parmakla köşenin tutulduğu pay.
/// The room by which an edge, a corner, and a corner with a finger, is held.
const HOLD: [f32; 3] = [size::GAP, size::GAP * 2.0, 36.0];

/// Köşedeki boyutlandırma işaretinin boyu ve çizgisinin kalınlığı.
/// The size of the resizing mark in the corner and the thickness of its line.
const MARK: [f32; 2] = [10.0, 2.0];

/// Kutunun yeni yerine kaymasının saniyesi.
/// The seconds a box takes to glide to its new place.
const GLIDE: f32 = 0.25;

/// Bir kutu.
/// A box.
pub(crate) struct Item<'a, Message> {
    /// Kısa adı; sırası değişen kutu durumunu bununla korur.
    /// Its short name; a box whose order changes keeps its state by it.
    pub key: String,
    pub name: String,
    /// Tutma işareti, başlığı, düğmeleri ve içi.
    /// The grip, the title, the buttons and what is inside.
    pub parts: [Element<'a, Message>; 4],
}

pub(crate) struct Tiles<'a, Message> {
    ui: Ui,
    board: Board,
    items: Vec<Item<'a, Act<Message>>>,
    /// Menüler kutular alt alta sanılarak mı kuruldu?
    /// Were the menus built as if the boxes were below each other?
    stacked: bool,
}

impl<'a, Message> Tiles<'a, Message> {
    pub(crate) fn new(
        ui: &Ui,
        board: &Board,
        items: Vec<Item<'a, Act<Message>>>,
        stacked: bool,
    ) -> Self {
        Self {
            ui: *ui,
            board: board.clone(),
            items,
            stacked,
        }
    }
}

/// Tutulan kutu.
/// The box being held.
struct Held {
    key: String,
    grip: TileGrip,
    /// Basılan yer ile kutunun ve panonun o andaki hâli.
    /// The pressed place, and the box and the board as they were at that moment.
    from: Point,
    start: Rectangle,
    board: Board,
    /// Kutunun imleçle birlikte giden yeri.
    /// The place of the box, which goes along with the pointer.
    place: Rectangle,
}

type Places = HashMap<String, Rectangle>;

/// Kutuları çizerken değişmeyen bilgiler.
/// What does not change while the boxes are drawn.
struct Scene<'s> {
    tree: &'s Tree,
    theme: &'s Theme,
    style: &'s renderer::Style,
    cursor: mouse::Cursor,
    viewport: &'s Rectangle,
}

#[derive(Default)]
struct State {
    keys: Vec<String>,
    width: f32,
    stacked: bool,
    /// Kutuların kayarken çıktığı, gideceği ve şimdi göründüğü yerler.
    /// Where the boxes glide from, where they go and where they are seen now.
    from: Places,
    targets: Places,
    shown: Places,
    glide: Glide,
    held: Option<Held>,
    touched: bool,
}

/// Kaymanın neresinde olunduğu.
/// How far the glide has gone.
#[derive(Default)]
enum Glide {
    #[default]
    Done,
    Ready,
    Going(Instant, f32),
}

impl State {
    /// Kutular göründükleri yerden yeni yerlerine kaymaya başlar.
    /// The boxes start gliding from where they are seen to their new places.
    fn glide(&mut self, still: bool) {
        self.from = self.shown.clone();
        self.glide = if still { Glide::Done } else { Glide::Ready };
    }

    /// Taşınan kutunun kısa adı ve yeri.
    /// The short name and the place of the box being moved.
    fn moved(&self) -> Option<(&str, Rectangle)> {
        let held = self.held.as_ref()?;
        (held.grip == TileGrip::Title).then_some((held.key.as_str(), held.place))
    }

    fn place(&self, key: &str, target: Rectangle) -> Rectangle {
        if let Some((_, place)) = self.moved().filter(|(moved, _)| *moved == key) {
            return place;
        }
        let part = match self.glide {
            Glide::Done => return target,
            Glide::Ready => 0.0,
            Glide::Going(_, part) => 1.0 - (1.0 - part).powi(3),
        };
        let from = self.from.get(key).copied().unwrap_or(target);
        let mix = |from: f32, to: f32| from + (to - from) * part;
        Rectangle {
            x: mix(from.x, target.x),
            y: mix(from.y, target.y),
            width: mix(from.width, target.width),
            height: mix(from.height, target.height),
        }
    }
}

/// Sütunun, sonraki boşlukla birlikte eni.
/// The width of a column together with the space after it.
fn column(width: f32) -> f32 {
    (width + SPACE) / f32::from(BOARD_COLUMNS)
}

/// Verilen satırların, sonuncunun altındaki boşluk olmadan yüksekliği.
/// The height of the given rows without the space under the last one.
fn tall(rows: u16) -> f32 {
    (f32::from(rows) * (ROW + SPACE) - SPACE).max(0.0)
}

fn mirrored(rtl: bool, total: f32, x: f32, width: f32) -> f32 {
    if rtl { total - x - width } else { x }
}

impl<'a, Message: Clone + 'a> Tiles<'a, Message> {
    fn is_folded(&self, item: &Item<'a, Act<Message>>) -> bool {
        let tile = self.board.tile(&item.key);
        tile.is_some_and(turevia_data::Tile::is_folded)
    }

    /// Kutuların yerleri ve panonun yüksekliği.
    /// The places of the boxes and the height of the board.
    fn targets(&self, width: f32, stacked: bool) -> (Places, f32) {
        let (mut all, mut y) = (HashMap::new(), 0.0);
        for tile in self.board.shown() {
            let ((left, top), (wide, high)) = (tile.place(), tile.size());
            let place = if stacked {
                let place = Rectangle::new(Point::new(0.0, y), Size::new(width, tall(high)));
                y += place.height + SPACE;
                place
            } else {
                let own = f32::from(wide) * column(width) - SPACE;
                let x = mirrored(self.ui.rtl(), width, f32::from(left) * column(width), own);
                let y = f32::from(top) * (ROW + SPACE);
                Rectangle::new(Point::new(x, y), Size::new(own, tall(high)))
            };
            all.insert(tile.id().to_owned(), place);
        }
        let height = if stacked {
            (y - SPACE).max(0.0)
        } else {
            tall(self.board.rows())
        };
        (all, height)
    }

    /// Panonun verilen yerine basınca neyin tutulacağı.
    /// What is held when the given place of the board is pressed.
    fn grip_at(&self, state: &State, at: Point, touched: bool) -> Option<(usize, TileGrip)> {
        if state.stacked {
            return None;
        }
        let place = |item: &Item<'a, Act<Message>>| state.shown.get(&item.key).copied();
        let mut items = self.items.iter();
        let found = items.position(|item| place(item).is_some_and(|own| own.contains(at)))?;
        let (own, folded) = (
            place(&self.items[found])?,
            self.is_folded(&self.items[found]),
        );
        let x = mirrored(self.ui.rtl(), own.width, at.x - own.x, 0.0);
        let y = at.y - own.y;
        let near = |room: f32| TileEdges {
            start: x < room,
            end: own.width - x < room,
            top: !folded && y < room,
            bottom: !folded && own.height - y < room,
        };
        let is_corner = |one: TileEdges| (one.start || one.end) && (one.top || one.bottom);
        let grip = if touched {
            // Parmak yalnız görünen işaretlerden tutar, başka yerde sayfayı kaydırır.
            // A finger holds only the marks that are seen; elsewhere it scrolls the page.
            let corner = near(HOLD[2]);
            if corner.end && corner.bottom {
                TileGrip::Edges(TileEdges {
                    end: true,
                    bottom: true,
                    ..TileEdges::default()
                })
            } else if y < ROW && x < EDGE + GRIP {
                TileGrip::Title
            } else {
                return None;
            }
        } else {
            let (edges, corner) = (near(HOLD[0]), near(HOLD[1]));
            if is_corner(corner) {
                TileGrip::Edges(corner)
            } else if edges != TileEdges::default() {
                TileGrip::Edges(edges)
            } else if y < ROW {
                TileGrip::Title
            } else {
                return None;
            }
        };
        Some((found, grip))
    }

    /// Süren sürüklemeyi ilerletir. Olay onunsa `true` verir.
    /// Carries on the dragging. It gives `true` if the event belongs to it.
    fn drag(
        &self,
        state: &mut State,
        event: &Event,
        at: Option<Point>,
        shell: &mut Shell<'_, Act<Message>>,
    ) -> bool {
        let Some(held) = &mut state.held else {
            return false;
        };
        match event {
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. }) => {
                state.held = None;
                state.glide(self.ui.still);
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(Named::Escape),
                ..
            })
            | Event::Touch(touch::Event::FingerLost { .. }) => {
                if held.board != self.board {
                    shell.publish(Act::Board(held.board.clone()));
                }
                state.held = None;
                state.glide(self.ui.still);
            }
            // Tekerlek sayfayı kaydırır; kutu yine imlecin altında kalır.
            // The wheel scrolls the page; the box still stays under the pointer.
            Event::Mouse(_) | Event::Touch(_) => {
                let Some(at) = at else {
                    return true;
                };
                let by = at - held.from;
                let across = if self.ui.rtl() { -by.x } else { by.x };
                let steps = (across / column(state.width), by.y / (ROW + SPACE));
                let steps = (f64::from(steps.0), f64::from(steps.1));
                let next = held.board.pulled(&held.key, held.grip, steps);
                if next != self.board {
                    shell.publish(Act::Board(next));
                }
                held.place = held.start + by;
                if matches!(event, Event::Mouse(mouse::Event::WheelScrolled { .. })) {
                    shell.invalidate_layout();
                    shell.request_redraw();
                    return true;
                }
            }
            _ => return false,
        }
        shell.invalidate_layout();
        shell.request_redraw();
        shell.capture_event();
        true
    }

    /// Kutunun parçaları; kapalı kutunun içi yoktur.
    /// The parts of a box; a folded box has no inside.
    fn seen(folded: bool) -> usize {
        if folded { 3 } else { 4 }
    }

    fn draw_tile(
        &self,
        at: usize,
        layout: Layout<'_>,
        renderer: &mut iced::Renderer,
        &Scene {
            tree,
            theme,
            style,
            cursor,
            viewport,
        }: &Scene<'_>,
    ) {
        let (state, item) = (tree.state.downcast_ref::<State>(), &self.items[at]);
        let (colors, bounds) = (self.ui.colors(), layout.bounds());
        let held = state.held.as_ref().filter(|held| held.key == item.key);
        let (pulled, moved) = (
            held.is_some_and(|held| held.grip != TileGrip::Title),
            held.is_some_and(|held| held.grip == TileGrip::Title),
        );
        let quad = renderer::Quad {
            bounds,
            border: Border {
                color: paint(if pulled { colors.accent } else { colors.line }),
                width: if pulled { size::FOCUS } else { 1.0 },
                radius: size::PANEL_RADIUS.into(),
            },
            shadow: if moved {
                Shadow {
                    color: Color::from_rgba(0.0, 0.0, 0.0, 0.25),
                    offset: Vector::new(0.0, 20.0),
                    blur_radius: 40.0,
                }
            } else {
                Shadow::default()
            },
            ..renderer::Quad::default()
        };
        renderer.fill_quad(quad, paint(colors.surface));
        let folded = self.is_folded(item);
        let trees = &tree.children[at].children;
        let parts = item.parts.iter().zip(trees.iter().zip(layout.children()));
        for (at, (part, (tree, layout))) in parts.enumerate().take(Self::seen(folded)) {
            let part = part.as_widget();
            if at == 0 && state.stacked {
                continue;
            }
            if at < 3 {
                part.draw(tree, renderer, theme, style, layout, cursor, viewport);
            } else if let Some(seen) = layout.bounds().intersection(viewport) {
                let layout = own(at, layout);
                renderer.with_layer(seen, |renderer| {
                    part.draw(tree, renderer, theme, style, layout, cursor, &seen);
                });
            }
        }
        if !state.stacked && !folded {
            self.mark(renderer, bounds, viewport);
        }
    }

    /// Sondaki alt köşede duran boyutlandırma işareti.
    /// The resizing mark in the bottom corner at the end.
    fn mark(&self, renderer: &mut iced::Renderer, tile: Rectangle, viewport: &Rectangle) {
        let [side, width] = MARK;
        let (rtl, room) = (self.ui.rtl(), size::GAP * 0.75);
        let corner = Rectangle {
            x: tile.x + mirrored(rtl, tile.width, tile.width - room - side, side),
            y: tile.y + tile.height - room - side,
            width: side,
            height: side,
        };
        let Some(seen) = corner.intersection(viewport) else {
            return;
        };
        // Yuvarlak köşeli bir çerçevenin yalnız köşesi görünür.
        // Only the corner of a frame with round corners is seen.
        let whole = Rectangle {
            x: if rtl { corner.x } else { corner.x - side },
            y: corner.y - side,
            width: side * 2.0,
            height: side * 2.0,
        };
        let quad = renderer::Quad {
            bounds: whole,
            border: Border {
                color: paint(self.ui.colors().control),
                width,
                radius: (side * 0.6).into(),
            },
            ..renderer::Quad::default()
        };
        renderer.with_layer(seen, |renderer| {
            renderer.fill_quad(quad, Color::TRANSPARENT)
        });
    }
}

impl<'a, Message: Clone + 'a> Widget<Act<Message>, Theme, iced::Renderer> for Tiles<'a, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            keys: self.items.iter().map(|item| item.key.clone()).collect(),
            ..State::default()
        })
    }

    fn children(&self) -> Vec<Tree> {
        let group = |item: &Item<'a, Act<Message>>| {
            let mut tree = Tree::empty();
            tree.children = item.parts.iter().map(Tree::new).collect();
            tree
        };
        self.items.iter().map(group).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let state: &mut State = tree.state.downcast_mut();
        let keys = self.items.iter().map(|item| item.key.clone()).collect();
        let was = std::mem::replace(&mut state.keys, keys);
        let mut old: HashMap<_, _> = was.into_iter().zip(tree.children.drain(..)).collect();
        for item in &self.items {
            let mut own = old.remove(&item.key).unwrap_or_else(Tree::empty);
            own.diff_children(&item.parts);
            tree.children.push(own);
        }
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
        let stacked = width < NARROW;
        let (targets, height) = self.targets(width, stacked);
        let state: &mut State = tree.state.downcast_mut();
        let same = (state.width - width).abs() < f32::EPSILON && state.stacked == stacked;
        if state.targets != targets {
            state.glide(self.ui.still || !same);
            state.targets = targets;
        }
        (state.width, state.stacked) = (width, stacked);
        let now = state.targets.iter();
        let now = now.map(|(key, target)| (key.clone(), state.place(key, *target)));
        state.shown = now.collect();
        let rtl = self.ui.rtl();
        let mut nodes = Vec::with_capacity(self.items.len());
        for (item, tree) in self.items.iter_mut().zip(&mut tree.children) {
            let own = state.shown.get(&item.key).copied().unwrap_or_default();
            let mut lay = |at: usize, room: Size| {
                let limits = layout::Limits::new(Size::ZERO, room);
                let part = item.parts[at].as_widget_mut();
                part.layout(&mut tree.children[at], renderer, &limits)
            };
            let set = |node: layout::Node, x: f32, y: f32| {
                let x = mirrored(rtl, own.width, x, node.size().width);
                node.move_to(Point::new(x, y))
            };
            let middle = |node: &layout::Node| (ROW - node.size().height) / 2.0;
            let grip = lay(0, Size::new(GRIP, ROW));
            let (x, y) = (EDGE + (GRIP - grip.size().width) / 2.0, middle(&grip));
            let grip = set(grip, x, y);
            let tools = lay(2, Size::new(own.width, ROW));
            let end = own.width - EDGE - tools.size().width;
            let y = middle(&tools);
            let tools = set(tools, end, y);
            let start = if stacked { SPACE } else { EDGE + GRIP };
            let title = lay(1, Size::new((end - start).max(0.0), ROW));
            let y = middle(&title);
            let title = set(title, start, y);
            let room = Size::new(
                (own.width - SPACE * 2.0).max(0.0),
                (own.height - ROW - SPACE).max(0.0),
            );
            // Kapalı kutunun içi durumunu korur ama ölçülmez.
            // The inside of a folded box keeps its state but is not measured.
            let folded = self.board.tile(&item.key);
            let inside = if folded.is_some_and(turevia_data::Tile::is_folded) {
                layout::Node::new(Size::ZERO)
            } else {
                let node = lay(3, room);
                let x = mirrored(rtl, room.width, 0.0, node.size().width);
                layout::Node::with_children(room, vec![node.move_to(Point::new(x, 0.0))])
                    .move_to(Point::new(SPACE, ROW))
            };
            let parts = vec![grip, title, tools, inside];
            nodes.push(layout::Node::with_children(own.size(), parts).move_to(own.position()));
        }
        layout::Node::with_children(Size::new(width, height), nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        for at in 0..self.items.len() {
            let folded = self.is_folded(&self.items[at]);
            let Some(layout) = layout.children().nth(at) else {
                return;
            };
            let (item, trees) = (&mut self.items[at], &mut tree.children[at].children);
            let mut talk = Talk {
                facts: Facts {
                    role: Role::Region,
                    name: item.name.clone(),
                    ..Facts::default()
                },
                press: false,
            };
            operation.custom(None, layout.bounds(), &mut talk);
            operation.traverse(&mut |operation| {
                let places = trees.iter_mut().zip(layout.children());
                let parts = item.parts.iter_mut().zip(places).enumerate();
                for (at, (part, (tree, layout))) in parts.take(Self::seen(folded)).skip(1) {
                    let layout = own(at, layout);
                    let part = part.as_widget_mut();
                    part.operate(tree, layout, renderer, operation);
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
        shell: &mut Shell<'_, Act<Message>>,
        viewport: &Rectangle,
    ) {
        let corner = layout.position() - Point::ORIGIN;
        let at = cursor.land().position().map(|at| at - corner);
        let state: &mut State = tree.state.downcast_mut();
        match event {
            Event::Mouse(mouse::Event::CursorMoved { .. }) => state.touched = false,
            Event::Touch(_) => state.touched = true,
            Event::Window(window::Event::RedrawRequested(now)) => {
                if state.stacked != self.stacked {
                    shell.publish(Act::Stacked(state.stacked));
                }
                let start = match state.glide {
                    Glide::Done => None,
                    Glide::Ready => Some(*now),
                    Glide::Going(start, _) => Some(start),
                };
                if let Some(start) = start {
                    let part = (*now - start).as_secs_f32() / GLIDE;
                    state.glide = if part < 1.0 {
                        Glide::Going(start, part)
                    } else {
                        Glide::Done
                    };
                    shell.invalidate_layout();
                    shell.request_redraw();
                }
            }
            _ => {}
        }
        if self.drag(state, event, at, shell) {
            return;
        }
        let pressed = matches!(
            event,
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
                | Event::Touch(touch::Event::FingerPressed { .. })
        );
        let grip = at
            .filter(|_| pressed && cursor.is_over(*viewport))
            .and_then(|at| Some((at, self.grip_at(state, at, state.touched)?)));
        // Kenar içeriğin üstündedir, başlık ise düğmelerin altında.
        // An edge is above the content, but the title is below the buttons.
        let is_edge = matches!(grip, Some((_, (_, TileGrip::Edges(_)))));
        if !is_edge {
            for at in 0..self.items.len() {
                let folded = self.is_folded(&self.items[at]);
                let Some(layout) = layout.children().nth(at) else {
                    return;
                };
                let places = tree.children[at].children.iter_mut().zip(layout.children());
                let parts = self.items[at].parts.iter_mut().zip(places).enumerate();
                for (at, (part, (tree, layout))) in parts.take(Self::seen(folded)).skip(1) {
                    let part = part.as_widget_mut();
                    // Kutunun görünmeyen yerine basılamaz.
                    // The part of a box that is not seen cannot be pressed.
                    let seen = layout.bounds().intersection(viewport).unwrap_or_default();
                    let viewport = if at == 3 { &seen } else { viewport };
                    let cursor = if at == 3 && !cursor.is_over(seen) {
                        cursor.levitate()
                    } else {
                        cursor
                    };
                    let layout = own(at, layout);
                    part.update(
                        tree, event, layout, cursor, renderer, clipboard, shell, viewport,
                    );
                }
            }
        }
        let Some((from, (found, grip))) = grip.filter(|_| !shell.is_event_captured()) else {
            return;
        };
        let state: &mut State = tree.state.downcast_mut();
        let key = self.items[found].key.clone();
        let start = state.shown.get(&key).copied().unwrap_or_default();
        state.held = Some(Held {
            key,
            grip,
            from,
            start,
            board: self.board.clone(),
            place: start,
        });
        shell.request_redraw();
        shell.capture_event();
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let state: &State = tree.state.downcast_ref();
        let corner = layout.position() - Point::ORIGIN;
        let at = cursor.position_over(*viewport).map(|at| at - corner);
        let over = at.and_then(|at| self.grip_at(state, at, false));
        let grip = state
            .held
            .as_ref()
            .map(|held| held.grip)
            .or(over.map(|(_, grip)| grip));
        if let Some(TileGrip::Edges(edges)) = grip {
            let across = edges.start || edges.end;
            let falls = (edges.start && edges.top) || (edges.end && edges.bottom);
            return if !(edges.top || edges.bottom) {
                mouse::Interaction::ResizingHorizontally
            } else if !across {
                mouse::Interaction::ResizingVertically
            } else if falls != self.ui.rtl() {
                mouse::Interaction::ResizingDiagonallyDown
            } else {
                mouse::Interaction::ResizingDiagonallyUp
            };
        }
        if state.held.is_some() {
            return mouse::Interaction::Grabbing;
        }
        let mut best = mouse::Interaction::None;
        for ((item, tree), layout) in self.items.iter().zip(&tree.children).zip(layout.children()) {
            let places = tree.children.iter().zip(layout.children());
            let parts = item.parts.iter().zip(places).enumerate();
            let seen = Self::seen(self.is_folded(item));
            for (at, (part, (tree, layout))) in parts.take(seen).skip(1) {
                if cursor.is_over(layout.bounds()) {
                    let (part, layout) = (part.as_widget(), own(at, layout));
                    best =
                        best.max(part.mouse_interaction(tree, layout, cursor, viewport, renderer));
                }
            }
        }
        if best == mouse::Interaction::None && grip.is_some() {
            return mouse::Interaction::Grab;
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
        let moved = state.moved().map(|(key, _)| key);
        // Taşınan kutunun bırakılacağı yer.
        // The place where the box being moved will be dropped.
        if let Some(target) = moved.and_then(|key| state.targets.get(key)) {
            let colors = self.ui.colors();
            let quad = renderer::Quad {
                bounds: *target + (layout.position() - Point::ORIGIN),
                border: Border {
                    color: paint(colors.accent),
                    width: 1.0,
                    radius: size::PANEL_RADIUS.into(),
                },
                ..renderer::Quad::default()
            };
            renderer.fill_quad(quad, paint(colors.selected));
        }
        // Yer değiştiren kutular birbirinin üstünden geçer; her biri kendi katında çizilir.
        // Boxes that change places pass over each other; each one is drawn on its own layer.
        let glides = !matches!(state.glide, Glide::Done) || moved.is_some();
        let mut last = None;
        let scene = Scene {
            tree,
            theme,
            style,
            cursor,
            viewport,
        };
        for (at, (item, layout)) in self.items.iter().zip(layout.children()).enumerate() {
            if moved == Some(item.key.as_str()) {
                last = Some((at, layout));
            } else if !layout.bounds().intersects(viewport) {
            } else if glides {
                renderer.with_layer(*viewport, |renderer| {
                    self.draw_tile(at, layout, renderer, &scene);
                });
            } else {
                self.draw_tile(at, layout, renderer, &scene);
            }
        }
        if let Some((at, layout)) = last {
            renderer.with_layer(*viewport, |renderer| {
                self.draw_tile(at, layout, renderer, &scene);
            });
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Act<Message>, Theme, iced::Renderer>> {
        let mut open = Vec::new();
        let board = &self.board;
        let items = self.items.iter_mut().zip(&mut tree.children);
        for ((item, tree), layout) in items.zip(layout.children()) {
            let folded = board.tile(&item.key);
            let folded = folded.is_some_and(turevia_data::Tile::is_folded);
            let places = tree.children.iter_mut().zip(layout.children());
            let parts = item.parts.iter_mut().zip(places).enumerate();
            for (at, (part, (tree, layout))) in parts.take(Self::seen(folded)).skip(1) {
                let (part, layout) = (part.as_widget_mut(), own(at, layout));
                open.extend(part.overlay(tree, layout, renderer, viewport, translation));
            }
        }
        (!open.is_empty()).then(|| overlay::Group::with_children(open).overlay())
    }
}

/// Parçanın kendi yeri. Kutunun içi, görünen alanın içinde durur.
/// The place of the part itself. The inside of a box stands within the area that is seen.
fn own(at: usize, layout: Layout<'_>) -> Layout<'_> {
    if at == 3 {
        layout.children().next().unwrap_or(layout)
    } else {
        layout
    }
}

impl<'a, Message: Clone + 'a> From<Tiles<'a, Message>> for Element<'a, Act<Message>> {
    fn from(own: Tiles<'a, Message>) -> Self {
        Element::new(own)
    }
}
