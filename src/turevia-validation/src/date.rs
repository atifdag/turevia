//! Tarih kuralı.\
//! The date rule.

use turevia_locale::letters::{is_invisible, plain_digits, trim};
use turevia_locale::{Date, Locale};

use crate::caret::{date_groups, separate};
use crate::{Code, Error, Input, Limit, Rule};

/// Tarihin takvimde yer aldığını ve belirlediğiniz günler arasında kaldığını denetler.\
/// Checks that a calendar date exists and falls within the allowed range.
///
/// İlk ve son gün de kabul edilir. Örneğin başvurular bugün sona eriyorsa bugünün tarihini
/// uygulamanızdan [`last`](Self::last) ile verin. Kural bilgisayarın saatini okumaz.\
/// Both endpoints are included. If applications close today, supply today’s date with
/// [`last`](Self::last). The rule never reads the system clock.
///
/// ```
/// use turevia_locale::{Date, Locale};
/// use turevia_validation::{Code, DateRule, Rule};
///
/// let deadline = Date::new(2028, 2, 29).unwrap();
/// let application = DateRule::new().last(deadline);
/// let tr = &Locale::TURKISH;
/// assert_eq!(application.read(tr, "29.02.2028"), Ok(Some(deadline)));
/// assert_eq!(application.read(tr, "29.02.2027").unwrap_err().code, Code::InvalidDate);
/// assert_eq!(application.read(tr, "01.03.2028").unwrap_err().code, Code::TooLate);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DateRule {
    first: Option<Date>,
    last: Option<Date>,
}

impl DateRule {
    /// Başlangıç ve bitiş sınırı olmadan günü denetler.\
    /// Checks a date without imposing a range.
    ///
    /// ```
    /// use turevia_locale::Locale;
    /// use turevia_validation::{DateRule, Rule};
    ///
    /// let rule = DateRule::new();
    /// assert!(rule.read(&Locale::TURKISH, "05.01.2026").is_ok());
    /// ```
    #[must_use]
    pub const fn new() -> Self {
        Self {
            first: None,
            last: None,
        }
    }

    /// Kabul edilen ilk günü belirler. Sınırın kendisi de geçerlidir.\
    /// Sets the earliest allowed date. The endpoint is included.
    ///
    /// # Panics
    ///
    /// Başlangıç bitişten sonra olursa kural oluşturulamaz.\
    /// Panics if the start is later than the end.
    ///
    /// # Örnek / Example
    /// ```
    /// use turevia_locale::{Date, Locale};
    /// use turevia_validation::{DateRule, Rule};
    ///
    /// let limit = Date::new(2026, 1, 5).unwrap();
    /// let rule = DateRule::new().first(limit);
    /// assert_eq!(rule.read(&Locale::TURKISH, "05.01.2026"), Ok(Some(limit)));
    /// ```
    #[must_use]
    pub const fn first(self, date: Date) -> Self {
        Self {
            first: Some(date),
            ..self
        }
        .checked()
    }

    /// Kabul edilen son günü belirler. Sınırın kendisi de geçerlidir.\
    /// Sets the latest allowed date. The endpoint is included.
    ///
    /// # Panics
    ///
    /// Başlangıç bitişten sonra olursa kural oluşturulamaz.\
    /// Panics if the start is later than the end.
    ///
    /// # Örnek / Example
    /// ```
    /// use turevia_locale::{Date, Locale};
    /// use turevia_validation::{DateRule, Rule};
    ///
    /// let limit = Date::new(2026, 1, 5).unwrap();
    /// let rule = DateRule::new().last(limit);
    /// assert_eq!(rule.read(&Locale::TURKISH, "05.01.2026"), Ok(Some(limit)));
    /// ```
    #[must_use]
    pub const fn last(self, date: Date) -> Self {
        Self {
            last: Some(date),
            ..self
        }
        .checked()
    }

    /// Takvimde seçilebilecek ilk ve son günü verir. Belirtilmeyen sınır için `None` döner.\
    /// Returns the first and last selectable dates. An unset endpoint is `None`.
    ///
    /// ```
    /// use turevia_locale::Date;
    /// use turevia_validation::DateRule;
    ///
    /// let day = Date::new(2026, 1, 5).unwrap();
    /// let rule = DateRule::new().first(day);
    /// assert_eq!(rule.days(), (Some(day), None));
    /// ```
    #[must_use]
    pub const fn days(&self) -> (Option<Date>, Option<Date>) {
        (self.first, self.last)
    }

    const fn checked(self) -> Self {
        if let (Some(first), Some(last)) = (self.first, self.last) {
            assert!(!first.is_after(last), "ilk gün son günden sonra olamaz");
        }
        self
    }
}

impl Rule for DateRule {
    type Value = Date;

