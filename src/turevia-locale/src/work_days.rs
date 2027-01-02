//! İş günü hesabı.\
//! Counting work days.

use std::collections::BTreeSet;

use crate::{Date, Weekday};

/// Art arda bu kadar gün tatilse iş günü yok sayılır.\
/// If this many days in a row are off, there is taken to be no work day.
const LONGEST_BREAK: i32 = 1_000;

/// Bir kurumun çalıştığı günler: hafta sonu ve tatiller. Vade, teslim ve izin günü bununla
/// hesaplanır.\
/// The days an institution works: its weekend and its holidays. Due dates, deliveries and days of
/// leave are counted with it.
///
/// ```
/// use turevia_locale::{Date, WorkDays};
///
/// // Dini bayramların günü her yıl değişir; onları kurum ekler.
/// // Religious holidays move every year; the institution adds them.
/// let bayram = Date::new(2027, 3, 9).unwrap();
/// let days = WorkDays::turkish().holiday(bayram);
///
/// // 8 Mart 2027 pazartesidir; ertesi gün tatildir.
/// // 8 March 2027 is a Monday; the next day is a holiday.
/// let monday = Date::new(2027, 3, 8).unwrap();
/// assert_eq!(days.add(monday, 1), Date::new(2027, 3, 10));
///
/// // Otuz gün vadeli fatura çarşambaya denk gelir; tatile denk gelse sonraki iş gününe kayardı.
/// // An invoice due in thirty days falls on a Wednesday; on a holiday it would move to the next
/// // work day.
/// assert_eq!(days.due(monday, 30), Date::new(2027, 4, 7));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkDays {
    weekend: Vec<Weekday>,
    holidays: BTreeSet<Date>,
    yearly: BTreeSet<(u8, u8)>,
}

impl Default for WorkDays {
    fn default() -> Self {
        Self::new()
    }
}

impl WorkDays {
    /// Cumartesi ve pazar dışında her gün; tatil yoktur.\
    /// Every day except Saturday and Sunday; there are no holidays.
    #[must_use]
    pub fn new() -> Self {
        Self {
            weekend: vec![Weekday::Saturday, Weekday::Sunday],
            holidays: BTreeSet::new(),
            yearly: BTreeSet::new(),
        }
    }

    /// Türkiye: cumartesi, pazar ve günü değişmeyen resmi tatiller. Dini bayramlar her yıl kaydığı
    /// için yoktur; [`holiday`](Self::holiday) ile ekleyin.\
    /// Türkiye: Saturday, Sunday and the public holidays whose day does not change. Religious
    /// holidays move every year and are not included; add them with [`holiday`](Self::holiday).
    #[must_use]
    pub fn turkish() -> Self {
        let fixed = [(1, 1), (4, 23), (5, 1), (5, 19), (7, 15), (8, 30), (10, 29)];
        Self {
            yearly: fixed.into(),
            ..Self::new()
        }
    }

    /// Hafta sonu günlerini değiştirir; örneğin cuma ve cumartesi ya da yalnız pazar.\
    /// Changes the days of the weekend; for example Friday and Saturday, or only Sunday.
    #[must_use]
    pub fn weekend(mut self, days: &[Weekday]) -> Self {
        self.weekend = days.to_vec();
        self
    }

    /// Bir güne özgü tatil ekler.\
    /// Adds a holiday on one day.
    #[must_use]
    pub fn holiday(mut self, day: Date) -> Self {
        self.holidays.insert(day);
        self
    }

    /// Her yıl aynı gün yinelenen tatil ekler; örneğin kuruluş günü.\
    /// Adds a holiday that comes back on the same day every year; for example the founding day.
    #[must_use]
    pub fn yearly(mut self, month: u8, day: u8) -> Self {
        self.yearly.insert((month, day));
        self
    }

    /// O gün çalışılıyor mu?\
    /// Is that day a work day?
    #[must_use]
    pub fn is_work_day(&self, day: Date) -> bool {
        !self.weekend.contains(&day.weekday())
            && !self.yearly.contains(&(day.month(), day.day()))
            && !self.holidays.contains(&day)
    }

    /// Gün iş günüyse kendisi, değilse sonraki iş günü. Hiç iş günü yoksa veya takvim biterse
    /// `None`.\
    /// The day itself if it is a work day, otherwise the next one. `None` if there is no work day
    /// or the calendar ends.
    #[must_use]
    pub fn on_or_after(&self, day: Date) -> Option<Date> {
        self.find(day, 1)
    }

