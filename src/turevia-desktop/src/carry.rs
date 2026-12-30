//! Fareyle bir yerden başka yere taşınan öğeler: panodaki kartlar ve akıştaki noktalar.
//! Items carried from one place to another with the mouse: the cards of a board and the steps of a
//! flow.

use std::any::Any;
use std::collections::HashMap;

use iced::advanced::widget::{Id, Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Renderer as _, Shell, Widget, renderer};
use iced::keyboard::{self, Key, key::Named};
use iced::{Border, Color, Element, Event, Point, Rectangle, Shadow, Theme, Vector, mouse};
use turevia_theme::size;

use crate::ui::{Ui, paint};
use crate::wrap::passes;

/// Tıklamanın taşımaya dönüştüğü uzaklık.
/// The distance after which a click becomes carrying.
const FAR: f32 = 6.0;

/// Bırakılacak yeri gösteren çizginin kalınlığı.
/// The thickness of the line that shows where the item will go.
const MARK: f32 = 3.0;

/// Öğenin yeri: şeridi ve şeritteki sırası.
/// The place of an item: its lane and its order in the lane.
pub(crate) type Place = (usize, usize);

/// Öğelerin alt alta durduğu şerit.
/// A lane in which the items are below each other.
pub(crate) struct Lane {
    pub id: Id,
    /// Öğeler ve taşınıp taşınamadıkları.
    /// The items and whether they can be carried.
    pub items: Vec<(Id, bool)>,
    /// İlk öğenin üstüne ve son öğenin altına bırakılabilen ilk sıra.
    /// The first place where an item can be dropped.
    pub first: usize,
}

type OnDrop<'a, Message> = Box<dyn Fn(Place, Place) -> Message + 'a>;

/// İçindeki öğeleri taşıtan parça. Öğeler ve şeritler kimlikleriyle bulunur. Taşınan öğe farenin
/// altında gider, bırakılacağı yer bir çizgiyle görünür; Escape vazgeçer.
/// A part that lets the items inside be carried. Items and lanes are found by their identity. The
/// carried item goes with the mouse and a line shows where it will be dropped; Escape gives up.
pub(crate) struct Carry<'a, Message> {
    content: Element<'a, Message>,
    lanes: Vec<Lane>,
    accent: Color,
    cover: Color,
    on_drop: OnDrop<'a, Message>,
}

impl<'a, Message> Carry<'a, Message> {
    /// `on_drop` öğenin eski ve yeni yerini alır; yeni yer, öğe eski yerinden kalktıktan sonraki
    /// sıradır.
    /// `on_drop` takes the old and the new place of the item; the new place is the order after the
    /// item has left its old one.
    pub(crate) fn new(
        ui: &Ui,
        content: impl Into<Element<'a, Message>>,
        lanes: Vec<Lane>,
        on_drop: impl Fn(Place, Place) -> Message + 'a,
    ) -> Self {
        Self {
            content: content.into(),
            lanes,
            accent: paint(ui.colors().accent),
            cover: paint(ui.colors().background).scale_alpha(0.6),
            on_drop: Box::new(on_drop),
        }
    }
}

/// Şeritlerin ve öğelerin ekrandaki yerleri.
/// The places of the lanes and the items on the screen.
type Seen = Vec<(Rectangle, Vec<Rectangle>)>;

/// Tutulan öğe.
/// The item that is held.
struct Held {
    from: Place,
    start: Point,
    now: Point,
    carried: bool,
    to: Option<Place>,
}

#[derive(Default)]
struct State {
    held: Option<Held>,
    seen: Seen,
}

/// Kimliği olan parçaların yerlerini toplayan iş.
/// The operation that gathers the places of the parts with an identity.
#[derive(Default)]
struct Gather(HashMap<Id, Rectangle>);

impl Operation for Gather {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn custom(&mut self, id: Option<&Id>, bounds: Rectangle, _state: &mut dyn Any) {
        if let Some(id) = id {
            self.0.insert(id.clone(), bounds);
        }
    }
}

