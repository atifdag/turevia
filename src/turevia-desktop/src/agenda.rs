//! Takvim: ayın haftaları ve günlerin olayları.
//! The calendar: the weeks of a month and the events of its days.

use std::rc::Rc;

use accesskit::Role;
use iced::advanced::widget::Id;
use iced::keyboard::key::Named;
use iced::widget::{Column, button, container, responsive, space, stack};
use iced::{Border, Element, Length};
use turevia_locale::{Date, fill};
use turevia_messages::{CalendarWords, Words};
use turevia_screens::{Agenda, DayName, Event, Strip, Week};
use turevia_theme::{ButtonKind, HOVER, Icon, size};

use crate::local::{Local, Wish};
use crate::part::Part;
use crate::people::today;
use crate::short::Short;
use crate::ui::{Ui, paint};
use crate::{Button, Dialog};

/// Bir günde en çok kaç olay yazar?
/// How many events are written in a day at most?
const MOST: usize = 3;

/// Hafta satırının bölümleri: günün sayısı, olay çizgisi, çizgilerin arası ve altı.
/// The parts of a week row: the number of the day, an event line, the space between the lines and
/// the foot.
const HEAD: f32 = 32.0;
const LINE: f32 = 24.0;
const BETWEEN: f32 = 2.0;
const FOOT: f32 = 24.0;

/// Dar takvimde çizgiler yazısızdır.
/// In a narrow calendar the lines have no text.
const NARROW: f32 = 640.0;
const THIN: f32 = 5.0;

/// Olayın başındaki renkli çizginin eni.
/// The width of the colored line at the start of an event.
const EDGE: f32 = 3.0;

type Color<'a> = Rc<dyn Fn(&str) -> u8 + 'a>;
pub(crate) type OnOpen<'a, Message> = Rc<dyn Fn(&str) -> Message + 'a>;

/// Olayları ayda gösteren takvim. Güne basılınca o günün bütün olayları açılır. Oklar günler,
/// Page Up ve Page Down aylar arasında gezer, Home bugüne döner. Dar yerde günün olayları takvimin
/// altında yazar.
/// A calendar that shows events in a month. Pressing a day opens all the events of that day. The
/// arrows walk between the days, Page Up and Page Down between the months, and Home goes back to
/// today. In a narrow place the events of the day are written below the calendar.
///
/// ```
/// use turevia_desktop::{AgendaView, Ui};
/// use turevia_locale::Date;
/// use turevia_screens::Event;
///
/// fn view<'a>(ui: &Ui, day: Date) -> iced::Element<'a, String> {
///     let events = [Event::days("fair", "Fuar", day, day)];
///     AgendaView::new(ui, &events, day).on_open(|id| id.to_owned()).into()
/// }
/// ```
pub struct AgendaView<'a, Message> {
    ui: Ui,
    events: Rc<[Event]>,
    day: Date,
    today: Option<Date>,
    color: Color<'a>,
    on_open: Option<OnOpen<'a, Message>>,
}

impl<'a, Message> AgendaView<'a, Message> {
    /// `day` ilk açılışta seçili gündür.
    /// `day` is the chosen day when it is first opened.
    pub fn new(ui: &Ui, events: &[Event], day: Date) -> Self {
        Self {
            ui: *ui,
            events: events.into(),
            day,
            today: None,
            color: Rc::new(|_| 0),
            on_open: None,
        }
    }

    /// Bugün; verilmezse cihazın günüdür.
    /// Today; it is the day of the device if it is not given.
    #[must_use]
    pub fn today(mut self, today: Date) -> Self {
        self.today = Some(today);
        self
    }

    /// Olayın rengi, 0 ile 5 arasında bir sıra; olayın kısa adını alır.
    /// The color of an event, a place from 0 to 5; takes the short name of the event.
    #[must_use]
    pub fn color(mut self, color: impl Fn(&str) -> u8 + 'a) -> Self {
        self.color = Rc::new(color);
        self
    }

    /// Olaya basılınca gönderilecek ileti; olayın kısa adını alır.
    /// The message to send when an event is pressed; takes the short name of the event.
    #[must_use]
    pub fn on_open(mut self, on_open: impl Fn(&str) -> Message + 'a) -> Self {
        self.on_open = Some(Rc::new(on_open));
        self
    }
}

struct State {
    day: Date,
    open: bool,
    grid: Id,
}

#[derive(Debug, Clone)]
enum Act<Message> {
    Own(Message),
    Go(Date),
    Step(i32),
    Turn(i32),
    Open(Date),
    OpenDay,
    Close,
}

