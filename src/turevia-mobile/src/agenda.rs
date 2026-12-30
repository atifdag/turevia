//! Olay takvimini telefonun ekranına açar.
//! Opens the event calendar to the phone's screen.

use std::sync::{Mutex, MutexGuard, PoisonError};

use turevia_locale::{Date, Locale};
use turevia_messages::{CalendarWords, Words};
use turevia_screens::{Agenda, DayName, Event, Strip};

use crate::chart::number;
use crate::people::{counted, given, series};
use crate::{Day, Language};

/// Bir günde çizilen en çok olay.
/// The greatest number of events drawn on a day.
const MOST: usize = 3;

/// Takvimde görünen ay ve seçili günün olayları.
/// The month seen in the calendar and the events of the chosen day.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AgendaMonth {
    /// Ayın adı ve yılı.
    /// The name of the month and the year.
    pub title: String,
    /// Haftanın günlerinin kısa adları.
    /// The short names of the days of the week.
    pub weekdays: Vec<String>,
    /// Haftalar.
    /// The weeks.
    pub weeks: Vec<AgendaWeek>,
    /// Seçili günün adı.
    /// The name of the chosen day.
    pub day: String,
    /// Seçili günün olayları.
    /// The events of the chosen day.
    pub events: Vec<AgendaEvent>,
}

/// Takvimin bir haftası.
/// A week of the calendar.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AgendaWeek {
    /// Günleri.
    /// Its days.
    pub days: Vec<AgendaDay>,
    /// Olayların bu haftadaki parçaları.
    /// The parts of the events in this week.
    pub strips: Vec<AgendaStrip>,
}

/// Takvimin bir günü.
/// A day of the calendar.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AgendaDay {
    /// Gün.
    /// The day.
    pub day: Day,
    /// Görünen ayda mı?
    /// Is it in the month that is seen?
    pub inside: bool,
    /// Bugün mü?
    /// Is it today?
    pub today: bool,
    /// Seçili mi?
    /// Is it chosen?
    pub chosen: bool,
    /// Sığmayan olayların sayısı: “+2 daha”.
    /// The number of events that do not fit: “+2 more”.
    pub more: Option<String>,
    /// Ekran okuyucunun okuduğu.
    /// What the screen reader reads.
    pub told: String,
}

/// Olayın bir haftadaki parçası.
/// The part of an event in one week.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AgendaStrip {
    /// Olayın başlığı.
    /// The title of the event.
    pub title: String,
    /// Başladığı saat; bütün gün sürüyorsa veya önceki haftada başladıysa yoktur.
    /// The time it starts; none if it lasts the whole day or started in an earlier week.
    pub time: Option<String>,
    /// Renginin serideki yeri.
    /// The place of its color in the series.
    pub color: i32,
    /// Haftanın başladığı günü, 0 ile 6 arasında.
    /// The day of the week it starts on, from 0 to 6.
    pub from: i32,
    /// Haftanın bittiği günü.
    /// The day of the week it ends on.
    pub to: i32,
    /// Günün altındaki sırası.
    /// Its row below the day.
    pub lane: i32,
    /// Olay bu haftada mı başlıyor?
    /// Does the event start in this week?
    pub starts: bool,
    /// Olay bu haftada mı bitiyor?
    /// Does the event end in this week?
    pub ends: bool,
}

/// Seçili günün bir olayı.
/// An event of the chosen day.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AgendaEvent {
    /// Kısa adı.
    /// The short name.
    pub id: String,
    /// Başlığı.
    /// Its title.
    pub title: String,
    /// Ne zaman olduğu.
    /// When it is.
    pub when: String,
    /// Renginin serideki yeri.
    /// The place of its color in the series.
    pub color: i32,
}

/// Telefondaki olay takvimi. Uygulamanın Rust bölümü kurar, ekran çizer.
/// The event calendar on the phone. The Rust part of the app builds it and the screen draws it.
#[derive(Debug, uniffi::Object)]
pub struct PhoneAgenda {
    inner: Mutex<(Date, Vec<Event>)>,
    color: fn(&str) -> u8,
}

impl PhoneAgenda {
    /// Takvimi verilen günde açar; `color`, kısa adı verilen olayın rengini söyler.
    /// Opens the calendar on the given day; `color` tells the color of the event whose short name is
    /// given.
    #[must_use]
    pub const fn new(day: Date, events: Vec<Event>, color: fn(&str) -> u8) -> Self {
        Self {
            inner: Mutex::new((day, events)),
            color,
        }
    }

    /// Olayları değiştirir; seçili gün aynı kalır.
    /// Changes the events; the chosen day stays the same.
    pub fn fill(&self, events: Vec<Event>) {
        self.lock().1 = events;
    }