impl<Message> Carry<'_, Message> {
    fn gather(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &iced::Renderer) -> Seen {
        let mut gather = Gather::default();
        let content = self.content.as_widget_mut();
        content.operate(tree, layout, renderer, &mut gather);
        let place = |id: &Id| gather.0.get(id).copied().unwrap_or_default();
        let lane = |lane: &Lane| {
            let items = lane.items.iter().map(|(id, _)| place(id)).collect();
            (place(&lane.id), items)
        };
        self.lanes.iter().map(lane).collect()
    }

    /// Bu noktada bırakılırsa öğenin gireceği yer; sırası, kendisi de yerindeyken sayılır.
    /// The place the item enters if it is dropped at this point, counted while it is still in its
    /// old place.
    fn target(&self, seen: &Seen, at: Point) -> Option<Place> {
        let across =
            |(own, _): &(Rectangle, Vec<Rectangle>)| (own.x..own.x + own.width).contains(&at.x);
        let lane = seen.iter().position(across)?;
        let above = |item: &&Rectangle| item.center_y() < at.y;
        let row = seen[lane].1.iter().filter(above).count();
        (row >= self.lanes[lane].first).then_some((lane, row))
    }
}

/// Öğe eski yerinden kalkınca yeni yerinin sırası.
/// The order of the new place once the item has left its old one.
fn settled(from: Place, to: Place) -> Place {
    let shift = from.0 == to.0 && from.1 < to.1;
    (to.0, to.1 - usize::from(shift))
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Carry<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    passes!(content: children size layout operate overlay);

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
        let state: &mut State = tree.state.downcast_mut();
        let carried = state.held.as_ref().is_some_and(|held| held.carried);
        let mut pass = |event: &Event, cursor, shell: &mut Shell<'_, Message>| {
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
        };
        if carried {
            let held = state.held.as_mut().expect("tutulan öğe");
            match event {
                Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                    let (from, to) = (held.from, held.to);
                    state.held = None;
                    // Basılı kalan düğme bırakılır; imleç üstünde sayılmadığı için işini yapmaz.
                    // The button still held is let go; as the cursor does not count as being above
                    // it, it does not do its work.
                    pass(event, mouse::Cursor::Unavailable, shell);
                    if let Some(to) = to.map(|to| settled(from, to)).filter(|to| *to != from) {
                        shell.publish((self.on_drop)(from, to));
                    }
                }
                Event::Keyboard(keyboard::Event::KeyPressed {
                    key: Key::Named(Named::Escape),
                    ..
                }) => {
                    state.held = None;
                    let up = mouse::Event::ButtonReleased(mouse::Button::Left);
                    pass(&Event::Mouse(up), mouse::Cursor::Unavailable, shell);
                }
                Event::Mouse(_) => {
                    if let Some(at) = cursor.position() {
                        let seen = self.gather(&mut tree.children[0], layout, renderer);
                        let state: &mut State = tree.state.downcast_mut();
                        let to = self.target(&seen, at);
                        state.seen = seen;
                        if let Some(held) = &mut state.held {
                            (held.now, held.to) = (at, to);
                        }
                    }
                }
                _ => return pass(event, mouse::Cursor::Unavailable, shell),
            }
            shell.capture_event();
            shell.request_redraw();
            return;
        }
        pass(event, cursor, shell);
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let Some(at) = cursor.position_over(*viewport) else {
                    return;
                };
                let seen = self.gather(&mut tree.children[0], layout, renderer);
                let from = seen.iter().enumerate().find_map(|(lane, (_, items))| {
                    let row = items.iter().position(|item| item.contains(at))?;
                    self.lanes[lane].items[row].1.then_some((lane, row))
                });
                let state: &mut State = tree.state.downcast_mut();
                state.seen = seen;
                state.held = from.map(|from| Held {
                    from,
                    start: at,
                    now: at,
                    carried: false,
                    to: None,
                });
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                state.held = None;
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                if let (Some(held), Some(at)) = (&mut state.held, cursor.position()) {
                    held.carried = at.distance(held.start) > FAR;
                    held.now = at;
                    if held.carried {
                        shell.request_redraw();
                    }
                }
            }
            _ => {}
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
        let state: &State = tree.state.downcast_ref();
        if state.held.as_ref().is_some_and(|held| held.carried) {
            return mouse::Interaction::Grabbing;
        }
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
        let state: &State = tree.state.downcast_ref();
        let held = state.held.as_ref().filter(|held| held.carried);
        let (content, inner) = (self.content.as_widget(), &tree.children[0]);
        let away = mouse::Cursor::Unavailable;
        let over = if held.is_some() { away } else { cursor };
        content.draw(inner, renderer, theme, style, layout, over, viewport);
        let Some(held) = held else {
            return;
        };
        let item = |(lane, row): Place| state.seen.get(lane)?.1.get(row).copied();
        let Some(own) = item(held.from) else {
            return;
        };
        let radius = size::CONTROL_RADIUS;
        renderer.with_layer(*viewport, |renderer| {
            let cover = renderer::Quad {
                bounds: own,
                border: iced::border::rounded(radius),
                ..renderer::Quad::default()
            };
            renderer.fill_quad(cover, self.cover);
            let target = held.to.filter(|to| settled(held.from, *to) != held.from);
            if let Some((lane, row)) = target {
                let (all, items) = &state.seen[lane];
                let edge = renderer::Quad {
                    bounds: *all,
                    border: Border {
                        color: self.accent,
                        width: 1.0,
                        radius: size::PANEL_RADIUS.into(),
                    },
                    ..renderer::Quad::default()
                };
                renderer.fill_quad(edge, Color::TRANSPARENT);
                // Çizgi iki öğenin tam ortasında durur.
                // The line is right in the middle of two items.
                let gap = size::GAP / 2.0;
                let bottom = |item: &Rectangle| item.y + item.height;
                let above = row.checked_sub(1).and_then(|row| items.get(row));
                let place = match (above, items.get(row)) {
                    (Some(above), Some(below)) => {
                        Some((*below, f32::midpoint(bottom(above), below.y)))
                    }
                    (None, Some(below)) => Some((*below, below.y - gap)),
                    (Some(above), None) => Some((*above, bottom(above) + gap)),
                    (None, None) => None,
                };
                if let Some((item, y)) = place {
                    let line = renderer::Quad {
                        bounds: Rectangle {
                            y: y - MARK / 2.0,
                            height: MARK,
                            ..item
                        },
                        border: iced::border::rounded(MARK / 2.0),
                        ..renderer::Quad::default()
                    };
                    renderer.fill_quad(line, self.accent);
                }
            }
        });
        // İçerik kaydırılıp yalnız öğenin bölgesi çizilir; öğe farenin altında görünür.
        // The content is shifted and only the area of the item is drawn, so the item is seen under
        // the mouse.
        let by = held.now - held.start;
        renderer.with_layer(*viewport, |renderer| {
            renderer.with_translation(Vector::new(by.x, by.y), |renderer| {
                let shadow = renderer::Quad {
                    bounds: own,
                    border: iced::border::rounded(radius),
                    shadow: Shadow {
                        color: Color::from_rgba(0.0, 0.0, 0.0, 0.25),
                        offset: Vector::new(0.0, 8.0),
                        blur_radius: 24.0,
                    },
                    ..renderer::Quad::default()
                };
                renderer.fill_quad(shadow, Color::TRANSPARENT);
                renderer.with_layer(own, |renderer| {
                    content.draw(inner, renderer, theme, style, layout, away, &own);
                });
            });
        });
    }
}

impl<'a, Message: 'a> From<Carry<'a, Message>> for Element<'a, Message> {
    fn from(own: Carry<'a, Message>) -> Self {
        Element::new(own)
    }
}