    /// Verilen sayıda iş günü sonrası, eksi sayıda öncesi. Başlangıç günü sayılmaz; sıfır günün
    /// kendisini verir. Hiç iş günü yoksa veya takvim biterse `None`.\
    /// That many work days later, or earlier for a negative count. The first day is not counted;
    /// zero gives the day itself. `None` if there is no work day or the calendar ends.
    #[must_use]
    pub fn add(&self, day: Date, count: i32) -> Option<Date> {
        let step = count.signum();
        (0..count.unsigned_abs()).try_fold(day, |day, _| self.find(day.add_days(step)?, step))
    }

    /// Vade günü: takvimde verilen gün sayısı kadar sonrası; tatile denk gelirse sonraki iş
    /// günü.\
    /// The due date: that many calendar days later; the next work day if it falls on a holiday.
    #[must_use]
    pub fn due(&self, day: Date, days: i32) -> Option<Date> {
        self.on_or_after(day.add_days(days)?)
    }

    /// `from` gününden sonra başlayıp `to` günüyle biten iş günlerinin sayısı; `to` önceyse eksi
    /// olur.\
    /// The number of work days that start after `from` and end with `to`; negative if `to` is
    /// earlier.
    ///
    /// ```
    /// use turevia_locale::{Date, WorkDays};
    ///
    /// // Cumadan pazartesiye bir iş günü vardır.
    /// // From Friday to Monday there is one work day.
    /// let (friday, monday) = (Date::new(2027, 1, 8).unwrap(), Date::new(2027, 1, 11).unwrap());
    /// assert_eq!(WorkDays::new().between(friday, monday), 1);
    /// assert_eq!(WorkDays::new().between(monday, friday), -1);
    /// ```
    #[must_use]
    pub fn between(&self, from: Date, to: Date) -> i32 {
        let length = to.number() - from.number();
        let step = length.signum();
        let days = (1..=length.abs()).filter_map(|index| from.add_days(index * step));
        let count = days.filter(|day| self.is_work_day(*day)).count();
        step * i32::try_from(count).unwrap_or(i32::MAX)
    }

    fn find(&self, day: Date, step: i32) -> Option<Date> {
        (0..LONGEST_BREAK)
            .map_while(|index| day.add_days(index * step))
            .find(|day| self.is_work_day(*day))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(month: u8, day: u8) -> Date {
        Date::new(2027, month, day).unwrap()
    }

    /// Vade ve teslim günü tatile düşmemeli. Hafta sonundan, resmi tatilden ve kurumun tatilinden
    /// ileri ve geri sayılır.
    /// A due date or a delivery must not fall on a day off. Days are counted forward and back over
    /// a weekend, a public holiday and a holiday of the institution.
    #[test]
    fn days_off_are_skipped() {
        let days = WorkDays::turkish();
        // 23 Nisan 2027 cumadır.
        // 23 April 2027 is a Friday.
        assert_eq!(days.add(day(4, 22), 1), Some(day(4, 26)));
        assert_eq!(days.add(day(4, 26), -1), Some(day(4, 22)));
        assert_eq!(days.add(day(4, 23), 0), Some(day(4, 23)));
        assert_eq!(days.on_or_after(day(4, 23)), Some(day(4, 26)));
        assert_eq!(days.due(day(3, 24), 30), Some(day(4, 26)));
        assert_eq!(days.between(day(4, 22), day(4, 26)), 1);

        let own = days.holiday(day(4, 26)).yearly(4, 27);
        assert_eq!(own.add(day(4, 22), 1), Some(day(4, 28)));
        assert!(!own.is_work_day(Date::new(2028, 4, 27).unwrap()));

        let gulf = WorkDays::new().weekend(&[Weekday::Friday, Weekday::Saturday]);
        assert_eq!(gulf.add(day(4, 22), 1), Some(day(4, 25)));
    }

    /// Saymak ve eklemek birbirini tutmalı, çalışılmayan takvim programı kilitlememeli. Bir yılın
    /// günleri eklenip sayılır; her günü tatil olan kurum ve takvimin sonu denenir.
    /// Counting and adding must agree, and a calendar without work days must not hang the program.
    /// Days of a year are added and counted; an institution that never works and the end of the
    /// calendar are tried.
    #[test]
    fn counting_agrees_with_adding() {
        let days = WorkDays::turkish();
        for count in -300..=300 {
            let end = days.add(day(6, 15), count).unwrap();
            assert_eq!(days.between(day(6, 15), end), count);
        }
        let never = WorkDays::new().weekend(&Weekday::ALL);
        assert_eq!(never.add(day(1, 1), 1), None);
        let last = Date::new(9999, 12, 31).unwrap();
        assert_eq!(days.add(last, 1), None);
    }
}
