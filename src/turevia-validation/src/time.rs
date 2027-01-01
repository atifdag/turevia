//! Saat ile tarih ve saat kuralları.\
//! The rules for a time and for a date with time.

use turevia_locale::letters::{is_invisible, plain_digits, trim};
use turevia_locale::{DateTime, Locale, Time};

use crate::caret::{date_groups, separate};
use crate::{Code, Error, Input, Limit, Rule};

/// Günün saatini dakika hassasiyetinde denetler.\
/// Checks the hour and minute of a time of day.
///
/// Aynı randevu saati Türkçede `14:30`, İngilizcede `2:30 PM` olarak girilebilir.
/// İlk ve son dakika dahildir. Tarihin de önemli olduğu randevular için [`DateTimeRule`] kullanın.\
/// The same appointment can be entered as `14:30` in Turkish or `2:30 PM` in English.
/// Both endpoints are included. Use [`DateTimeRule`] when the date also matters.
///
/// ```
/// use turevia_locale::{Locale, Time};
/// use turevia_validation::{Code, Rule, TimeRule};
///
/// let close = Time::new(17, 0).unwrap();
/// let hours = TimeRule::new().first(Time::new(9, 0).unwrap()).last(close);
/// assert_eq!(hours.read(&Locale::ENGLISH, "5:00 PM"), Ok(Some(close)));
/// assert_eq!(hours.read(&Locale::TURKISH, "08:30").unwrap_err().code, Code::TooEarly);
/// let error = hours.read(&Locale::TURKISH, "17:01").unwrap_err();
/// assert_eq!(error.code, Code::TooLate);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TimeRule {
    first: Option<Time>,
    last: Option<Time>,
}

impl TimeRule {
    /// Başlangıç ve bitiş sınırı olmadan saati denetler.\
    /// Checks a time without imposing a range.
    ///
    /// ```
    /// use turevia_locale::Locale;
    /// use turevia_validation::{Rule, TimeRule};
    ///
    /// let rule = TimeRule::new();
    /// assert!(rule.read(&Locale::TURKISH, "09:30").is_ok());
    /// ```
    #[must_use]
    pub const fn new() -> Self {
        Self {
            first: None,
            last: None,
        }
    }

    /// Kabul edilen ilk saati belirler. Sınırın kendisi de geçerlidir.\
    /// Sets the earliest allowed time. The endpoint is included.
    ///
    /// # Panics
    ///
    /// Başlangıç bitişten sonra olursa kural oluşturulamaz.\
    /// Panics if the start is later than the end.
    ///
    /// # Örnek / Example
    /// ```
    /// use turevia_locale::{Locale, Time};
    /// use turevia_validation::{Rule, TimeRule};
    ///
    /// let limit = Time::new(9, 30).unwrap();
    /// let rule = TimeRule::new().first(limit);
    /// assert_eq!(rule.read(&Locale::TURKISH, "09:30"), Ok(Some(limit)));
    /// ```
    #[must_use]
    pub const fn first(self, time: Time) -> Self {
        Self {
            first: Some(time),
            ..self
        }
        .checked()
    }

    /// Kabul edilen son saati belirler. Sınırın kendisi de geçerlidir.\
    /// Sets the latest allowed time. The endpoint is included.
    ///
    /// # Panics
    ///
    /// Başlangıç bitişten sonra olursa kural oluşturulamaz.\
    /// Panics if the start is later than the end.
    ///
    /// # Örnek / Example
    /// ```
    /// use turevia_locale::{Locale, Time};
    /// use turevia_validation::{Rule, TimeRule};
    ///
    /// let limit = Time::new(9, 30).unwrap();
    /// let rule = TimeRule::new().last(limit);
    /// assert_eq!(rule.read(&Locale::TURKISH, "09:30"), Ok(Some(limit)));
    /// ```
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

/// Tarih ve saati birlikte okuyarak bir randevunun başlangıç veya bitiş sınırını denetler.\
/// Checks a date and time together against the earliest or latest allowed appointment.
///
/// Tarih ve saat arasına boşluk koyun. Son gün saat 17.00’de biten bir başvuru için
/// aynı günün 17.01’i artık geçtir. Saat dilimi dönüşümü yapılmaz.\
/// Separate the date and time with a space. For a deadline of 5 pm, 5:01 pm on the same
/// day is already too late. The rule performs no time zone conversion.
///
/// ```
/// use turevia_locale::{Date, DateTime, Locale, Time};
/// use turevia_validation::{Code, DateTimeRule, Rule};
///
/// let day = Date::new(2026, 12, 25).unwrap();
/// let end = DateTime::new(day, Time::new(17, 0).unwrap());
/// let booking = DateTimeRule::new().last(end);
/// let tr = &Locale::TURKISH;
/// assert_eq!(booking.read(tr, "25.12.2026 17:00"), Ok(Some(end)));
/// let error = booking.read(tr, "25.12.2026 17:01").unwrap_err();
/// assert_eq!(error.code, Code::TooLate);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DateTimeRule {
    first: Option<DateTime>,
    last: Option<DateTime>,
}

