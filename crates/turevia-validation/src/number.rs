//! Sayı yazımı ve kuralı. Hesap rakamlarla yapılır; kesirli sayı türü yuvarlama hatası getirirdi.

use crate::letters::{is_invisible, plain_digit, trim};
use crate::{Code, Error, Input, Limit, Locale, Rule};

/// Dilin sayı işaretleri.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NumberStyle {
    /// Kesri ayıran işaret.
    pub decimal: char,
    /// Binlikleri ayıran işaret.
    pub group: char,
}

impl NumberStyle {
    /// Tam sayı olarak saklanan değerin yazımı: iki basamakta `123450`, Türkçede `1.234,50` olur.
    #[must_use]
    pub fn format(self, value: i64, decimals: u8) -> String {
        Amount::new(value < 0, &value.unsigned_abs().to_string()).format(self, decimals)
    }

    /// Rakamları ve işaretleri dilin yazımına getirir, görünmeyen karakterleri atar.
    fn clean(self, text: &str) -> String {
        text.chars()
            .filter(|letter| !is_invisible(*letter))
            .map(|letter| match letter {
                '\u{66b}' => self.decimal,
                '\u{66c}' => self.group,
                '\u{2212}' => '-',
                _ if letter.is_whitespace() && self.group.is_whitespace() => self.group,
                _ => plain_digit(letter),
            })
            .collect()
    }

    /// Yazılan sayı; bu dilin yazımına uymuyorsa `None`.
    fn parse(self, text: &str, decimals: u8) -> Option<Amount> {
        let text = self.clean(trim(text));
        let (negative, text) = match text.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, text.as_str()),
        };
        let (whole, fraction) = text.split_once(self.decimal).unwrap_or((text, ""));
        let missing = usize::from(decimals).checked_sub(fraction.len())?;
        let has_mark = whole.len() < text.len();
        if (has_mark && decimals == 0) || (whole.is_empty() && fraction.is_empty()) {
            return None;
        }

        let groups: Vec<&str> = whole.split(self.group).collect();
        // Binliklere ayrılan sayı sıfırla başlamaz; `0.500` başka bir dilin kesirli sayısıdır.
        let grouped = groups.len() == 1
            || (1..=3).contains(&groups[0].len())
                && !groups[0].starts_with('0')
                && groups[1..].iter().all(|group| group.len() == 3);
        let digits = format!("{}{fraction}{}", groups.concat(), "0".repeat(missing));
        (grouped && digits.chars().all(|letter| letter.is_ascii_digit()))
            .then(|| Amount::new(negative, &digits))
    }
}

/// Okunan sayı. `i64` içine sığmayan sayı da burada durur; böylece okunamadı sayılmaz.
struct Amount {
    negative: bool,
    /// Kesir basamakları dahil, başında sıfır olmayan rakamlar. Sıfır için boştur.
    digits: String,
}

impl Amount {
    fn new(negative: bool, digits: &str) -> Self {
        let digits = digits.trim_start_matches('0').to_owned();
        Self {
            negative: negative && !digits.is_empty(),
            digits,
        }
    }

    /// Saklanacak tam sayı; sığmıyorsa `None`.
    fn value(&self) -> Option<i64> {
        let sign = if self.negative { "-" } else { "" };
        format!("{sign}0{}", self.digits).parse().ok()
    }

    fn format(&self, style: NumberStyle, decimals: u8) -> String {
        let decimals = usize::from(decimals);
        let digits = format!("{:0>1$}", self.digits, decimals + 1);
        let (whole, fraction) = digits.split_at(digits.len() - decimals);

        let mut text = String::from(if self.negative { "-" } else { "" });
        for (index, digit) in whole.chars().enumerate() {
            if index > 0 && (whole.len() - index).is_multiple_of(3) {
                text.push(style.group);
            }
            text.push(digit);
        }
        if decimals > 0 {
            text.push(style.decimal);
            text.push_str(fraction);
        }
        text
    }
}

/// Kesir basamağı ve sınırları belli sayı. Değer tam sayı olarak saklanır.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NumberRule {
    decimals: u8,
    min: i64,
    max: i64,
}

