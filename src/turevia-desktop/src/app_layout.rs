//! Çerçevenin bölgelerinin yerleri ve panellerin açılıp kapanırkenki hareketi.\
//! The places of the regions of the frame, and the movement of the panes while they open and close.

use std::time::Instant;

use iced::advanced::widget::operation::Focusable;
use iced::advanced::widget::{Id, Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Renderer as _, Shell, Widget, layout, overlay, renderer};
use iced::keyboard::{self, Key, key::Named};
use iced::{
    Color, Element, Event, Length, Point, Rectangle, Size, Theme, Vector, mouse, touch, window,
};
use turevia_shell::{FrameLayout, PaneLook, Panel, Region, Room};

use crate::bar::Workspace;
use crate::edge::{Grab, Place, Side};

/// Üst çubuğun yüksekliği.\
/// The height of the top bar.
pub(crate) const BAR: f32 = 64.0;

/// Kenarın arkasındaki sayfa bu paydan daha küçük kalmaz.\
/// The page behind the edge does not get smaller than this share.
const MOST: f32 = 0.5;

/// Hareketin hızı: kalan yolun üçte ikisi bu kadar saniyede alınır.\
/// The speed of the movement: two thirds of the way left is covered in this many seconds.
const PACE: f32 = 0.055;

/// Bölümlerin sırası; Tab ve ekran okuyucu da bu sırayı izler.\
/// The order of the parts; Tab and the screen reader follow this order too.
const SKIP: usize = 0;
const TOP: usize = 1;
const NAV: usize = 2;
const NAV_EDGE: usize = 3;
const PAGE: usize = 4;
const BOTTOM_EDGE: usize = 5;
const BOTTOM: usize = 6;
const DETAILS_EDGE: usize = 7;
const DETAILS: usize = 8;
const STATUS: usize = 9;
const COUNT: usize = 10;

/// Panelin `Region::PANES` içindeki sırasıyla kendisi, kenarı ve yönü.\
/// The pane itself, its edge and its side, by its order in `Region::PANES`.
const PANES: [(usize, usize, Side); 3] = [
    (NAV, NAV_EDGE, Side::Start),
    (DETAILS, DETAILS_EDGE, Side::End),
    (BOTTOM, BOTTOM_EDGE, Side::Below),
];

pub(crate) struct Areas<'a, Message> {
    /// Menüyü atlayan düğme, üst çubuk, gezinme paneli ve kenarı, sayfa, alt panelin kenarı ve
    /// kendisi, ayrıntı panelinin kenarı ve kendisi, durum çubuğu.\
    /// The button that skips the menu, the top bar, the navigation pane and its edge, the page, the
    /// edge of the bottom pane and the pane, the edge of the details pane and the pane, the status
    /// bar.
    pub parts: [Element<'a, Message>; COUNT],
    pub frame: FrameLayout,
    /// Üst çubuk çalışma alanının yerini buradan öğrenir.\
    /// The top bar learns the place of the workspace from here.
    pub workspace: Workspace,
    /// Bölgelerin arasında ve çevresinde kalan boşluk; kenar da burada tutulur.\
    /// The space between and around the regions; the edge is held here too.
    pub gap: f32,
    /// Hareket azaltılmış mı?\
    /// Is motion reduced?
    pub still: bool,
    /// Menüyü atlayan düğme görünüyor mu?\
    /// Is the button that skips the menu seen?
    pub skipping: bool,
    pub rtl: bool,
    pub mark: Color,
    pub on_room: fn(Room) -> Message,
    pub on_panel: fn(Region, Panel) -> Message,
    /// İçinde odak varken gizlenen bölge.\
    /// The region that was hidden while the focus was in it.
    pub on_lost: fn(Region) -> Message,
    /// Bulunulan yer değiştiyse çizimden sonra gönderilen ileti.\
    /// The message sent after drawing if the current place has changed.
    pub moved: Option<Message>,
    /// Sayfanın üstündeki paneli kapatan ileti.\
    /// The message that closes the pane over the page.
    pub on_close: Message,
}