impl DateTimeRule {
    /// Başlangıç ve bitiş sınırı olmadan tarih ve saati denetler.\
    /// Checks a date and time without imposing a range.
    ///
    /// ```
    /// use turevia_locale::Locale;
    /// use turevia_validation::{DateTimeRule, Rule};
    ///
    /// let rule = DateTimeRule::new();
    /// assert!(rule.read(&Locale::TURKISH, "05.01.2026 09:30").is_ok());
    /// ```
    #[must_use]
    pub const fn new() -> Self {
        Self {
            first: None,
            last: None,
        }
    }

    /// Kabul edilen ilk anı belirler. Sınırın kendisi de geçerlidir.\
    /// Sets the earliest allowed date and time. The endpoint is included.
    ///
    /// # Panics
    ///
    /// Başlangıç bitişten sonra olursa kural oluşturulamaz.\
    /// Panics if the start is later than the end.
    ///
    /// # Örnek / Example
    /// ```
    /// use turevia_locale::{Date, DateTime, Locale, Time};
    /// use turevia_validation::{DateTimeRule, Rule};
    ///
    /// let limit = DateTime::new(Date::new(2026, 1, 5).unwrap(), Time::new(9, 30).unwrap());
    /// let rule = DateTimeRule::new().first(limit);
    /// assert_eq!(rule.read(&Locale::TURKISH, "05.01.2026 09:30"), Ok(Some(limit)));
    /// ```
    #[must_use]
    pub const fn first(self, moment: DateTime) -> Self {
        Self {
            first: Some(moment),
            ..self
        }
        .checked()
    }

    /// Kabul edilen son anı belirler. Sınırın kendisi de geçerlidir.\
    /// Sets the latest allowed date and time. The endpoint is included.
    ///
    /// # Panics
    ///
    /// Başlangıç bitişten sonra olursa kural oluşturulamaz.\
    /// Panics if the start is later than the end.
    ///
    /// # Örnek / Example
    /// ```
    /// use turevia_locale::{Date, DateTime, Locale, Time};
    /// use turevia_validation::{DateTimeRule, Rule};
    ///
    /// let limit = DateTime::new(Date::new(2026, 1, 5).unwrap(), Time::new(9, 30).unwrap());
    /// let rule = DateTimeRule::new().last(limit);
    /// assert_eq!(rule.read(&Locale::TURKISH, "05.01.2026 09:30"), Ok(Some(limit)));
    /// ```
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

    /// Takvim için yalnızca günleri verir. İlk ve son günün saatlerini [`Rule::read`] ile
    /// denetleyin.\
    /// Returns just the dates for a calendar. Use [`Rule::read`] to check times on the boundary
    /// dates.
    ///
    /// ```
    /// use turevia_locale::{Date, DateTime, Locale, Time};
    /// use turevia_validation::DateTimeRule;
    ///
    /// let day = Date::new(2026, 1, 5).unwrap();
    /// let rule = DateTimeRule::new().first(DateTime::new(day, Time::new(9, 0).unwrap()));
    /// assert_eq!(rule.days(), (Some(day), None));
    /// ```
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