impl<'a, Message: Clone + 'a> AgendaView<'a, Message> {
    fn view(&self, day: Date, grid: &Id, room: f32) -> Element<'a, Act<Message>> {
        let ui = &self.ui;
        let (words, names) = (Words::of(&ui.locale), CalendarWords::of(&ui.locale));
        let agenda = Agenda::new(day, ui.locale.week_start);
        let narrow = room < NARROW;
        let present = today(self.today);
        let month = names.month(day);
        let title = ui.title(month.clone()).color(paint(ui.colors().accent));
        let title = Part::new(Role::Heading, month.clone(), title).live();
        let turn = |icon, label, by| Button::only_icon(ui, icon, label).on_press(Act::Turn(by));
        let back = Button::new(ui, words.today).kind(ButtonKind::Secondary);
        let head = ui.row(vec![
            ui.filling(title),
            turn(Icon::ChevronStart, words.previous_month, -1).into(),
            back.on_press(Act::Go(present)).into(),
            turn(Icon::ChevronEnd, words.next_month, 1).into(),
        ]);
        let heads = agenda.weekdays().map(|day| {
            let name = ui.muted(names.short_day(day)).size(size::SMALL_TEXT);
            container(name).center_x(Length::FillPortion(1)).into()
        });
        let weeks = agenda.weeks(&self.events, MOST);
        let mut rows = Vec::new();
        for week in &weeks {
            if !rows.is_empty() {
                rows.push(ui.separator());
            }
            rows.push(self.week(week, agenda, present, narrow));
        }
        let (line, rtl) = (paint(ui.colors().line), ui.rtl());
        let drawn = container(Column::with_children(rows))
            .padding(1)
            .style(move |_| container::Style::default().border(iced::border::color(line).width(1)));
        let part = Part::new(Role::Grid, month, drawn)
            .keys(ui, move |key| {
                let side = if rtl { -1 } else { 1 };
                Some(match key {
                    Named::ArrowLeft => Act::Step(-side),
                    Named::ArrowRight => Act::Step(side),
                    Named::ArrowUp => Act::Step(-7),
                    Named::ArrowDown => Act::Step(7),
                    Named::PageUp => Act::Turn(-1),
                    Named::PageDown => Act::Turn(1),
                    Named::Home => Act::Go(present),
                    Named::Enter | Named::Space => Act::OpenDay,
                    _ => return None,
                })
            })
            .id(grid.clone());
        let mut lines = vec![head.into(), ui.row(heads.into()).spacing(0).into()];
        lines.push(part.into());
        if narrow {
            let name = DayName::On(day).text(&ui.locale);
            let title = ui.strong_text(name.clone()).size(16);
            let title = title.color(paint(ui.colors().accent));
            lines.push(Part::new(Role::Heading, name, title).into());
            lines.push(self.list(day));
        }
        ui.card(ui.column(lines))
    }

    fn week(
        &self,
        week: &Week<'_>,
        agenda: Agenda,
        present: Date,
        narrow: bool,
    ) -> Element<'a, Act<Message>> {
        let ui = &self.ui;
        let line = if narrow { THIN } else { LINE };
        #[expect(clippy::cast_precision_loss, reason = "en çok üç çizgi vardır")]
        let height = HEAD + (line + BETWEEN) * MOST as f32 + if narrow { BETWEEN } else { FOOT };
        let days = week.days.iter().zip(week.more).enumerate();
        let days = days.map(|(at, (day, more))| {
            let more = more * usize::from(!narrow);
            let cell = self.day(*day, more, agenda, present, narrow);
            let mut cell = vec![cell];
            if at < 6 {
                let color = paint(ui.colors().line);
                let edge = container("").width(1).height(Length::Fill);
                cell.push(edge.style(move |_| container::background(color)).into());
            }
            let cell = ui.row(cell).tall().spacing(0);
            container(cell).width(Length::FillPortion(1)).into()
        });
        let days = container(ui.row(days.collect()).tall().spacing(0)).height(height);
        let mut lanes = vec![space().height(HEAD).into()];
        for lane in 0..MOST {
            let mut strips: Vec<_> = week.strips.iter().filter(|one| one.lane == lane).collect();
            strips.sort_by_key(|strip| strip.from);
            let (mut items, mut at) = (Vec::new(), 0);
            for strip in strips {
                items.extend(gap(strip.from - at));
                items.push(self.strip(strip, narrow));
                at = strip.to + 1;
            }
            items.extend(gap(7 - at));
            let row = container(ui.row(items).spacing(0));
            lanes.push(row.height(line + BETWEEN).into());
        }
        stack![days, Column::with_children(lanes)].into()
    }

    fn day(
        &self,
        day: Date,
        more: usize,
        agenda: Agenda,
        present: Date,
        narrow: bool,
    ) -> Element<'a, Act<Message>> {
        let (ui, colors) = (&self.ui, *self.ui.colors());
        let words = Words::of(&ui.locale);
        let count = |sentence: &str, count: usize| {
            let count = i64::try_from(count).unwrap_or(i64::MAX);
            fill(sentence, &ui.locale, &[("count", count.into())])
        };
        let (is_today, chosen) = (day == present, day == agenda.day());
        let inside = agenda.holds(day);
        let number = ui.text(day.day().to_string()).size(size::SMALL_TEXT);
        let number = if is_today {
            number.color(paint(colors.on_accent)).font(ui.strong())
        } else {
            number.color(paint(if inside { colors.text } else { colors.muted }))
        };
        let round = paint(colors.accent);
        let number = container(number).center(LINE).style(move |_| {
            let style = container::Style::default().border(iced::border::rounded(LINE / 2.0));
            if is_today {
                style.background(round)
            } else {
                style
            }
        });
        let mut lines = vec![number.into(), space().height(Length::Fill).into()];
        if more > 0 {
            let more = ui.muted(count(words.more_events, more));
            lines.push(more.size(size::SMALL_TEXT).into());
        }
        let side = match (narrow, ui.rtl()) {
            (true, _) => iced::Alignment::Center,
            (_, true) => iced::Alignment::End,
            _ => iced::Alignment::Start,
        };
        let content = Column::with_children(lines).align_x(side);
        let ground = match (narrow && chosen, inside) {
            (true, _) => colors.selected,
            (_, true) => colors.surface,
            _ => colors.surface.mix(colors.text, 0.04),
        };
        let drawn = button(content.width(Length::Fill))
            .padding(size::GAP / 2.0)
            .width(Length::Fill)
            .height(Length::Fill)
            .on_press(Act::Open(day))
            .style(move |_, status| {
                let over = matches!(status, button::Status::Hovered | button::Status::Pressed);
                let share = if over { HOVER } else { 0.0 };
                button::Style {
                    background: Some(paint(ground.mix(colors.text, share)).into()),
                    border: Border {
                        color: paint(colors.accent),
                        width: if chosen { size::FOCUS } else { 0.0 },
                        ..Border::default()
                    },
                    ..button::Style::default()
                }
            });
        let events = count(words.event_count, Agenda::on(&self.events, day).len());
        let name = format!("{}, {events}", DayName::On(day).text(&ui.locale));
        let mut part = Part::new(Role::GridCell, name, drawn).on_press(Act::Open(day));
        part.facts.selected = Some(chosen);
        part.facts.tell_state(ui);
        part.facts.current = chosen;
        part.into()
    }

    fn strip(&self, strip: &Strip<'_>, narrow: bool) -> Element<'a, Act<Message>> {
        let ui = &self.ui;
        let color = (self.color)(&strip.event.id);
        let (tint, ground) = (paint(ui.tint(color)), paint(ui.tinted(color)));
        let mut inside = Vec::new();
        if !narrow {
            if strip.starts {
                inside.push(bar(tint));
            }
            let time = strip.event.times.filter(|_| strip.starts);
            if let Some((start, _)) = time {
                let time = ui.text(ui.locale.times.format(start));
                inside.push(time.size(11).into());
            }
            inside.push(ui.filling(Short::new(ui, strip.event.title.clone()).small()));
        }
        let height = if narrow { THIN } else { LINE };
        let content = container(ui.row(inside).spacing(size::GAP / 2.0))
            .width(Length::Fill)
            .center_y(height)
            .clip(true)
            .style(move |_| {
                let radius = if narrow { THIN / 2.0 } else { 4.0 };
                container::background(if narrow { tint } else { ground })
                    .border(iced::border::rounded(radius))
            });
        let sides = [strip.starts, strip.ends].map(|ends| if ends { EDGE } else { 0.0 });
        let [left, right] = if ui.rtl() {
            [sides[1], sides[0]]
        } else {
            sides
        };
        #[expect(clippy::cast_possible_truncation, reason = "en çok yedi gündür")]
        let days = (strip.to + 1 - strip.from) as u16;
        container(content)
            .width(Length::FillPortion(days))
            .padding(iced::Padding::ZERO.left(left).right(right))
            .into()
    }

    /// Günün bütün olayları.
    /// All the events of a day.
    fn list(&self, day: Date) -> Element<'a, Act<Message>> {
        let ui = &self.ui;
        let own = Agenda::on(&self.events, day);
        if own.is_empty() {
            let words = Words::of(&ui.locale);
            return ui.empty(Some(Icon::Calendar), words.no_events, "", None);
        }
        let own = own.into_iter().map(|event| self.event(event));
        Part::new(Role::List, "", ui.column(own.collect())).into()
    }

    fn event(&self, event: &Event) -> Element<'a, Act<Message>> {
        let (ui, colors) = (&self.ui, *self.ui.colors());
        let color = (self.color)(&event.id);
        let ground = ui.tinted(color);
        let when = event.when(&ui.locale);
        let words = ui.column(vec![
            ui.strong_text(event.title.clone()).into(),
            ui.muted(when.clone()).size(size::SMALL_TEXT).into(),
        ]);
        let words = container(words.spacing(2)).padding([size::GAP, 0.0]);
        let row = ui.row(vec![bar(paint(ui.tint(color))), words.into()]);
        let message = self.on_open.as_ref().map(|open| Act::Own(open(&event.id)));
        let drawn = button(row)
            .padding(0)
            .width(Length::Fill)
            .on_press_maybe(message.clone())
            .style(move |_, status| {
                let over = matches!(status, button::Status::Hovered | button::Status::Pressed);
                let share = if over { HOVER } else { 0.0 };
                button::Style {
                    background: Some(paint(ground.mix(colors.text, share)).into()),
                    border: iced::border::rounded(4),
                    ..button::Style::default()
                }
            });
        let name = format!("{}, {when}", event.title);
        let Some(message) = message else {
            return Part::new(Role::ListItem, name, drawn).into();
        };
        let press = message.clone();
        Part::new(Role::Button, name, drawn)
            .keys(ui, move |key| {
                matches!(key, Named::Enter | Named::Space).then(|| press.clone())
            })
            .on_press(message)
            .into()
    }

    fn update(&self, state: &mut State, act: Act<Message>, out: &mut Vec<Message>) -> Wish {
        let mut agenda = Agenda::new(state.day, self.ui.locale.week_start);
        match act {
            Act::Own(message) => {
                state.open = false;
                out.push(message);
            }
            Act::Go(day) => agenda.go(day),
            Act::Step(days) => agenda.step(days),
            Act::Turn(months) => agenda.turn(months),
            Act::Open(day) => {
                agenda.go(day);
                state.open = true;
            }
            Act::OpenDay => state.open = true,
            Act::Close => state.open = false,
        }
        state.day = agenda.day();
        Wish::NONE
    }
}

