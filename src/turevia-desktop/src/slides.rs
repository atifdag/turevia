//! Kayan kartlar.\
//! Sliding cards.

use std::rc::Rc;
use std::time::Duration;

use accesskit::Role;
use iced::keyboard::key::Named;
use iced::widget::{button, container, responsive};
use iced::{Element, Length};
use turevia_locale::fill;
use turevia_messages::Words;
use turevia_screens::Slides;
use turevia_theme::{Icon, size};

use crate::Button;
use crate::local::{Local, Wish};
use crate::part::Part;
use crate::timed::Timed;
use crate::ui::{Ui, paint};

/// Kartın yerini gösteren noktanın çapı ve basılan alanı.\
/// The diameter of the dot that shows the place of a card, and the area that is pressed.
const DOT: f32 = 8.0;
const HOLD: f32 = 24.0;

type Slide<'a, Message> = Rc<dyn Fn(usize) -> Element<'a, Message> + 'a>;

/// Yana kayan kartlar. Düğmeler, noktalar ve oklar gezdirir; istenirse sığdığı kadarı yan yana
/// durur ve kendiliğinden geçer.\
/// Cards that slide sideways. The buttons, the dots and the arrows walk through them; if asked, as
/// many as fit stand side by side and they move by themselves.
///
/// ```
/// use std::time::Duration;
///
/// use turevia_desktop::{Carousel, Ui};
/// use turevia_messages::Words;
///
/// fn view<'a>(ui: &Ui) -> iced::Element<'a, ()> {
///     let words = Words::of(&ui.locale);
///     let own = *ui;
///     let slide = move |at: usize| own.card(own.text([words.first_day, words.last_day][at]));
///     let cards = Carousel::new(ui, words.about, 2, slide);
///     cards.beside().every(Duration::from_secs(6)).into()
/// }
/// ```
pub struct Carousel<'a, Message> {
    ui: Ui,
    label: String,
    count: usize,
    slide: Slide<'a, Message>,
    beside: bool,
    every: Option<Duration>,
}

impl<'a, Message> Carousel<'a, Message> {
    /// `label` ekran okuyucuda okunan addır, `slide` sırası verilen kartı çizer.\
    /// `label` is the name read by the screen reader; `slide` draws the card whose order is given.
    pub fn new(
        ui: &Ui,
        label: impl Into<String>,
        count: usize,
        slide: impl Fn(usize) -> Element<'a, Message> + 'a,
    ) -> Self {
        Self {
            ui: *ui,
            label: label.into(),
            count,
            slide: Rc::new(slide),
            beside: false,
            every: None,
        }
    }

    /// Sığdığı kadar kart yan yana durur ve birlikte geçer.\
    /// As many cards as fit stand side by side and move together.
    #[must_use]
    pub fn beside(mut self) -> Self {
        self.beside = true;
        self
    }

    /// Kartlar bu sürede bir kendiliğinden geçer; bir düğme durdurur.\
    /// The cards move by themselves each time this much time has passed; a button stops them.
    #[must_use]
    pub fn every(mut self, every: Duration) -> Self {
        self.every = Some(every);
        self
    }
}

#[derive(Debug, Clone)]
enum Event<Message> {
    Own(Message),
    Go(usize),
    Play(bool),
}

/// Görünen ilk kart ve kartların kendiliğinden geçip geçmediği.\
/// The first seen card and whether the cards move by themselves.
#[derive(Debug, Clone, Copy)]
struct State {
    card: usize,
    playing: bool,
}

/// Yan yana duran kartların arası.\
/// The space between cards that stand side by side.
const GAP: f32 = size::GAP * 2.0;

