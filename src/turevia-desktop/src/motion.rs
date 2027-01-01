//! Bekleme sırasındaki hareketler. Hareket azaltılmışsa hepsi durur.\
//! The movements while waiting. All of them stand still if motion is reduced.

use std::time::{Duration, Instant};

use iced::advanced::svg::{Renderer as _, Svg};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Renderer as _, Shell, Widget, layout, renderer};
use iced::widget::svg;
use iced::{Element, Event, Length, Rectangle, Size, Theme, mouse, window};
use turevia_theme::size;

use crate::wrap::passes;

/// İlerleme çizgisinin kalınlığı.\
/// The thickness of the progress line.
pub(crate) const LINE: f32 = 4.0;

/// Dönen simgenin bir turunun saniyesi.\
/// The seconds of one turn of the spinning icon.
const TURN: f32 = 1.0;

/// Kısa süren iş bu kadar geçmeden görünmez.\
/// Short work is not seen until this much has passed.
const LATE: Duration = Duration::from_millis(300);

/// Neyin hareket ettiği.\
/// What moves.
#[derive(Clone, Copy)]
pub(crate) enum Shape {
    /// Dönen simge.\
    /// The spinning icon.
    Spinner(iced::Color),
    /// Gidip gelen çizgi; çizginin ve yolunun rengi.\
    /// The line that goes back and forth; the colors of the line and of its way.
    Slide(iced::Color, iced::Color),
    /// Gelecek satırların yerini tutan çizgiler: sayısı, rengi ve sağdan sola mı olduğu.\
    /// The lines that keep the place of the rows to come: their number, color and whether they are
    /// right to left.
    Rows(u16, iced::Color, bool),
}

pub(crate) struct Motion {
    shape: Shape,
    still: bool,
}

impl Motion {
    pub(crate) const fn new(shape: Shape, still: bool) -> Self {
        Self { shape, still }
    }
}

struct Clock {
    start: Instant,
    seconds: f32,
}

/// Bir uçtan ötekine gidip gelen değer; uçlarda yavaşlar. `period` tek yönün saniyesidir.\
/// A value that goes from one end to the other and back; it slows down at the ends. `period` is the
/// seconds of one way.
fn swing(seconds: f32, period: f32) -> f32 {
    (1.0 - (seconds / period * std::f32::consts::PI).cos()) / 2.0
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Motion {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Clock>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Clock {
            start: Instant::now(),
            seconds: 0.0,
        })
    }

    fn size(&self) -> Size<Length> {
        match self.shape {
            Shape::Spinner(_) => Size::new(Length::Fixed(size::ICON), Length::Fixed(size::ICON)),
            Shape::Slide(..) => Size::new(Length::Fill, Length::Fixed(LINE)),
            Shape::Rows(count, ..) => {
                Size::new(Length::Fill, Length::Fixed(f32::from(count) * size::ROW))
            }
        }
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let own = Widget::<Message, Theme, iced::Renderer>::size(self);
        layout::atomic(limits, own.width, own.height)
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        if let Event::Window(window::Event::RedrawRequested(now)) = event
            && !self.still
            && layout.bounds().intersects(viewport)
        {
            let clock: &mut Clock = tree.state.downcast_mut();
            clock.seconds = now.duration_since(clock.start).as_secs_f32();
            shell.request_redraw();
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        const ARC: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2.5" stroke-linecap="round"><path d="M12 3a9 9 0 1 1-9 9"/></svg>"#;
        let seconds = tree.state.downcast_ref::<Clock>().seconds;
        let all = layout.bounds();
        let mut bar = |bounds: Rectangle, color: iced::Color| {
            let bar = renderer::Quad {
                bounds,
                border: iced::border::rounded(bounds.height / 2.0),
                ..renderer::Quad::default()
            };
            renderer.fill_quad(bar, color);
        };
        match self.shape {
            Shape::Spinner(color) => {
                let drawing = Svg::new(svg::Handle::from_memory(ARC))
                    .color(color)
                    .rotation(iced::Radians(seconds / TURN % 1.0 * std::f32::consts::TAU));
                renderer.draw_svg(drawing, all, *viewport);
            }
            Shape::Slide(color, way) => {
                bar(all, way);
                let width = all.width * 0.4;
                let x = all.x + (all.width - width) * swing(seconds, 1.5);
                bar(Rectangle { x, width, ..all }, color);
            }
            Shape::Rows(count, color, rtl) => {
                let color = color.scale_alpha(1.0 - 0.6 * swing(seconds, 1.0));
                for row in 0..count {
                    let width = all.width * if row % 2 == 0 { 0.45 } else { 0.7 };
                    let height = 12.0;
                    let middle = (f32::from(row) + 0.5) * size::ROW;
                    let x = if rtl { all.width - width } else { 0.0 };
                    let line = Rectangle {
                        x: all.x + x,
                        y: all.y + middle - height / 2.0,
                        width,
                        height,
                    };
                    bar(line, color);
                }
            }
        }
    }
}

/// İçeriğini 0,3 saniye geçmeden göstermez ve ekran okuyucuya söylemez; yeri baştan durur.\
/// Does not show its content or tell it to the screen reader before 0.3 seconds have passed; its
/// place is kept from the start.
pub(crate) struct Late<'a, Message>(pub Element<'a, Message>);

struct Shown {
    start: Instant,
    now: Instant,
}

impl Shown {
    fn seen(&self) -> bool {
        self.now >= self.start + LATE
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Late<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Shown>()
    }

    fn state(&self) -> tree::State {
        let now = Instant::now();
        tree::State::new(Shown { start: now, now })
    }

    passes!(0: children size layout mouse);

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        if tree.state.downcast_ref::<Shown>().seen() {
            let content = self.0.as_widget_mut();
            content.operate(&mut tree.children[0], layout, renderer, operation);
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
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            let shown: &mut Shown = tree.state.downcast_mut();
            shown.now = *now;
            if !shown.seen() {
                shell.request_redraw_at(shown.start + LATE);
                return;
            }
        }
        self.0.as_widget_mut().update(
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
        if tree.state.downcast_ref::<Shown>().seen() {
            let (content, tree) = (self.0.as_widget(), &tree.children[0]);
            content.draw(tree, renderer, theme, style, layout, cursor, viewport);
        }
    }
}
