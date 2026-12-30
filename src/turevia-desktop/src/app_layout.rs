//! Çerçevenin bölümlerinin yerleri: üst çubuk, menü, sayfa ve durum çubuğu.
//! The places of the parts of the frame: the top bar, the menu, the page and the status bar.

use iced::advanced::widget::{Operation, Tree};
use iced::advanced::{Clipboard, Layout, Renderer as _, Shell, Widget, layout, overlay, renderer};
use iced::keyboard::{self, Key, key::Named};
use iced::{
    Color, Element, Event, Length, Point, Rectangle, Size, Theme, Vector, mouse, touch, window,
};
use turevia_theme::size;

/// Üst çubuğun yüksekliği.
/// The height of the top bar.
pub(crate) const BAR: f32 = 64.0;

/// Menünün geniş ve ince eni.
/// The wide and the slim width of the menu.
pub(crate) const NAV: [f32; 2] = [272.0, 72.0];

/// Pencere bundan darsa menü sayfanın üstünde açılır.
/// If the window is narrower than this, the menu opens over the page.
const NARROW: f32 = 896.0;

/// Bölümlerin sırası; Tab da bu sırayı izler.
/// The order of the parts; Tab follows this order too.
const SKIP: usize = 0;
const TOP: usize = 1;
const SIDE: usize = 2;
const PAGE: usize = 3;
const STATUS: usize = 4;

pub(crate) struct Areas<'a, Message> {
    /// Menüyü atlayan düğme, üst çubuk, menü, sayfa ve durum çubuğu.
    /// The button that skips the menu, the top bar, the menu, the page and the status bar.
    pub parts: [Element<'a, Message>; 5],
    /// Menünün geniş pencerede eni; gizliyse sıfırdır.
    /// The width of the menu in a wide window; zero if it is hidden.
    pub nav: f32,
    /// Dar pencerede menü sayfanın üstünde açık mı?
    /// Is the menu open over the page in a narrow window?
    pub drawer: bool,
    /// Son bildirilen darlık.
    /// The narrowness told last.
    pub narrow: bool,
    /// Menüyü atlayan düğme görünüyor mu?
    /// Is the button that skips the menu seen?
    pub skipping: bool,
    pub rtl: bool,
    pub on_narrow: fn(bool) -> Message,
    /// Bulunulan yer değiştiyse çizimden sonra gönderilen ileti.
    /// The message sent after drawing if the current place has changed.
    pub moved: Option<Message>,
    /// Sayfanın üstündeki menüyü kapatan ileti.
    /// The message that closes the menu over the page.
    pub on_close: Message,
}

fn is_narrow(bounds: Size) -> bool {
    bounds.width < NARROW
}

impl<Message> Areas<'_, Message> {
    /// Menü sayfanın üstünde mi duruyor?
    /// Does the menu stand over the page?
    fn covers(&self, bounds: Size) -> bool {
        is_narrow(bounds) && self.drawer
    }

    /// Bölüm bu pencerede kullanılır mı?
    /// Is the part used in this window?
    fn is_used(&self, part: usize, bounds: Size) -> bool {
        match part {
            SIDE => self.drawer || !is_narrow(bounds) && self.nav > 0.0,
            PAGE | STATUS => !self.covers(bounds),
            _ => true,
        }
    }
}