#[derive(Default)]
struct State {
    grabs: [Grab; 3],
    /// Panellerin o anda kapladığı ve varacağı boyut.\
    /// The size the panes take at the moment and the size they will reach.
    now: [f32; 3],
    ends: [f32; 3],
    /// Gizlenen panel, kayarken son boyutunda durur.\
    /// A pane that is being hidden keeps its last size while it slides.
    last: [f32; 3],
    /// Üstte açılan panelin ne kadarı geldi; birde tamdır.\
    /// How much of the pane opening over the page has come; it is whole at one.
    came: f32,
    begun: bool,
    /// Son hareketin anı.\
    /// The moment of the last movement.
    moved: Option<Instant>,
    /// Paneller son çizimde kullanılıyor muydu?\
    /// Were the panes in use in the last drawing?
    used: [bool; 3],
}

impl State {
    fn is_moving(&self, covers: bool) -> bool {
        self.now != self.ends || covers && self.came < 1.0
    }

    /// Panelleri varacakları yere bir çizim kadar yaklaştırır.\
    /// Brings the panes closer to where they will be, by one drawing.
    fn step(&mut self, at: Instant) {
        let passed = self.moved.replace(at).map_or(0.016, |before| {
            at.saturating_duration_since(before).as_secs_f32().min(0.05)
        });
        let left = (-passed / PACE).exp();
        for (now, end) in self.now.iter_mut().zip(self.ends) {
            let gap = (*now - end) * left;
            *now = if gap.abs() < 0.5 { end } else { end + gap };
        }
        let gap = (1.0 - self.came) * left;
        self.came = if gap < 0.01 { 1.0 } else { 1.0 - gap };
    }

    fn finish(&mut self) {
        (self.now, self.came, self.moved) = (self.ends, 1.0, None);
    }
}

impl<Message> Areas<'_, Message> {
    /// Bölüm bu hâlde kullanılır mı? Panel sayfanın üstündeyken yalnız o ve üst çubuk kullanılır.\
    /// Is the part used in this state? While a pane is over the page only it and the top bar are.
    fn is_used(&self, part: usize) -> bool {
        let over = self.frame.over();
        for (region, (pane, edge, _)) in Region::PANES.into_iter().zip(PANES) {
            if part == pane {
                return self.is_seen(region) && over.is_none_or(|over| over == region);
            }
            if part == edge {
                return over.is_none() && self.frame.is_held(region);
            }
        }
        matches!(part, SKIP | TOP) || over.is_none()
    }

    fn is_seen(&self, region: Region) -> bool {
        self.frame.look(region) != PaneLook::Hidden
    }

    /// Panellerin çalışma alanının yanında kaplayacağı boyutlar.\
    /// The sizes the panes will take beside the workspace.
    #[expect(
        clippy::cast_precision_loss,
        reason = "panelin boyutu f32'ye kayıpsız sığar"
    )]
    fn ends(&self, room: Size) -> [f32; 3] {
        let beside = |region| self.frame.beside(region) as f32;
        let [nav, details, bottom] = Region::PANES.map(beside);
        [
            nav,
            details.min((room.width - nav) * MOST),
            bottom.min(room.height * MOST),
        ]
    }

    fn place(&self, at: usize, state: &State, layout: Layout<'_>) -> Place {
        let (_, edge, side) = PANES[at];
        let area = self.inner(layout);
        let edge = layout.children().nth(edge).filter(|_| self.is_used(edge));
        Place {
            side,
            area,
            edge: edge.map(|edge| edge.bounds()),
            own: state.now[at],
            rtl: self.rtl,
        }
    }

    /// Üst çubukla durum çubuğunun arasında, boşlukların içinde kalan alan.\
    /// The area between the top bar and the status bar, inside the spaces.
    fn inner(&self, layout: Layout<'_>) -> Rectangle {
        let (all, status) = (layout.bounds(), layout.children().nth(STATUS));
        let end = status.map_or(all.y + all.height, |status| status.bounds().y);
        let top = all.y + BAR + self.gap;
        Rectangle {
            x: all.x + self.gap,
            y: top,
            width: (all.width - self.gap * 2.0).max(0.0),
            height: (end - self.gap - top).max(0.0),
        }
    }

    fn mirrored(&self, window: f32, place: Rectangle) -> Rectangle {
        if self.rtl {
            Rectangle {
                x: window - place.x - place.width,
                ..place
            }
        } else {
            place
        }
    }
}

