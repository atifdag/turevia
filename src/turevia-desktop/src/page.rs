//! Sayfanın başlığı, açılıp kapanan bölümü ve kişi resmi.\
//! The page heading, the section that opens and closes, and the picture of a person.

use std::rc::Rc;

use accesskit::Role;
use iced::keyboard::key::Named;
use iced::widget::{button, container};
use iced::{Border, Element, Length};
use turevia_shell::initials;
use turevia_theme::{HOVER, Icon, size};

use crate::local::{Local, Once, Wish};
use crate::part::Part;
use crate::ui::{Ui, paint};

/// Sayfanın büyük başlığının yazı boyu.\
/// The text size of the large heading of a page.
const HEADING: f32 = 24.0;

/// Kişi resminin eni ve yüksekliği.\
/// The width and height of the picture of a person.
const FACE: f32 = 32.0;

impl Ui {
    /// Sayfanın büyük başlığı, varsa altında bir satır açıklaması ve sonunda sayfanın düğmeleri.\
    /// The large heading of the page, a line of explanation under it if there is one, and the
    /// buttons of the page at the end.
    ///
    /// ```
    /// use turevia_desktop::{Button, Ui};
    /// use turevia_messages::Words;
    ///
    /// fn head<'a>(ui: &Ui) -> iced::Element<'a, &'static str> {
    ///     let words = Words::of(&ui.locale);
    ///     let add = Button::new(ui, words.add).on_press("add");
    ///     ui.page_header(words.todos, Some(words.one_per_line), vec![add.into()])
    /// }
    /// ```
    pub fn page_header<'a, Message: Clone + 'a>(
        &self,
        title: impl Into<String>,
        detail: Option<&str>,
        actions: Vec<Element<'a, Message>>,
    ) -> Element<'a, Message> {
        let (title, colors) = (title.into(), self.colors());
        let words = self.passage(&title, colors.text.mix(self.heading(), 0.25), HEADING);
        let mut part = Part::new(Role::Heading, title, words);
        part.facts.place = Some([1, 0, 0]);
        let mut lines = vec![part.into()];
        lines.extend(detail.map(|detail| self.passage(detail, colors.muted, size::TEXT)));
        let words = self.column(lines).spacing(size::GAP / 2.0);
        if actions.is_empty() {
            return words.into();
        }
        let words = words.width(Length::Shrink);
        let actions = self.row(actions).wrap();
        let row = self.row(vec![words.into(), actions.into()]);
        row.apart().spacing(size::GAP * 2.0).into()
    }

    /// Kişinin adının baş harfleri, yuvarlak bir zeminde.\
    /// The initials of a person's name on a round ground.
    pub(crate) fn face<'a, Message: 'a>(&self, name: &str) -> Element<'a, Message> {
        self.disc(initials(name), 1.0)
    }

    /// Yuvarlak içinde birkaç harf veya sayı ve onun görünürlüğü.\
    /// A few letters or a number in a circle, and how visible it is.
    pub(crate) fn disc<'a, Message: 'a>(
        &self,
        words: String,
        strength: f32,
    ) -> Element<'a, Message> {
        let colors = self.colors();
        let [ground, ink] =
            [colors.selected, colors.text].map(|one| paint(one).scale_alpha(strength));
        let letters = self.text(words).size(size::SMALL_TEXT);
        let face = container(letters.font(self.strong()).color(ink)).center(FACE);
        let face = face.style(move |_| {
            container::background(ground).border(iced::border::rounded(FACE / 2.0))
        });
        face.into()
    }

    /// Kişi resmi; resim yoksa adın baş harfleri yazar. Ekran okuyucuda ad okunur.\
    /// The picture of a person; the initials of the name are written if there is no picture. The
    /// screen reader reads the name.
    ///
    /// Resmi uygulama çizer: `iced`'in `image` özelliğini açar ve 32 birimlik yuvarlak bir resim
    /// verir.\
    /// The app draws the picture: it turns on the `image` feature of `iced` and gives a round
    /// picture of 32 units.
    pub fn avatar<'a, Message: Clone + 'a>(
        &self,
        name: &str,
        picture: Option<Element<'a, Message>>,
    ) -> Element<'a, Message> {
        let face = match picture {
            Some(picture) => container(picture).center(FACE).clip(true).into(),
            None => self.face(name),
        };
        Part::new(Role::Image, name, face).into()
    }
}

