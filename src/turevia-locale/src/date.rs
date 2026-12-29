//! Tarih ve yazımı.
//! The date and how it is written.

use std::fmt;
use std::str::FromStr;

use crate::letters::{is_invisible, plain_digits, trim};

/// Günün, ayın ve yılın sırası.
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

/// Dilin tarih yazımı.
/// How the language writes dates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateStyle {
    /// Parçaların sırası.
    /// The order of the parts.
    pub order: DateOrder,
    /// Parçaları ayıran işaret.
    /// The mark that separates the parts.
    pub separator: char,
}

/// Takvimde bulunan bir gün. Saklanan yazımı `2026-12-25` biçimindedir.
/// A day that exists in the calendar. It is stored in the form `2026-12-25`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: i32,
    month: u8,
    day: u8,
}

impl Date {
    /// Yılı 1 ile 9999 arasında olan gün; takvimde yoksa `None`.
    /// A day whose year is between 1 and 9999; `None` if it is not in the calendar.
    #[must_use]
    pub const fn new(year: i32, month: u8, day: u8) -> Option<Self> {
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let last = match month {
            1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
            4 | 6 | 9 | 11 => 30,
            2 if leap => 29,
            2 => 28,
            _ => return None,
        };
        if year < 1 || year > 9999 || day < 1 || day > last {
            return None;
        }
        Some(Self { year, month, day })
    }

    /// Yıl.
    /// Year.
    #[must_use]
    pub const fn year(self) -> i32 {
        self.year
    }

    /// Ay, 1 ile 12 arasında.
    /// Month, between 1 and 12.
    #[must_use]
    pub const fn month(self) -> u8 {
        self.month
    }

    /// Ayın günü.
    /// Day of the month.
    #[must_use]
    pub const fn day(self) -> u8 {
        self.day
    }

    /// Bu gün ötekinden sonra mı? `>` işaretinden farkı, sabitlerde de çalışmasıdır.
    /// Is this day after the other? Unlike the `>` sign, it also works in constants.
    #[must_use]
    pub const fn is_after(self, other: Self) -> bool {
        self.rank() > other.rank()
    }

    const fn rank(self) -> i32 {
        self.year * 10_000 + self.month as i32 * 100 + self.day as i32
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// Yazı, saklanan tarih biçiminde değil.
/// The text is not in the form in which dates are stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseDateError;

impl fmt::Display for ParseDateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("tarih YYYY-AA-GG biçiminde değil")
    }
}

impl std::error::Error for ParseDateError {}

impl FromStr for Date {
    type Err = ParseDateError;

    /// Yalnız saklanan biçimi okur: `2026-12-25`.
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
    /// Günün bu dildeki yazımı.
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

    /// Tarihin parçalarını ayırabilen karakter mi?
    /// Can the character separate the parts of a date?
    #[must_use]
    pub fn is_separator(self, letter: char) -> bool {
        letter == self.separator || matches!(letter, '.' | '/' | '-') || letter.is_whitespace()
    }

    /// Yazılan gün; ayırıcının hangisi olduğuna bakılmaz, sıra dilin sırasıdır.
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

/// Yalnız rakamlardan oluşan sayı; `+5` gibi işaretli yazıyı kabul etmez.
/// A number made only of digits; it does not accept signed text such as `+5`.
fn number(text: &str) -> Option<u16> {
    text.chars()
        .all(|letter| letter.is_ascii_digit())
        .then(|| text.parse().ok())?
}

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn only_days_in_the_calendar_exist() {
        assert!(Date::new(2024, 2, 29).is_some() && Date::new(2000, 2, 29).is_some());
        assert!(Date::new(0, 1, 1).is_none() && Date::new(10_000, 1, 1).is_none());
    }
}
