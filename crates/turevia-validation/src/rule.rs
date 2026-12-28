//! Bütün kuralların ortak arayüzü.

use crate::{Code, Error, Locale};

/// Bir alanın kuralı: yazarken düzeltir, okur ve düzgün biçimde yazar.
///
/// Uygulama kendi alanı için bu arayüzü uygulayabilir.
pub trait Rule {
    /// Saklanacak değer.
    type Value;

    /// Bir tuştan veya yapıştırmadan sonra kutuda duracak yazı.
    ///
    /// `before` önceki yazı, `after` kullanıcının değiştirdiği hâlidir.
    fn typed(&self, locale: &Locale, before: &str, after: &str) -> String;

    /// Yazı düzeltilince imlecin yeri.
    ///
    /// `typed` kullanıcının bıraktığı, `text` düzeltilmiş yazıdır. Yerler karakter sayısıdır.
    fn caret(&self, locale: &Locale, typed: &str, at: usize, text: &str) -> usize;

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