    /// Rakam ve ayırıcı dışındakileri atar, dolan günün ve ayın ardına ayırıcı koyar.\
    /// Removes everything except digits and separators, and adds a separator after a full day and
    /// month.
    fn edit(&self, locale: &Locale, before: &Input, after: Input) -> Input {
        let mut text = plain_digits(&after.text);
        text.retain(|letter| letter.is_ascii_digit() || locale.dates.is_separator(letter));
        let [first, second, _] = date_groups(locale.dates);
        let is_mark = |letter| locale.dates.is_separator(letter);
        let text = separate(&before.text, text, &[first, second], is_mark);
        after.corrected(before, text, |letter| {
            !letter.is_alphabetic() && !is_invisible(letter)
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

    /// Sınırın dışındaki günü de çevirir; okunamayan yazı aynı kalır.\
    /// Rewrites a day outside the limits too; text that cannot be read stays the same.
    fn rewrite(&self, text: &str, from: &Locale, to: &Locale) -> String {
        match from.dates.parse(text) {
            Some(date) => to.dates.format(date),
            None => trim(text).to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use turevia_locale::{DateOrder, DateStyle};

    use super::*;

    const TR: &Locale = &Locale::TURKISH;
    const EN: &Locale = &Locale::ENGLISH;

    fn date(year: i32, month: u8, day: u8) -> Date {
        Date::new(year, month, day).unwrap()
    }

    /// Aynı gün her dilde o dilin sırasıyla yazılmalı ve geri okunmalı; yoksa gün ile ay karışır.
    /// Dört yazım, farklı ayırıcılar ve Arapça rakamlar gidiş dönüş denenir.
    /// The same day must be written and read back in the order of each language; otherwise day and
    /// month get mixed up. Four styles, different separators and Arabic digits are tried both ways.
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

    /// Takvimde olmayan gün sessizce başka güne çevrilmemeli. 31 Şubat, eksik yıl ve ayırıcısız
    /// yazı gibi örneklerin hepsinden aynı hata beklenir.
    /// A day that is not in the calendar must not silently become another day. The same error is
    /// expected for examples such as 31 February, a short year and text without separators.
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
    }

    /// İlk ve son gün kabul edilmeli, bir öncesi ve bir sonrası edilmemeli; bir günlük kayma
    /// geçerli kaydı engeller. İki sınırın iki yanı okunur ve hatadaki güne bakılır.
    /// The first and last day must be accepted, one day before and after must not; being off by one
    /// day blocks a valid record. Both sides of both limits are read and the day in the error is
    /// checked.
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

    /// Yazılan tarih düzelirken gün değişmemeli. Araya giren harf atılır, kısa gün tamamlanır, dil
    /// değişince yazım çevrilir; okunamayan yazı olduğu gibi kalmalıdır.
    /// The day must not change while the written date is corrected. A letter in between is dropped,
    /// a short day is completed and the style is rewritten when the language changes; unreadable
    /// text must stay as it is.
    #[test]
    fn dates_are_cleaned_tidied_and_rewritten() {
        let rule = DateRule::new();
        let typed = rule.edit(TR, &Input::at_end("25.12"), Input::new("2a5.12", 2));
        assert_eq!((typed.text.as_str(), typed.caret), ("25.12", 1));
        assert_eq!(rule.tidy(TR, "5/1/2026"), "05.01.2026");
        assert_eq!(rule.tidy(TR, "31.02.2026"), "31.02.2026");
        assert_eq!(rule.rewrite("5.1.2026", TR, EN), "01/05/2026");
        assert_eq!(rule.rewrite("yarın", TR, EN), "yarın");
        // Sınırı aşan gün de çevrilir; yoksa öteki dilde ay ile gün yer değiştirirdi.
        // A day past the limit is rewritten too; otherwise the month and the day would change
        // places in the other language.
        let late = DateRule::new().last(date(2020, 1, 1));
        assert_eq!(late.rewrite("5.1.2026", TR, EN), "01/05/2026");
    }

    /// Kullanıcı ayırıcıyı yazmak zorunda kalmamalı, sildiği ayırıcı da geri gelmemeli. Rakamlar
    /// tek tek basılır, ayırıcı silinir ve bitişik bir yazı yapıştırılır.
    /// The user must not have to type the separator, and a deleted one must not come back. The
    /// digits are pressed one by one, a separator is deleted and an unseparated text is pasted.
    #[test]
    fn a_full_day_and_month_bring_their_separator() {
        let rule = DateRule::new();
        let edit = |before: &str, after: &str| {
            let edited = rule.edit(TR, &Input::at_end(before), Input::at_end(after));
            edited.text
        };
        let mut seen = String::new();
        for letter in "25122026".chars() {
            seen = edit(&seen, &format!("{seen}{letter}"));
        }
        assert_eq!(seen, "25.12.2026");
        assert_eq!(edit("25.", "25.."), "25.");
        assert_eq!(edit("25.", "25"), "25", "silinen ayırıcı geri gelmez");
        assert_eq!(edit("25", "251"), "25.1");
        assert_eq!(
            edit("", "25122026"),
            "25122026",
            "yapıştırılan yazı değişmez"
        );
    }

    /// İlk günü son gününden sonra olan kural hiçbir tarihi kabul etmez; hata uygulamanın
    /// kullanıcısına değil, geliştiriciye görünmeli. Kural ters sınırlarla kurulur ve durması
    /// beklenir.
    /// A rule whose first day is after its last accepts no date; the mistake must be seen by the
    /// developer, not the user of the app. The rule is built with crossed limits and is expected to
    /// stop.
    #[test]
    #[should_panic(expected = "ilk gün son günden sonra olamaz")]
    fn crossed_date_limits_stop() {
        let _ = DateRule::new()
            .last(date(2026, 1, 1))
            .first(date(2026, 1, 2));
    }
}
