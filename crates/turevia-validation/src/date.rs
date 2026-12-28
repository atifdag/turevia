//! Tarih yazımı ve kuralı.

use std::fmt;
use std::str::FromStr;

use crate::letters::{caret_by, is_invisible, plain_digit, plain_digits, trim};
use crate::{Code, Error, Limit, Locale, Rule};

/// Günün, ayın ve yılın sırası.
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateStyle {
    /// Parçaların sırası.
    pub order: DateOrder,
    /// Parçaları ayıran işaret.
    pub separator: char,
}

/// Takvimde bulunan bir gün. Saklanan yazımı `2026-12-25` biçimindedir.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: i32,
    month: u8,
    day: u8,
}

impl Date {
    /// Yılı 1 ile 9999 arasında olan gün; takvimde yoksa `None`.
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
    #[must_use]
    pub const fn year(self) -> i32 {
        self.year
    }

    /// Ay, 1 ile 12 arasında.
    #[must_use]
    pub const fn month(self) -> u8 {
        self.month
    }

    /// Ayın günü.
    #[must_use]
    pub const fn day(self) -> u8 {
        self.day
    }

    /// Sabitlerde de karşılaştırılabilen sıra numarası.
    const fn rank(self) -> i32 {
        self.year * 10_000 + self.month as i32 * 100 + self.day as i32
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl FromStr for Date {
    type Err = Error;

    /// Yalnız saklanan biçimi okur: `2026-12-25`.
    fn from_str(text: &str) -> Result<Self, Error> {
        let style = DateStyle {
            order: DateOrder::YearMonthDay,
            separator: '-',
        };
        style
            .parse(text)
            .filter(|date| date.to_string() == text)
            .ok_or(Error::new(Code::InvalidDate))
    }
}

impl DateStyle {
    /// Günün bu dildeki yazımı.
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

    fn is_separator(self, letter: char) -> bool {
        letter == self.separator || matches!(letter, '.' | '/' | '-') || letter.is_whitespace()
    }

    /// Yazılan gün; ayırıcının hangisi olduğuna bakılmaz, sıra dilin sırasıdır.
    fn parse(self, text: &str) -> Option<Date> {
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
fn number(text: &str) -> Option<u16> {
    text.chars()
        .all(|letter| letter.is_ascii_digit())
        .then(|| text.parse().ok())?
}

/// İlk ve son günü belli tarih. Bugünün tarihini kendisi okumaz, uygulama verir.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DateRule {
    first: Option<Date>,
    last: Option<Date>,
}

impl DateRule {
    /// Sınırı olmayan tarih.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            first: None,
            last: None,
        }
    }

    /// Kabul edilen ilk gün.
    ///
    /// # Panics
    ///
    /// Son günden sonraysa durur.
    #[must_use]
    pub const fn first(self, date: Date) -> Self {
        Self {
            first: Some(date),
            ..self
        }
        .checked()
    }

    /// Kabul edilen son gün.
    ///
    /// # Panics
    ///
    /// İlk günden önceyse durur.
    #[must_use]
    pub const fn last(self, date: Date) -> Self {
        Self {
            last: Some(date),
            ..self
        }
        .checked()
    }

    const fn checked(self) -> Self {
        if let (Some(first), Some(last)) = (self.first, self.last) {
            assert!(
                first.rank() <= last.rank(),
                "ilk gün son günden sonra olamaz"
            );
        }
        self
    }
}

impl Rule for DateRule {
    type Value = Date;

    /// Rakam ve ayırıcı dışındakileri atar.
    fn typed(&self, locale: &Locale, _: &str, after: &str) -> String {
        after
            .chars()
            .map(plain_digit)
            .filter(|letter| is_date_letter(locale, *letter))
            .collect()
    }

    fn caret(&self, locale: &Locale, typed: &str, at: usize, text: &str) -> usize {
        caret_by(typed, at, text, |letter| {
            is_date_letter(locale, plain_digit(letter))
        })
    }

    fn read(&self, locale: &Locale, text: &str) -> Result<Option<Date>, Error> {
        if trim(text).is_empty() {
            return Ok(None);
        }
        let date = locale
            .dates
            .parse(text)
            .ok_or(Error::new(Code::InvalidDate))?;
        match (self.first, self.last) {
            (Some(first), _) if date < first => {
                Err(Error::with_limit(Code::TooEarly, Limit::Date(first)))
            }
            (_, Some(last)) if date > last => {
                Err(Error::with_limit(Code::TooLate, Limit::Date(last)))
            }
            _ => Ok(Some(date)),
        }
    }

