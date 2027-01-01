//! Sürgü ve fareyle sürüklenen alan.\
//! The slider and the area dragged with the mouse.

use accesskit::Role;
use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Layout, Renderer as _, Shell, Widget, layout, renderer};
use iced::keyboard::key::Named;
use iced::widget::container;
use iced::{Border, Element, Event, Length, Rectangle, Size, Theme, mouse, touch};
use turevia_form::{Key, Slider};
use turevia_theme::size;

use crate::frame::Naming;
use crate::part::Part;
use crate::ui::{Ui, paint};

/// Sürgünün düğmesi ve çizgisi.\
/// The knob and the line of the slider.
const KNOB: f32 = 18.0;
const LINE: f32 = 4.0;

type OnMove<'a, Message> = Box<dyn Fn(f32, f32) -> Message + 'a>;
type Paint<'a> = Box<dyn Fn(&mut iced::Renderer, Rectangle) + 'a>;

/// Basılan veya sürüklenen yeri, soldan ve yukarıdan 0 ile 1 arasında bildiren alan. Fare alanın
/// dışına çıksa da bırakılana kadar izlenir.\
/// An area that tells the place pressed or dragged to, between 0 and 1 from the left and the top.
/// The mouse is followed until it is let go, even outside the area.
pub(crate) struct Track<'a, Message> {
    height: f32,
    /// İki uçta, düğmenin yarısı kadar boşluk.\
    /// Half a knob of space at both ends.
    edge: f32,
    on_move: Option<OnMove<'a, Message>>,
    paint: Paint<'a>,
}

impl<'a, Message> Track<'a, Message> {
    pub(crate) fn new(
        height: f32,
        edge: f32,
        paint: impl Fn(&mut iced::Renderer, Rectangle) + 'a,
    ) -> Self {
        Self {
            height,
            edge,
            on_move: None,
            paint: Box::new(paint),
        }
    }

    pub(crate) fn on_move(mut self, on_move: impl Fn(f32, f32) -> Message + 'a) -> Self {
        self.on_move = Some(Box::new(on_move));
        self
    }
}

#[derive(Default)]
struct Held(bool);

impl<Message> Widget<Message, Theme, iced::Renderer> for Track<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Held>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Held::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(self.height))
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        layout::atomic(limits, Length::Fill, self.height)
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        _viewport: &Rectangle,
    ) {
        let Some(on_move) = &self.on_move else {
            return;
        };
        let Held(held) = tree.state.downcast_mut();
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. })
                if cursor.is_over(layout.bounds()) =>
            {
                *held = true;
            }
            Event::Mouse(mouse::Event::CursorMoved { .. })
            | Event::Touch(touch::Event::FingerMoved { .. })
                if *held => {}
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. } | touch::Event::FingerLost { .. }) => {
                *held = false;
                return;
            }
            _ => return,
        }
        if let Some(at) = cursor.position() {
            let bounds = layout.bounds();
            let across = (at.x - bounds.x - self.edge) / (bounds.width - self.edge * 2.0);
            let down = (at.y - bounds.y) / bounds.height;
            shell.publish(on_move(across.clamp(0.0, 1.0), down.clamp(0.0, 1.0)));
            shell.capture_event();
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let Held(held) = tree.state.downcast_ref();
        if self.on_move.is_some() && (*held || cursor.is_over(layout.bounds())) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        (self.paint)(renderer, layout.bounds());
    }
}

impl<'a, Message: 'a> From<Track<'a, Message>> for Element<'a, Message> {
    fn from(own: Track<'a, Message>) -> Self {
        Element::new(own)
    }
}

/// Sürgü; değeri yanında yazar.\
/// Slider; its value is written next to it.
pub struct Range<'a, Message> {
    ui: Ui,
    naming: Naming,
    slider: Slider,
    value: i64,
    unit: Option<String>,
    on_change: Box<dyn Fn(i64) -> Message + 'a>,
}

