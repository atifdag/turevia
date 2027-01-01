//! Saat ile tarih ve saat kuralları.\
//! The rules for a time and for a date with time.

use turevia_locale::letters::{is_invisible, plain_digits, trim};
use turevia_locale::{DateTime, Locale, Time};

use crate::caret::{date_groups, separate};
use crate::{Code, Error, Input, Limit, Rule};

/// İlk ve son dakikası belli saat.\
/// A time with a known first and last minute.
///
/// ```
/// use turevia_locale::{Locale, Time};
/// use turevia_validation::{Code, Rule, TimeRule};
///
/// let opening = Time::new(9, 0).unwrap();
/// let visit = TimeRule::new().first(opening);
/// assert_eq!(visit.read(&Locale::TURKISH, "09:00"), Ok(Some(opening)));
/// assert_eq!(visit.read(&Locale::TURKISH, "08:30").unwrap_err().code, Code::TooEarly);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TimeRule {
    first: Option<Time>,
    last: Option<Time>,
}

impl TimeRule {
    /// Sınırı olmayan saat.\
    /// A time without limits.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            first: None,
            last: None,
        }
    }

    /// Kabul edilen ilk saat.\
    /// The first time accepted.
    ///
    /// # Panics
    ///
    /// Son saatten sonraysa durur.\
    /// Stops if it is after the last time.
    #[must_use]
    pub const fn first(self, time: Time) -> Self {
        Self {
            first: Some(time),
            ..self
        }
        .checked()
    }

    /// Kabul edilen son saat.\
    /// The last time accepted.
    ///
    /// # Panics
    ///
    /// İlk saatten önceyse durur.\
    /// Stops if it is before the first time.
    #[must_use]
    pub const fn last(self, time: Time) -> Self {
        Self {
            last: Some(time),
            ..self
        }
        .checked()
    }

    const fn checked(self) -> Self {
        if let (Some(first), Some(last)) = (self.first, self.last) {
            assert!(!first.is_after(last), "ilk saat son saatten sonra olamaz");
        }
        self
    }
}

/// Rakamları sadeleştirir, görünmeyen karakterleri atar. Harfe dokunmaz; `PM` işaretini atmak saati
/// sessizce değiştirirdi.\
/// Simplifies the digits and removes invisible characters. It leaves letters alone; removing the
/// `PM` sign would silently change the time.
fn clean(text: &str) -> String {
    let mut text = plain_digits(text);
    text.retain(|letter| !is_invisible(letter));
    text
}

impl Rule for TimeRule {
    type Value = Time;

    fn edit(&self, locale: &Locale, before: &Input, after: Input) -> Input {
        let style = locale.times;
        let is_mark = |letter| style.is_separator(letter);
        let groups = [(2, style.separator)];
        let text = separate(&before.text, clean(&after.text), &groups, is_mark);
        after.corrected(before, text, |letter| !is_invisible(letter))
    }

    fn read(&self, locale: &Locale, text: &str) -> Result<Option<Time>, Error> {
        if trim(text).is_empty() {
            return Ok(None);
        }
        let time = locale
            .times
            .parse(text)
            .ok_or(Error::new(Code::InvalidTime))?;
        match (self.first, self.last) {
            (Some(first), _) if time < first => {
                Err(Error::with_limit(Code::TooEarly, Limit::Time(first)))
            }
            (_, Some(last)) if time > last => {
                Err(Error::with_limit(Code::TooLate, Limit::Time(last)))
            }
            _ => Ok(Some(time)),
        }
    }

    fn tidy(&self, locale: &Locale, text: &str) -> String {
        self.rewrite(text, locale, locale)
    }

    fn rewrite(&self, text: &str, from: &Locale, to: &Locale) -> String {
        match from.times.parse(text) {
            Some(time) => to.times.format(time),
            None => trim(text).to_owned(),
        }
    }
}

/// İlk ve son anı belli tarih ve saat.\
/// A date with time, with a known first and last moment.
///
/// ```
/// use turevia_locale::Locale;
/// use turevia_validation::{DateTimeRule, Rule};
///
/// let meeting = DateTimeRule::new().read(&Locale::TURKISH, "25.12.2026 14:30");
/// assert_eq!(meeting, Ok(Some("2026-12-25T14:30".parse().unwrap())));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DateTimeRule {
    first: Option<DateTime>,
    last: Option<DateTime>,
}

impl DateTimeRule {
    /// Sınırı olmayan tarih ve saat.\
    /// A date with time, without limits.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            first: None,
            last: None,
        }
    }

    /// Kabul edilen ilk an.\
    /// The first moment accepted.
    ///
    /// # Panics
    ///
    /// Son andan sonraysa durur.\
    /// Stops if it is after the last moment.
    #[must_use]
    pub const fn first(self, moment: DateTime) -> Self {
        Self {
            first: Some(moment),
            ..self
        }
        .checked()
    }

    /// Kabul edilen son an.\
    /// The last moment accepted.
    ///
    /// # Panics
    ///
    /// İlk andan önceyse durur.\
    /// Stops if it is before the first moment.
    #[must_use]
    pub const fn last(self, moment: DateTime) -> Self {
        Self {
            last: Some(moment),
            ..self
        }
        .checked()
    }

    const fn checked(self) -> Self {
        if let (Some(first), Some(last)) = (self.first, self.last) {
            assert!(!first.is_after(last), "ilk an son andan sonra olamaz");
        }
        self
    }

    /// Kabul edilen ilk ve son gün; takvim yalnız bu günleri seçtirir.\
    /// The first and last day accepted; the calendar lets only these days be chosen.
    #[must_use]
    pub fn days(&self) -> (Option<turevia_locale::Date>, Option<turevia_locale::Date>) {
        (
            self.first.map(|moment| moment.date),
            self.last.map(|moment| moment.date),
        )
    }
}