impl NumberRule {
    /// Kesir basamaklarının sayısıyla başlar; sınır yoktur.
    ///
    /// # Panics
    ///
    /// 18'den çok basamak istenirse durur; `i64` daha fazlasını taşıyamaz.
    #[must_use]
    pub const fn new(decimals: u8) -> Self {
        assert!(decimals <= 18, "en çok 18 kesir basamağı olabilir");
        Self {
            decimals,
            min: i64::MIN,
            max: i64::MAX,
        }
    }

    /// Kabul edilen en küçük değer, saklanan biçimde: iki basamakta `10,00` için `1000`.
    ///
    /// # Panics
    ///
    /// En büyük değerden büyükse durur.
    #[must_use]
    pub const fn min(self, min: i64) -> Self {
        Self { min, ..self }.checked()
    }

    /// Kabul edilen en büyük değer, saklanan biçimde.
    ///
    /// # Panics
    ///
    /// En küçük değerden küçükse durur.
    #[must_use]
    pub const fn max(self, max: i64) -> Self {
        Self { max, ..self }.checked()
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

    /// Gösterilen sayının binlik işaretlerini kaldırır; `tidy` onları geri koyar.
    fn focus(&self, locale: &Locale, text: &str) -> String {
        let style = locale.numbers;
        if style.parse(text, self.decimals).is_none() {
            return text.to_owned();
        }
        let mut plain = style.clean(trim(text));
        plain.retain(|letter| letter != style.group);
        plain
    }

    /// Kullanıcının yazdığı işaretlere ve harflere dokunmaz; `12.5` yazısındaki noktayı atmak
    /// sayıyı sessizce `125` yapardı.
    fn edit(&self, locale: &Locale, before: &Input, after: Input) -> Input {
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
            None if amount.negative => Err(self.limit(Code::TooSmall, self.min)),
            None => Err(self.limit(Code::TooLarge, self.max)),
        }
    }

    fn tidy(&self, locale: &Locale, text: &str) -> String {
        self.rewrite(text, locale, locale)
    }

    /// Sınırı aşan sayıyı da çevirir; okunamayan yazı aynı kalır.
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

    #[test]
    fn numbers_of_another_locale_are_refused() {
        for text in [
            "1,234.50", "12.5", "12.34,5", "1,234", "-", ",", "on", "1,234,5", "12\n34", "1 234",
            "1.234.", ".123", "0.500", "-0.250", "00.500",
        ] {
            assert_eq!(RULE.read(TR, text), Err(INVALID), "{text}");
        }
    }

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

    #[test]
    fn group_marks_leave_on_focus_and_return_on_leave() {
        assert_eq!(RULE.focus(TR, "1.234,50"), "1234,50");
        assert_eq!(RULE.focus(TR, "12.5"), "12.5");
        assert_eq!(RULE.focus(TR, "on"), "on");
        assert_eq!(RULE.tidy(TR, "1234,5"), "1.234,50");
        assert_eq!(RULE.tidy(TR, "on"), "on");
    }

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

    #[test]
    fn numbers_are_rewritten_for_another_locale() {
        assert_eq!(RULE.rewrite("1234,5", TR, EN), "1,234.50");
        assert_eq!(RULE.rewrite("on", TR, EN), "on");
        // Sınırı aşan sayı da çevrilir; yoksa öteki dilde başka bir sayı olarak okunurdu.
        assert_eq!(
            NumberRule::new(3).max(5).rewrite("1.234", TR, EN),
            "1,234.000"
        );
        assert_eq!(
            RULE.rewrite("99999999999999999999", TR, EN),
            "99,999,999,999,999,999,999.00"
        );
    }

    #[test]
    #[should_panic(expected = "en küçük değer en büyük değerden büyük olamaz")]
    fn crossed_number_limits_stop() {
        let _ = NumberRule::new(0).max(1).min(2);
    }

    #[test]
    #[should_panic(expected = "en çok 18 kesir basamağı olabilir")]
    fn too_many_decimals_stop() {
        let _ = NumberRule::new(19);
    }
}
