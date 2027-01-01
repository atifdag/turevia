//! Tarih ve saat kutusu, takvimi ve saat listesi.\
//! The date and time box, its calendar and its list of times.

use std::rc::Rc;

use accesskit::Role;
use iced::advanced::widget::Id;
use iced::keyboard::key::Named;
use iced::widget::{Column, button, container, space, text};
use iced::{Border, Element, Length, Rectangle};
use turevia_form::{Calendar as Days, Key, time_row, times};
use turevia_locale::{Date, Time};
use turevia_messages::{CalendarWords, Words};
use turevia_theme::{ButtonKind, HOVER, Icon, size};
use turevia_validation::Input;

use crate::choice::Line;
use crate::frame::Naming;
use crate::local::{Local, Wish};
use crate::part::Part;
use crate::popup::Popup;
use crate::short::Short;
use crate::system::now;
use crate::ui::{Ui, paint};
use crate::watch::Watch;
use crate::{Button, TextBox};

/// Seçilebilen ilk ve son gün.\
/// The first and last day that can be chosen.
pub type DayLimits = (Option<Date>, Option<Date>);

/// Sayfa tuşlarının atladığı saat sayısı.\
/// How many times the page keys jump over.
const PAGE: usize = 8;
const EDGE: f32 = size::GAP / 2.0;
/// Takvimin ve saat listesinin yüksekliği.\
/// The height of the calendar and of the list of times.
const HEIGHT: f32 = 288.0;
/// Takvimin genişliği: yedi gün ve araları.\
/// The width of the calendar: seven days and the spaces between them.
const WIDTH: f32 = 7.0 * (size::BUTTON + 2.0);
const TIMES: f32 = 144.0;

/// Tarih ve saat kutusunda olan.\
/// What happened in the date and time box.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Moment {
    /// Kullanıcı yazdı.\
    /// The user typed.
    Typed(Input),
    /// Takvimden gün seçildi.\
    /// A day was chosen in the calendar.
    Day(Date),
    /// Listeden saat seçildi.\
    /// A time was chosen in the list.
    Time(Time),
    /// Kutu boşaltıldı.\
    /// The box was emptied.
    Clear,
}

/// Yazılabilen tarih ve saat kutusu. Sonundaki düğme takvimi, saat listesini veya ikisini açar.\
/// A date and time box that can be typed in. The button at its end opens the calendar, the list of
/// times or both.
pub struct DateBox<'a, Message> {
    ui: Ui,
    naming: Naming,
    value: Input,
    day: Option<(Option<Date>, DayLimits)>,
    time: Option<Option<Time>>,
    on_change: Box<dyn Fn(Moment) -> Message + 'a>,
    on_submit: Option<Message>,
}

impl<'a, Message: Clone + 'a> DateBox<'a, Message> {
    /// Adı ve içindeki yazıyla bir kutu. Takvimi [`day`](Self::day), saat listesini
    /// [`time`](Self::time) ekler.\
    /// A box with its name and the text inside. [`day`](Self::day) adds the calendar and
    /// [`time`](Self::time) the list of times.
    pub fn new(
        ui: &Ui,
        naming: &Naming,
        value: Input,
        on_change: impl Fn(Moment) -> Message + 'a,
    ) -> Self {
        Self {
            ui: *ui,
            naming: naming.clone(),
            value,
            day: None,
            time: None,
            on_change: Box::new(on_change),
            on_submit: None,
        }
    }

    /// Takvim açılır; `day` kutudaki gündür.\
    /// A calendar opens; `day` is the day in the box.
    #[must_use]
    pub fn day(mut self, day: Option<Date>, limits: DayLimits) -> Self {
        self.day = Some((day, limits));
        self
    }

    /// Saat listesi açılır; `time` kutudaki saattir.\
    /// A list of times opens; `time` is the time in the box.
    #[must_use]
    pub fn time(mut self, time: Option<Time>) -> Self {
        self.time = Some(time);
        self
    }

    /// Kutuda Enter basılınca gönderilecek ileti.\
    /// The message to send when Enter is pressed in the box.
    #[must_use]
    pub fn on_submit(mut self, message: Message) -> Self {
        self.on_submit = Some(message);
        self
    }
}

