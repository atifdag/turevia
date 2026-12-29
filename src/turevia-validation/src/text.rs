//! Serbest metin kuralı.
//! The free text rule.

use turevia_locale::Locale;
use turevia_locale::letters::trim;

use crate::{Code, Error, Limit, Rule};

/// Uzunluğu denetlenen metin.
/// Text whose length is checked.
///
/// Uzunluk karakter sayısıdır; baştaki ve sondaki boşluklar sayılmaz. Birkaç karakterden oluşan
/// işaretler parça parça sayılır.
/// The length is the number of characters; spaces at the start and end do not count. Signs made of
/// several characters are counted piece by piece.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TextRule {
    min: usize,
    max: Option<usize>,
    keeps_spaces: bool,
}

impl TextRule {
    /// Uzunluk sınırı olmayan metin.
    /// Text without a length limit.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            min: 0,
            max: None,
            keeps_spaces: false,
        }
    }

    /// En az karakter sayısı.
    /// The smallest number of characters.
    ///
    /// # Panics
    ///
    /// En çok uzunluktan büyükse durur.
    /// Stops if it is larger than the largest length.
    #[must_use]
    pub const fn min(self, min: usize) -> Self {
        Self { min, ..self }.checked()
    }

    /// En çok karakter sayısı.
    /// The largest number of characters.
    ///
    /// # Panics
    ///
    /// En az uzunluktan küçükse durur.
    /// Stops if it is smaller than the smallest length.
    #[must_use]
    pub const fn max(self, max: usize) -> Self {
        Self {
            max: Some(max),
            ..self
        }
        .checked()
    }

    /// Baştaki ve sondaki boşlukları metnin parçası sayar; parolada kullanılır. Yalnız boşluktan
    /// oluşan metin yine boştur.
    /// Counts the spaces at the start and end as part of the text; it is used for passwords. Text
    /// made only of spaces is still empty.
    #[must_use]
    pub const fn keep_spaces(self) -> Self {
        Self {
            keeps_spaces: true,
            ..self
        }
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

    fn read(&self, _: &Locale, text: &str) -> Result<Option<String>, Error> {
        if trim(text).is_empty() {
            return Ok(None);
        }
        let text = if self.keeps_spaces { text } else { trim(text) };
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
        let text = if self.keeps_spaces { text } else { trim(text) };
        text.to_owned()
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
    fn a_password_keeps_its_spaces() {
        let (rule, tr) = (TextRule::new().min(5).keep_spaces(), Locale::TURKISH);
        assert_eq!(rule.read(&tr, " abc "), Ok(Some(" abc ".into())));
        assert_eq!(rule.tidy(&tr, " abc "), " abc ");
        assert_eq!(rule.read(&tr, "     "), Ok(None));
    }

    #[test]
    fn invisible_text_is_empty() {
        for text in [
            "",
            "  ",
            "\u{a0}",
            "\u{200b}\u{feff}",
            "\u{202a}\u{202c}",
            "\u{2800}",
            "\u{115f}\u{1160}",
        ] {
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
