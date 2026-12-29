//! Renk kutusu: rengin kodu yazılır veya açılan pencereden seçilir.
//! The color box: the code of the color is typed or chosen in a window that opens.

use std::rc::Rc;

use accesskit::Role;
use iced::advanced::widget::Id;
use iced::advanced::{Renderer as _, renderer};
use iced::gradient::Linear;
use iced::keyboard::key::Named;
use iced::widget::{Space, button, container};
use iced::{Border, Element, Radians, Rectangle};
use turevia_messages::Words;
use turevia_theme::{Icon, SERIES, size};
use turevia_validation::Input;

use crate::frame::Naming;
use crate::local::{Local, Wish};
use crate::part::Part;
use crate::popup::Popup;
use crate::range::Track;
use crate::segments::step;
use crate::ui::{Ui, paint};
use crate::watch::Watch;
use crate::{Button, TextBox};

/// Hazır rengin kenarı ve aralarındaki boşluk.
/// The side of a ready color and the space between them.
const SIDE: f32 = 28.0;
const SPACE: f32 = 4.0;
/// Serbest seçim alanının ve ton çubuğunun yüksekliği.
/// The height of the free area and of the bar of hues.
const FIELD: f32 = 144.0;
const STRIP: f32 = 14.0;
/// Yerini gösteren halka.
/// The ring that shows the place.
const RING: f32 = 14.0;

/// Renk kutusu. Kodu elle yazılır; sonundaki düğme serbest alanı, ton çubuğunu ve hazır renkleri
/// açar.
/// Color box. Its code is typed by hand; the button at its end opens the free area, the bar of
/// hues and the ready colors.
pub struct ColorBox<'a, Message> {
    ui: Ui,
    naming: Naming,
    value: Input,
    color: Option<turevia_theme::Color>,
    on_edit: Box<dyn Fn(Input) -> Message + 'a>,
    on_submit: Option<Message>,
}

impl<'a, Message: Clone + 'a> ColorBox<'a, Message> {
    /// Kutudaki yazıyla kurar. `color`, yazıdan okunan `#1A2B3C` biçimindeki renktir; okunamıyorsa
    /// `None` verilir.
    /// Sets it up with the text in the box. `color` is the color read from the text, in the form
    /// `#1A2B3C`; `None` is given if it cannot be read.
    pub fn new(
        ui: &Ui,
        naming: &Naming,
        value: Input,
        color: Option<&str>,
        on_edit: impl Fn(Input) -> Message + 'a,
    ) -> Self {
        Self {
            ui: *ui,
            naming: naming.clone(),
            value,
            color: color.and_then(parse),
            on_edit: Box::new(on_edit),
            on_submit: None,
        }
    }

    /// Kutuda Enter basılınca gönderilecek ileti.
    /// The message to send when Enter is pressed in the box.
    #[must_use]
    pub fn on_submit(mut self, message: Message) -> Self {
        self.on_submit = Some(message);
        self
    }
}

fn parse(code: &str) -> Option<turevia_theme::Color> {
    let digits = code.strip_prefix('#')?;
    if digits.len() != 6 || !digits.bytes().all(|one| one.is_ascii_hexdigit()) {
        return None;
    }
    let part = |at: usize| u8::from_str_radix(&digits[at..at + 2], 16).ok();
    Some(turevia_theme::Color {
        red: part(0)?,
        green: part(2)?,
        blue: part(4)?,
    })
}

fn code(color: turevia_theme::Color) -> String {
    format!("#{:02X}{:02X}{:02X}", color.red, color.green, color.blue)
}

/// Rengin tonu, canlılığı ve açıklığı; hepsi 0 ile 1 arasındadır.
/// The hue, vividness and lightness of a color; all are between 0 and 1.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Tone {
    hue: f32,
    vivid: f32,
    light: f32,
}

impl Tone {
    fn of(color: turevia_theme::Color) -> Self {
        let [red, green, blue] =
            [color.red, color.green, color.blue].map(|part| f32::from(part) / 255.0);
        let (most, least) = (red.max(green).max(blue), red.min(green).min(blue));
        let spread = most - least;
        let hue = if spread == 0.0 {
            0.0
        } else if most == red {
            ((green - blue) / spread).rem_euclid(6.0)
        } else if most == green {
            (blue - red) / spread + 2.0
        } else {
            (red - green) / spread + 4.0
        };
        Self {
            hue: hue / 6.0,
            vivid: if most == 0.0 { 0.0 } else { spread / most },
            light: most,
        }
    }

