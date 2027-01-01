//! Seçimlerin sayısı ve dosyalar için kurallar.\
//! Rules for the number of choices and for files.

use crate::{Code, Error, Limit};

/// Seçenek ve dosya sayısına alt ve üst sınır koyar.\
/// Checks the number of selected options or files.
///
/// Örneğin bir ankette isteğe bağlı bir soruya iki ya da üç yanıt verilebilir.
/// Hiç yanıt verilmemesi de geçerlidir. Zorunlu sorularda boş seçimi ayrıca denetleyin.\
/// An optional survey question might allow two or three answers. Skipping the question is
/// also valid. For required questions, check for an empty selection separately.
///
/// ```
/// use turevia_validation::{Code, CountRule};
///
/// let answers = CountRule::new().min(2).max(3);
/// assert_eq!(answers.check(0), Ok(()));
/// assert_eq!(answers.check(1).unwrap_err().code, Code::TooFew);
/// assert_eq!(answers.check(2), Ok(()));
/// assert_eq!(answers.check(4).unwrap_err().code, Code::TooMany);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CountRule {
    min: usize,
    max: Option<usize>,
}

impl CountRule {
    /// Seçim sayısına sınır koymaz.\
    /// Allows any number of selections.
    ///
    /// ```
    /// use turevia_validation::CountRule;
    ///
    /// assert_eq!(CountRule::new().check(12), Ok(()));
    /// ```
    #[must_use]
    pub const fn new() -> Self {
        Self { min: 0, max: None }
    }

    /// En az bir seçim yapıldığında gereken toplam sayıyı belirler.\
    /// Sets the minimum count once the user makes a selection.
    ///
    /// # Panics
    ///
    /// `min` değeri `max` değerini aşarsa kural oluşturulamaz.\
    /// Panics if `min` exceeds `max`.
    ///
    /// # Örnek / Example
    /// ```
    /// use turevia_validation::{Code, CountRule};
    ///
    /// let days = CountRule::new().min(2);
    /// assert_eq!(days.check(0), Ok(()));
    /// assert_eq!(days.check(1).unwrap_err().code, Code::TooFew);
    /// ```
    #[must_use]
    pub const fn min(self, min: usize) -> Self {
        Self { min, ..self }.checked()
    }

    /// En fazla kaç seçenek işaretlenebileceğini belirler.\
    /// Limits how many options the user can select.
    ///
    /// # Panics
    ///
    /// `min` değeri `max` değerini aşarsa kural oluşturulamaz.\
    /// Panics if `min` exceeds `max`.
    ///
    /// # Örnek / Example
    /// ```
    /// use turevia_validation::{Code, CountRule};
    ///
    /// let colors = CountRule::new().max(2);
    /// assert_eq!(colors.check(2), Ok(()));
    /// assert_eq!(colors.check(3).unwrap_err().code, Code::TooMany);
    /// ```
    #[must_use]
    pub const fn max(self, max: usize) -> Self {
        Self {
            max: Some(max),
            ..self
        }
        .checked()
    }

    /// Üst sınırı verir. Sınır belirtilmemişse `None` döner.\
    /// Returns the maximum count, or `None` if no maximum was set.
    ///
    /// ```
    /// use turevia_validation::CountRule;
    ///
    /// assert_eq!(CountRule::new().largest(), None);
    /// assert_eq!(CountRule::new().max(3).largest(), Some(3));
    /// ```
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

