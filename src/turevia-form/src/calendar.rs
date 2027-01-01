//! Gün seçilen takvim.\
//! The calendar for choosing a day.

use turevia_locale::{Date, Weekday};

use crate::Key;

/// Takvimin üstünde durduğu gün ve seçilebilen günler.\
/// The day the calendar is on and the days that can be chosen.
///
/// ```
/// use turevia_form::{Calendar, Key};
/// use turevia_locale::{Date, Weekday};
///
/// let day = |day| Date::new(2026, 12, day).unwrap();
/// let mut calendar = Calendar::new(day(24), (None, Some(day(25))), Weekday::Monday);
/// calendar.press(Key::Right, false);
/// calendar.press(Key::Right, false);
/// assert_eq!(calendar.day(), day(25));
/// assert!(!calendar.allows(day(26)));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Calendar {
    day: Date,
    first: Option<Date>,
    last: Option<Date>,
    start: Weekday,
}

impl Calendar {
    /// Takvimi verilen günde açar; gün sınırın dışındaysa en yakın sınırda açılır.\
    /// Opens the calendar on the given day, or on the nearest limit if the day is outside.
    #[must_use]
    pub fn new(day: Date, (first, last): (Option<Date>, Option<Date>), start: Weekday) -> Self {
        let mut calendar = Self {
            day,
            first,
            last,
            start,
        };
        calendar.go(Some(day));
        calendar
    }

    /// Klavyenin üstünde durduğu gün; görünen ay da onunkidir.\
    /// The day the keyboard is on; the month shown is its month.
    #[must_use]
    pub fn day(&self) -> Date {
        self.day
    }

    /// Görünen ayın haftaları.\
    /// The weeks of the month shown.
    #[must_use]
    pub fn weeks(&self) -> Vec<[Option<Date>; 7]> {
        self.day.month_weeks(self.start)
    }

    /// Haftanın günleri, dilin ilk gününden başlayarak.\
    /// The days of the week, starting from the language's first day.
    #[must_use]
    pub fn weekdays(&self) -> [Weekday; 7] {
        self.start.week()
    }

    /// Gün seçilebilir mi?\
    /// Can the day be chosen?
    #[must_use]
    pub fn allows(&self, day: Date) -> bool {
        self.first.is_none_or(|first| day >= first) && self.last.is_none_or(|last| day <= last)
    }

    /// Verilen ay kadar ileri, eksi sayıda geri gider.\
    /// Goes that many months forward, or back for a negative count.
    pub fn turn(&mut self, months: i32) {
        self.go(self.day.add_months(months));
    }

    /// Verilen yöndeki ayda seçilebilen gün var mı? Yoksa ay düğmesi pasiftir.\
    /// Does the month in the given direction have a day that can be chosen? If not, its button is
    /// disabled.
    #[must_use]
    pub fn can_turn(&self, months: i32) -> bool {
        let mut there = *self;
        there.turn(months);
        (there.day.year(), there.day.month()) != (self.day.year(), self.day.month())
    }

    /// Tuşa basıldı. Seçilen günü verir; oklar gün ve hafta, sayfa tuşları ay değiştirir.\
    /// A key was pressed. Gives the chosen day; arrows change the day and week, page keys the month.
    pub fn press(&mut self, key: Key, rtl: bool) -> Option<Date> {
        let column = (self.day.weekday() as i32 - self.start as i32).rem_euclid(7);
        let days = match key {
            Key::Up => -7,
            Key::Down => 7,
            Key::Left if rtl => 1,
            Key::Right if rtl => -1,
            Key::Left => -1,
            Key::Right => 1,
            Key::Home => -column,
            Key::End => 6 - column,
            Key::PageUp | Key::PageDown => {
                self.turn(if key == Key::PageUp { -1 } else { 1 });
                return None;
            }
            Key::Enter => return Some(self.day),
            Key::Escape => return None,
        };
        self.go(self.day.add_days(days));
        None
    }

    fn go(&mut self, day: Option<Date>) {
        let Some(mut day) = day else { return };
        if let Some(last) = self.last {
            day = day.min(last);
        }
        if let Some(first) = self.first {
            day = day.max(first);
        }
        self.day = day;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(text: &str) -> Date {
        text.parse().unwrap()
    }

    /// Neyi: takvimde tuşlarla gezilmesi ve izin verilen günlerin dışına çıkılmaması. Niçin: sınır
    /// dışı gün seçilirse form ancak sonradan hata verir. Nasıl: günler, haftalar ve aylar iki
    /// yönde gezilir; sınırda durduğuna bakılır.
    /// What: keys walk the days and stay inside the limits. Why: if a day outside could be chosen,
    /// the form would show an error only later. How: days, weeks and months are walked in both
    /// directions and the walk must stop at the limits.
    #[test]
    fn keys_walk_the_days_and_stay_inside_the_limits() {
        let limits = (Some(day("2026-12-10")), Some(day("2027-02-05")));
        let mut calendar = Calendar::new(day("2026-01-01"), limits, Weekday::Monday);
        assert_eq!(calendar.day(), day("2026-12-10"));
        assert!(!calendar.can_turn(-1) && calendar.can_turn(1));
        for (key, rtl, there) in [
            (Key::Right, false, "2026-12-11"),
            (Key::Right, true, "2026-12-10"),
            (Key::Down, false, "2026-12-17"),
            (Key::Home, false, "2026-12-14"),
            (Key::End, false, "2026-12-20"),
            (Key::PageDown, false, "2027-01-20"),
            (Key::PageDown, false, "2027-02-05"),
        ] {
            assert_eq!(calendar.press(key, rtl), None);
            assert_eq!(calendar.day(), day(there), "{key:?}");
        }
        assert_eq!(calendar.press(Key::Enter, false), Some(day("2027-02-05")));
        assert!(!calendar.allows(day("2027-02-06")));
        assert_eq!(calendar.weeks()[0][0], Some(day("2027-02-01")));
    }
}