    fn color(self) -> turevia_theme::Color {
        let part = |shift: f32| {
            let at = (shift + self.hue * 6.0).rem_euclid(6.0);
            let share = at.min(4.0 - at).clamp(0.0, 1.0);
            let value = self.light * (1.0 - self.vivid * share);
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let value = (value * 255.0).round() as u8;
            value
        };
        turevia_theme::Color {
            red: part(5.0),
            green: part(3.0),
            blue: part(1.0),
        }
    }
}

struct State {
    open: Option<Tone>,
    id: Id,
    area: Id,
}

#[derive(Clone)]
enum Event {
    Typed(Input),
    Submit,
    Toggle,
    Close,
    Away,
    Focus(bool),
    Blank,
    Tone(Tone),
    Ready(usize),
}

struct Shown<'a, Message> {
    own: ColorBox<'a, Message>,
}

impl<'a, Message: Clone + 'a> Shown<'a, Message> {
    fn id(&self, state: &State) -> Id {
        self.own.naming.id.as_ref().unwrap_or(&state.id).clone()
    }

    fn view(&self, state: &State) -> Element<'a, Event> {
        let own = &self.own;
        let ui = &own.ui;
        let words = Words::of(&ui.locale);
        let mut opener = Button::only_icon(ui, Icon::Palette, words.choose_color);
        if !own.naming.locked {
            opener = opener.on_press(Event::Toggle);
        }
        let naming = own.naming.clone().id(self.id(state)).told_outside();
        let mut anchor = TextBox::new(ui, &naming, own.value.clone(), Event::Typed)
            .tail(opener)
            .on_submit(Event::Submit);
        if let Some(color) = own.color {
            anchor = anchor.side(sample(ui, color, size::ICON), true, true);
        }
        let panel = state.open.map(|tone| self.panel(tone, &state.area));
        let popup = Popup::new(ui, anchor, panel, Event::Close)
            .on_away(Event::Away)
            .on_blank(Event::Blank);
        let content = own.naming.noted(ui, true, popup);
        Watch::new(self.id(state), content, Event::Focus).into()
    }

    fn panel(&self, tone: Tone, area: &Id) -> Element<'a, Event> {
        let ui = &self.own.ui;
        let words = Words::of(&ui.locale);
        let now = code(tone.color());
        let plane = Track::new(FIELD, 0.0, move |renderer, bounds| {
            draw_plane(renderer, bounds, tone);
        });
        let plane = plane.on_move(move |across, down| {
            Event::Tone(Tone {
                vivid: across,
                light: 1.0 - down,
                ..tone
            })
        });
        let mut plane = Part::new(Role::Slider, words.color_shade, plane);
        plane.facts.value = Some(now.clone());
        let plane = plane.keys(ui, move |key| {
            let by = |now: f32, by: f32| (now + by).clamp(0.0, 1.0);
            let (vivid, light) = match key {
                Named::ArrowLeft => (by(tone.vivid, -STEP), tone.light),
                Named::ArrowRight => (by(tone.vivid, STEP), tone.light),
                Named::ArrowUp => (tone.vivid, by(tone.light, STEP)),
                Named::ArrowDown => (tone.vivid, by(tone.light, -STEP)),
                _ => return None,
            };
            Some(Event::Tone(Tone {
                vivid,
                light,
                ..tone
            }))
        });
        let strip = Track::new(STRIP, STRIP / 2.0, move |renderer, bounds| {
            draw_strip(renderer, bounds, tone);
        });
        // Çubuğun iki ucu aynı renktir; son uç ilk uca dönmesin diye bire ulaşmaz.
        // Both ends of the bar are the same color; the last one does not reach one, so that it
        // does not turn back to the first.
        const LAST: f32 = 0.999;
        let strip = strip.on_move(move |across, _| {
            Event::Tone(Tone {
                hue: across.min(LAST),
                ..tone
            })
        });
        let mut strip = Part::new(Role::Slider, words.color_tone, strip);
        let degrees = f64::from(tone.hue * 360.0).round();
        strip.facts.range = Some([degrees, 0.0, 360.0]);
        let strip = strip.keys(ui, move |key| {
            let by = match key {
                Named::ArrowLeft | Named::ArrowDown => -STEP,
                Named::ArrowRight | Named::ArrowUp => STEP,
                _ => return None,
            };
            let hue = (tone.hue + by / 2.0).clamp(0.0, LAST);
            Some(Event::Tone(Tone { hue, ..tone }))
        });
        let content = ui.column(vec![
            plane.id(area.clone()).into(),
            strip.into(),
            self.ready(),
        ]);
        #[allow(clippy::cast_precision_loss)]
        let width = SERIES.len() as f32 * (SIDE + SPACE) - SPACE;
        let content = container(content.spacing(size::GAP * 1.5).width(width));
        Part::new(
            Role::Dialog,
            words.choose_color,
            content.padding(size::GAP * 1.5),
        )
        .into()
    }

    /// Hazır renkler: Tab bir kez durur, oklar seçer.
    /// The ready colors: Tab stops once and the arrows choose.
    fn ready(&self) -> Element<'a, Event> {
        let ui = self.own.ui;
        let edge = ui.colors().text;
        let chosen = SERIES
            .iter()
            .position(|one| Some(one.light) == self.own.color);
        let mut items = Vec::new();
        for (index, one) in SERIES.iter().enumerate() {
            let color = one.light;
            let is_chosen = chosen == Some(index);
            let drawn = button(Space::new())
                .width(SIDE)
                .height(SIDE)
                .on_press(Event::Ready(index))
                .style(move |_, _| button::Style {
                    background: Some(paint(color).into()),
                    border: Border {
                        color: paint(edge),
                        width: if is_chosen { size::FOCUS } else { 0.0 },
                        radius: size::ITEM_RADIUS.into(),
                    },
                    ..button::Style::default()
                });
            let mut part = Part::new(Role::RadioButton, code(color), drawn);
            part.facts.checked = Some(is_chosen);
            items.push(part.on_press(Event::Ready(index)).into());
        }
        let words = Words::of(&ui.locale);
        let count = SERIES.len() as isize;
        Part::new(
            Role::RadioGroup,
            words.ready_colors,
            ui.row(items).spacing(SPACE),
        )
        .keys(&ui, move |key| {
            let by = step(key, ui.rtl())?;
            let next = chosen.map_or(0, |now| (now as isize + by).rem_euclid(count));
            Some(Event::Ready(usize::try_from(next).ok()?))
        })
        .into()
    }

    fn update(&self, state: &mut State, event: Event, out: &mut Vec<Message>) -> Wish {
        let mut tell = |input| {
            if !self.own.naming.locked {
                out.push((self.own.on_edit)(input));
            }
        };
        let back = Wish::focus(self.id(state));
        match event {
            Event::Typed(input) => tell(input),
            Event::Submit => out.extend(self.own.on_submit.clone()),
            Event::Toggle if state.open.is_none() => {
                let color = self.own.color.unwrap_or(turevia_theme::Color::WHITE);
                state.open = Some(Tone::of(color));
                return Wish::focus(state.area.clone());
            }
            Event::Toggle | Event::Close => {
                state.open = None;
                return back;
            }
            Event::Away | Event::Focus(false) => state.open = None,
            Event::Focus(true) => {}
            Event::Blank => return Wish::focus(state.area.clone()),
            Event::Tone(tone) => {
                // Siyah veya gri rengin tonu yoktur; seçilen ton burada tutulur.
                // A black or gray color has no hue; the chosen one is kept here.
                state.open = Some(tone);
                tell(Input::at_end(code(tone.color())));
            }
            Event::Ready(index) => {
                let color = SERIES[index].light;
                state.open = Some(Tone::of(color));
                tell(Input::at_end(code(color)));
            }
        }
        Wish::NONE
    }
}