impl Rule for DateTimeRule {
    type Value = DateTime;

    fn edit(&self, locale: &Locale, before: &Input, after: Input) -> Input {
        let is_mark =
            |letter| locale.dates.is_separator(letter) || locale.times.is_separator(letter);
        let [first, second, third] = date_groups(locale.dates);
        let groups = [first, second, third, (2, locale.times.separator)];
        let text = separate(&before.text, clean(&after.text), &groups, is_mark);
        after.corrected(before, text, |letter| !is_invisible(letter))
    }

    fn read(&self, locale: &Locale, text: &str) -> Result<Option<DateTime>, Error> {
        if trim(text).is_empty() {
            return Ok(None);
        }
        let moment = locale
            .parse_date_time(text)
            .ok_or(Error::new(Code::InvalidDateTime))?;
        match (self.first, self.last) {
            (Some(first), _) if moment < first => {
                Err(Error::with_limit(Code::TooEarly, Limit::DateTime(first)))
            }
            (_, Some(last)) if moment > last => {
                Err(Error::with_limit(Code::TooLate, Limit::DateTime(last)))
            }
            _ => Ok(Some(moment)),
        }
    }

    fn tidy(&self, locale: &Locale, text: &str) -> String {
        self.rewrite(text, locale, locale)
    }

    fn rewrite(&self, text: &str, from: &Locale, to: &Locale) -> String {
        match from.parse_date_time(text) {
            Some(moment) => to.format_date_time(moment),
            None => trim(text).to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TR: &Locale = &Locale::TURKISH;
    const EN: &Locale = &Locale::ENGLISH;

    fn typed<R: Rule>(rule: &R, locale: &Locale, letters: &str) -> String {
        let mut seen = Input::default();
        for letter in letters.chars() {
            let after = Input::at_end(format!("{}{letter}", seen.text));
            seen = rule.edit(locale, &seen, after);
        }
        seen.text
    }

    /// Saatin ve tarihin ayırıcılarını kullanıcı yazmak zorunda kalmamalı, yazarsa da iki kez
    /// çıkmamalı. Aynı değerler ayırıcılı ve ayırıcısız tuş tuş yazılır.
    /// The user must not have to type the separators of a time or date, and they must not appear
    /// twice if typed. The same values are typed key by key with and without separators.
    #[test]
    fn separators_appear_while_typing() {
        assert_eq!(typed(&TimeRule::new(), TR, "1430"), "14:30");
        assert_eq!(typed(&TimeRule::new(), TR, "14:30"), "14:30");
        assert_eq!(typed(&TimeRule::new(), EN, "2:30 PM"), "2:30 PM");
        let rule = DateTimeRule::new();
        assert_eq!(typed(&rule, TR, "251220261430"), "25.12.2026 14:30");
        assert_eq!(typed(&rule, TR, "5.1.2026 9:30"), "5.1.2026 9:30");
        assert_eq!(typed(&rule, EN, "122520260230 pm"), "12/25/2026 02:30 pm");
    }

    /// Çalışma saati dışındaki saat kabul edilmemeli, dil değişince saat kaymamalı. Sınırların iki
    /// yanı okunur, değerler Türkçeden İngilizceye çevrilir.
    /// A time outside working hours must not be accepted, and the time must not shift when the
    /// language changes. Both sides of the limits are read and values are rewritten from Turkish to
    /// English.
    #[test]
    fn times_have_limits_and_are_rewritten() {
        let time = |hour| Time::new(hour, 0).unwrap();
        let rule = TimeRule::new().first(time(9)).last(time(17));
        assert_eq!(rule.read(TR, "09:00"), Ok(Some(time(9))));
        let early = Error::with_limit(Code::TooEarly, Limit::Time(time(9)));
        assert_eq!(rule.read(TR, "08:59"), Err(early));
        let late = Error::with_limit(Code::TooLate, Limit::Time(time(17)));
        assert_eq!(rule.read(EN, "5:01 PM"), Err(late));
        assert_eq!(rule.read(TR, "saat 9"), Err(Error::new(Code::InvalidTime)));
        assert_eq!(rule.rewrite("18.00", TR, EN), "6:00 PM");
        assert_eq!(
            DateTimeRule::new().rewrite("5.1.2026 18:00", TR, EN),
            "01/05/2026 6:00 PM"
        );
        assert_eq!(
            DateTimeRule::new().read(TR, "05.01.2026"),
            Err(Error::new(Code::InvalidDateTime))
        );
    }
}
