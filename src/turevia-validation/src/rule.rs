//! Bütün kuralların ortak arayüzü.

use std::fmt;

use turevia_locale::Locale;

use crate::caret::{caret_by, one_letter_more};
use crate::{Code, Error};

/// Yazı kutusunun içi ve imlecin yeri.
///
/// Yazı kişisel bilgi olabilir; hata ayıklama çıktısında görünmez.
#[derive(Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct Input {
    /// Kutudaki yazı.
    pub text: String,
    /// İmlecin solundaki karakterlerin sayısı.
    pub caret: usize,
}

impl Input {
    /// İmleci belli bir yerde duran kutu. Yazının sonunu aşan yer sona çekilir.
    #[must_use]
    pub fn new(text: impl Into<String>, caret: usize) -> Self {
        let text = text.into();
        let caret = caret.min(text.chars().count());
        Self { text, caret }
    }

    /// İmleci sonda duran kutu. İmlecin yerini bildirmeyen ekranlar da bunu kullanır.
    #[must_use]
    pub fn at_end(text: impl Into<String>) -> Self {
        Self::new(text, usize::MAX)
    }

    /// Yazıyı düzeltir ve imleci, kullanıcının bıraktığı `own` karakterinin yanında tutar.
    pub(crate) fn corrected(&self, before: &Self, text: String, own: fn(char) -> bool) -> Self {
        let mut caret = caret_by(&self.text, self.caret, &text, own);
        // Silme tuşu bir ayırıcıya denk geldi: ayırıcı yerine geldiği için imleç onu atlar,
        // yoksa tuş hiçbir şey yapmıyor gibi görünürdü.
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

    /// Dolu kutuya tek bir karakter daha yazıldıysa önceki durum; yapıştırmada `None`.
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

/// Bir alanın kuralı: yazarken düzeltir, okur ve düzgün biçimde yazar.
///
/// Uygulama kendi alanı için bu arayüzü uygulayabilir.
pub trait Rule {
    /// Saklanacak değer.
    type Value;

    /// Kullanıcı alana girince kutuda duracak yazı. Yazmayı zorlaştıran işaretler burada kalkar.
    fn focus(&self, locale: &Locale, text: &str) -> String {
        let _ = locale;
        text.to_owned()
    }

    /// Bir tuştan veya yapıştırmadan sonra kutunun durumu.
    ///
    /// `before` önceki, `after` kullanıcının değiştirdiği durumdur. Kural hiçbir yazıyı sessizce
    /// başka bir değere çevirmez; okunamayan yazı kutuda kalır.
    fn edit(&self, locale: &Locale, before: &Input, after: Input) -> Input {
        let _ = (locale, before);
        after
    }

    /// Yazılanı saklanacak değere çevirir. Boş kutu hata değildir, `Ok(None)` döner.
    ///
    /// # Errors
    ///
    /// Yazılan okunamıyorsa veya bir sınırı aşıyorsa nedenini döndürür.
    fn read(&self, locale: &Locale, text: &str) -> Result<Option<Self::Value>, Error>;

    /// Kullanıcı alandan çıkınca görünecek yazı. Okunamayan yazı değişmez.
    fn tidy(&self, locale: &Locale, text: &str) -> String;

    /// Dil değişince görünecek yazı. Yazımı dile bağlı olmayan alanda aynı kalır.
    fn rewrite(&self, text: &str, from: &Locale, to: &Locale) -> String {
        let _ = (from, to);
        text.to_owned()
    }
}

/// Zorunlu alanın değeri.
///
/// # Errors
///
/// Değer yoksa [`Code::Required`] döner.
pub fn require<T>(value: Option<T>) -> Result<T, Error> {
    value.ok_or(Error::new(Code::Required))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_text_is_not_written_to_logs() {
        let input = Input::at_end("ada@example.com");
        assert_eq!(input.caret, 15);
        assert!(!format!("{input:?}").contains("ada"));
    }
}