/// Olayın rengi, başında dik bir çizgi olarak.
/// The color of an event as an upright line at its start.
fn bar<'a, Message: 'a>(tint: iced::Color) -> Element<'a, Message> {
    let bar = container("").width(EDGE).height(Length::Fill);
    bar.style(move |_| container::background(tint)).into()
}

fn gap<'a, Message: 'a>(days: usize) -> Option<Element<'a, Message>> {
    #[expect(clippy::cast_possible_truncation, reason = "en çok yedi gündür")]
    let width = Length::FillPortion(days as u16);
    (days > 0).then(|| space().width(width).into())
}

impl<'a, Message: Clone + 'a> From<AgendaView<'a, Message>> for Element<'a, Message> {
    fn from(own: AgendaView<'a, Message>) -> Self {
        let day = own.day;
        let own = Rc::new(own);
        let shown = Rc::clone(&own);
        let start = move || State {
            day,
            open: false,
            grid: Id::unique(),
        };
        let view = move |state: &State| -> Element<'a, Act<Message>> {
            let (own, day, grid) = (Rc::clone(&shown), state.day, state.grid.clone());
            let page = responsive(move |room| own.view(day, &grid, room.width));
            let title = DayName::On(day).text(&shown.ui.locale);
            let dialog = state
                .open
                .then(|| Dialog::new(&shown.ui, title, shown.list(day), Act::Close));
            shown.ui.with_dialog(page.height(Length::Shrink), dialog)
        };
        let update =
            move |state: &mut State, act, out: &mut Vec<Message>| own.update(state, act, out);
        Local::new(None, start, view, update).into()
    }
}
