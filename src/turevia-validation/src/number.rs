//! Sayı kuralı.\
//! The number rule.

use turevia_locale::Locale;
use turevia_locale::letters::{is_invisible, trim};

use crate::caret::typed;
use crate::{Code, Error, Input, Limit, Rule};

/// Sayıyı seçili dilin yazımına göre okur ve tam sayı olarak verir.\
/// Reads a number using the selected language’s separators and returns an integer.
///
/// Örneğin kilogramı üç ondalık basamakla okursanız sonucu gram cinsinden alırsınız.
/// `min` ve `max` sınırlarını da gram cinsinden verin. Fazladan ondalık basamak girilirse
/// kural değeri yuvarlamaz, `InvalidNumber` hatası verir.\
/// For example, reading kilograms with three decimal places gives you grams. Specify `min`
/// and `max` in grams as well. Extra decimal places produce an `InvalidNumber` error without
/// rounding the value.
///
/// ```
/// use turevia_locale::Locale;
/// use turevia_validation::{Code, Limit, NumberRule, Rule};
///
/// let weight = NumberRule::new(3).min(0).max(5_000);
/// assert_eq!(weight.read(&Locale::TURKISH, "1,25"), Ok(Some(1_250)));
/// assert_eq!(weight.read(&Locale::ENGLISH, "1.250"), Ok(Some(1_250)));
/// let error = weight.read(&Locale::ENGLISH, "5.001").unwrap_err();
/// assert_eq!(error.code, Code::TooLarge);
/// assert_eq!(error.limit, Some(Limit::Number { value: 5_000, decimals: 3 }));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NumberRule {
    decimals: u8,
    min: i64,
    max: i64,
}

impl NumberRule {
    /// Ondalık basamak sayısını belirler. Tam sayılar için `0` kullanın.\
    /// Sets the number of decimal places. Use `0` for whole numbers.
    ///
    /// # Panics
    ///
    /// 18’den fazla ondalık basamak belirtilirse kural oluşturulamaz.\
    /// Panics if the number of decimal places exceeds 18.
    ///
    /// # Örnek / Example
    /// ```
    /// use turevia_locale::Locale;
    /// use turevia_validation::{NumberRule, Rule};
    ///
    /// let seats = NumberRule::new(0);
    /// assert_eq!(seats.read(&Locale::ENGLISH, "12"), Ok(Some(12)));
    /// assert!(seats.read(&Locale::ENGLISH, "1.5").is_err());
    /// ```
    #[must_use]
    pub const fn new(decimals: u8) -> Self {
        assert!(decimals <= 18, "en çok 18 kesir basamağı olabilir");
        Self {
            decimals,
            min: i64::MIN,
            max: i64::MAX,
        }
    }

    /// Alt sınırı saklanan değerle aynı ölçüde belirler. İki ondalık basamakta `1000`, `10,00`
    /// eder.\
    /// Sets the minimum in storage units. With two decimal places, `1000` means `10.00`.
    ///
    /// # Panics
    ///
    /// `min` değeri `max` değerini aşarsa kural oluşturulamaz.\
    /// Panics if `min` exceeds `max`.
    ///
    /// # Örnek / Example
    /// ```
    /// use turevia_locale::Locale;
    /// use turevia_validation::{NumberRule, Rule};
    ///
    /// let rule = NumberRule::new(2).min(1_000);
    /// assert_eq!(rule.read(&Locale::TURKISH, "10,00"), Ok(Some(1_000)));
    /// ```
    #[must_use]
    pub const fn min(self, min: i64) -> Self {
        Self { min, ..self }.checked()
    }

    /// Üst sınırı belirler. Sınırın kendisi kabul edilir.\
    /// Sets the maximum allowed value, including the limit itself.
    ///
    /// # Panics
    ///
    /// `min` değeri `max` değerini aşarsa kural oluşturulamaz.\
    /// Panics if `min` exceeds `max`.
    ///
    /// # Örnek / Example
    /// ```
    /// use turevia_locale::Locale;
    /// use turevia_validation::{Code, NumberRule, Rule};
    ///
    /// let score = NumberRule::new(0).max(100);
    /// assert_eq!(score.read(&Locale::ENGLISH, "101").unwrap_err().code, Code::TooLarge);
    /// ```
    #[must_use]
    pub const fn max(self, max: i64) -> Self {
        Self { max, ..self }.checked()
    }