impl<'a, Message: Clone + 'a> Range<'a, Message> {
    /// Uçları ve değeriyle bir sürgü.\
    /// A slider with its ends and its value.
    pub fn new(
        ui: &Ui,
        naming: &Naming,
        slider: Slider,
        value: i64,
        on_change: impl Fn(i64) -> Message + 'a,
    ) -> Self {
        Self {
            ui: *ui,
            naming: naming.clone(),
            slider,
            value,
            unit: None,
            on_change: Box::new(on_change),
        }
    }

    /// Değerin yanında duran birim, örneğin `%`.\
    /// The unit next to the value, for example `%`.
    #[must_use]
    pub fn unit(mut self, unit: impl Into<String>) -> Self {
        self.unit = Some(unit.into());
        self
    }
}

/// Sürgüde iş gören tuş.\
/// A key that works on a slider.
pub(crate) fn slide_key(named: Named) -> Option<Key> {
    Some(match named {
        Named::ArrowUp => Key::Up,
        Named::ArrowDown => Key::Down,
        Named::ArrowLeft => Key::Left,
        Named::ArrowRight => Key::Right,
        Named::PageUp => Key::PageUp,
        Named::PageDown => Key::PageDown,
        Named::Home => Key::Home,
        Named::End => Key::End,
        _ => return None,
    })
}

impl<'a, Message: Clone + 'a> From<Range<'a, Message>> for Element<'a, Message> {
    fn from(own: Range<'a, Message>) -> Self {
        let (ui, naming, slider, value) = (own.ui, own.naming, own.slider, own.value);
        let (colors, rtl) = (*ui.colors(), ui.rtl());
        #[allow(clippy::cast_possible_truncation)]
        let share = slider.share(value) as f32;
        let mut written = ui.locale.numbers.format(value, 0);
        if let Some(unit) = &own.unit {
            written = format!("{written} {unit}");
        }
        let accent = if naming.is_wrong() {
            colors.danger
        } else {
            colors.accent
        };
        let on_change = std::rc::Rc::new(own.on_change);
        let mut track = Track::new(size::BUTTON, KNOB / 2.0, move |renderer, bounds| {
            let place = if rtl { 1.0 - share } else { share };
            let (left, length) = (bounds.x + KNOB / 2.0, bounds.width - KNOB);
            let (middle, knob) = (bounds.center_y(), left + length * place);
            let mut line = |x: f32, width: f32, color| {
                let line = renderer::Quad {
                    bounds: Rectangle {
                        x,
                        y: middle - LINE / 2.0,
                        width,
                        height: LINE,
                    },
                    border: iced::border::rounded(LINE / 2.0),
                    ..renderer::Quad::default()
                };
                renderer.fill_quad(line, paint(color));
            };
            line(left, length, colors.control);
            if rtl {
                line(knob, left + length - knob, accent);
            } else {
                line(left, knob - left, accent);
            }
            let round = renderer::Quad {
                bounds: Rectangle {
                    x: knob - KNOB / 2.0,
                    y: middle - KNOB / 2.0,
                    width: KNOB,
                    height: KNOB,
                },
                border: Border {
                    color: paint(colors.surface),
                    width: size::FOCUS,
                    radius: (KNOB / 2.0).into(),
                },
                ..renderer::Quad::default()
            };
            renderer.fill_quad(round, paint(accent));
        });
        let locked = naming.locked;
        if !locked {
            let on_change = std::rc::Rc::clone(&on_change);
            track = track.on_move(move |across, _| {
                let across = if rtl { 1.0 - across } else { across };
                on_change(slider.at(across.into()))
            });
        }
        let words = container(ui.text(written.clone()));
        let words = words.width(size::BUTTON * 1.5).align_x(if rtl {
            iced::Alignment::Start
        } else {
            iced::Alignment::End
        });
        let mut part = Part::new(Role::Slider, "", track);
        part.facts = naming.facts(Role::Slider);
        part.facts.value = Some(written);
        #[allow(clippy::cast_precision_loss)]
        let ends = [value as f64, slider.min as f64, slider.max as f64];
        part.facts.range = Some(ends);
        let mut part = part.keys(&ui, move |named| {
            let next = slider.press(value, slide_key(named)?, rtl)?;
            (!locked).then(|| on_change(next))
        });
        if let Some(id) = &naming.id {
            part = part.id(id.clone());
        }
        naming.headed(&ui, ui.row(vec![part.into(), words.into()]))
    }
}