/// Açık pencere: takvimin durduğu gün ve saat listesinde klavyenin durduğu satır.\
/// The open window: the day the calendar is on and the row the keyboard is on in the list of times.
#[derive(Clone, Copy)]
struct Open {
    days: Days,
    row: usize,
}

struct State {
    open: Option<Open>,
    ids: Ids,
}

struct Ids {
    own: Id,
    days: Id,
    times: Id,
    list: Id,
}

#[derive(Clone)]
enum Event {
    Typed(Input),
    Submit,
    Toggle,
    Close,
    /// Dışarıya basıldı.\
    /// The outside was pressed.
    Away,
    Focus(bool),
    /// Boş yere basıldı; odak pencerede kalır.\
    /// An empty place was pressed; the focus stays in the window.
    Blank,
    DayKey(Key),
    TimeKey(Named),
    Turn(i32),
    Day(Date),
    Time(Time),
    Clear,
    Now,
}

/// Tuşun takvimdeki karşılığı.\
/// What a key means in the calendar.
fn key(named: Named) -> Option<Key> {
    Some(match named {
        Named::ArrowUp => Key::Up,
        Named::ArrowDown => Key::Down,
        Named::ArrowLeft => Key::Left,
        Named::ArrowRight => Key::Right,
        Named::PageUp => Key::PageUp,
        Named::PageDown => Key::PageDown,
        Named::Home => Key::Home,
        Named::End => Key::End,
        Named::Enter | Named::Space => Key::Enter,
        _ => return None,
    })
}

struct Shown<'a, Message> {
    own: DateBox<'a, Message>,
}

