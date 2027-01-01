//! Yazı alanlarını düzenleme ve denetleme.\
//! Editing and validating text fields.

use std::fmt;

use turevia_locale::Locale;

use crate::caret::{caret_by, one_letter_more};
use crate::{Code, Error};

/// Kullanıcının yazdığı metni ve imlecin yerini birlikte tutar. [`Rule::edit`] ayırıcı
/// eklediğinde imlecin yeni yerini de verir. Hata ayıklama çıktısı metni gizler.\
/// Keeps the text and cursor position together. When [`Rule::edit`] inserts a separator,
/// it also returns the new cursor position. Debug output omits the text.
///
/// ```
/// use turevia_locale::Locale;
/// use turevia_validation::{Input, PhoneRule, Rule};
///
/// let before = Input::at_end("0312");
/// let after = Input::at_end("03125");
/// let input = PhoneRule.edit(&Locale::TURKISH, &before, after);
/// assert_eq!(input.text, "0312 5");
/// assert_eq!(input.caret, 6);
/// ```
#[derive(Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct Input {
    /// Alanda görünen metin.\
    /// The text displayed in the field.
    pub text: String,
    /// Metnin başından imlece kadar olan karakter sayısı.\
    /// The number of characters from the start of the text to the cursor.
    pub caret: usize,
}

impl Input {
    /// İmlecin yerini baştan itibaren karakter sayısıyla belirtin. Metni aşan değerler sona
    /// çekilir.\
    /// Count characters from the start to position the cursor. Positions past the end are clamped.
    ///
    /// ```
    /// use turevia_validation::Input;
    ///
    /// let input = Input::new("İzmir", 2);
    /// assert_eq!(input.text.chars().nth(input.caret), Some('m'));
    /// assert_eq!(Input::new("İzmir", 99).caret, 5);
    /// ```
    #[must_use]
    pub fn new(text: impl Into<String>, caret: usize) -> Self {
        let text = text.into();
        let caret = caret.min(text.chars().count());
        Self { text, caret }
    }

    /// İmleci metnin sonuna koyar. İmlecin yerini bilmediğinizde bu yöntemi kullanın.\
    /// Places the cursor at the end. Use this when the exact position is unavailable.
    ///
    /// ```
    /// use turevia_validation::Input;
    ///
    /// assert_eq!(Input::at_end("Göl").caret, 3);
    /// ```
    #[must_use]
    pub fn at_end(text: impl Into<String>) -> Self {
        Self::new(text, usize::MAX)
    }

    /// Yazıyı düzeltir ve imleci, kullanıcının bıraktığı `own` karakterinin yanında tutar.\
    /// Corrects the text and keeps the caret next to the `own` character where the user left it.
    pub(crate) fn corrected(&self, before: &Self, text: String, own: fn(char) -> bool) -> Self {
        let mut caret = caret_by(&self.text, self.caret, &text, own);
        // Silme tuşu bir ayırıcıya denk geldi: ayırıcı yerine geldiği için imleç onu atlar,
        // yoksa tuş hiçbir şey yapmıyor gibi görünürdü.
        // The delete key hit a separator: since the separator returns, the caret jumps over it;
        // otherwise the key would seem to do nothing.
        let deleted_forward = before.caret == self.caret
            && before.text == text
            && self.text.chars().count() < text.chars().count();
        if deleted_forward {
            caret += text
                .chars()
                .skip(caret)
                .take_while(|letter| !own(*letter))
                .count();
        }
        Self::new(text, caret)
    }

    /// Dolu kutuya tek bir karakter daha yazıldıysa önceki durum; yapıştırmada `None`.\
    /// The previous state if a single character was typed into a full box; `None` when pasting.
    pub(crate) fn unchanged(&self, before: &Self) -> Option<Self> {
        one_letter_more(&before.text, &self.text)
            .then(|| Self::new(before.text.clone(), self.caret.saturating_sub(1)))
    }
}

impl fmt::Debug for Input {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Input")
            .field("caret", &self.caret)
            .finish_non_exhaustive()
    }
}