    fn lock(&self) -> MutexGuard<'_, (Date, Vec<Event>)> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn turned(&self, turn: impl FnOnce(&mut Agenda)) {
        let mut own = self.lock();
        let mut agenda = Agenda::new(own.0, turevia_locale::Weekday::Monday);
        turn(&mut agenda);
        own.0 = agenda.day();
    }

    fn strip(&self, strip: &Strip<'_>, locale: &Locale) -> AgendaStrip {
        let time = strip.event.times.filter(|_| strip.starts);
        AgendaStrip {
            title: strip.event.title.clone(),
            time: time.map(|(start, _)| locale.times.format(start)),
            color: series((self.color)(&strip.event.id)),
            from: number(strip.from),
            to: number(strip.to),
            lane: number(strip.lane),
            starts: strip.starts,
            ends: strip.ends,
        }
    }
}

#[uniffi::export]
impl PhoneAgenda {
    /// Seçili günün ayı.
    /// The month of the chosen day.
    pub fn month(&self, language: &Language, today: Day) -> AgendaMonth {
        let ((day, events), locale) = (&*self.lock(), language.locale());
        let (words, names) = (Words::of(&locale), CalendarWords::of(&locale));
        let agenda = Agenda::new(*day, locale.week_start);
        let today = given(Some(today));
        let name = |day: Date| today.map_or(DayName::On(day), |today| DayName::of(day, today));
        let weeks = agenda.weeks(events, MOST);
        let weeks = weeks.iter().map(|week| {
            let days = week.days.iter().zip(week.more);
            let days = days.map(|(one, more)| {
                let count = Agenda::on(events, *one).len();
                let count = counted(words.event_count, &locale, count);
                AgendaDay {
                    day: (*one).into(),
                    inside: agenda.holds(*one),
                    today: today == Some(*one),
                    chosen: one == day,
                    more: (more > 0).then(|| counted(words.more_events, &locale, more)),
                    told: format!("{}, {count}", DayName::On(*one).text(&locale)),
                }
            });
            AgendaWeek {
                days: days.collect(),
                strips: week
                    .strips
                    .iter()
                    .map(|one| self.strip(one, &locale))
                    .collect(),
            }
        });
        let own = Agenda::on(events, *day).into_iter();
        let own = own.map(|event| AgendaEvent {
            id: event.id.clone(),
            title: event.title.clone(),
            when: event.when(&locale),
            color: series((self.color)(&event.id)),
        });
        AgendaMonth {
            title: names.month(*day),
            weekdays: agenda
                .weekdays()
                .map(|day| names.short_day(day).to_owned())
                .into(),
            weeks: weeks.collect(),
            day: name(*day).text(&locale),
            events: own.collect(),
        }
    }

    /// Güne gider.
    /// Goes to the day.
    pub fn go(&self, day: Day) {
        if let Some(day) = day.date() {
            self.lock().0 = day;
        }
    }

    /// Verilen gün kadar ileri, eksi sayıda geri gider.
    /// Goes that many days forward, or back for a negative count.
    pub fn step(&self, days: i32) {
        self.turned(|agenda| agenda.step(days));
    }

    /// Verilen ay kadar ileri, eksi sayıda geri gider.
    /// Goes that many months forward, or back for a negative count.
    pub fn turn(&self, months: i32) {
        self.turned(|agenda| agenda.turn(months));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neyi: haftanın dile göre başlaması ve seçili günün olayları. Niçin: Arapçada hafta cumartesi
    /// başlar; yanlış başlarsa olay başka günün altında görünür. Nasıl: aynı takvim iki dilde
    /// istenir, olaylı güne gidilir.
    /// What: the week starts by the language, and the events of the chosen day. Why: in Arabic the week
    /// starts on Saturday; if it started wrong an event would be seen under another day. How: the same
    /// calendar is asked for in two languages, and a day with an event is opened.
    #[test]
    fn the_week_and_the_day_follow_the_language() {
        let day = |day| Date::new(2026, 12, day).unwrap();
        let fair = Event::days("fair", "Fuar", day(24), day(28));
        let agenda = PhoneAgenda::new(day(1), vec![fair], |_| 8);
        let month = |id| agenda.month(&crate::choose_language(id), day(25).into());
        let (turkish, arabic) = (month("tr"), month("ar"));
        assert_eq!(turkish.title, "Aralık 2026");
        assert_eq!(turkish.weeks[0].days[1].day, day(1).into());
        assert_eq!(arabic.weeks[0].days[3].day, day(1).into());
        let strips: Vec<_> = turkish.weeks.iter().flat_map(|week| &week.strips).collect();
        assert_eq!((strips[0].from, strips[0].to), (3, 6));
        assert_eq!((strips[1].starts, strips[1].ends), (false, true));
        assert!(turkish.events.is_empty());
        agenda.go(day(24).into());
        agenda.step(1);
        let today = month("tr");
        assert_eq!(
            (today.day.as_str(), today.events[0].when.as_str()),
            ("Bugün", "Tüm gün")
        );
        agenda.turn(1);
        assert_eq!(month("tr").title, "Ocak 2027");
    }
}