/// Bir ok tuşunun değiştirdiği pay.
/// The share changed by one arrow key.
const STEP: f32 = 0.05;

/// Rengi gösteren küçük kare.
/// The small square that shows the color.
fn sample<'a, Message: 'a>(
    ui: &Ui,
    color: turevia_theme::Color,
    side: f32,
) -> Element<'a, Message> {
    let edge = ui.colors().control;
    let square = container(Space::new().width(side).height(side)).style(move |_| {
        container::background(paint(color)).border(Border {
            color: paint(edge),
            width: 1.0,
            radius: size::SMALL_RADIUS.into(),
        })
    });
    square.into()
}

fn fill(renderer: &mut iced::Renderer, bounds: Rectangle, radius: f32, ground: Linear) {
    let quad = renderer::Quad {
        bounds,
        border: iced::border::rounded(radius),
        ..renderer::Quad::default()
    };
    renderer.fill_quad(quad, iced::Gradient::Linear(ground));
}

fn draw_ring(renderer: &mut iced::Renderer, x: f32, y: f32) {
    // İç içe açık ve koyu iki halka her renkte görünür.
    // Two rings, one light inside one dark, are seen on every color.
    for (side, color) in [(RING, iced::Color::BLACK), (RING - 2.0, iced::Color::WHITE)] {
        let ring = renderer::Quad {
            bounds: Rectangle {
                x: x - side / 2.0,
                y: y - side / 2.0,
                width: side,
                height: side,
            },
            border: Border {
                color,
                width: 1.5,
                radius: (side / 2.0).into(),
            },
            ..renderer::Quad::default()
        };
        renderer.fill_quad(ring, iced::Color::TRANSPARENT);
    }
}

