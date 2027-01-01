//! Tarih ve yazımı.\
//! The date and how it is written.

use std::fmt;
use std::str::FromStr;

use crate::letters::{is_invisible, plain_digits, trim};

/// Günün, ayın ve yılın sırası.\
/// The order of day, month and year.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateOrder {
    /// 25.12.2026
    DayMonthYear,
    /// 12/25/2026
    MonthDayYear,
    /// 2026-12-25
    YearMonthDay,
}

/// Dilin tarih yazımı.\
/// How the language writes dates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateStyle {
    /// Parçaların sırası.\
    /// The order of the parts.
    pub order: DateOrder,
    /// Parçaları ayıran işaret.\
    /// The mark that separates the parts.
    pub separator: char,
}

/// Takvimde bulunan bir gün. Saklanan yazımı `2026-12-25` biçimindedir.\
/// A day that exists in the calendar. It is stored in the form `2026-12-25`.
///
/// ```
/// use turevia_locale::{Date, Weekday};
///
/// let day = Date::new(2026, 12, 25).unwrap();
/// assert_eq!(day.weekday(), Weekday::Friday);
/// assert_eq!(day.add_days(7).unwrap().to_string(), "2027-01-01");
/// assert_eq!(Date::new(2026, 2, 30), None);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: i32,
    month: u8,
    day: u8,
}

impl Date {
    /// Yılı 1 ile 9999 arasında olan gün; takvimde yoksa `None`.\
    /// A day whose year is between 1 and 9999; `None` if it is not in the calendar.
    #[must_use]
    pub const fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        if year < 1 || year > 9999 || day < 1 || day > Self::days_in_month(year, month) {
            return None;
        }
        Some(Self { year, month, day })
    }

    /// Yıl.\
    /// Year.
    #[must_use]
    pub const fn year(self) -> i32 {
        self.year
    }

    /// Ay, 1 ile 12 arasında.\
    /// Month, between 1 and 12.
    #[must_use]
    pub const fn month(self) -> u8 {
        self.month
    }

    /// Ayın günü.\
    /// Day of the month.
    #[must_use]
    pub const fn day(self) -> u8 {
        self.day
    }

    /// Bu gün ötekinden sonra mı? `>` işaretinden farkı, sabitlerde de çalışmasıdır.\
    /// Is this day after the other? Unlike the `>` sign, it also works in constants.
    #[must_use]
    pub const fn is_after(self, other: Self) -> bool {
        self.rank() > other.rank()
    }

    const fn rank(self) -> i32 {
        self.year * 10_000 + self.month as i32 * 100 + self.day as i32
    }
}

/// Haftanın günü.\
/// Day of the week.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Weekday {
    /// Pazartesi.\
    /// Monday.
    Monday,
    /// Salı.\
    /// Tuesday.
    Tuesday,
    /// Çarşamba.\
    /// Wednesday.
    Wednesday,
    /// Perşembe.\
    /// Thursday.
    Thursday,
    /// Cuma.\
    /// Friday.
    Friday,
    /// Cumartesi.\
    /// Saturday.
    Saturday,
    /// Pazar.\
    /// Sunday.
    Sunday,
}

impl Weekday {
    /// Pazartesiden başlayarak bütün günler.\
    /// All days, starting from Monday.
    pub const ALL: [Self; 7] = [
        Self::Monday,
        Self::Tuesday,
        Self::Wednesday,
        Self::Thursday,
        Self::Friday,
        Self::Saturday,
        Self::Sunday,
    ];

    /// Bu günle başlayan hafta.\
    /// The week that starts with this day.
    #[must_use]
    pub fn week(self) -> [Self; 7] {
        let mut week = Self::ALL;
        week.rotate_left(self as usize);
        week
    }
}

/// 1 Ocak 0001'den önceki günlerin sayısı; bütün hesaplar bu sayıyla yapılır.\
/// The number of days before 1 January 0001; all calculations use this number.
const fn days_before_year(year: i32) -> i32 {
    let past = year - 1;
    past * 365 + past / 4 - past / 100 + past / 400
}