    /// Sayının gösteriminde kullanılacak ondalık basamak sayısını verir.\
    /// Returns the number of decimal places to display.
    ///
    /// ```
    /// use turevia_validation::NumberRule;
    ///
    /// assert_eq!(NumberRule::new(3).decimals(), 3);
    /// ```
    #[must_use]
    pub const fn decimals(&self) -> u8 {
        self.decimals
    }

    /// Alt sınır sıfırdan küçükse `true` döner. Ekran klavyesinde eksi tuşunu buna göre gösterin.\
    /// Returns `true` when the lower bound is negative. Use it to decide whether to show a minus
    /// key.
    ///
    /// ```
    /// use turevia_validation::NumberRule;
    ///
    /// assert!(!NumberRule::new(0).min(0).allows_negative());
    /// ```
    #[must_use]
    pub const fn allows_negative(&self) -> bool {
        self.min < 0
    }

    const fn checked(self) -> Self {
        assert!(
            self.min <= self.max,
            "en küçük değer en büyük değerden büyük olamaz"
        );
        self
    }

    const fn limit(&self, code: Code, value: i64) -> Error {
        Error::with_limit(
            code,
            Limit::Number {
                value,
                decimals: self.decimals,
            },
        )
    }
}

impl Rule for NumberRule {
    type Value = i64;

    /// Gösterilen sayının binlik işaretlerini kaldırır; `tidy` onları geri koyar.\
    /// Removes the thousands marks of the number shown; `tidy` puts them back.
    fn focus(&self, locale: &Locale, text: &str) -> String {
        let style = locale.numbers;
        if style.parse(text, self.decimals).is_none() {
            return text.to_owned();
        }
        let mut plain = style.clean(trim(text));
        plain.retain(|letter| letter != style.group);
        plain
    }

    /// Tuşla basılan harf yazılmaz. İşaretlere ve yapıştırılan harflere dokunulmaz; `12.5`
    /// yazısındaki noktayı atmak sayıyı sessizce `125` yapardı.\
    /// A letter pressed on the keyboard is not written. Marks and pasted letters are not touched;
    /// removing the dot in `12.5` would silently turn the number into `125`.
    fn edit(&self, locale: &Locale, before: &Input, after: Input) -> Input {
        if typed(&before.text, &after.text).is_some_and(char::is_alphabetic) {
            return Input::new(before.text.clone(), after.caret.saturating_sub(1));
        }
        let text = locale.numbers.clean(&after.text);
        after.corrected(before, text, |letter| !is_invisible(letter))
    }

    fn read(&self, locale: &Locale, text: &str) -> Result<Option<i64>, Error> {
        if trim(text).is_empty() {
            return Ok(None);
        }
        let amount = locale
            .numbers
            .parse(text, self.decimals)
            .ok_or(Error::with_limit(
                Code::InvalidNumber,
                Limit::Decimals(self.decimals),
            ))?;
        match amount.value() {
            Some(value) if value < self.min => Err(self.limit(Code::TooSmall, self.min)),
            Some(value) if value > self.max => Err(self.limit(Code::TooLarge, self.max)),
            Some(value) => Ok(Some(value)),
            None if amount.is_negative() => Err(self.limit(Code::TooSmall, self.min)),
            None => Err(self.limit(Code::TooLarge, self.max)),
        }
    }

    fn tidy(&self, locale: &Locale, text: &str) -> String {
        self.rewrite(text, locale, locale)
    }