/// Bir alana yazılan metni denetler ve saklanacak değere dönüştürür. Sunucuda yalnızca
/// [`read`](Self::read) yeterlidir. Formda ise [`focus`](Self::focus) ile düzenlemeye başlayın,
/// her değişiklikte [`edit`](Self::edit), alandan çıkınca [`tidy`](Self::tidy) çağırın.\
/// Checks a field and returns a value ready to store. On the server, you only need
/// [`read`](Self::read). In a form, call [`focus`](Self::focus) when editing starts,
/// [`edit`](Self::edit) after each change and [`tidy`](Self::tidy) when editing ends.
///
/// ```
/// use turevia_locale::Locale;
/// use turevia_validation::{Input, NumberRule, Rule};
///
/// let tr = &Locale::TURKISH;
/// let price = NumberRule::new(2);
/// let start = Input::at_end(price.focus(tr, "1.200,00"));
/// let changed = price.edit(tr, &start, Input::at_end("1250,5"));
/// assert_eq!(price.tidy(tr, &changed.text), "1.250,50");
/// assert_eq!(price.read(tr, &changed.text), Ok(Some(125_050)));
/// ```
///
/// # Kendi kuralınızı yazın / Define your own rule
/// Bir ürün kodu üç harf ve üç rakamdan oluşsun. Bu örnekte [`read`](Self::read) harfleri
/// büyütür ve kodu denetler. [`tidy`](Self::tidy) geçerli kodu büyük harflerle gösterir.
/// Diğer yöntemlerin varsayılan davranışı metni olduğu gibi bırakır.\
/// Suppose a product code consists of three letters followed by three digits. Here
/// [`read`](Self::read) converts the letters to uppercase and checks the code.
/// [`tidy`](Self::tidy) displays a valid code in uppercase. The remaining methods
/// leave the text unchanged by default.
///
/// ```
/// use turevia_locale::Locale;
/// use turevia_validation::{Code, Error, Rule};
///
/// struct ProductCode;
///
/// impl Rule for ProductCode {
///     type Value = String;
///
///     fn read(&self, _: &Locale, text: &str) -> Result<Option<String>, Error> {
///         let code = text.trim().to_ascii_uppercase();
///         let (letters, digits) = code.split_at_checked(3).unwrap_or((&code, ""));
///         let right = letters.bytes().all(|one| one.is_ascii_uppercase())
///             && digits.len() == 3
///             && digits.bytes().all(|one| one.is_ascii_digit());
///         match code.as_str() {
///             "" => Ok(None),
///             _ if right => Ok(Some(code)),
///             _ => Err(Error::new(Code::Custom("wrong_product_code"))),
///         }
///     }
///
///     fn tidy(&self, locale: &Locale, text: &str) -> String {
///         self.read(locale, text).ok().flatten().unwrap_or_else(|| text.to_owned())
///     }
/// }
///
/// let locale = Locale::ENGLISH;
/// assert_eq!(ProductCode.read(&locale, "abc123"), Ok(Some("ABC123".to_owned())));
/// assert_eq!(ProductCode.read(&locale, "12").unwrap_err().code.id(), "wrong_product_code");
/// ```
pub trait Rule {
    /// Kuralın ürettiği veri türüdür. Örneğin tarih alanından bir takvim günü alırsınız.\
    /// The type returned by the rule. A date field, for example, yields a calendar date.
    ///
    /// ```
    /// use turevia_locale::{Date, Locale};
    /// use turevia_validation::{DateRule, Rule};
    ///
    /// let day: <DateRule as Rule>::Value = Date::new(2028, 2, 29).unwrap();
    /// assert_eq!(DateRule::new().read(&Locale::TURKISH, "29.02.2028"), Ok(Some(day)));
    /// ```
    type Value;

    /// Düzenlemeye başlarken metni hazırlar. Sayı alanında binlik ayırıcıları kaldırır.\
    /// Prepares the text for editing. In a number field, this removes grouping separators.
    ///
    /// ```
    /// use turevia_locale::Locale;
    /// use turevia_validation::{NumberRule, Rule};
    ///
    /// let price = NumberRule::new(2);
    /// assert_eq!(price.focus(&Locale::TURKISH, "1.234,50"), "1234,50");
    /// ```
    fn focus(&self, locale: &Locale, text: &str) -> String {
        let _ = locale;
        text.to_owned()
    }

    /// Bir tuşa basıldığında veya metin yapıştırıldığında önceki ve yeni durumu karşılaştırır.
    /// Dönen metinle imlecin yerini birlikte güncelleyin.\
    /// Compares the field before and after a keystroke or paste. Apply the returned text and
    /// cursor position together.
    ///
    /// ```
    /// use turevia_locale::Locale;
    /// use turevia_validation::{Input, PhoneRule, Rule};
    ///
    /// let before = Input::at_end("0312");
    /// let after = Input::at_end("03125");
    /// let edited = PhoneRule.edit(&Locale::TURKISH, &before, after);
    /// assert_eq!(edited, Input::new("0312 5", 6));
    /// ```
    fn edit(&self, locale: &Locale, before: &Input, after: Input) -> Input {
        let _ = (locale, before);
        after
    }