impl Date {
    /// Ayın gün sayısı; ay 1 ile 12 arasında değilse 0.\
    /// The number of days in the month; 0 if the month is not between 1 and 12.
    #[must_use]
    pub const fn days_in_month(year: i32, month: u8) -> u8 {
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if leap => 29,
            2 => 28,
            _ => 0,
        }
    }

    /// 1 Ocak 0001 için 0 olan gün sırası.\
    /// The order of the day, 0 for 1 January 0001.
    #[must_use]
    pub fn number(self) -> i32 {
        let months = (1..self.month).map(|month| i32::from(Self::days_in_month(self.year, month)));
        days_before_year(self.year) + months.sum::<i32>() + i32::from(self.day) - 1
    }

    /// Haftanın hangi günü olduğu.\
    /// Which day of the week it is.
    #[must_use]
    pub fn weekday(self) -> Weekday {
        // 1 Ocak 0001 pazartesidir.
        // 1 January 0001 is a Monday.
        Weekday::ALL[self.number().rem_euclid(7) as usize]
    }

    /// Verilen gün sayısı kadar sonrası, eksi sayıda öncesi. Takvimin dışına çıkarsa `None`.\
    /// The day that many days later, or earlier for a negative count. `None` outside the calendar.
    #[must_use]
    pub fn add_days(self, days: i32) -> Option<Self> {
        let number = self.number().checked_add(days)?;
        if !(0..days_before_year(10_000)).contains(&number) {
            return None;
        }
        let mut year = number / 366 + 1;
        while days_before_year(year + 1) <= number {
            year += 1;
        }
        let (mut month, mut rest) = (1, number - days_before_year(year));
        while rest >= i32::from(Self::days_in_month(year, month)) {
            rest -= i32::from(Self::days_in_month(year, month));
            month += 1;
        }
        Self::new(year, month, u8::try_from(rest + 1).ok()?)
    }

    /// Verilen ay sayısı kadar sonrası. Gün o ayda yoksa ayın son günü alınır.\
    /// The day that many months later. If the month lacks the day, its last day is taken.
    #[must_use]
    pub fn add_months(self, months: i32) -> Option<Self> {
        let total = (self.year * 12 + i32::from(self.month) - 1).checked_add(months)?;
        let (year, month) = (total.div_euclid(12), total.rem_euclid(12) as u8 + 1);
        Self::new(year, month, self.day.min(Self::days_in_month(year, month)))
    }

    /// Bu günün ayını gösteren haftalar. Öteki ayların günleri de yerindedir; takvimin dışında
    /// kalan gün `None` olur.\
    /// The weeks that show the month of this day. Days of other months are in place too; a day
    /// outside the calendar is `None`.
    #[must_use]
    pub fn month_weeks(self, start: Weekday) -> Vec<[Option<Self>; 7]> {
        let first = Self { day: 1, ..self };
        let before = (first.weekday() as i32 - start as i32).rem_euclid(7);
        let days = before + i32::from(Self::days_in_month(self.year, self.month));
        (0..(days + 6) / 7)
            .map(|week| std::array::from_fn(|day| first.add_days(week * 7 + day as i32 - before)))
            .collect()
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// Yazı, saklanan `2026-12-25` biçiminde değil. Yazısı çevrilmiş bir cümle değil, `invalid_date`
/// kısa kodudur; kullanıcıya gösterilecek cümleyi uygulama seçer.\
/// The text is not in the stored form `2026-12-25`. Its text is not a translated sentence but the
/// short code `invalid_date`; the app chooses the sentence shown to the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseDateError;

impl fmt::Display for ParseDateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("invalid_date")
    }
}

impl std::error::Error for ParseDateError {}

impl FromStr for Date {
    type Err = ParseDateError;

    /// Yalnız saklanan biçimi okur: `2026-12-25`.\
    /// Reads only the stored form: `2026-12-25`.
    fn from_str(text: &str) -> Result<Self, ParseDateError> {
        let style = DateStyle {
            order: DateOrder::YearMonthDay,
            separator: '-',
        };
        style
            .parse(text)
            .filter(|date| date.to_string() == text)
            .ok_or(ParseDateError)
    }
}

impl DateStyle {
    /// Günün bu dildeki yazımı.\
    /// The day as this language writes it.
    #[must_use]
    pub fn format(self, date: Date) -> String {
        let Date { year, month, day } = date;
        let mark = self.separator;
        match self.order {
            DateOrder::DayMonthYear => format!("{day:02}{mark}{month:02}{mark}{year:04}"),
            DateOrder::MonthDayYear => format!("{month:02}{mark}{day:02}{mark}{year:04}"),
            DateOrder::YearMonthDay => format!("{year:04}{mark}{month:02}{mark}{day:02}"),
        }
    }

    /// Tarihin parçalarını ayırabilen karakter mi?\
    /// Can the character separate the parts of a date?
    #[must_use]
    pub fn is_separator(self, letter: char) -> bool {
        letter == self.separator || matches!(letter, '.' | '/' | '-') || letter.is_whitespace()
    }

    /// Yazılan gün; ayırıcının hangisi olduğuna bakılmaz, sıra dilin sırasıdır.\
    /// The day written; which separator is used does not matter, the order is that of the language.
    #[must_use]
    pub fn parse(self, text: &str) -> Option<Date> {
        let mut text = plain_digits(trim(text));
        text.retain(|letter| !is_invisible(letter));
        if !text.starts_with(|letter: char| letter.is_ascii_digit()) {
            return None;
        }
        let parts: Vec<&str> = text
            .split(|letter| self.is_separator(letter))
            .filter(|part| !part.is_empty())
            .collect();
        let [first, second, third] = parts[..] else {
            return None;
        };
        let (year, month, day) = match self.order {
            DateOrder::DayMonthYear => (third, second, first),
            DateOrder::MonthDayYear => (third, first, second),
            DateOrder::YearMonthDay => (first, second, third),
        };
        if year.len() != 4 || month.len() > 2 || day.len() > 2 {
            return None;
        }
        Date::new(
            number(year)?.into(),
            number(month)?.try_into().ok()?,
            number(day)?.try_into().ok()?,
        )
    }
}