    /// Sınırı aşan sayıyı da çevirir; okunamayan yazı aynı kalır.\
    /// Rewrites a number past the limit too; text that cannot be read stays the same.
    fn rewrite(&self, text: &str, from: &Locale, to: &Locale) -> String {
        match from.numbers.parse(text, self.decimals) {
            Some(amount) => amount.format(to.numbers, self.decimals),
            None => trim(text).to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TR: &Locale = &Locale::TURKISH;
    const EN: &Locale = &Locale::ENGLISH;
    const RULE: NumberRule = NumberRule::new(2).min(0).max(1_000_000);
    const INVALID: Error = Error::with_limit(Code::InvalidNumber, Limit::Decimals(2));

    /// Sayı her dilde kendi ayırıcılarıyla yazılmalı ve aynı değere dönmeli. Kesirli, eksi, sıfır
    /// ve en uçtaki sayı yazılır; farklı yazımlar ve Arapça rakamlar okunur.
    /// A number must be written with the separators of each language and come back to the same
    /// value. A decimal, a negative, zero and the extreme number are written; different styles and
    /// Arabic digits are read.
    #[test]
    fn numbers_follow_the_locale() {
        assert_eq!(TR.numbers.format(123_450, 2), "1.234,50");
        assert_eq!(EN.numbers.format(123_450, 2), "1,234.50");
        assert_eq!(TR.numbers.format(-5, 2), "-0,05");
        assert_eq!(TR.numbers.format(0, 0), "0");
        assert_eq!(TR.numbers.format(i64::MIN, 0), "-9.223.372.036.854.775.808");
        for (text, value) in [
            ("1.234,50", 123_450),
            ("1234,5", 123_450),
            (" 12 ", 1_200),
            (",5", 50),
            ("١٢٣٤٫٥", 123_450),
            ("١٬٢٣٤٫٥٠", 123_450),
        ] {
            assert_eq!(RULE.read(TR, text), Ok(Some(value)), "{text}");
        }
        assert_eq!(RULE.read(TR, " "), Ok(None));
    }

    /// Başka dilin yazımı tahminle okunursa 1,234 bin kat yanılır. Türkçe kural, İngilizce yazılmış
    /// ve yanlış yere işaret konmuş sayıları geri çevirmelidir.
    /// If the style of another language is read by guessing, 1,234 is wrong by a factor of a
    /// thousand. The Turkish rule must refuse numbers written in English or with a mark in the
    /// wrong place.
    #[test]
    fn numbers_of_another_locale_are_refused() {
        for text in [
            "1,234.50", "12.5", "12.34,5", "1,234", "-", ",", "on", "1,234,5", "12\n34", "1 234",
            "1.234.", ".123", "0.500", "-0.250", "00.500",
        ] {
            assert_eq!(RULE.read(TR, text), Err(INVALID), "{text}");
        }
    }

    /// Çok büyük sayı taşıp küçük bir değere dönmemeli; kullanıcı sınırı görmeli. Sınırın kendisi,
    /// az ötesi ve hiçbir türe sığmayan sayılar okunur.
    /// A very large number must not overflow into a small value; the user must see the limit. The
    /// limit itself, just past it and numbers that fit no type are read.
    #[test]
    fn limits_are_reported_even_for_huge_numbers() {
        let limit = |code, value| {
            Err(Error::with_limit(
                code,
                Limit::Number { value, decimals: 2 },
            ))
        };
        for text in ["10.000,01", "99999999999999999999"] {
            assert_eq!(
                RULE.read(TR, text),
                limit(Code::TooLarge, 1_000_000),
                "{text}"
            );
        }
        for text in ["-0,01", "-99999999999999999999"] {
            assert_eq!(RULE.read(TR, text), limit(Code::TooSmall, 0), "{text}");
        }
        assert_eq!(RULE.read(TR, "10.000,00"), Ok(Some(1_000_000)));
        assert_eq!(RULE.read(TR, "-0"), Ok(Some(0)));
        let whole = NumberRule::new(0);
        assert_eq!(whole.read(TR, "-9223372036854775808"), Ok(Some(i64::MIN)));
        assert_eq!(
            whole.read(TR, "9223372036854775808").unwrap_err().code,
            Code::TooLarge
        );
    }

    fn edit(before: &str, after: &str) -> String {
        RULE.edit(TR, &Input::at_end(before), Input::at_end(after))
            .text
    }

    /// Binlik işaretleri düzenlemeyi zorlaştırdığından kutuya girince kalkar, çıkınca gelir;
    /// okunamayan yazı ise değişmemeli. Kutuya girme ve çıkma düzgün ve bozuk yazılarla denenir.
    /// Group marks make editing harder, so they leave on entering the box and return on leaving;
    /// unreadable text must not change. Entering and leaving are tried with sound and broken text.
    #[test]
    fn group_marks_leave_on_focus_and_return_on_leave() {
        assert_eq!(RULE.focus(TR, "1.234,50"), "1234,50");
        assert_eq!(RULE.focus(TR, "12.5"), "12.5");
        assert_eq!(RULE.focus(TR, "on"), "on");
        assert_eq!(RULE.tidy(TR, "1234,5"), "1.234,50");
        assert_eq!(RULE.tidy(TR, "on"), "on");
    }

    /// Kullanıcının koyduğu işaret silinirse 12.5 sessizce 125 olur. Binlik işaretleriyle tuş tuş
    /// yazılır, noktalı sayı yapıştırılır ve hata verdiğine bakılır.
    /// If a mark put by the user is dropped, 12.5 silently becomes 125. A number is typed key by
    /// key with its group marks, a dotted number is pasted and is seen to give an error.
    #[test]
    fn marks_written_by_the_user_stay() {
        let mut seen = String::new();
        for letter in "1.234.567,50".chars() {
            seen = edit(&seen, &format!("{seen}{letter}"));
        }
        assert_eq!(seen, "1.234.567,50");
        for (before, pasted) in [
            ("1.500,00", "1.25"),
            ("1.234,50", "1.5"),
            ("12.500,00", "12.75"),
            ("1.234,50", "1.50"),
        ] {
            assert_eq!(edit(before, pasted), pasted);
            assert_eq!(RULE.read(TR, pasted), Err(INVALID), "{pasted}");
        }
    }

    /// Yanlışlıkla basılan harf sayıyı bozmamalı, yapıştırılan yazı ise sessizce sayıya
    /// çevrilmemeli. Sona, ortaya ve seçili yazının üstüne harf basılır, harfli yazı yapıştırılır.
    /// A letter pressed by mistake must not spoil the number, but pasted text must not silently
    /// become a number. Letters are pressed at the end, in the middle and over a selection, and
    /// text with letters is pasted.
    #[test]
    fn a_typed_letter_is_not_written_but_a_pasted_text_stays() {
        assert_eq!(edit("42,50", "42,50f"), "42,50");
        assert_eq!(edit("", "a"), "");
        assert_eq!(edit("1", "1e5"), "1e5");
        assert_eq!(edit("42,50", "çok"), "çok");
        // Seçili yazının üstüne basılan harf de sayıyı silmez.
        // A letter pressed over a selected text does not delete the number either.
        assert_eq!(edit("42,50", "4x0"), "42,50");
        let middle = RULE.edit(TR, &Input::new("125", 1), Input::new("1x25", 2));
        assert_eq!((middle.text.as_str(), middle.caret), ("125", 1));
    }

    /// Dil değişince kutudaki sayı aynı değeri taşımalı. Olağan, okunamayan ve sınırı aşan sayılar
    /// Türkçeden İngilizceye çevrilir.
    /// When the language changes, the number in the box must keep its value. A usual, an unreadable
    /// and an out-of-limit number are rewritten from Turkish to English.
    #[test]
    fn numbers_are_rewritten_for_another_locale() {
        assert_eq!(RULE.rewrite("1234,5", TR, EN), "1,234.50");
        assert_eq!(RULE.rewrite("on", TR, EN), "on");
        // Sınırı aşan sayı da çevrilir; yoksa öteki dilde başka bir sayı olarak okunurdu.
        // A number past the limit is rewritten too; otherwise it would be read as another number in
        // the other language.
        assert_eq!(
            NumberRule::new(3).max(5).rewrite("1.234", TR, EN),
            "1,234.000"
        );
        assert_eq!(
            RULE.rewrite("99999999999999999999", TR, EN),
            "99,999,999,999,999,999,999.00"
        );
    }

    /// En küçüğü en büyüğünden büyük kural hiçbir sayıyı kabul etmez; bunu geliştirici görmeli.
    /// Kural ters sınırlarla kurulur ve durması beklenir.
    /// A rule whose smallest value is above its largest accepts no number; the developer must see
    /// this. The rule is built with crossed limits and is expected to stop.
    #[test]
    #[should_panic(expected = "en küçük değer en büyük değerden büyük olamaz")]
    fn crossed_number_limits_stop() {
        let _ = NumberRule::new(0).max(1).min(2);
    }

    /// On sekizden çok kesir basamağı saklanan sayıya sığmaz ve değeri bozar. Kural on dokuz
    /// basamakla kurulur ve durması beklenir.
    /// More than eighteen decimals do not fit the stored number and would spoil its value. The rule
    /// is built with nineteen and is expected to stop.
    #[test]
    #[should_panic(expected = "en çok 18 kesir basamağı olabilir")]
    fn too_many_decimals_stop() {
        let _ = NumberRule::new(19);
    }
}