impl<Message: Clone> Widget<Message, Theme, iced::Renderer> for Areas<'_, Message> {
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
        let (narrow, rtl) = (is_narrow(window), self.rtl);
        let nav = match (narrow, self.drawer) {
            (true, true) => (window.width * 0.85).min(320.0),
            (true, false) => 0.0,
            (false, _) => self.nav,
        };
        let mut lay = |part: usize, least: Size, most: Size| {
            let limits = layout::Limits::new(least, most);
            let content = self.parts[part].as_widget_mut();
            content.layout(&mut tree.children[part], renderer, &limits)
        };
        let skip = lay(SKIP, Size::ZERO, window);
        let bar = Size::new(window.width, BAR);
        let top = lay(TOP, bar, bar);
        let status = lay(STATUS, Size::new(window.width, 0.0), window);
        let bottom = window.height - status.size().height;
        let tall = if narrow { window.height } else { bottom };
        let side = Size::new(nav, (tall - BAR).max(0.0));
        let menu = lay(SIDE, side, side);
        let beside = if narrow { 0.0 } else { nav };
        let rest = Size::new(window.width - beside, (bottom - BAR).max(0.0));
        let page = lay(PAGE, rest, rest);
        // Verilen baştan sayılan uzaklığın soldan yeri.
        // The place from the left of a distance counted from the start.
        let from = |start: f32, width: f32| {
            if rtl {
                window.width - start - width
            } else {
                start
            }
        };
        let gap = size::GAP;
        let skip_place = Point::new(from(gap, skip.size().width), gap);
        let children = vec![
            skip.move_to(skip_place),
            top,
            menu.move_to(Point::new(from(0.0, nav), BAR)),
            page.move_to(Point::new(from(beside, rest.width), BAR)),
            status.move_to(Point::new(0.0, bottom)),
        ];
        layout::Node::with_children(window, children)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let bounds = layout.bounds().size();
        let used: Vec<bool> = (0..5).map(|part| self.is_used(part, bounds)).collect();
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
        let bounds = layout.bounds().size();
        let covers = self.covers(bounds);
        let used: Vec<bool> = (0..5).map(|part| self.is_used(part, bounds)).collect();
        let parts = self.parts.iter_mut().zip(&mut tree.children);
        for (at, ((part, tree), layout)) in parts.zip(layout.children()).enumerate() {
            // Üstü örtülen sayfa yalnız pencerenin olaylarını alır; hareketleri sürer.
            // A covered page only gets the events of the window; its movements go on.
            let cursor = match (used[at], event) {
                // Görünmeyen düğmeye basılamaz; klavye odağını yine alır.
                // A button that is not seen cannot be pressed; it still takes the keyboard focus.
                (true, _) if at == SKIP && !self.skipping => mouse::Cursor::Unavailable,
                (true, _) => cursor,
                (false, Event::Window(_)) if at != SIDE => mouse::Cursor::Unavailable,
                _ => continue,
            };
            part.as_widget_mut().update(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
        match event {
            Event::Window(window::Event::RedrawRequested(_)) => {
                let narrow = is_narrow(bounds);
                if narrow != self.narrow {
                    shell.publish((self.on_narrow)(narrow));
                }
                if let Some(moved) = self.moved.clone() {
                    shell.publish(moved);
                }
            }
            _ if !covers || shell.is_event_captured() => {}
            Event::Mouse(mouse::Event::ButtonPressed(_))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                let menu = layout.children().nth(SIDE).expect("menü").bounds();
                let below = Rectangle {
                    y: menu.y,
                    height: menu.height,
                    ..layout.bounds()
                };
                if cursor.is_over(below) && !cursor.is_over(menu) {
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
        let bounds = layout.bounds().size();
        let parts = self.parts.iter().zip(&tree.children);
        let parts = parts.zip(layout.children()).enumerate();
        parts
            .filter(|(at, _)| self.is_used(*at, bounds) && (*at != SKIP || self.skipping))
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
        let bounds = layout.bounds().size();
        let covers = self.covers(bounds);
        let part = |renderer: &mut iced::Renderer, at: usize, cursor: mouse::Cursor| {
            let own = layout.children().nth(at).expect("bölüm");
            let content = self.parts[at].as_widget();
            let tree = &tree.children[at];
            content.draw(tree, renderer, theme, style, own, cursor, viewport);
        };
        let behind = if covers {
            mouse::Cursor::Unavailable
        } else {
            cursor
        };
        for at in [PAGE, STATUS] {
            part(renderer, at, behind);
        }
        if covers {
            renderer.with_layer(*viewport, |renderer| {
                let shade = renderer::Quad {
                    bounds: layout.bounds(),
                    ..renderer::Quad::default()
                };
                renderer.fill_quad(shade, Color::from_rgba(0.0, 0.0, 0.0, 0.45));
            });
        }
        // Çubuğun ve menünün gölgesi sayfanın üstüne düşer.
        // The shadow of the bar and of the menu falls on the page.
        for at in [SIDE, TOP, SKIP] {
            if self.is_used(at, bounds) && (at != SKIP || self.skipping) {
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
        let bounds = layout.bounds().size();
        let used: Vec<bool> = (0..5).map(|part| self.is_used(part, bounds)).collect();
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
