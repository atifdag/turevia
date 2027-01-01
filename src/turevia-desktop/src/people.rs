//! Etiketler, kişiler ve hazır ekranların arama kutusu.\
//! Labels, people and the search box of the ready screens.

use std::rc::Rc;

use accesskit::Role;
use iced::advanced::widget::Id;
use iced::keyboard::key::Named;
use iced::widget::{button, container};
use iced::{Border, Element, Length};
use turevia_locale::Date;
use turevia_messages::Words;
use turevia_screens::{Person, Tag};
use turevia_shell::initials;
use turevia_theme::{Color, HOVER, Icon, size};
use turevia_validation::Input;

use crate::chart::series;
use crate::part::Part;
use crate::system::now;
use crate::ui::{Ui, paint};
use crate::{Naming, TextBox};

/// Etiketin renginin zemine karıştığı pay.\
/// The share of the color of a label mixed into the ground.
const TINT: f32 = 0.2;

/// Resimlerin çevresindeki halka ve üst üste binme payı.\
/// The ring around the pictures and how much they overlap.
const RING: f32 = 2.0;
const OVERLAP: f32 = 8.0;

/// Seçilmeyen kişinin görünürlüğü.\
/// How visible a person who is not chosen is.
const FADED: f32 = 0.45;

/// Uygulama bir gün vermediyse cihazın günü.\
/// The day of the device if the app gave none.
pub(crate) fn today(given: Option<Date>) -> Date {
    given.unwrap_or_else(|| now().0)
}

impl Ui {
    /// Etiketin ve takvim olayının rengi.\
    /// The color of a label and of a calendar event.
    pub(crate) fn tint(&self, color: u8) -> Color {
        series(usize::from(color % 6), self.dark)
    }

    /// Bu rengin yazı altındaki açık hâli.\
    /// The light form of this color below a text.
    pub(crate) fn tinted(&self, color: u8) -> Color {
        self.colors().surface.mix(self.tint(color), TINT)
    }

    /// Etiketlerin satırı.\
    /// The row of labels.
    #[must_use]
    pub fn tags<'a, Message: 'a>(&self, tags: &[Tag]) -> Element<'a, Message> {
        let tag = |tag: &Tag| {
            let ground = paint(self.tinted(tag.color));
            let words = self.text(tag.label.clone()).size(size::SMALL_TEXT);
            let pill = container(words).padding([1.0, size::GAP]);
            pill.style(move |_| {
                container::background(ground).border(iced::border::rounded(size::PANEL_RADIUS))
            })
            .into()
        };
        let row = self.row(tags.iter().map(tag).collect()).wrap();
        row.spacing(size::GAP / 2.0).into()
    }

    /// Resmin çevresindeki halka; üst üste binen resimleri ayırır.\
    /// The ring around a picture, which tells overlapping pictures apart.
    fn ringed<'a, Message: 'a>(
        &self,
        face: Element<'a, Message>,
        ring: Color,
    ) -> Element<'a, Message> {
        let ring = paint(ring);
        container(face)
            .padding(RING)
            .style(move |_| container::background(ring).border(iced::border::rounded(size::FIELD)))
            .into()
    }

    /// Üst üste binen kişiler: en çok `most` kişi, sonra kalanların sayısı. Resim çizilmez, baş
    /// harfler yazar.\
    /// Overlapping people: at most `most` of them, then the number of the rest. Pictures are not
    /// drawn, the initials are written.
    #[must_use]
    pub fn people<'a, Message: Clone + 'a>(
        &self,
        people: &[Person],
        most: usize,
    ) -> Element<'a, Message> {
        let ring = self.colors().surface;
        let face = |person: &Person| self.ringed(self.avatar(&person.name, None), ring);
        let mut items: Vec<_> = people.iter().take(most).map(face).collect();
        let hidden: Vec<_> = people.iter().skip(most).map(|one| &*one.name).collect();
        if !hidden.is_empty() {
            let disc = self.disc(format!("+{}", hidden.len()), 1.0);
            let rest = Part::new(Role::Image, hidden.join(", "), disc);
            items.push(self.ringed(rest.tip(self, hidden.join(", ")).into(), ring));
        }
        self.row(items).hug().spacing(-OVERLAP).into()
    }

    /// Kişinin baş harfleri, adı, ayrıntısı ve sonunda duran düğmeler.\
    /// The initials of a person, the name, a detail and the buttons at the end.
    #[must_use]
    pub fn person<'a, Message: Clone + 'a>(
        &self,
        name: &str,
        detail: Option<&str>,
        actions: Vec<Element<'a, Message>>,
    ) -> Element<'a, Message> {
        let colors = self.colors();
        let mut lines = vec![self.strong_text(name.to_owned()).into()];
        lines.extend(detail.map(|detail| self.flowing(detail, colors.muted)));
        let words = self.column(lines).spacing(2);
        let mut row = vec![self.avatar(name, None), words.into()];
        row.extend(actions);
        self.row(row).spacing(size::GAP * 1.5).into()
    }

    /// Arama kutusu.\
    /// The search box.
    pub(crate) fn search<'a, Message: Clone + 'a>(
        &self,
        id: &Id,
        typed: Input,
        on_search: impl Fn(Input) -> Message + 'a,
    ) -> Element<'a, Message> {
        let label = Words::of(&self.locale).search;
        let naming = Naming::new(label).bare().id(id.clone());
        TextBox::new(self, &naming, typed, on_search)
            .placeholder(label)
            .icon(Icon::Search)
            .into()
    }
}

