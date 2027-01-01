//! Yazışmanın ve e-posta kutusunun ortak çerçevesi: yanda liste, ortada açılan kayıt.\
//! The shared frame of chat and the mailbox: the list at the side and the opened record in the
//! middle.

use accesskit::Role;
use iced::advanced::widget::Id;
use iced::keyboard::key::Named;
use iced::widget::{button, container, responsive};
use iced::{Border, Element, Length};
use turevia_messages::Words;
use turevia_theme::{HOVER, Icon, size};

use crate::Button;
use crate::part::Part;
use crate::short::Short;
use crate::ui::{Ui, paint};

/// Uygulama başka bir boy vermezse çerçevenin boyu.\
/// The height of the frame if the app gives no other.
pub(crate) const HEIGHT: f32 = 640.0;

/// Listenin en az ve en çok eni; çerçeve bundan darsa yalnız biri görünür.\
/// The least and the greatest width of the list; if the frame is narrower than this, only one of
/// them is seen.
const LEAST: f32 = 224.0;
const MOST: f32 = 352.0;
const NARROW: f32 = 640.0;

/// Listede bir satır.\
/// A row in the list.
pub(crate) struct Entry<'a, Message> {
    pub id: Id,
    pub name: String,
    pub time: String,
    /// Adın altındaki koyu satır, örneğin konu.\
    /// The dark line below the name, for example the subject.
    pub subject: Option<String>,
    pub text: String,
    /// Yazının sonundaki işaretler ve ekran okuyucudaki karşılıkları.\
    /// The marks at the end of the text and what they are for the screen reader.
    pub marks: Vec<Element<'a, Message>>,
    pub told: Vec<String>,
    pub unread: bool,
    pub open: bool,
    pub message: Message,
}

impl Ui {
    /// `is_open` doğruysa dar yerde listenin yerini `page` alır. İkisi de geri düğmesinin görünüp
    /// görünmediğini alır.\
    /// If `is_open` is true, `page` takes the place of the list in a narrow place. Both take
    /// whether the back button is seen.
    pub(crate) fn inbox<'a, Message: 'a>(
        &self,
        height: f32,
        is_open: bool,
        list: impl Fn() -> Element<'a, Message> + 'a,
        page: impl Fn(bool) -> Element<'a, Message> + 'a,
    ) -> Element<'a, Message> {
        let (ui, colors) = (*self, *self.colors());
        let sides = responsive(move |room| {
            if room.width < NARROW {
                return if is_open { page(true) } else { list() };
            }
            let width = (room.width * 0.35).clamp(LEAST, MOST);
            let list = container(list()).width(width).height(Length::Fill);
            let line = container("").width(1).height(Length::Fill);
            let line = line.style(move |_| container::background(paint(colors.line)));
            let page = container(page(false)).height(Length::Fill);
            let parts = vec![list.into(), line.into(), ui.filling(page)];
            ui.row(parts).tall().spacing(0).into()
        });
        container(sides)
            .height(height)
            .padding(1)
            .clip(true)
            .style(move |_| {
                container::background(paint(colors.surface)).border(Border {
                    color: paint(colors.line),
                    width: 1.0,
                    radius: size::PANEL_RADIUS.into(),
                })
            })
            .into()
    }

    /// Üstte arama ve daraltma, altında kayan satırlar.\
    /// Search and narrowing at the top, the scrolling rows below.
    pub(crate) fn inbox_list<'a, Message: Clone + 'a>(
        &self,
        search: Element<'a, Message>,
        shows: Element<'a, Message>,
        rows: Vec<Entry<'a, Message>>,
        nothing: (Icon, &str),
    ) -> Element<'a, Message> {
        let head = container(self.column(vec![search, shows])).padding(size::GAP * 1.5);
        let content = if rows.is_empty() {
            self.empty(Some(nothing.0), nothing.1, "", None)
        } else {
            let mut lines = Vec::new();
            for row in rows {
                lines.push(self.entry(row));
                lines.push(self.separator());
            }
            let rows = self.column(lines).spacing(0);
            let area = self.bare_scroll(rows).height(Length::Fill);
            Part::new(Role::List, "", area).into()
        };
        let lines = vec![head.into(), self.separator(), content];
        self.column(lines).spacing(0).into()
    }

    fn entry<'a, Message: Clone + 'a>(&self, own: Entry<'a, Message>) -> Element<'a, Message> {
        let colors = *self.colors();
        let weigh = |line: Short<'a, Message>| if own.unread { line.strong() } else { line };
        let mut told = vec![own.name.clone(), own.time.clone()];
        told.extend(own.subject.clone());
        told.push(own.text.clone());
        told.extend(own.told);
        let name = weigh(Short::new(self, own.name.clone()));
        let time = self.muted(own.time).size(size::SMALL_TEXT);
        let mut lines = vec![self.row(vec![self.filling(name), time.into()]).into()];
        lines.extend(
            own.subject
                .map(|subject| weigh(Short::new(self, subject)).into()),
        );
        // Yazı tek satırda kısalır; satır sonları boşluk olur.
        // The text is shortened on one line; its line ends become spaces.
        let text = own.text.split_whitespace().collect::<Vec<_>>().join(" ");
        let text = Short::new(self, text).small().color(colors.muted);
        let mut row = vec![self.filling(text)];
        row.extend(own.marks);
        lines.push(self.row(row).spacing(size::GAP / 2.0).into());
        let lines = self.column(lines).spacing(2);
        let row = vec![self.face(&own.name), self.filling(lines)];
        let open = own.open;
        let drawn = button(self.row(row).spacing(size::GAP * 1.5))
            .padding(size::GAP * 1.5)
            .width(Length::Fill)
            .on_press(own.message.clone())
            .style(move |_, status| {
                let over = matches!(status, button::Status::Hovered | button::Status::Pressed);
                let share = if over { HOVER } else { 0.0 };
                let ground = if open {
                    colors.selected
                } else {
                    colors.surface
                };
                button::Style {
                    background: Some(paint(ground.mix(colors.text, share)).into()),
                    ..button::Style::default()
                }
            });
        let press = own.message.clone();
        let mut part = Part::new(Role::Button, told.join(", "), drawn)
            .keys(self, move |key| {
                matches!(key, Named::Enter | Named::Space).then(|| press.clone())
            })
            .on_press(own.message)
            .id(own.id);
        part.facts.current = open;
        part.into()
    }

    /// Açılan kaydın üstü: dar yerde geri düğmesi, başlık ve düğmeler.\
    /// The top of the opened record: the back button in a narrow place, the title and the buttons.
    pub(crate) fn inbox_top<'a, Message: Clone + 'a>(
        &self,
        back: Option<Message>,
        face: Option<Element<'a, Message>>,
        title: &str,
        tools: Vec<Element<'a, Message>>,
    ) -> Element<'a, Message> {
        let mut row = Vec::new();
        row.extend(back.map(|back| {
            let label = Words::of(&self.locale).back;
            let back = Button::only_icon(self, Icon::ChevronStart, label).on_press(back);
            back.into()
        }));
        row.extend(face);
        let name = Short::new(self, title.to_owned()).strong();
        row.push(self.filling(Part::new(Role::Heading, title.to_owned(), name)));
        row.extend(tools);
        let row = self.row(row).spacing(size::GAP / 2.0);
        let top = container(row)
            .padding([size::GAP, size::GAP * 1.5])
            .center_y(size::BUTTON + size::GAP * 2.0);
        self.column(vec![top.into(), self.separator()])
            .spacing(0)
            .into()
    }
}