impl<Message: Clone> Widget<Message, Theme, iced::Renderer> for Areas<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        self.parts.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.parts);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fill)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let window = limits.max();
        let own = self.gap;
        let mut nodes = vec![layout::Node::default(); COUNT];
        let mut lay = |part: usize, least: Size, most: Size| {
            let limits = layout::Limits::new(least, most);
            let content = self.parts[part].as_widget_mut();
            content.layout(&mut tree.children[part], renderer, &limits)
        };
        let skip = lay(SKIP, Size::ZERO, window);
        let status = lay(STATUS, Size::new(window.width, 0.0), window);
        let foot = window.height - status.size().height;
        nodes[STATUS] = status.move_to(Point::new(0.0, foot));
        let (left, right) = (own, (window.width - own).max(own));
        let top = BAR + own;
        let end = (foot - own).max(top);

        let ends = self.ends(Size::new(right - left, end - top));
        let state: &mut State = tree.state.downcast_mut();
        state.ends = ends;
        for ((last, end), region) in state.last.iter_mut().zip(ends).zip(Region::PANES) {
            #[expect(
                clippy::cast_precision_loss,
                reason = "panelin boyutu f32'ye kayıpsız sığar"
            )]
            let first = self.frame.panel(region).map_or(0.0, |p| p.size() as f32);
            if end > 0.0 || *last == 0.0 {
                *last = if end > 0.0 { end } else { first };
            }
        }
        if self.still || !std::mem::replace(&mut state.begun, true) {
            state.finish();
        }
        // Tutulan kenar fareyi gecikmeden izler; şeride inerken ve şeritten çıkarken kayar.
        // A held edge follows the mouse without delay; it slides while going down to the strip and
        // coming out of it.
        for ((grab, now), end) in state.grabs.iter().zip(&mut state.now).zip(ends) {
            if grab.is_held() && (*now - end).abs() < 48.0 {
                *now = end;
            }
        }
        let [nav, details, bottom] = state.now;
        // İncelen panel kapladığı yerle birlikte küçülür; açılan ve gizlenen panel ise son
        // boyutunda durur.
        // A pane that gets thinner shrinks with the room it takes; one that opens or hides keeps
        // its last size.
        let sizes: [f32; 3] = std::array::from_fn(|at| {
            let shrinks = ends[at] > 0.0 && state.now[at] > ends[at];
            if shrinks {
                state.now[at]
            } else {
                state.last[at]
            }
        });
        let [wide, last, tall] = sizes;
        let came = state.came;

        let gap = |size: f32| own.min(size);
        let page_left = left + nav + gap(nav);
        let page_width = (right - details - gap(details) - page_left).max(0.0);
        let page_height = (end - top - bottom - gap(bottom)).max(0.0);
        let height = end - top;
        // Panel, kaplayacağı boyutta kurulur ve çalışma alanına bakan kenarından açılır; içindeki
        // yazı hareket boyunca yeniden dizilmez.
        // The pane is laid out in the size it will take and opens from its edge that faces the
        // workspace; the text in it is not laid out again during the movement.
        let whole = Size::new(page_width, page_height);
        let mut places = [Rectangle::default(); COUNT];
        places[NAV] = Rectangle::new(Point::new(left + nav - wide, top), Size::new(wide, height));
        places[NAV_EDGE] = Rectangle::new(Point::new(left + nav, top), Size::new(gap(nav), height));
        places[PAGE] = Rectangle::new(Point::new(page_left, top), whole);
        places[BOTTOM_EDGE] = Rectangle::new(
            Point::new(page_left, end - bottom - gap(bottom)),
            Size::new(page_width, gap(bottom)),
        );
        places[BOTTOM] = Rectangle::new(
            Point::new(page_left, end - bottom),
            Size::new(page_width, tall),
        );
        places[DETAILS_EDGE] = Rectangle::new(
            Point::new(right - details - gap(details), top),
            Size::new(gap(details), height),
        );
        places[DETAILS] = Rectangle::new(Point::new(right - details, top), Size::new(last, height));
        if let Some(region) = self.frame.over() {
            #[expect(
                clippy::cast_precision_loss,
                reason = "panelin boyutu f32'ye kayıpsız sığar"
            )]
            let size = self.frame.panel(region).map_or(0.0, |p| p.size() as f32);
            let width = size.max(280.0).min(window.width * 0.85);
            let out = (width + own) * (1.0 - came);
            let (part, x) = if region == Region::Navigation {
                (NAV, left - out)
            } else {
                (DETAILS, right - width + out)
            };
            let size = Size::new(width, (window.height - own - top).max(0.0));
            places[part] = Rectangle::new(Point::new(x, top), size);
        }
        self.workspace.set([page_left, page_left + page_width]);
        let bar = Size::new(window.width, BAR);
        let bar = layout::Limits::new(bar, bar);
        let top_bar = self.parts[TOP].as_widget_mut();
        nodes[TOP] = top_bar.layout(&mut tree.children[TOP], renderer, &bar);
        let around = Rectangle::new(Point::new(own, own), skip.size());
        nodes[SKIP] = skip.move_to(self.mirrored(window.width, around).position());
        for part in NAV..STATUS {
            let place = self.mirrored(window.width, places[part]);
            let limits = layout::Limits::new(place.size(), place.size());
            let content = self.parts[part].as_widget_mut();
            let node = content.layout(&mut tree.children[part], renderer, &limits);
            nodes[part] = node.move_to(place.position());
        }
        layout::Node::with_children(window, nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let used: Vec<bool> = (0..COUNT).map(|part| self.is_used(part)).collect();
        operation.traverse(&mut |operation| {
            let parts = self.parts.iter_mut().zip(&mut tree.children);
            let parts = parts.zip(layout.children()).zip(&used);
            for (((part, tree), layout), used) in parts {
                if *used {
                    let part = part.as_widget_mut();
                    part.operate(tree, layout, renderer, operation);
                }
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
        let used: Vec<bool> = (0..COUNT).map(|part| self.is_used(part)).collect();
        let parts = self.parts.iter_mut().zip(&mut tree.children);
        for (at, ((part, tree), layout)) in parts.zip(layout.children()).enumerate() {
            // Üstü örtülen sayfa yalnız pencerenin olaylarını alır; hareketleri sürer.
            // A covered page only gets the events of the window; its movements go on.
            let cursor = match (used[at], event) {
                // Görünmeyen düğmeye basılamaz; klavye odağını yine alır.
                // A button that is not seen cannot be pressed; it still takes the keyboard focus.
                (true, _) if at == SKIP && !self.skipping => mouse::Cursor::Unavailable,
                (true, _) => cursor,
                (false, Event::Window(_)) if matches!(at, PAGE | BOTTOM | STATUS) => {
                    mouse::Cursor::Unavailable
                }
                _ => continue,
            };
            part.as_widget_mut().update(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }

        let covers = self.frame.over();
        for (at, region) in Region::PANES.into_iter().enumerate() {
            let place = self.place(at, tree.state.downcast_ref(), layout);
            let Some(panel) = self.frame.panel(region) else {
                continue;
            };
            let state: &mut State = tree.state.downcast_mut();
            let changed = state.grabs[at].update(event, cursor, &place, panel, shell);
            if let Some(panel) = changed {
                shell.publish((self.on_panel)(region, panel));
            }
        }

        match event {
            Event::Window(window::Event::RedrawRequested(now)) => {
                let room = Room::of(layout.bounds().width);
                if room != self.frame.room() {
                    shell.publish((self.on_room)(room));
                }
                if let Some(moved) = self.moved.clone() {
                    shell.publish(moved);
                }
                let state: &mut State = tree.state.downcast_mut();
                if state.is_moving(covers.is_some()) {
                    state.step(*now);
                    shell.invalidate_layout();
                    shell.request_redraw();
                } else {
                    state.moved = None;
                }
                if covers.is_none() {
                    state.came = 0.0;
                }
                let before = state.used;
                state.used = PANES.map(|(pane, ..)| used[pane]);
                // Gizlenen panelde kalan odak üst çubuktaki düğmesine döner.
                // A focus left in a hidden pane goes back to its button in the title bar.
                for (at, region) in Region::PANES.into_iter().enumerate() {
                    let (pane, ..) = PANES[at];
                    if before[at] && !used[pane] {
                        let mut leave = Leave::default();
                        let own = layout.children().nth(pane).expect("panel");
                        let content = self.parts[pane].as_widget_mut();
                        content.operate(&mut tree.children[pane], own, renderer, &mut leave);
                        if leave.had {
                            shell.publish((self.on_lost)(region));
                        }
                    }
                }
            }
            _ if covers.is_none() || shell.is_event_captured() => {}
            Event::Mouse(mouse::Event::ButtonPressed(_))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                let pane = if covers == Some(Region::Details) {
                    DETAILS
                } else {
                    NAV
                };
                let pane = layout.children().nth(pane).expect("panel").bounds();
                let below = Rectangle {
                    y: BAR,
                    height: (layout.bounds().height - BAR).max(0.0),
                    ..layout.bounds()
                };
                if cursor.is_over(below) && !cursor.is_over(pane) {
                    shell.publish(self.on_close.clone());
                    shell.capture_event();
                }
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(Named::Escape),
                ..
            }) => {
                shell.publish(self.on_close.clone());
                shell.capture_event();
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
        for (at, grab) in state.grabs.iter().enumerate() {
            let place = self.place(at, state, layout);
            if grab.is_held() || place.edge.is_some_and(|edge| cursor.is_over(edge)) {
                return place.side.cursor();
            }
        }
        let parts = self.parts.iter().zip(&tree.children);
        let parts = parts.zip(layout.children()).enumerate();
        parts
            .filter(|(at, _)| self.is_used(*at) && (*at != SKIP || self.skipping))
            .map(|(_, ((part, tree), layout))| {
                let part = part.as_widget();
                part.mouse_interaction(tree, layout, cursor, viewport, renderer)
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
        let state: &State = tree.state.downcast_ref();
        let over = self.frame.over();
        let part = |renderer: &mut iced::Renderer, at: usize, cursor: mouse::Cursor| {
            let own = layout.children().nth(at).expect("bölüm");
            let content = self.parts[at].as_widget();
            let tree = &tree.children[at];
            content.draw(tree, renderer, theme, style, own, cursor, viewport);
        };
        let behind = if over.is_some() {
            mouse::Cursor::Unavailable
        } else {
            cursor
        };
        for at in [PAGE, STATUS] {
            part(renderer, at, behind);
        }
        let window = layout.bounds();
        let area = self.inner(layout);
        for (at, region) in Region::PANES.into_iter().enumerate() {
            let (pane, _, side) = PANES[at];
            let now = state.now[at];
            if over == Some(region) || now <= 0.0 || self.frame.panel(region).is_none() {
                continue;
            }
            // Kayan panel yalnız açılmış bölümü kadar görünür; duran panelin gölgesi kesilmez.
            // A sliding pane is seen only as far as it has opened; the shadow of a pane at rest is
            // not cut.
            let seen = if now == state.ends[at] {
                *viewport
            } else {
                match side {
                    Side::Below => Rectangle {
                        y: area.y + area.height - now,
                        height: now,
                        ..area
                    },
                    Side::Start | Side::End => {
                        let start = (side == Side::Start) != self.rtl;
                        let x = if start {
                            area.x
                        } else {
                            area.x + area.width - now
                        };
                        Rectangle {
                            x,
                            width: now,
                            ..area
                        }
                    }
                }
            };
            renderer.with_layer(seen, |renderer| part(renderer, pane, behind));
        }
        for (at, grab) in state.grabs.iter().enumerate() {
            grab.draw(renderer, cursor, &self.place(at, state, layout), self.mark);
        }
        if let Some(region) = over {
            renderer.with_layer(*viewport, |renderer| {
                let shade = renderer::Quad {
                    bounds: window,
                    ..renderer::Quad::default()
                };
                let cover = Color::from_rgba(0.0, 0.0, 0.0, 0.45 * state.came);
                renderer.fill_quad(shade, cover);
            });
            let pane = if region == Region::Details {
                DETAILS
            } else {
                NAV
            };
            renderer.with_layer(*viewport, |renderer| part(renderer, pane, cursor));
        }
        // Çubuğun gölgesi sayfanın üstüne düşer.
        // The shadow of the bar falls on the page.
        for at in [TOP, SKIP] {
            if at != SKIP || self.skipping {
                renderer.with_layer(*viewport, |renderer| part(renderer, at, cursor));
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
        let used: Vec<bool> = (0..COUNT).map(|part| self.is_used(part)).collect();
        let parts = self.parts.iter_mut().zip(&mut tree.children);
        let open = parts.zip(layout.children()).zip(used);
        let open = open.filter_map(|(((part, tree), layout), used)| {
            let part = part.as_widget_mut();
            used.then(|| part.overlay(tree, layout, renderer, viewport, translation))?
        });
        let open: Vec<_> = open.collect();
        (!open.is_empty()).then(|| overlay::Group::with_children(open).overlay())
    }
}

/// Odağı bıraktıran ve orada odak olup olmadığını öğrenen iş.\
/// The operation that lets go of the focus and finds out whether there was any.
#[derive(Default)]
struct Leave {
    had: bool,
}

impl Operation for Leave {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        if state.is_focused() {
            self.had = true;
            state.unfocus();
        }
    }
}