/// Kişilerden seçtiren satır, örneğin bir listeyi kişiye göre süzmek için. Seçilmeyenler
/// soluklaşır.\
/// A row to choose from people, for example to filter a list by person. The ones not chosen fade.
///
/// ```
/// use iced::Element;
/// use turevia_desktop::{PeopleFilter, Ui};
/// use turevia_messages::Words;
/// use turevia_screens::Person;
///
/// fn view<'a>(ui: &Ui, chosen: &[String]) -> Element<'a, Vec<String>> {
///     let people = ["Ayşe Kaya", "Can Demir"].map(Person::from);
///     let label = Words::of(&ui.locale).flow_people;
///     PeopleFilter::new(ui, label, &people, chosen, |chosen| chosen).into()
/// }
/// ```
pub struct PeopleFilter<'a, Message> {
    ui: Ui,
    label: String,
    people: Vec<Person>,
    chosen: Vec<String>,
    on_change: Rc<dyn Fn(Vec<String>) -> Message + 'a>,
}

impl<'a, Message> PeopleFilter<'a, Message> {
    /// `on_change` seçilen adların tümünü alır.\
    /// `on_change` takes all the chosen names.
    pub fn new(
        ui: &Ui,
        label: impl Into<String>,
        people: &[Person],
        chosen: &[String],
        on_change: impl Fn(Vec<String>) -> Message + 'a,
    ) -> Self {
        Self {
            ui: *ui,
            label: label.into(),
            people: people.to_vec(),
            chosen: chosen.to_vec(),
            on_change: Rc::new(on_change),
        }
    }
}

impl<'a, Message: Clone + 'a> From<PeopleFilter<'a, Message>> for Element<'a, Message> {
    fn from(own: PeopleFilter<'a, Message>) -> Self {
        let (ui, colors) = (own.ui, *own.ui.colors());
        let any = !own.chosen.is_empty();
        let one = |person: &Person| -> Element<'a, Message> {
            let on = own.chosen.contains(&person.name);
            let mut next = own.chosen.clone();
            if on {
                next.retain(|name| *name != person.name);
            } else {
                next.push(person.name.clone());
            }
            let message = (own.on_change)(next);
            let strength = if any && !on { FADED } else { 1.0 };
            let drawn = button(ui.disc(initials(&person.name), strength))
                .padding(RING + 1.0)
                .on_press(message.clone())
                .style(move |_, status| {
                    let over = matches!(status, button::Status::Hovered);
                    button::Style {
                        background: over
                            .then(|| paint(colors.surface.mix(colors.text, HOVER)).into()),
                        border: Border {
                            color: if on {
                                paint(colors.accent)
                            } else {
                                iced::Color::TRANSPARENT
                            },
                            width: RING,
                            radius: size::FIELD.into(),
                        },
                        ..button::Style::default()
                    }
                });
            let press = message.clone();
            let mut part = Part::new(Role::Button, person.name.clone(), drawn)
                .keys(&ui, move |key| {
                    matches!(key, Named::Enter | Named::Space).then(|| press.clone())
                })
                .on_press(message)
                .tip(&ui, person.name.clone());
            part.facts.checked = Some(on);
            part.into()
        };
        let row = ui.row(own.people.iter().map(one).collect());
        let row = row.wrap().spacing(0);
        let row = container(row).width(Length::Shrink);
        Part::new(Role::Group, own.label.clone(), row).into()
    }
}
