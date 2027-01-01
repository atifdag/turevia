//! Akış: olan biten, günlere bölünmüş.\
//! The timeline: what happened, divided into days.

use std::rc::Rc;

use accesskit::Role;
use iced::advanced::layout::Node;
use iced::keyboard::key::Named;
use iced::widget::{Column, button, container};
use iced::{Element, Length, Point, Size};
use turevia_locale::Date;
use turevia_messages::Words;
use turevia_screens::{Change, Moment, by_day};
use turevia_theme::{Icon, size};

use crate::Button;
use crate::agenda::OnOpen;
use crate::over::Over;
use crate::part::Part;
use crate::people::today;
use crate::ui::{Ui, paint};

/// İşaret sütununun eni ve simgenin küçük hâli.\
/// The width of the column of marks and the small form of the icon.
const MARK: f32 = 40.0;
const BADGE: f32 = 20.0;

/// Yorumun en çok eni.\
/// The greatest width of a comment.
const COMMENT: f32 = 672.0;

/// Olan biteni günlere bölerek gösterir; yeni olan üsttedir.\
/// Shows what happened divided into days, with the newest on top.
///
/// ```
/// use turevia_desktop::{Timeline, Ui};
/// use turevia_messages::Words;
/// use turevia_screens::Moment;
/// use turevia_theme::Icon;
///
/// fn view<'a>(ui: &Ui, at: turevia_locale::DateTime) -> iced::Element<'a, String> {
///     let words = Words::of(&ui.locale);
///     let added = Moment::new(Icon::Add, words.uploaded, at).person("Ayşe Kaya");
///     let records = [added.record("contract", words.terms)];
///     Timeline::new(ui, &records).on_open(|id| id.to_owned()).into()
/// }
/// ```
pub struct Timeline<'a, Message> {
    ui: Ui,
    records: Vec<Moment>,
    today: Option<Date>,
    on_open: Option<OnOpen<'a, Message>>,
    more: Option<(Message, bool)>,
}

impl<'a, Message> Timeline<'a, Message> {
    /// Akışı kurar; kayıtların sırası önemsizdir.\
    /// Builds the timeline; the order of the records does not matter.
    pub fn new(ui: &Ui, records: &[Moment]) -> Self {
        Self {
            ui: *ui,
            records: records.to_vec(),
            today: None,
            on_open: None,
            more: None,
        }
    }

    /// Bugün; verilmezse cihazın günüdür.\
    /// Today; it is the day of the device if it is not given.
    #[must_use]
    pub fn today(mut self, today: Date) -> Self {
        self.today = Some(today);
        self
    }

    /// İlgili kayda basılınca gönderilecek ileti; kaydın kısa adını alır.\
    /// The message to send when the related record is pressed; takes its short name.
    #[must_use]
    pub fn on_open(mut self, on_open: impl Fn(&str) -> Message + 'a) -> Self {
        self.on_open = Some(Rc::new(on_open));
        self
    }

    /// Eski kayıtları isteyen düğme ve onların beklenip beklenmediği.\
    /// The button that asks for older records, and whether they are awaited.
    #[must_use]
    pub fn more(mut self, message: Message, busy: bool) -> Self {
        self.more = Some((message, busy));
        self
    }
}

impl<'a, Message: Clone + 'a> Timeline<'a, Message> {
    fn moment(&self, moment: &Moment, last: bool) -> Element<'a, Message> {
        let (ui, colors) = (&self.ui, *self.ui.colors());
        let time = ui.muted(ui.locale.times.format(moment.at.time));
        let mut said = Vec::new();
        if let Some(person) = &moment.person {
            said.push(ui.strong_text(person.name.clone()).into());
        }
        said.push(ui.passage(&moment.title, colors.text, size::TEXT));
        let said = ui.row(said).wrap().spacing(size::GAP / 2.0);
        let head = ui.row(vec![ui.filling(said), time.size(size::SMALL_TEXT).into()]);
        let mut lines = vec![head.spacing(size::GAP * 2.0).into()];
        lines.extend(moment.record.as_ref().map(|one| self.record(one)));
        lines.extend(moment.changes.iter().map(|change| changed(ui, change)));
        lines.extend(moment.comment.as_ref().map(|comment| said_by(ui, comment)));
        let body = container(ui.column(lines)).padding(iced::Padding {
            top: size::GAP * 1.25,
            bottom: if last { 0.0 } else { size::GAP * 3.0 },
            ..iced::Padding::ZERO
        });
        let mut mark = vec![self.mark(moment)];
        if !last {
            let color = paint(colors.line);
            let line = container("").width(1).height(Length::Fill);
            let line = line.style(move |_| container::background(color));
            mark.push(container(line).padding([size::GAP / 2.0, 0.0]).into());
        }
        let mark = Column::with_children(mark)
            .width(MARK)
            .height(Length::Fill)
            .align_x(iced::Alignment::Center);
        let row = ui.row(vec![mark.into(), body.into()]).top();
        row.spacing(size::GAP * 1.5).into()
    }

    /// Kişinin baş harfleri ve köşesinde kaydın simgesi; kişi yoksa yalnız simge.\
    /// The initials of the person with the icon of the record in the corner; only the icon if
    /// there is no person.
    fn mark(&self, moment: &Moment) -> Element<'a, Message> {
        let (ui, colors) = (&self.ui, *self.ui.colors());
        let tone = moment.tone.color(&colors);
        let round = |side: f32, icon: f32, ink, ground| {
            let icon = ui.sized_icon(moment.icon, paint(ink), icon);
            container(icon).center(side).style(move |_| {
                container::background(paint(ground)).border(iced::border::rounded(side / 2.0))
            })
        };
        let Some(person) = &moment.person else {
            let ground = colors.surface.mix(tone, 0.15);
            return round(MARK, size::ICON, tone, ground).into();
        };
        fn corner(below: Size, above: Node, rtl: bool) -> Node {
            let own = above.size();
            let out = size::GAP / 2.0;
            let x = if rtl {
                -out
            } else {
                below.width - own.width + out
            };
            above.move_to(Point::new(x, below.height - own.height + out))
        }
        let ring = paint(colors.surface);
        let badge = container(round(BADGE, 13.0, colors.surface, tone)).padding(2);
        let badge =
            badge.style(move |_| container::background(ring).border(iced::border::rounded(BADGE)));
        let face = container(ui.avatar(&person.name, None)).center(MARK);
        Over::new(face, badge, |_| Size::INFINITE, corner, ui.rtl()).into()
    }

    fn record(&self, (id, title): &(String, String)) -> Element<'a, Message> {
        let (ui, colors) = (&self.ui, *self.ui.colors());
        let Some(on_open) = &self.on_open else {
            return ui.strong_text(title.clone()).into();
        };
        let message = on_open(id);
        let words = ui.strong_text(title.clone()).color(paint(colors.accent));
        let drawn = button(words)
            .padding(0)
            .on_press(message.clone())
            .style(|_, _| button::Style::default());
        let press = message.clone();
        Part::new(Role::Link, title.clone(), drawn)
            .keys(ui, move |key| (key == Named::Enter).then(|| press.clone()))
            .on_press(message)
            .into()
    }
}

