//! Serbest metin kuralı.

use crate::letters::trim;
use crate::{Code, Error, Limit, Locale, Rule};

/// Uzunluğu denetlenen metin.
///
/// Uzunluk karakter sayısıdır; baştaki ve sondaki boşluklar sayılmaz. Birkaç karakterden oluşan
/// işaretler parça parça sayılır.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TextRule {
    min: usize,
    max: Option<usize>,
}

impl TextRule {
    /// Uzunluk sınırı olmayan metin.
    #[must_use]
    pub const fn new() -> Self {
        Self { min: 0, max: None }
    }

    /// En az karakter sayısı.
    ///
    /// # Panics
    ///
    /// En çok uzunluktan büyükse durur.
    #[must_use]
    pub const fn min(self, min: usize) -> Self {
        Self { min, ..self }.checked()
    }

    /// En çok karakter sayısı.
    ///
    /// # Panics
    ///
    /// En az uzunluktan küçükse durur.
    #[must_use]
    pub const fn max(self, max: usize) -> Self {
        Self {
            max: Some(max),
            ..self
        }
        .checked()
    }

    const fn checked(self) -> Self {
        if let Some(max) = self.max {
            assert!(
                self.min <= max,
                "en az uzunluk en çok uzunluktan büyük olamaz"
            );
        }
        self
    }
}

impl Rule for TextRule {
    type Value = String;

    fn typed(&self, _: &Locale, _: &str, after: &str) -> String {
        after.to_owned()
    }

    fn caret(&self, _: &Locale, _: &str, at: usize, text: &str) -> usize {
        at.min(text.chars().count())
    }

    fn read(&self, _: &Locale, text: &str) -> Result<Option<String>, Error> {
        let text = trim(text);
        if text.is_empty() {
            return Ok(None);
        }
        let length = text.chars().count();
        if length < self.min {
            return Err(Error::with_limit(Code::TooShort, Limit::Length(self.min)));
        }
        match self.max {
            Some(max) if length > max => Err(Error::with_limit(Code::TooLong, Limit::Length(max))),
            _ => Ok(Some(text.to_owned())),
        }
    }

    fn tidy(&self, _: &Locale, text: &str) -> String {
        trim(text).to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::require;

    #[test]
    fn text_is_trimmed_and_measured_in_characters() {
        let rule = TextRule::new().min(3).max(5);
        let read = |text| rule.read(&Locale::TURKISH, text);
        assert_eq!(read(" Çağrı "), Ok(Some("Çağrı".into())));
        assert_eq!(
            read("şu"),
            Err(Error::with_limit(Code::TooShort, Limit::Length(3)))
        );
        assert_eq!(
            read("Çağrım"),
            Err(Error::with_limit(Code::TooLong, Limit::Length(5)))
        );
    }

    #[test]
    fn invisible_text_is_empty() {
        for text in ["", "  ", "\u{a0}", "\u{200b}\u{feff}", "\u{202a}\u{202c}"] {
            let value = TextRule::new().read(&Locale::TURKISH, text).unwrap();
            assert_eq!(require(value), Err(Error::new(Code::Required)), "{text:?}");
        }
    }

    #[test]
    fn joiners_inside_a_word_are_kept() {
        let word = "می\u{200c}خواهم";
        assert_eq!(
            TextRule::new().read(&Locale::ARABIC, word),
            Ok(Some(word.to_owned()))
        );
    }

    #[test]
    #[should_panic(expected = "en az uzunluk en çok uzunluktan büyük olamaz")]
    fn crossed_text_limits_stop() {
        let _ = TextRule::new().max(2).min(3);
    }
}
