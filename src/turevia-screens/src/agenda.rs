//! Olayların bir ayda gösterilmesi.\
//! Showing events in a month.

use turevia_locale::{Date, DateTime, Locale, Time, Weekday};
use turevia_messages::Words;

/// Takvimdeki bir olay.\
/// An event in the calendar.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Event {
    /// Değişmeyen kısa adı.\
    /// Its short name that never changes.
    pub id: String,
    /// Başlığı.\
    /// Its title.
    pub title: String,
    /// Başladığı gün.\
    /// The day it starts.
    pub first: Date,
    /// Bittiği gün.\
    /// The day it ends.
    pub last: Date,
    /// Başladığı ve bittiği saat; bütün gün sürüyorsa yoktur.\
    /// The times it starts and ends; none if it lasts the whole day.
    pub times: Option<(Time, Time)>,
}

impl Event {
    /// Bir veya birkaç gün süren olay. Günler ters verilirse yerleri değişir.\
    /// An event that lasts one or more days. Days given in reverse are swapped.
    pub fn days(id: impl Into<String>, title: impl Into<String>, first: Date, last: Date) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            first: first.min(last),
            last: first.max(last),
            times: None,
        }
    }

    /// Saatleri belli olay.\
    /// An event with known times.
    pub fn at(
        id: impl Into<String>,
        title: impl Into<String>,
        start: DateTime,
        end: DateTime,
    ) -> Self {
        let (start, end) = (start.min(end), start.max(end));
        Self {
            times: Some((start.time, end.time)),
            ..Self::days(id, title, start.date, end.date)
        }
    }

    /// Olay o gün sürüyor mu?\
    /// Does the event go on that day?
    #[must_use]
    pub fn is_on(&self, day: Date) -> bool {
        self.first <= day && day <= self.last
    }

    /// Ne zaman olduğu: saatleri veya “Tüm gün”.\
    /// When it is: its times or “All day”.
    #[must_use]
    pub fn when(&self, locale: &Locale) -> String {
        let time = |time| locale.times.format(time);
        match self.times {
            Some((start, end)) => format!("{} - {}", time(start), time(end)),
            None => Words::of(locale).all_day.to_owned(),
        }
    }
}

/// Olayın bir haftadaki parçası.\
/// The part of an event in one week.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Strip<'a> {
    /// Olay.\
    /// The event.
    pub event: &'a Event,
    /// Haftanın başladığı günü, 0 ile 6 arasında.\
    /// The day of the week it starts on, from 0 to 6.
    pub from: usize,
    /// Haftanın bittiği günü.\
    /// The day of the week it ends on.
    pub to: usize,
    /// Günün altındaki sırası.\
    /// Its row below the day.
    pub lane: usize,
    /// Olay bu haftada mı başlıyor?\
    /// Does the event start in this week?
    pub starts: bool,
    /// Olay bu haftada mı bitiyor?\
    /// Does the event end in this week?
    pub ends: bool,
}

/// Takvimin bir haftası.\
/// A week of the calendar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Week<'a> {
    /// Günleri; komşu ayın günleri de içindedir.\
    /// Its days, with the days of the neighbor months.
    pub days: [Date; 7],
    /// Görünen olaylar.\
    /// The events seen.
    pub strips: Vec<Strip<'a>>,
    /// Her günde sığmayan olay sayısı.\
    /// The number of events that do not fit on each day.
    pub more: [usize; 7],
}

/// Olay takviminin üstünde durduğu gün.\
/// The day the event calendar is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Agenda {
    day: Date,
    start: Weekday,
}

impl Agenda {
    /// Takvimi verilen günde, haftanın verilen ilk gününe göre açar.\
    /// Opens the calendar on the given day with the given first day of the week.
    #[must_use]
    pub const fn new(day: Date, start: Weekday) -> Self {
        Self { day, start }
    }

    /// Üstünde durulan gün; görünen ay onundur.\
    /// The day it is on; the month shown is its month.
    #[must_use]
    pub const fn day(&self) -> Date {
        self.day
    }

    /// Güne gider.\
    /// Goes to the day.
    pub const fn go(&mut self, day: Date) {
        self.day = day;
    }

    /// Verilen gün kadar ileri, eksi sayıda geri gider.\
    /// Goes that many days forward, or back for a negative count.
    pub fn step(&mut self, days: i32) {
        self.day = self.day.add_days(days).unwrap_or(self.day);
    }

    /// Verilen ay kadar ileri, eksi sayıda geri gider.\
    /// Goes that many months forward, or back for a negative count.
    pub fn turn(&mut self, months: i32) {
        self.day = self.day.add_months(months).unwrap_or(self.day);
    }

    /// Haftanın günleri, dilin ilk gününden başlayarak.\
    /// The days of the week, starting from the first day of the language.
    #[must_use]
    pub fn weekdays(&self) -> [Weekday; 7] {
        self.start.week()
    }

    /// Gün görünen ayda mı?\
    /// Is the day in the month shown?
    #[must_use]
    pub const fn holds(&self, day: Date) -> bool {
        self.day.year() == day.year() && self.day.month() == day.month()
    }

