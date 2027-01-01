//! Bütün kuralların ortak arayüzü.\
//! The interface shared by all rules.

use std::fmt;

use turevia_locale::Locale;

use crate::caret::{caret_by, one_letter_more};
use crate::{Code, Error};

/// Yazı kutusunun içi ve imlecin yeri.\
/// The content of the text box and the place of the caret.
///
/// Yazı kişisel bilgi olabilir; hata ayıklama çıktısında görünmez.\
/// The text may be personal information; it does not appear in debug output.
#[derive(Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct Input {
    /// Kutudaki yazı.\
    /// The text in the box.
    pub text: String,
    /// İmlecin solundaki karakterlerin sayısı.\
    /// The number of characters to the left of the caret.
    pub caret: usize,
}

impl Input {
    /// İmleci belli bir yerde duran kutu. Yazının sonunu aşan yer sona çekilir.\
    /// A box whose caret is at a given place. A place past the end of the text is moved to the end.
    #[must_use]
    pub fn new(text: impl Into<String>, caret: usize) -> Self {
        let text = text.into();
        let caret = caret.min(text.chars().count());
        Self { text, caret }
    }

    /// İmleci sonda duran kutu. İmlecin yerini bildirmeyen ekranlar da bunu kullanır.\
    /// A box whose caret is at the end. Screens that do not report the place of the caret use this
    /// too.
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

/// Bir alanın kuralı: yazarken düzeltir, okur ve düzgün biçimde yazar.\
/// The rule of a field: corrects while typing, reads and writes neatly.
///
/// Uygulama kendi alanı için bu arayüzü uygulayabilir.\
/// The app can implement this interface for its own field.
///
/// Yalnız [`read`](Self::read) ve [`tidy`](Self::tidy) yazılması gerekir; ötekilerin hazır hâli
/// yazıya dokunmaz. Örnekteki kural üç harf ve üç rakamdan oluşan bir ürün kodunu okur:\
/// Only [`read`](Self::read) and [`tidy`](Self::tidy) have to be written; the ready form of the
/// others leaves the text alone. The rule in the example reads a product code of three letters and
/// three digits:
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
    /// Saklanacak değer.\
    /// The value to store.
    type Value;

    /// Kullanıcı alana girince kutuda duracak yazı. Yazmayı zorlaştıran işaretler burada kalkar.\
    /// The text that stands in the box when the user enters the field. Marks that make typing
    /// harder are removed here.
    fn focus(&self, locale: &Locale, text: &str) -> String {
        let _ = locale;
        text.to_owned()
    }

    /// Bir tuştan veya yapıştırmadan sonra kutunun durumu.\
    /// The state of the box after a key press or a paste.
    ///
    /// `before` önceki, `after` kullanıcının değiştirdiği durumdur. Kural hiçbir yazıyı sessizce
    /// başka bir değere çevirmez; okunamayan yazı kutuda kalır.\
    /// `before` is the previous state, `after` the one the user changed. The rule never silently
    /// turns a text into another value; text that cannot be read stays in the box.
    fn edit(&self, locale: &Locale, before: &Input, after: Input) -> Input {
        let _ = (locale, before);
        after
    }

    /// Yazılanı saklanacak değere çevirir. Boş kutu hata değildir, `Ok(None)` döner.\
    /// Turns the text into the value to store. An empty box is not an error, `Ok(None)` comes back.
    ///
    /// # Errors
    ///
    /// Yazılan okunamıyorsa veya bir sınırı aşıyorsa nedenini döndürür.\
    /// If the text cannot be read or crosses a limit, returns the reason.
    fn read(&self, locale: &Locale, text: &str) -> Result<Option<Self::Value>, Error>;

    /// Kullanıcı alandan çıkınca görünecek yazı. Okunamayan yazı değişmez.\
    /// The text to show when the user leaves the field. Text that cannot be read does not change.
    fn tidy(&self, locale: &Locale, text: &str) -> String;

    /// Dil değişince görünecek yazı. Yazımı dile bağlı olmayan alanda aynı kalır.\
    /// The text to show when the language changes. It stays the same in a field whose form does not
    /// depend on the language.
    fn rewrite(&self, text: &str, from: &Locale, to: &Locale) -> String {
        let _ = (from, to);
        text.to_owned()
    }
}

/// Zorunlu alanın değeri.\
/// The value of a required field.
///
/// # Errors
///
/// Değer yoksa [`Code::Required`] döner.\
/// [`Code::Required`] comes back if there is no value.
///
/// ```
/// use turevia_validation::{Code, require};
///
/// assert_eq!(require(Some(5)), Ok(5));
/// assert_eq!(require::<i64>(None).unwrap_err().code, Code::Required);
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
