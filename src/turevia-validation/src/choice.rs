//! Seçimlerin sayısı ve dosyalar için kurallar.\
//! Rules for the number of choices and for files.

use crate::{Code, Error, Limit};

/// Kaç seçenek veya dosya seçilebileceği. Hiç seçilmemesini zorunlu alan denetler.\
/// How many options or files can be chosen. Choosing none is checked by the required field.
///
/// Okunacak bir yazı olmadığı için [`Rule`](crate::Rule) arayüzünü uygulamaz;
/// [`check`](Self::check) ile çalışır.\
/// Since there is no text to read, it does not implement the [`Rule`](crate::Rule) interface; it
/// works with [`check`](Self::check).
///
/// ```
/// use turevia_validation::{Code, CountRule};
///
/// let rule = CountRule::new().min(2).max(3);
/// assert_eq!(rule.check(2), Ok(()));
/// assert_eq!(rule.check(4).unwrap_err().code, Code::TooMany);
/// assert_eq!(rule.check(0), Ok(()));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CountRule {
    min: usize,
    max: Option<usize>,
}

impl CountRule {
    /// Sınırı olmayan seçim.\
    /// A choice without limits.
    #[must_use]
    pub const fn new() -> Self {
        Self { min: 0, max: None }
    }

    /// En az seçim.\
    /// The smallest number of choices.
    ///
    /// # Panics
    ///
    /// En çok seçimden büyükse durur.\
    /// Stops if it is larger than the largest number.
    #[must_use]
    pub const fn min(self, min: usize) -> Self {
        Self { min, ..self }.checked()
    }

    /// En çok seçim.\
    /// The largest number of choices.
    ///
    /// # Panics
    ///
    /// En az seçimden küçükse durur.\
    /// Stops if it is smaller than the smallest number.
    #[must_use]
    pub const fn max(self, max: usize) -> Self {
        Self {
            max: Some(max),
            ..self
        }
        .checked()
    }

    /// En çok seçim; sınır yoksa `None`.\
    /// The largest number of choices; `None` if there is no limit.
    #[must_use]
    pub const fn largest(&self) -> Option<usize> {
        self.max
    }

    const fn checked(self) -> Self {
        if let Some(max) = self.max {
            assert!(self.min <= max, "en az seçim en çok seçimden büyük olamaz");
        }
        self
    }

    /// Seçilenlerin sayısını denetler.\
    /// Checks how many were chosen.
    ///
    /// # Errors
    ///
    /// Sayı sınırların dışındaysa [`Code::TooFew`] veya [`Code::TooMany`] döner.\
    /// Returns [`Code::TooFew`] or [`Code::TooMany`] if the number is outside the limits.
    pub fn check(&self, count: usize) -> Result<(), Error> {
        match self.max {
            _ if count > 0 && count < self.min => {
                Err(Error::with_limit(Code::TooFew, Limit::Length(self.min)))
            }
            Some(max) if count > max => Err(Error::with_limit(Code::TooMany, Limit::Length(max))),
            _ => Ok(()),
        }
    }
}

/// Tek bir dosyanın boyutu ve türü.\
/// The size and kind of a single file.
///
/// Okunacak bir yazı olmadığı için [`Rule`](crate::Rule) arayüzünü uygulamaz;
/// [`check`](Self::check) ile çalışır.\
/// Since there is no text to read, it does not implement the [`Rule`](crate::Rule) interface; it
/// works with [`check`](Self::check).
///
/// ```
/// use turevia_validation::{Code, FileRule};
///
/// let rule = FileRule::new().max_size(5_000_000).kinds(&["pdf", "png"]);
/// assert_eq!(rule.check("offer.PDF", 120_000), Ok(()));
/// assert_eq!(rule.check("offer.pdf", 6_000_000).unwrap_err().code, Code::FileTooLarge);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FileRule {
    max_size: Option<u64>,
    kinds: &'static [&'static str],
}