/// Değişen değer: üstü çizili eskisi ve yenisi.\
/// A value that changed: the old one struck through and the new one.
fn changed<'a, Message: Clone + 'a>(ui: &Ui, change: &Change) -> Element<'a, Message> {
    let (words, colors) = (Words::of(&ui.locale), *ui.colors());
    let mut told = format!("{}: ", change.label);
    let mut row = vec![ui.muted(change.label.clone()).into()];
    if !change.before.is_empty() {
        told.push_str(&format!("{}: {}, ", words.changed_from, change.before));
        row.push(ui.crossed(&change.before));
        row.push(ui.sized_icon(Icon::ChevronEnd, paint(colors.muted), 16.0));
    }
    told.push_str(&format!("{}: {}", words.changed_to, change.after));
    row.push(ui.strong_text(change.after.clone()).into());
    Part::new(Role::ListItem, told, ui.row(row).wrap()).into()
}

/// Kişinin yorumu, açık bir zeminde.\
/// The comment of the person on a light ground.
fn said_by<'a, Message: 'a>(ui: &Ui, comment: &str) -> Element<'a, Message> {
    let colors = *ui.colors();
    let ground = paint(colors.text).scale_alpha(0.06);
    let start = if ui.rtl() {
        iced::border::Radius::from(size::CONTROL_RADIUS).top_right(0)
    } else {
        iced::border::Radius::from(size::CONTROL_RADIUS).top_left(0)
    };
    container(ui.passage(comment, colors.text, size::TEXT))
        .padding([size::GAP, size::GAP * 1.5])
        .max_width(COMMENT)
        .style(move |_| container::background(ground).border(iced::border::rounded(start)))
        .into()
}

/// Günün başlığı, yuvarlak bir zeminde.\
/// The heading of a day on a round ground.
pub(crate) fn day_mark<'a, Message: Clone + 'a>(ui: &Ui, name: String) -> Element<'a, Message> {
    let ground = paint(ui.colors().selected);
    let words = ui.strong_text(name.clone()).size(size::SMALL_TEXT);
    let pill = container(words).padding([2.0, size::GAP]).style(move |_| {
        container::background(ground).border(iced::border::rounded(size::PANEL_RADIUS))
    });
    Part::new(Role::Heading, name, pill).into()
}

impl<'a, Message: Clone + 'a> From<Timeline<'a, Message>> for Element<'a, Message> {
    fn from(own: Timeline<'a, Message>) -> Self {
        let ui = own.ui;
        let words = Words::of(&ui.locale);
        if own.records.is_empty() {
            return ui.muted(words.no_records).into();
        }
        let mut days = Vec::new();
        for (day, records) in by_day(&own.records, |one| one.at, today(own.today)) {
            let mut lines = vec![day_mark(&ui, day.text(&ui.locale))];
            let last = records.len() - 1;
            let records = records.into_iter().enumerate();
            let records = records.map(|(at, one)| own.moment(one, at == last));
            let list = ui.column(records.collect()).spacing(0);
            lines.push(Part::new(Role::List, day.text(&ui.locale), list).into());
            days.push(ui.column(lines).spacing(size::GAP * 1.5).into());
        }
        if let Some((message, busy)) = own.more {
            let more = Button::new(&ui, words.show_more).busy(busy);
            days.push(more.on_press(message).into());
        }
        ui.column(days).spacing(size::GAP * 2.0).into()
    }
}