/// Yalnız rakamlardan oluşan sayı; `+5` gibi işaretli yazıyı kabul etmez.\
/// A number made only of digits; it does not accept signed text such as `+5`.
fn number(text: &str) -> Option<u16> {
    text.chars()
        .all(|letter| letter.is_ascii_digit())
        .then(|| text.parse().ok())?
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Saklanan tarih her dilde aynı okunmalı; yoksa dil değişince kayıt bozulur. Gün yazılıp geri
    /// okunur, eksik haneli ve yerel yazımların reddedildiğine bakılır.
    /// A stored date must read the same in every language; otherwise records break when the
    /// language changes. A day is written and read back, and short and local styles are seen to be
    /// refused.
    #[test]
    fn dates_are_stored_as_year_month_day() {
        let day = Date::new(2026, 1, 5).unwrap();
        assert_eq!(day.to_string(), "2026-01-05");
        assert_eq!("2026-01-05".parse(), Ok(day));
        for text in [
            "2026-1-5",
            "2026-02-30",
            "05.01.2026",
            "2026-01-05 ",
            "+026-01-05",
            "",
        ] {
            assert_eq!(text.parse::<Date>(), Err(ParseDateError), "{text}");
        }
    }

    fn day(text: &str) -> Date {
        text.parse().unwrap()
    }

    /// Ay sonu, artık yıl ve takvimin iki ucu yanlış hesaplanırsa süreler kayar. Bilinen günlere
    /// gün ve ay eklenip çıkarılır, takvimin dışına çıkınca sonuç beklenmez.
    /// If month ends, leap years and the two ends of the calendar are miscounted, time limits
    /// shift. Days and months are added to and taken from known days, and no result is expected
    /// past the calendar.
    #[test]
    fn days_and_months_are_counted_on_the_calendar() {
        assert_eq!(day("2026-12-25").weekday(), Weekday::Friday);
        assert_eq!(day("2000-01-01").weekday(), Weekday::Saturday);
        for (from, days, to) in [
            ("2026-12-31", 1, "2027-01-01"),
            ("2024-03-01", -1, "2024-02-29"),
            ("0001-01-01", 3_652_058, "9999-12-31"),
            ("9999-12-31", -3_652_058, "0001-01-01"),
        ] {
            assert_eq!(day(from).add_days(days), Some(day(to)), "{from} {days}");
        }
        assert_eq!(day("9999-12-31").add_days(1), None);
        assert_eq!(day("0001-01-01").add_days(-1), None);
        assert_eq!(day("2026-01-31").add_months(1), Some(day("2026-02-28")));
        assert_eq!(day("2026-01-31").add_months(-2), Some(day("2025-11-30")));
        assert_eq!(day("9999-12-01").add_months(1), None);
    }

    /// Takvimde gün yanlış haftanın altında görünmemeli. Aynı ay pazartesi ve pazar başlangıcıyla
    /// bölünür, ilk ve son kutudaki günlere bakılır.
    /// A day must not appear under the wrong week in the calendar. The same month is split starting
    /// on Monday and on Sunday, and the days in the first and last box are checked.
    #[test]
    fn a_month_is_split_into_weeks() {
        let weeks = day("2026-12-25").month_weeks(Weekday::Monday);
        assert_eq!(weeks.len(), 5);
        assert_eq!(weeks[0][0], Some(day("2026-11-30")));
        assert_eq!(weeks[4][6], Some(day("2027-01-03")));
        let weeks = day("2026-12-25").month_weeks(Weekday::Sunday);
        assert_eq!(weeks[0][0], Some(day("2026-11-29")));
        assert_eq!(day("0001-01-01").month_weeks(Weekday::Sunday)[0][0], None);
        assert_eq!(Weekday::Sunday.week()[1], Weekday::Monday);
    }

    /// Takvimde olmayan gün hiçbir yerde oluşamamalı; bütün tarih işleri buna güvenir. Artık
    /// yıllar, ay sonları ve yılın sınırları kurulmaya çalışılır.
    /// A day that is not in the calendar must never come into being; all date work relies on this.
    /// Leap years, month ends and the limits of the year are tried.
    #[test]
    fn only_days_in_the_calendar_exist() {
        assert!(Date::new(2024, 2, 29).is_some() && Date::new(2000, 2, 29).is_some());
        assert!(Date::new(0, 1, 1).is_none() && Date::new(10_000, 1, 1).is_none());
    }
}