    /// Metni denetler ve kaydedilecek değeri verir. Boş alan için `Ok(None)` döner.
    /// Zorunlu alanlarda sonucu [`require`] ile denetleyin.\
    /// Validates the text and returns the value to save. An empty field gives `Ok(None)`.
    /// Pass the result to [`require`] for required fields.
    ///
    /// # Errors
    ///
    /// Geçersiz yazım veya sınır aşımı için [`Error`] döner.\
    /// Returns an [`Error`] for invalid input or a value outside the allowed range.
    ///
    /// # Örnek / Example
    /// ```
    /// use turevia_locale::Locale;
    /// use turevia_validation::{Code, NumberRule, Rule};
    ///
    /// let en = &Locale::ENGLISH;
    /// let seats = NumberRule::new(0).min(1);
    /// assert_eq!(seats.read(en, ""), Ok(None));
    /// assert_eq!(seats.read(en, "3"), Ok(Some(3)));
    /// assert_eq!(seats.read(en, "0").unwrap_err().code, Code::TooSmall);
    /// ```
    fn read(&self, locale: &Locale, text: &str) -> Result<Option<Self::Value>, Error>;

    /// Alandan çıkınca metni gösterime hazırlar. Sınırı aşan bir sayı da biçimlendirilebilir.
    /// Kaydetmeden önce [`read`](Self::read) çağırın.\
    /// Formats text for display when the user leaves the field. Even an out-of-range number can
    /// be formatted. Call [`read`](Self::read) before saving.
    ///
    /// ```
    /// use turevia_locale::Locale;
    /// use turevia_validation::{NumberRule, Rule};
    ///
    /// let amount = NumberRule::new(2).max(10_000);
    /// let en = &Locale::ENGLISH;
    /// assert_eq!(amount.tidy(en, "120.5"), "120.50");
    /// assert!(amount.read(en, "120.5").is_err());
    /// ```
    fn tidy(&self, locale: &Locale, text: &str) -> String;

    /// Dil değişince değeri yeni dilin yazımına uyarlar. Önce eski dili, sonra yeni dili verin.\
    /// Reformats a value when the language changes. Pass the original language first.
    ///
    /// ```
    /// use turevia_locale::Locale;
    /// use turevia_validation::{NumberRule, Rule};
    ///
    /// let price = NumberRule::new(2);
    /// assert_eq!(price.rewrite("1.234,50", &Locale::TURKISH, &Locale::ENGLISH), "1,234.50");
    /// ```
    fn rewrite(&self, text: &str, from: &Locale, to: &Locale) -> String {
        let _ = (from, to);
        text.to_owned()
    }
}

/// Alan doluysa içindeki değeri verir. `read` çağrısından sonra `?` kullanarak yazım
/// hatalarını boş alan hatasından ayırabilirsiniz.\
/// Returns the value when present. Use `?` after `read` to keep format errors distinct
/// from missing values.
///
/// # Errors
///
/// Değer `None` ise hata kodu [`Code::Required`] olur.\
/// Returns an error with [`Code::Required`] for `None`.
///
/// # Örnek / Example
/// ```
/// use turevia_locale::Locale;
/// use turevia_validation::{Code, Error, Rule, TextRule, require};
///
/// fn name(text: &str) -> Result<String, Error> {
///     require(TextRule::new().min(2).read(&Locale::TURKISH, text)?)
/// }
/// assert_eq!(name(" Ada ").unwrap(), "Ada");
/// assert_eq!(name("").unwrap_err().code, Code::Required);
/// assert_eq!(name("A").unwrap_err().code, Code::TooShort);
/// ```
pub fn require<T>(value: Option<T>) -> Result<T, Error> {
    value.ok_or(Error::new(Code::Required))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Kullanıcının yazdığı kişisel bilgi hata kayıtlarına düşmemeli. Bir e-posta yazılır ve hata
    /// ayıklama çıktısında adın geçmediğine bakılır.
    /// Personal details typed by the user must not end up in logs. An email is typed and its name
    /// is seen to be missing from the debug output.
    #[test]
    fn typed_text_is_not_written_to_logs() {
        let input = Input::at_end("ada@example.com");
        assert_eq!(input.caret, 15);
        assert!(!format!("{input:?}").contains("ada"));
    }
}