fn draw_plane(renderer: &mut iced::Renderer, bounds: Rectangle, tone: Tone) {
    let pure = Tone {
        vivid: 1.0,
        light: 1.0,
        ..tone
    };
    let across = Linear::new(Radians(std::f32::consts::FRAC_PI_2))
        .add_stop(0.0, iced::Color::WHITE)
        .add_stop(1.0, paint(pure.color()));
    fill(renderer, bounds, size::ITEM_RADIUS, across);
    let down = Linear::new(Radians(std::f32::consts::PI))
        .add_stop(0.0, iced::Color::TRANSPARENT)
        .add_stop(1.0, iced::Color::BLACK);
    fill(renderer, bounds, size::ITEM_RADIUS, down);
    let half = RING / 2.0;
    let x = bounds.x + bounds.width * tone.vivid;
    let y = bounds.y + bounds.height * (1.0 - tone.light);
    draw_ring(
        renderer,
        x.clamp(bounds.x + half, bounds.x + bounds.width - half),
        y.clamp(bounds.y + half, bounds.y + bounds.height - half),
    );
}

fn draw_strip(renderer: &mut iced::Renderer, bounds: Rectangle, tone: Tone) {
    let mut all = Linear::new(Radians(std::f32::consts::FRAC_PI_2));
    for at in 0..=6_u8 {
        let hue = f32::from(at) / 6.0;
        let pure = Tone {
            hue,
            vivid: 1.0,
            light: 1.0,
        };
        all = all.add_stop(hue, paint(pure.color()));
    }
    fill(renderer, bounds, STRIP / 2.0, all);
    let x = bounds.x + STRIP / 2.0 + (bounds.width - STRIP) * tone.hue;
    draw_ring(renderer, x, bounds.center_y());
}

impl<'a, Message: Clone + 'a> From<ColorBox<'a, Message>> for Element<'a, Message> {
    fn from(own: ColorBox<'a, Message>) -> Self {
        let shown = Rc::new(Shown { own });
        let view = Rc::clone(&shown);
        Local::new(
            shown.own.naming.id.clone(),
            || State {
                open: None,
                id: Id::unique(),
                area: Id::unique(),
            },
            move |state| view.view(state),
            move |state, event, out| shown.update(state, event, out),
        )
        .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Renk penceresi açılınca kutudaki renk değişmemeli. Kodlar tona ve tondan koda çevrilir.
    /// The color in the box must not change when the color window opens. Codes are turned into a
    /// tone and back into a code.
    #[test]
    fn a_color_stays_the_same_through_its_tone() {
        for one in [
            "#000000", "#FFFFFF", "#808080", "#FF0000", "#1A2B3C", "#3C2B1A", "#0F9D58",
        ] {
            let color = parse(one).expect("renk kodu");
            assert_eq!(code(Tone::of(color).color()), one);
        }
        assert_eq!(parse("#12"), None);
        assert_eq!(parse("#ééé"), None);
    }
}
