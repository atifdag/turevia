//! Serbest metin kuralı.\
//! The free text rule.

use turevia_locale::Locale;
use turevia_locale::letters::trim;

use crate::{Code, Error, Limit, Rule};

/// Metnin başındaki ve sonundaki boşlukları temizler, ardından karakterleri sayar.\
/// Trims spaces from both ends before counting characters.
///
/// Ad alanında `min(3)` kullanırsanız ` Ada ` kabul edilir. Yalnızca boşluk içeren bir alan
/// boş sayılır. Boşlukların önemli olduğu parolalar için [`keep_spaces`](Self::keep_spaces)
/// kullanın. Uzunluk `chars().count()` ile ölçülür. Bir harf ve ona sonradan eklenen aksan
/// ayrı sayılır.\
/// With `min(3)`, a name such as ` Ada ` passes. A field containing only spaces counts as empty.
/// Use [`keep_spaces`](Self::keep_spaces) for passwords where spaces matter. Length follows
/// `chars().count()`, so a letter and a separate accent mark count as two characters.
///
/// ```
/// use turevia_locale::Locale;
/// use turevia_validation::{Code, Limit, Rule, TextRule};
///
/// let name = TextRule::new().min(3).max(30);
/// let tr = &Locale::TURKISH;
/// assert_eq!(name.read(tr, " Ada "), Ok(Some("Ada".to_owned())));
/// assert_eq!(name.read(tr, "   "), Ok(None));
/// let error = name.read(tr, "Al").unwrap_err();
/// assert_eq!(error.code, Code::TooShort);
/// assert_eq!(error.limit, Some(Limit::Length(3)));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TextRule {
    min: usize,
    max: Option<usize>,
    keeps_spaces: bool,
}

impl TextRule {
    /// Uzunluk sınırı koymadan baştaki ve sondaki boşlukları temizler.\
    /// Trims surrounding spaces without imposing a length limit.
    ///
    /// ```
    /// use turevia_locale::Locale;
    /// use turevia_validation::{Rule, TextRule};
    ///
    /// assert_eq!(TextRule::new().tidy(&Locale::TURKISH, " Ada "), "Ada");
    /// ```
    #[must_use]
    pub const fn new() -> Self {
        Self {
            min: 0,
            max: None,
            keeps_spaces: false,
        }
    }

    /// Boş olmayan metin için gereken en az karakter sayısını belirler.\
    /// Sets the minimum length for nonempty text.
    ///
    /// # Panics
    ///
    /// `min` değeri `max` değerini aşarsa kural oluşturulamaz.\
    /// Panics if `min` exceeds `max`.
    ///
    /// # Örnek / Example
    /// ```
    /// use turevia_locale::Locale;
    /// use turevia_validation::{Code, Rule, TextRule};
    ///
    /// let name = TextRule::new().min(3);
    /// assert_eq!(name.read(&Locale::ENGLISH, "Al").unwrap_err().code, Code::TooShort);
    /// ```
    #[must_use]
    pub const fn min(self, min: usize) -> Self {
        Self { min, ..self }.checked()
    }

    /// Sınırdaki metni kabul eder. Uzun metni kesmeden hata verir.\
    /// Accepts text at the limit and reports longer input without cutting it short.
    ///
    /// # Panics
    ///
    /// `min` değeri `max` değerini aşarsa kural oluşturulamaz.\
    /// Panics if `min` exceeds `max`.
    ///
    /// # Örnek / Example
    /// ```
    /// use turevia_locale::Locale;
    /// use turevia_validation::{Code, Rule, TextRule};
    ///
    /// let tag = TextRule::new().max(3);
    /// assert!(tag.read(&Locale::TURKISH, "Göl").is_ok());
    /// assert_eq!(tag.read(&Locale::TURKISH, "Göle").unwrap_err().code, Code::TooLong);
    /// ```
    #[must_use]
    pub const fn max(self, max: usize) -> Self {
        Self {
            max: Some(max),
            ..self
        }
        .checked()
    }

    /// Baştaki ve sondaki boşlukları korur ve uzunluğa dahil eder. Sadece boşluk yazılırsa alan boş
    /// sayılır.\
    /// Keeps surrounding spaces and counts them toward the length. Spaces alone still mean an empty
    /// field.
    ///
    /// ```
    /// use turevia_locale::Locale;
    /// use turevia_validation::{Rule, TextRule};
    ///
    /// let rule = TextRule::new().keep_spaces().min(3);
    /// assert_eq!(rule.read(&Locale::ENGLISH, " A "), Ok(Some(" A ".to_owned())));
    /// assert_eq!(rule.read(&Locale::ENGLISH, "   "), Ok(None));
    /// ```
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

    /// Uzunluk bayt ile ölçülürse Türkçe harfli ad haksız yere reddedilir. Boşlukları olan,
    /// sınırdan kısa ve uzun Türkçe sözcükler okunur.
    /// If length were measured in bytes, a name with Turkish letters would be refused unfairly.
    /// Turkish words with spaces around, below the limit and above it are read.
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

    /// Paroladaki boşluk atılırsa kullanıcı bir daha giremez. Boşluklu parola okunur ve düzeltilir,
    /// yalnız boşluktan oluşan boş sayılır.
    /// If a space in a password is dropped, the user can never sign in again. A password with
    /// spaces is read and tidied, and one made only of spaces counts as empty.
    #[test]
    fn a_password_keeps_its_spaces() {
        let (rule, tr) = (TextRule::new().min(5).keep_spaces(), Locale::TURKISH);
        assert_eq!(rule.read(&tr, " abc "), Ok(Some(" abc ".into())));
        assert_eq!(rule.tidy(&tr, " abc "), " abc ");
        assert_eq!(rule.read(&tr, "     "), Ok(None));
    }

    /// Zorunlu alan görünmeyen karakterlerle doldurulmuş sayılmamalı. Boşluk, sıfır genişlikte ve
    /// boş çizilen karakterler okunur, zorunluluk hatası beklenir.
    /// A required field must not count as filled by invisible characters. Spaces, zero-width and
    /// blank characters are read and the required error is expected.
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

    /// Farsça sözcüğün içindeki birleştirme işareti silinirse yazım bozulur. Böyle bir sözcük
    /// okunur ve aynen döndüğüne bakılır.
    /// If the joiner inside a Persian word is dropped, its spelling breaks. Such a word is read and
    /// seen to come back unchanged.
    #[test]
    fn joiners_inside_a_word_are_kept() {
        let word = "می\u{200c}خواهم";
        assert_eq!(
            TextRule::new().read(&Locale::ARABIC, word),
            Ok(Some(word.to_owned()))
        );
    }

    /// En azı en çoğundan büyük kural hiçbir yazıyı kabul etmez; bunu geliştirici görmeli. Kural
    /// ters sınırlarla kurulur ve durması beklenir.
    /// A rule whose minimum is above its maximum accepts no text; the developer must see this. The
    /// rule is built with crossed limits and is expected to stop.
    #[test]
    #[should_panic(expected = "en az uzunluk en çok uzunluktan büyük olamaz")]
    fn crossed_text_limits_stop() {
        let _ = TextRule::new().max(2).min(3);
    }
}