    /// Seçim sayısını denetler. Sıfır her zaman kabul edilir.\
    /// Checks a selection count. Zero always passes.
    ///
    /// # Errors
    ///
    /// Sıfırdan büyük sayı alt sınırın altındaysa [`Code::TooFew`], üst sınırı aşıyorsa
    /// [`Code::TooMany`] döner.\
    /// A positive count below the minimum gives [`Code::TooFew`]. A count above the maximum gives
    /// [`Code::TooMany`].
    ///
    /// # Örnek / Example
    /// ```
    /// use turevia_validation::CountRule;
    ///
    /// let files = ["one.pdf", "two.pdf"];
    /// assert_eq!(CountRule::new().max(2).check(files.len()), Ok(()));
    /// ```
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

/// Bir dosyanın uzantısını ve bayt cinsinden boyutunu denetler.\
/// Checks one file’s extension and size in bytes.
///
/// Dosya adındaki son noktadan sonraki bölüm kullanılır. `rapor.PDF` ile `rapor.pdf`
/// aynı uzantıya sahiptir. Dosyanın içeriğini sunucuda ayrıca denetleyin.\
/// Only the part after the last dot counts. `report.PDF` and `report.pdf` have the same
/// extension. Check the file contents separately on the server.
///
/// ```
/// use turevia_validation::{Code, FileRule};
///
/// let receipt = FileRule::new().kinds(&["pdf"]).max_size(1_000_000);
/// assert_eq!(receipt.check("receipt.PDF", 1_000_000), Ok(()));
/// let wrong = receipt.check("receipt.pdf.exe", 42).unwrap_err();
/// assert_eq!(wrong.code, Code::WrongFileType);
/// let large = receipt.check("receipt.pdf", 1_000_001).unwrap_err();
/// assert_eq!(large.code, Code::FileTooLarge);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FileRule {
    max_size: Option<u64>,
    kinds: &'static [&'static str],
}

impl FileRule {
    /// Başlangıçta dosya boyutu ve uzantısı için sınır koymaz.\
    /// Starts with no restrictions on file size or extension.
    ///
    /// ```
    /// use turevia_validation::FileRule;
    ///
    /// assert_eq!(FileRule::new().check("notes", 500), Ok(()));
    /// ```
    #[must_use]
    pub const fn new() -> Self {
        Self {
            max_size: None,
            kinds: &[],
        }
    }

    /// Üst sınırı bayt cinsinden belirler. Sınıra eşit boyuttaki dosyalar kabul edilir.\
    /// Sets the size limit in bytes. A file exactly at the limit passes.
    ///
    /// ```
    /// use turevia_validation::{FileRule, Limit};
    ///
    /// let file = FileRule::new().max_size(512);
    /// assert_eq!(file.check("a.txt", 512), Ok(()));
    /// assert_eq!(file.check("b.txt", 513).unwrap_err().limit, Some(Limit::Bytes(512)));
    /// ```
    #[must_use]
    pub const fn max_size(self, bytes: u64) -> Self {
        Self {
            max_size: Some(bytes),
            ..self
        }
    }

    /// Uzantıları noktasız yazın. Karşılaştırmada İngilizce büyük ve küçük harfler eşdeğerdir.\
    /// List extensions without a leading dot. Matching ignores case for letters from A to Z.
    ///
    /// ```
    /// use turevia_validation::FileRule;
    ///
    /// let photo = FileRule::new().kinds(&["jpg", "png"]);
    /// assert_eq!(photo.check("lake.JPG", 800), Ok(()));
    /// assert!(photo.check("lake", 800).is_err());
    /// ```
    #[must_use]
    pub const fn kinds(self, kinds: &'static [&'static str]) -> Self {
        Self { kinds, ..self }
    }

    /// Kabul edilen uzantıları verir. Boş liste tüm uzantılara izin verir.\
    /// Lists the allowed extensions. An empty list permits any extension.
    ///
    /// ```
    /// use turevia_validation::FileRule;
    ///
    /// assert!(FileRule::new().extensions().is_empty());
    /// assert_eq!(FileRule::new().kinds(&["pdf"]).extensions(), &["pdf"]);
    /// ```
    #[must_use]
    pub const fn extensions(&self) -> &'static [&'static str] {
        self.kinds
    }

    /// Önce adın son uzantısını, ardından dosya boyutunu denetler. Dosyayı açmaz.\
    /// Checks the final extension before checking the size. It never opens the file.
    ///
    /// # Errors
    ///
    /// Uzantı uygun değilse [`Code::WrongFileType`], boyut sınırı aşılırsa [`Code::FileTooLarge`]
    /// döner.\
    /// Reports [`Code::WrongFileType`] for an unsupported extension or [`Code::FileTooLarge`] for
    /// excess size.
    ///
    /// # Örnek / Example
    /// ```
    /// use turevia_validation::{Code, FileRule};
    ///
    /// let file = FileRule::new().kinds(&["pdf"]).max_size(500);
    /// let error = file.check("invoice.pdf.exe", 501).unwrap_err();
    /// assert_eq!(error.code, Code::WrongFileType);
    /// ```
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