impl FileRule {
    /// Her boyutta ve türde dosya.\
    /// A file of any size and kind.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            max_size: None,
            kinds: &[],
        }
    }

    /// En büyük boyut, bayt olarak.\
    /// The largest size, in bytes.
    #[must_use]
    pub const fn max_size(self, bytes: u64) -> Self {
        Self {
            max_size: Some(bytes),
            ..self
        }
    }

    /// Kabul edilen uzantılar, küçük harfle ve noktasız: `["pdf", "png"]`.\
    /// The extensions accepted, in lowercase and without a dot: `["pdf", "png"]`.
    #[must_use]
    pub const fn kinds(self, kinds: &'static [&'static str]) -> Self {
        Self { kinds, ..self }
    }

    /// Kabul edilen uzantılar; boşsa hepsi kabul edilir.\
    /// The extensions accepted; all are accepted if it is empty.
    #[must_use]
    pub const fn extensions(&self) -> &'static [&'static str] {
        self.kinds
    }

    /// Dosyanın adını ve boyutunu denetler. İçeriğine bakmaz; onu sunucu denetler.\
    /// Checks the name and size of the file. It does not look inside; the server checks that.
    ///
    /// # Errors
    ///
    /// Tür uygun değilse [`Code::WrongFileType`], dosya büyükse [`Code::FileTooLarge`] döner.\
    /// Returns [`Code::WrongFileType`] for a wrong kind and [`Code::FileTooLarge`] for a large file.
    pub fn check(&self, name: &str, size: u64) -> Result<(), Error> {
        let extension = name.rsplit_once('.').map_or("", |(_, extension)| extension);
        let mut kinds = self.kinds.iter();
        if !self.kinds.is_empty() && !kinds.any(|kind| kind.eq_ignore_ascii_case(extension)) {
            return Err(Error::new(Code::WrongFileType));
        }
        match self.max_size {
            Some(max) if size > max => {
                Err(Error::with_limit(Code::FileTooLarge, Limit::Bytes(max)))
            }
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// İşaretlenen seçenek sayısı sınırların içinde kalmalı; yoksa eksik veya fazla seçim
    /// kaydedilir. Sınırların altı, kendisi ve üstü tek tek denenir.
    /// The number of ticked choices must stay within the limits; otherwise too few or too many are
    /// saved. Below, at and above the limits are tried one by one.
    #[test]
    fn choices_are_counted() {
        let rule = CountRule::new().min(2).max(3);
        let few = Error::with_limit(Code::TooFew, Limit::Length(2));
        let many = Error::with_limit(Code::TooMany, Limit::Length(3));
        let results = [0, 1, 2, 3, 4].map(|count| rule.check(count));
        assert_eq!(results, [Ok(()), Err(few), Ok(()), Ok(()), Err(many)]);
    }

    /// İstenmeyen türde veya çok büyük dosya gönderilmeden durdurulmalı. Büyük harfli uzantı,
    /// sondaki asıl uzantı, uzantısız ad ve sınırdaki boyut denenir.
    /// A file of an unwanted kind or a very large one must be stopped before it is sent. An
    /// uppercase extension, the real last extension, a name without one and a size at the limit are
    /// tried.
    #[test]
    fn files_are_checked_by_extension_and_size() {
        let rule = FileRule::new().max_size(10).kinds(&["pdf", "png"]);
        assert_eq!(rule.check("Rapor.PDF", 10), Ok(()));
        let large = Error::with_limit(Code::FileTooLarge, Limit::Bytes(10));
        assert_eq!(rule.check("rapor.pdf", 11), Err(large));
        for name in ["rapor.pdf.exe", "pdf", "rapor"] {
            assert_eq!(rule.check(name, 1), Err(Error::new(Code::WrongFileType)));
        }
        assert_eq!(FileRule::new().check("rapor", u64::MAX), Ok(()));
    }
}
