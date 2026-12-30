//! Kayan kartlar.
//! Sliding cards.

use std::rc::Rc;

use accesskit::Role;
use iced::Element;
use iced::keyboard::key::Named;
use iced::widget::{button, container};
use turevia_locale::fill;
use turevia_messages::Words;
use turevia_screens::Slides;
use turevia_theme::{Icon, size};

use crate::Button;
use crate::local::{Local, Wish};
use crate::part::Part;
use crate::ui::{Ui, paint};

/// Kartın yerini gösteren noktanın çapı ve basılan alanı.
/// The diameter of the dot that shows the place of a card, and the area that is pressed.
const DOT: f32 = 8.0;
const HOLD: f32 = 24.0;

type Slide<'a, Message> = Rc<dyn Fn(usize) -> Element<'a, Message> + 'a>;

/// Yan yana duran ve tek tek görünen kartlar. Kendiliğinden ilerlemez; düğmeler, noktalar ve oklar
/// gezdirir.
/// Cards beside each other that are seen one at a time. It does not move by itself; the buttons,
/// the dots and the arrows walk through them.
///
/// ```
/// use turevia_desktop::{Carousel, Ui};
///
/// fn view<'a>(ui: &Ui) -> iced::Element<'a, ()> {
///     let own = *ui;
///     let slide = move |at: usize| own.card(own.text(["İlk", "İkinci"][at]));
///     Carousel::new(ui, "Tanıtım", 2, slide).into()
/// }
/// ```
pub struct Carousel<'a, Message> {
    ui: Ui,
    label: String,
    count: usize,
    slide: Slide<'a, Message>,
}

impl<'a, Message> Carousel<'a, Message> {
    /// `label` ekran okuyucuda okunan addır, `slide` sırası verilen kartı çizer.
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
        }
    }
}

#[derive(Debug, Clone)]
enum Event<Message> {
    Own(Message),
    Go(usize),
    Step(isize),
}

fn view<'a, Message: Clone + 'a>(
    own: &Carousel<'a, Message>,
    slides: Slides,
) -> Element<'a, Event<Message>> {
    let (ui, colors) = (&own.ui, *own.ui.colors());
    let words = Words::of(&ui.locale);
    let name = |at: usize| {
        let number = |number: usize| i64::try_from(number).unwrap_or(i64::MAX).into();
        let values = [("at", number(at + 1)), ("count", number(slides.count()))];
        fill(words.slide, &ui.locale, &values)
    };
    let step = |icon, label, step| {
        let button = Button::only_icon(ui, icon, label);
        if slides.can_step(step) {
            button.on_press(Event::Step(step))
        } else {
            button
        }
    };
    let dot = |at: usize| {
        let current = at == slides.at();
        let color = paint(if current {
            colors.accent
        } else {
            colors.control
        });
        let dot = container("").width(DOT).height(DOT);
        let dot = dot
            .style(move |_| container::background(color).border(iced::border::rounded(DOT / 2.0)));
        let drawn = button(container(dot).center(HOLD))
            .padding(0)
            .on_press(Event::Go(at))
            .style(|_, _| button::Style::default());
        let mut part = Part::new(Role::Button, name(at), drawn)
            .keys(ui, move |key| {
                matches!(key, Named::Enter | Named::Space).then_some(Event::Go(at))
            })
            .on_press(Event::Go(at));
        part.facts.selected = Some(current);
        part.into()
    };
    let mut foot = vec![step(Icon::ChevronStart, words.previous, -1).into()];
    foot.extend((0..slides.count()).map(dot));
    foot.push(step(Icon::ChevronEnd, words.next, 1).into());
    let foot = container(ui.row(foot).spacing(0).hug()).center_x(iced::Length::Fill);
    let mut lines = Vec::new();
    if slides.count() > 0 {
        let card = (own.slide)(slides.at()).map(Event::Own);
        let rtl = ui.rtl();
        let card = Part::new(Role::Group, name(slides.at()), card).keys(ui, move |key| {
            Some(Event::Step(match key {
                Named::ArrowLeft if rtl => 1,
                Named::ArrowRight if rtl => -1,
                Named::ArrowLeft => -1,
                Named::ArrowRight => 1,
                _ => return None,
            }))
        });
        lines.push(card.into());
    }
    if slides.count() > 1 {
        lines.push(foot.into());
    }
    let content = ui.column(lines).spacing(size::GAP);
    Part::new(Role::Region, own.label.clone(), content).into()
}

impl<'a, Message: Clone + 'a> From<Carousel<'a, Message>> for Element<'a, Message> {
    fn from(own: Carousel<'a, Message>) -> Self {
        // Kartların sayısı değişse de açık kart, varsa yerinde kalır.
        // The open card stays where it is if it is still there when the number of cards changes.
        let count = own.count;
        let slides = move |at: usize| {
            let mut slides = Slides::new(count);
            slides.go(at);
            slides
        };
        let update = move |at: &mut usize, event, out: &mut Vec<Message>| {
            let mut slides = slides(*at);
            match event {
                Event::Own(message) => out.push(message),
                Event::Go(at) => slides.go(at),
                Event::Step(step) => slides.step(step),
            }
            *at = slides.at();
            Wish::NONE
        };
        Local::new(
            None,
            || 0,
            move |at: &usize| view(&own, slides(*at)),
            update,
        )
        .into()
    }
}