/// Başlığına basınca açılıp kapanan bölüm. Açık olduğunu kendi tutar.\
/// A section that opens and closes when its heading is pressed. It keeps by itself whether it is
/// open.
///
/// ```
/// use turevia_desktop::{Collapse, Ui};
/// use turevia_messages::Words;
///
/// fn about<'a>(ui: &Ui) -> iced::Element<'a, ()> {
///     let words = Words::of(&ui.locale);
///     Collapse::new(ui, words.details, ui.text(words.no_records)).into()
/// }
/// ```
pub struct Collapse<'a, Message> {
    ui: Ui,
    label: String,
    open: bool,
    content: Once<Element<'a, Message>>,
}

impl<'a, Message: Clone + 'a> Collapse<'a, Message> {
    /// Kapalı gelen bölüm.\
    /// A section that comes closed.
    pub fn new(
        ui: &Ui,
        label: impl Into<String>,
        content: impl Into<Element<'a, Message>>,
    ) -> Self {
        Self {
            ui: *ui,
            label: label.into(),
            open: false,
            content: Once::new(content.into()),
        }
    }

    /// Açık gelir.\
    /// It comes open.
    #[must_use]
    pub fn open(mut self) -> Self {
        self.open = true;
        self
    }

    fn view(&self, open: bool) -> Element<'a, Fold<Message>> {
        let ui = &self.ui;
        let colors = *ui.colors();
        let icon = if open {
            Icon::ChevronUp
        } else {
            Icon::ChevronDown
        };
        let edge = size::GAP * 1.5;
        let head = ui.row(vec![
            ui.filling(ui.strong_text(self.label.clone())),
            ui.icon(icon, colors.muted),
        ]);
        let head = button(container(head).center_y(size::ROW - 2.0))
            .padding([0.0, edge])
            .width(Length::Fill)
            .on_press(Fold::Turn)
            .style(move |_, status| {
                let share = match status {
                    button::Status::Hovered | button::Status::Pressed => HOVER,
                    _ => 0.0,
                };
                button::Style {
                    background: Some(paint(colors.surface.mix(colors.text, share)).into()),
                    text_color: paint(colors.text),
                    border: iced::border::rounded(size::CONTROL_RADIUS - 1.0),
                    ..button::Style::default()
                }
            });
        let mut head = Part::new(Role::Button, self.label.clone(), head)
            .keys(ui, |key| {
                matches!(key, Named::Enter | Named::Space).then_some(Fold::Turn)
            })
            .on_press(Fold::Turn);
        head.facts.expanded = Some(open);
        head.facts.tell_state(ui);
        let mut parts = vec![head.into()];
        if open {
            let content = container(self.content.take().map(Fold::Own));
            let content = content.width(Length::Fill).padding(iced::Padding {
                top: size::GAP,
                right: edge,
                bottom: edge,
                left: edge,
            });
            parts.push(content.into());
        }
        container(ui.column(parts).spacing(0))
            .padding(1)
            .style(move |_| {
                container::background(paint(colors.surface)).border(Border {
                    color: paint(colors.line),
                    width: 1.0,
                    radius: size::CONTROL_RADIUS.into(),
                })
            })
            .into()
    }
}

#[derive(Debug, Clone)]
enum Fold<Message> {
    Own(Message),
    Turn,
}

impl<'a, Message: Clone + 'a> From<Collapse<'a, Message>> for Element<'a, Message> {
    fn from(own: Collapse<'a, Message>) -> Self {
        let first = own.open;
        let own = Rc::new(own);
        let view = move |open: &bool| own.view(*open);
        let update = |open: &mut bool, event, out: &mut Vec<Message>| {
            match event {
                Fold::Own(message) => out.push(message),
                Fold::Turn => *open = !*open,
            }
            Wish::NONE
        };
        Local::new(None, move || first, view, update).into()
    }
}