/// `fits` kart yan yana durur.\
/// `fits` cards stand side by side.
fn view<'a, Message: Clone + 'a>(
    own: &Carousel<'a, Message>,
    state: State,
    fits: usize,
) -> Element<'a, Event<Message>> {
    let (ui, colors) = (&own.ui, *own.ui.colors());
    let words = Words::of(&ui.locale);
    let parts = Slides::parts(own.count, fits, state.card);
    let name = |at: usize| {
        let number = |number: usize| i64::try_from(number).unwrap_or(i64::MAX).into();
        let values = [("at", number(at + 1)), ("count", number(own.count))];
        fill(words.slide, &ui.locale, &values)
    };
    let there = move |step| {
        let mut there = parts;
        there.step(step);
        Event::Go(there.at() * fits)
    };
    let step = |icon, label, step| {
        let button = Button::only_icon(ui, icon, label);
        if parts.can_step(step) {
            button.on_press(there(step))
        } else {
            button
        }
    };
    let dot = |part: usize| {
        let current = part == parts.at();
        let color = paint(if current {
            colors.accent
        } else {
            colors.control
        });
        let dot = container("").width(DOT).height(DOT);
        let dot = dot
            .style(move |_| container::background(color).border(iced::border::rounded(DOT / 2.0)));
        let go = Event::Go(part * fits);
        let drawn = button(container(dot).center(HOLD))
            .padding(0)
            .on_press(go.clone())
            .style(|_, _| button::Style::default());
        let pressed = go.clone();
        let mut part = Part::new(Role::Button, name(part * fits), drawn)
            .keys(ui, move |key| {
                matches!(key, Named::Enter | Named::Space).then(|| pressed.clone())
            })
            .on_press(go);
        part.facts.selected = Some(current);
        part.into()
    };
    let mut foot = Vec::new();
    if own.every.is_some() {
        let (icon, label) = if state.playing {
            (Icon::Pause, words.stop_cards)
        } else {
            (Icon::Play, words.play_cards)
        };
        let play = Button::only_icon(ui, icon, label);
        foot.push(play.on_press(Event::Play(!state.playing)).into());
    }
    foot.push(step(Icon::ChevronStart, words.previous, -1).into());
    foot.extend((0..parts.count()).map(dot));
    foot.push(step(Icon::ChevronEnd, words.next, 1).into());
    let foot = container(ui.row(foot).spacing(0).hug()).center_x(Length::Fill);
    let card = |at: usize| {
        let card = (own.slide)(at).map(Event::Own);
        let rtl = ui.rtl();
        let card = Part::new(Role::Group, name(at), card).keys(ui, move |key| {
            Some(there(match key {
                Named::ArrowLeft if rtl => 1,
                Named::ArrowRight if rtl => -1,
                Named::ArrowLeft => -1,
                Named::ArrowRight => 1,
                _ => return None,
            }))
        });
        Element::from(container(card).width(Length::FillPortion(1)))
    };
    // Eksik kalan son bölüm, öncekilerle dolar.
    // The last part that is not full is filled with the ones before.
    let first = (parts.at() * fits).min(own.count.saturating_sub(fits));
    let cards = (first..own.count.min(first + fits)).map(card).collect();
    let mut lines = vec![ui.row(cards).spacing(GAP).top().into()];
    if parts.count() > 1 {
        lines.push(foot.into());
    }
    let content = ui.column(lines).spacing(size::GAP);
    let content = Part::new(Role::Region, own.label.clone(), content).into();
    let mut next = parts;
    next.turn();
    let moves = state.playing && parts.count() > 1;
    Element::new(Timed {
        content,
        time: own.every.filter(|_| moves),
        message: Event::Go(next.at() * fits),
        keys_only: true,
    })
}

impl<'a, Message: Clone + 'a> From<Carousel<'a, Message>> for Element<'a, Message> {
    fn from(own: Carousel<'a, Message>) -> Self {
        let start = State {
            card: 0,
            playing: !own.ui.still,
        };
        let own = Rc::new(own);
        let view = move |state: &State| {
            let (own, state) = (Rc::clone(&own), *state);
            if !own.beside {
                return view(&own, state, 1);
            }
            let page = move |room: iced::Size| {
                view(&own, state, Slides::beside(own.count, room.width, GAP))
            };
            responsive(page).height(Length::Shrink).into()
        };
        let update = |state: &mut State, event, out: &mut Vec<Message>| {
            match event {
                Event::Own(message) => out.push(message),
                Event::Go(card) => state.card = card,
                Event::Play(playing) => state.playing = playing,
            }
            Wish::NONE
        };
        Local::new(None, move || start, view, update).into()
    }
}