    fn tidy(&self, locale: &Locale, text: &str) -> String {
        self.rewrite(text, locale, locale)
    }

    /// Sınırın dışındaki günü de çevirir; okunamayan yazı aynı kalır.
    fn rewrite(&self, text: &str, from: &Locale, to: &Locale) -> String {
        match from.dates.parse(text) {
            Some(date) => to.dates.format(date),
            None => trim(text).to_owned(),
        }
    }
}

fn is_date_letter(locale: &Locale, letter: char) -> bool {
    letter.is_ascii_digit() || locale.dates.is_separator(letter)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TR: &Locale = &Locale::TURKISH;
    const EN: &Locale = &Locale::ENGLISH;

    fn date(year: i32, month: u8, day: u8) -> Date {
        Date::new(year, month, day).unwrap()
    }

    #[test]
    fn dates_follow_the_locale() {
        let christmas = date(2026, 12, 25);
        let iso = Locale {
            dates: DateStyle {
                order: DateOrder::YearMonthDay,
                separator: '-',
            },
            ..Locale::ENGLISH
        };
        for (locale, text) in [
            (Locale::TURKISH, "25.12.2026"),
            (Locale::ENGLISH, "12/25/2026"),
            (Locale::ARABIC, "25/12/2026"),
            (iso, "2026-12-25"),
        ] {
            assert_eq!(locale.dates.format(christmas), text);
            assert_eq!(DateRule::new().read(&locale, text), Ok(Some(christmas)));
        }
        for text in ["25 12 2026", "25/12/2026", "25. 12. 2026", "٢٥.١٢.٢٠٢٦"] {
            assert_eq!(
                DateRule::new().read(TR, text),
                Ok(Some(christmas)),
                "{text}"
            );
        }
        assert_eq!(DateRule::new().read(TR, " "), Ok(None));
    }

    #[test]
    fn dates_are_stored_as_year_month_day() {
        let day = date(2026, 1, 5);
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
            assert_eq!(
                text.parse::<Date>(),
                Err(Error::new(Code::InvalidDate)),
                "{text}"
            );
        }
    }

    #[test]
    fn impossible_dates_are_refused() {
        for text in [
            "31.02.2026",
            "29.02.2100",
            "1.1.26",
            "1.1",
            "1.1.2026.5",
            "yarın",
            "00.01.2026",
            "1.13.2026",
            "001.1.2026",
            "-1.1.2026",
            "25122026",
        ] {
            assert_eq!(
                DateRule::new().read(TR, text),
                Err(Error::new(Code::InvalidDate)),
                "{text}"
            );
        }
        assert!(Date::new(2024, 2, 29).is_some() && Date::new(2000, 2, 29).is_some());
        assert!(Date::new(0, 1, 1).is_none() && Date::new(10_000, 1, 1).is_none());
    }

    #[test]
    fn date_limits_are_included() {
        let (first, last) = (date(2026, 1, 10), date(2026, 12, 20));
        let rule = DateRule::new().first(first).last(last);
        assert_eq!(rule.read(TR, "10.01.2026"), Ok(Some(first)));
        assert_eq!(rule.read(TR, "20.12.2026"), Ok(Some(last)));
        assert_eq!(
            rule.read(TR, "09.01.2026"),
            Err(Error::with_limit(Code::TooEarly, Limit::Date(first)))
        );
        assert_eq!(
            rule.read(TR, "21.12.2026"),
            Err(Error::with_limit(Code::TooLate, Limit::Date(last)))
        );
    }

    #[test]
    fn dates_are_cleaned_tidied_and_rewritten() {
        let rule = DateRule::new();
        assert_eq!(rule.typed(TR, "", "25a.12"), "25.12");
        assert_eq!(rule.caret(TR, "2a5.12", 2, "25.12"), 1);
        assert_eq!(rule.tidy(TR, "5/1/2026"), "05.01.2026");
        assert_eq!(rule.tidy(TR, "31.02.2026"), "31.02.2026");
        assert_eq!(rule.rewrite("5.1.2026", TR, EN), "01/05/2026");
        assert_eq!(rule.rewrite("yarın", TR, EN), "yarın");
        // Sınırı aşan gün de çevrilir; yoksa öteki dilde ay ile gün yer değiştirirdi.
        let late = DateRule::new().last(date(2020, 1, 1));
        assert_eq!(late.rewrite("5.1.2026", TR, EN), "01/05/2026");
    }

    #[test]
    #[should_panic(expected = "ilk gün son günden sonra olamaz")]
    fn crossed_date_limits_stop() {
        let _ = DateRule::new()
            .last(date(2026, 1, 1))
            .first(date(2026, 1, 2));
    }
}