    /// Ayın haftaları. Bir günde en çok `most` olay görünür, kalanlar sayılır.\
    /// The weeks of the month. At most `most` events are seen on a day and the rest are counted.
    #[must_use]
    pub fn weeks<'a>(&self, events: &'a [Event], most: usize) -> Vec<Week<'a>> {
        let weeks = self.day.month_weeks(self.start);
        let days = weeks.iter().filter_map(|week| {
            let (at, day) = week
                .iter()
                .enumerate()
                .find_map(|(at, day)| Some((at, (*day)?)))?;
            let first = day.add_days(-i32::try_from(at).ok()?)?;
            let mut days = [first; 7];
            for (step, day) in days.iter_mut().enumerate() {
                *day = first.add_days(i32::try_from(step).ok()?)?;
            }
            Some(days)
        });
        days.map(|days| Self::week(days, events, most)).collect()
    }

    fn week(days: [Date; 7], events: &[Event], most: usize) -> Week<'_> {
        let mut own: Vec<&Event> = events
            .iter()
            .filter(|event| event.first <= days[6] && event.last >= days[0])
            .collect();
        // Önce başlayan üstte, aynı gün başlayanlarda uzun süren üsttedir.
        // The one that starts first is on top, and the longer one if they start on the same day.
        own.sort_by_key(|event| {
            let time = event.times.map(|times| times.0);
            (
                event.first.max(days[0]),
                std::cmp::Reverse(event.last.min(days[6])),
                time,
            )
        });
        let mut full: Vec<[bool; 7]> = Vec::new();
        let (mut strips, mut more) = (Vec::new(), [0; 7]);
        for event in own {
            let from = days.iter().position(|day| *day >= event.first).unwrap_or(0);
            let to = days.iter().rposition(|day| *day <= event.last).unwrap_or(6);
            let free = full
                .iter()
                .position(|lane| !lane[from..=to].contains(&true));
            let lane = free.unwrap_or_else(|| {
                full.push([false; 7]);
                full.len() - 1
            });
            full[lane][from..=to].fill(true);
            if lane >= most {
                more[from..=to].iter_mut().for_each(|count| *count += 1);
                continue;
            }
            strips.push(Strip {
                event,
                from,
                to,
                lane,
                starts: event.first >= days[0],
                ends: event.last <= days[6],
            });
        }
        Week { days, strips, more }
    }

    /// O gün süren olaylar; bütün gün sürenler başta, ötekiler saatine göre.\
    /// The events of that day; the ones lasting the whole day first, the others by time.
    #[must_use]
    pub fn on(events: &[Event], day: Date) -> Vec<&Event> {
        let mut own: Vec<_> = events.iter().filter(|event| event.is_on(day)).collect();
        own.sort_by_key(|event| (event.times.map(|times| times.0), event.first));
        own
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(day: u8) -> Date {
        Date::new(2026, 12, day).unwrap()
    }

    /// Haftayı aşan olay her haftada görünmeli, sığmayanlar sayıyla söylenmeli; yoksa kullanıcı
    /// olayı kaçırır. Uzun ve aynı güne düşen olaylar iki satırlık takvime yerleştirilir.
    /// An event longer than a week must be seen in every week, and those that do not fit must be
    /// counted; otherwise the user misses an event. Long events and events on the same day are
    /// placed in a calendar with two rows.
    #[test]
    fn long_event_is_cut_by_weeks_and_the_rest_is_counted() {
        let events = [
            Event::days("setup", "Kurulum", day(21), day(29)),
            Event::days("offer", "Teklif", day(25), day(29)),
            Event::days("a", "Yedek", day(25), day(25)),
            Event::days("b", "Bakım", day(25), day(25)),
        ];
        let agenda = Agenda::new(day(25), Weekday::Monday);
        let weeks = agenda.weeks(&events, 2);
        assert_eq!(weeks.len(), 5);
        assert_eq!(weeks[0].days[0], Date::new(2026, 11, 30).unwrap());
        let week = &weeks[3];
        let shown: Vec<_> = week
            .strips
            .iter()
            .map(|one| (one.event.id.as_str(), one.from, one.to, one.lane))
            .collect();
        assert_eq!(shown, [("setup", 0, 6, 0), ("offer", 4, 6, 1)]);
        assert!(week.strips[0].starts && !week.strips[0].ends);
        assert_eq!(week.more, [0, 0, 0, 0, 2, 0, 0]);
        assert!(!weeks[4].strips[0].starts && weeks[4].strips[0].ends);
    }

    /// Boşalan satır kullanılmazsa takvim gereksiz uzar ve olaylar gizlenir. Birbirine ucundan
    /// değen üç olay yerleştirilir, üçüncünün ilk satıra döndüğüne bakılır.
    /// If a free row is not used again, the calendar grows for nothing and events are hidden. Three
    /// events that touch at their ends are placed, and the third is seen to go back to the first
    /// row.
    #[test]
    fn free_lane_is_used_again() {
        let events = [
            Event::days("a", "A", day(1), day(2)),
            Event::days("b", "B", day(2), day(3)),
            Event::days("c", "C", day(3), day(4)),
        ];
        let weeks = Agenda::new(day(1), Weekday::Monday).weeks(&events, 3);
        let lanes: Vec<_> = weeks[0].strips.iter().map(|strip| strip.lane).collect();
        assert_eq!(lanes, [0, 1, 0]);
    }

    /// Günün listesi saat sırasıyla okunmalı, bütün gün süren üstte durmalı. Karışık sırada verilen
    /// olaylar istenir; bitişi başlangıcından önce olan olayın düzeldiğine de bakılır.
    /// The list of a day must read by time with whole-day events on top. Events given out of order
    /// are asked for; one that ends before it starts is also seen to be put right.
    #[test]
    fn day_starts_with_whole_day_events() {
        let time = |hour| DateTime::new(day(5), Time::new(hour, 0).unwrap());
        let events = [
            Event::at("late", "Geç", time(15), time(14)),
            Event::at("early", "Erken", time(9), time(10)),
            Event::days("all", "Gün", day(4), day(6)),
        ];
        let ids: Vec<_> = Agenda::on(&events, day(5))
            .iter()
            .map(|one| one.id.as_str())
            .collect();
        assert_eq!(ids, ["all", "early", "late"]);
        assert_eq!(events[0].times.unwrap().0.hour(), 14);
    }
}