impl<'a, Message: Clone + 'a> Shown<'a, Message> {
    fn id(&self, ids: &Ids) -> Id {
        self.own.naming.id.as_ref().unwrap_or(&ids.own).clone()
    }

    fn view(&self, State { open, ids }: &State) -> Element<'a, Event> {
        let (ui, own) = (&self.own.ui, &self.own);
        let words = Words::of(&ui.locale);
        let (icon, label) = if own.day.is_some() {
            (Icon::Calendar, words.choose_date)
        } else {
            (Icon::Clock, words.choose_time)
        };
        let mut opener = Button::only_icon(ui, icon, label);
        if !own.naming.locked {
            opener = opener.on_press(Event::Toggle);
        }
        let naming = own.naming.clone().id(self.id(ids)).told_outside();
        let anchor = TextBox::new(ui, &naming, own.value.clone(), Event::Typed)
            .tail(opener)
            .on_submit(Event::Submit);
        let panel = open.map(|open| self.panel(label, open, ids));
        let popup = Popup::new(ui, anchor, panel, Event::Close)
            .on_away(Event::Away)
            .on_blank(Event::Blank);
        let content = own.naming.noted(ui, true, popup);
        Watch::new(self.id(ids), content, Event::Focus).into()
    }

    fn panel(&self, label: &str, open: Open, ids: &Ids) -> Element<'a, Event> {
        let ui = &self.own.ui;
        let words = Words::of(&ui.locale);
        let (mut sides, mut width) = (Vec::new(), 0.0);
        if let Some((chosen, _)) = self.own.day {
            sides.push(self.calendar(chosen, open.days, &ids.days));
            width += WIDTH + size::GAP * 2.0;
        }
        if let Some(chosen) = self.own.time {
            sides.push(self.time_list(chosen, open.row, ids));
            width += TIMES;
        }
        let clear = Button::new(ui, words.clear).kind(ButtonKind::Quiet);
        let present = if self.own.day.is_some() {
            words.today
        } else {
            words.now
        };
        let mut present = Button::new(ui, present).kind(ButtonKind::Quiet);
        if self.own.day.is_none() || self.today().is_some() {
            present = present.on_press(Event::Now);
        }
        let foot = ui.row(vec![
            clear.on_press(Event::Clear).into(),
            space().width(Length::Fill).into(),
            present.into(),
        ]);
        let content = ui
            .column(vec![
                ui.row(sides).spacing(0).into(),
                ui.separator(),
                container(foot).padding([EDGE, size::GAP]).into(),
            ])
            .spacing(0)
            .width(width);
        Part::new(Role::Dialog, label, content).into()
    }

    fn calendar(&self, chosen: Option<Date>, days: Days, id: &Id) -> Element<'a, Event> {
        let ui = &self.own.ui;
        let (words, names) = (Words::of(&ui.locale), CalendarWords::of(&ui.locale));
        let turn = |months: i32| {
            let (icon, label) = if months < 0 {
                (Icon::ChevronStart, words.previous_month)
            } else {
                (Icon::ChevronEnd, words.next_month)
            };
            let button = Button::only_icon(ui, icon, label);
            if days.can_turn(months) {
                button.on_press(Event::Turn(months))
            } else {
                button
            }
        };
        let month = ui.strong_text(names.month(days.day()));
        let head = ui.row(vec![
            turn(-1).into(),
            container(month).center_x(Length::Fill).into(),
            turn(1).into(),
        ]);
        let week = days.weekdays().map(|day| {
            let name = ui.muted(names.short_day(day)).size(size::SMALL_TEXT);
            container(name).center(size::BUTTON).height(24).into()
        });
        let mut lines = vec![ui.row(week.into()).spacing(2).into()];
        for week in days.weeks() {
            let cells = week.map(|day| match day {
                Some(day) => self.day(day, chosen, days),
                None => space().width(size::BUTTON).into(),
            });
            lines.push(ui.row(cells.into()).spacing(2).into());
        }
        let grid = Column::with_children(lines).spacing(2);
        let grid = Part::new(Role::Grid, names.month(days.day()), grid)
            .keys(ui, |named| key(named).map(Event::DayKey))
            .without_ring()
            .id(id.clone());
        container(ui.column(vec![head.into(), grid.into()]).spacing(EDGE))
            .padding(size::GAP)
            .width(WIDTH + size::GAP * 2.0)
            .into()
    }

    fn day(&self, day: Date, chosen: Option<Date>, days: Days) -> Element<'a, Event> {
        let ui = &self.own.ui;
        let colors = *ui.colors();
        let (chosen, current) = (chosen == Some(day), days.day() == day);
        let (allowed, today) = (days.allows(day), now().0 == day);
        let shown = days.day();
        let here = (shown.year(), shown.month()) == (day.year(), day.month());
        let ink = match (chosen, here && allowed) {
            (true, _) => colors.on_accent,
            (_, true) => colors.text,
            _ => colors.muted,
        };
        // Bugün altı çizili, seçilemeyen gün üstü çizili yazılır; renk tek işaret değildir.
        // Today is underlined and a day that cannot be chosen is struck through; color is not the
        // only sign.
        let font = if chosen { ui.strong() } else { ui.font() };
        let number: text::Span<'a, (), iced::Font> = text::Span::new(day.day().to_string())
            .underline(today)
            .strikethrough(!allowed)
            .color(paint(ink))
            .font(font);
        let number = text::Rich::<(), Event>::with_spans(vec![number]).size(size::TEXT);
        let message = allowed.then_some(Event::Day(day));
        let drawn = button(container(number).center(Length::Fill))
            .padding(0)
            .width(size::BUTTON)
            .height(size::BUTTON)
            .on_press_maybe(message.clone())
            .style(move |_, status| {
                let over = matches!(status, button::Status::Hovered | button::Status::Pressed);
                let ground = match (chosen, over) {
                    (true, _) => paint(colors.accent),
                    (_, true) => paint(colors.surface.mix(colors.text, HOVER)),
                    _ => iced::Color::TRANSPARENT,
                };
                let (edge, width) = match (current, today) {
                    (true, _) => (
                        if chosen { colors.text } else { colors.accent },
                        size::FOCUS,
                    ),
                    (_, true) => (colors.control, 1.0),
                    _ => (colors.control, 0.0),
                };
                button::Style {
                    background: Some(ground.into()),
                    text_color: paint(ink),
                    border: Border {
                        color: paint(edge),
                        width,
                        radius: size::ITEM_RADIUS.into(),
                    },
                    ..button::Style::default()
                }
            });
        let name = CalendarWords::of(&ui.locale).full_day(day);
        let mut part = Part::new(Role::GridCell, name, drawn);
        part.facts.selected = Some(chosen);
        part.facts.tell_state(ui);
        part.facts.current = current;
        part.facts.disabled = !allowed;
        match message {
            Some(message) => part.on_press(message).into(),
            None => part.into(),
        }
    }

    fn time_list(&self, chosen: Option<Time>, row: usize, ids: &Ids) -> Element<'a, Event> {
        let ui = &self.own.ui;
        let lines = times().enumerate().map(|(index, time)| {
            let label = ui.locale.times.format(time);
            let line = Line {
                content: Short::new(ui, label.clone()).into(),
                chosen: chosen == Some(time),
                current: row == index,
                message: Some(Event::Time(time)),
            };
            let mut part = Part::new(Role::ListBoxOption, label, line.draw(ui));
            part.facts.selected = Some(chosen == Some(time));
            part.facts.current = row == index;
            part.on_press(Event::Time(time)).into()
        });
        let rows = container(Column::with_children(lines)).padding(EDGE);
        let area = ui.bare_scroll(rows).id(ids.list.clone());
        let words = Words::of(&ui.locale);
        Part::new(
            Role::ListBox,
            words.choose_time,
            container(area).width(TIMES).height(HEIGHT),
        )
        .keys(ui, |named| {
            let moves = key(named).is_some_and(|key| !matches!(key, Key::Left | Key::Right));
            moves.then_some(Event::TimeKey(named))
        })
        .without_ring()
        .id(ids.times.clone())
        .into()
    }

    /// Sınırların izin verdiği bugün.\
    /// Today, if the limits allow it.
    fn today(&self) -> Option<Date> {
        let (_, (first, last)) = self.own.day?;
        let today = now().0;
        let inside =
            first.is_none_or(|first| today >= first) && last.is_none_or(|last| today <= last);
        inside.then_some(today)
    }

    fn open(&self) -> Open {
        let (today, hour) = now();
        let (day, limits) = self.own.day.unwrap_or_default();
        let start = self.own.ui.locale.week_start;
        let time = self.own.time.flatten().unwrap_or(hour);
        Open {
            days: Days::new(day.unwrap_or(today), limits, start),
            row: time_row(time),
        }
    }

    /// Saat listesinde klavyenin durduğu satırı görünür kılar.\
    /// Makes the row the keyboard is on in the list of times visible.
    fn see(&self, list: &Id, row: usize, around: f32) -> Option<(Id, Rectangle)> {
        self.own.time?;
        let top = EDGE + row as f32 * size::BUTTON;
        let place = Rectangle {
            y: (top - around).max(0.0),
            height: size::BUTTON + around * 2.0,
            ..Rectangle::default()
        };
        Some((list.clone(), place))
    }

    fn update(&self, state: &mut State, event: Event, out: &mut Vec<Message>) -> Wish {
        let mut tell = |moment| {
            if !self.own.naming.locked {
                out.push((self.own.on_change)(moment));
            }
        };
        let first = if self.own.day.is_some() {
            state.ids.days.clone()
        } else {
            state.ids.times.clone()
        };
        let back = Wish::focus(self.id(&state.ids));
        match event {
            Event::Typed(input) => tell(Moment::Typed(input)),
            Event::Submit => out.extend(self.own.on_submit.clone()),
            Event::Toggle if state.open.is_none() => {
                let open = self.open();
                state.open = Some(open);
                return Wish {
                    focus: Some(first),
                    show: self.see(
                        &state.ids.list,
                        open.row,
                        (HEIGHT - size::BUTTON) / 2.0 - EDGE,
                    ),
                    ..Wish::NONE
                };
            }
            Event::Close | Event::Toggle => {
                state.open = None;
                return back;
            }
            Event::Away | Event::Focus(false) => state.open = None,
            Event::Focus(true) => {}
            Event::Blank => return Wish::focus(first),
            Event::DayKey(key) => {
                let Some(open) = &mut state.open else {
                    return Wish::NONE;
                };
                if let Some(day) = open.days.press(key, self.own.ui.rtl())
                    && open.days.allows(day)
                {
                    return self.update(state, Event::Day(day), out);
                }
            }
            Event::TimeKey(named) => {
                let Some(open) = &mut state.open else {
                    return Wish::NONE;
                };
                let last = times().count() - 1;
                open.row = match named {
                    Named::ArrowUp => open.row.checked_sub(1).unwrap_or(last),
                    Named::ArrowDown if open.row == last => 0,
                    Named::ArrowDown => open.row + 1,
                    Named::PageUp => open.row.saturating_sub(PAGE),
                    Named::PageDown => (open.row + PAGE).min(last),
                    Named::Home => 0,
                    Named::End => last,
                    _ => {
                        let time = times().nth(open.row).expect("listedeki saat");
                        return self.update(state, Event::Time(time), out);
                    }
                };
                return Wish {
                    show: self.see(&state.ids.list, open.row, 0.0),
                    ..Wish::NONE
                };
            }
            Event::Turn(months) => {
                if let Some(open) = &mut state.open {
                    open.days.turn(months);
                }
            }
            Event::Day(day) => {
                tell(Moment::Day(day));
                if self.own.time.is_none() {
                    state.open = None;
                    return back;
                }
                // Saat de seçilecekse pencere açık kalır ve klavye saatlere geçer.
                // If a time is to be chosen too, the window stays open and the keyboard moves to
                // the times.
                if let Some(open) = &mut state.open {
                    let start = self.own.ui.locale.week_start;
                    let limits = self.own.day.unwrap_or_default().1;
                    open.days = Days::new(day, limits, start);
                }
                return Wish::focus(state.ids.times.clone());
            }
            Event::Time(time) => {
                // Gün seçilmeden saate basılırsa bugün sayılır.
                // If a time is pressed before a day is chosen, today is meant.
                if let (Some((None, _)), Some(today)) = (self.own.day, self.today()) {
                    tell(Moment::Day(today));
                }
                tell(Moment::Time(time));
                state.open = None;
                return back;
            }
            Event::Clear => {
                tell(Moment::Clear);
                state.open = None;
                return back;
            }
            Event::Now => {
                let present = if self.own.day.is_none() {
                    Some(Event::Time(now().1))
                } else {
                    self.today().map(Event::Day)
                };
                if let Some(present) = present {
                    return self.update(state, present, out);
                }
            }
        }
        Wish::NONE
    }
}

impl<'a, Message: Clone + 'a> From<DateBox<'a, Message>> for Element<'a, Message> {
    fn from(own: DateBox<'a, Message>) -> Self {
        let shown = Rc::new(Shown { own });
        let view = Rc::clone(&shown);
        Local::new(
            shown.own.naming.id.clone(),
            || State {
                open: None,
                ids: Ids {
                    own: Id::unique(),
                    days: Id::unique(),
                    times: Id::unique(),
                    list: Id::unique(),
                },
            },
            move |state| view.view(state),
            move |state, event, out| shown.update(state, event, out),
        )
        .into()
    }
}
