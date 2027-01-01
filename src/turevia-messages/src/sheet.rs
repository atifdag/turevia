//! Hesap tablosunun altındaki yazılar.\
//! The texts under a sheet.

use turevia_locale::{Locale, fill};
use turevia_validation::Error;

use crate::{Messages, Words};

/// Hatanın cümlesi. Hücrenin yeri verilirse sütunun başlığı ve satırın numarası başa yazılır.\
/// The sentence of the error. If the place of the cell is given, the heading of the column and the
/// number of the row are written at the start.
#[must_use]
pub fn sheet_error(place: Option<(&str, usize)>, error: &Error, locale: &Locale) -> Option<String> {
    let text = Messages::of(locale).text(error, locale)?;
    Some(match place {
        Some((heading, row)) => format!("{heading}, {row}: {text}"),
        None => text,
    })
}

/// Yapıştırılamayan hücrelerin sayısı, hücrenin önceki değeri ve kaydedilmemiş satırların sayısı.
/// Söylenecek bir şey yoksa boştur.\
/// The number of cells that could not be pasted, the old value of the cell and the number of
/// unsaved rows. It is empty if there is nothing to say.
#[must_use]
pub fn sheet_note(skipped: usize, before: Option<&str>, unsaved: usize, locale: &Locale) -> String {
    let words = Words::of(locale);
    let count = |text: &str, count: usize| {
        let count = i64::try_from(count).unwrap_or(i64::MAX);
        fill(text, locale, &[("count", count.into())])
    };
    let before = before.map(|text| {
        let text = if text.is_empty() { words.empty } else { text };
        fill(words.old_value, locale, &[("value", text.into())])
    });
    let parts = [
        (skipped > 0).then(|| count(words.not_pasted, skipped)),
        before,
        (unsaved > 0).then(|| count(words.changed_rows, unsaved)),
    ];
    parts.into_iter().flatten().collect::<Vec<_>>().join(" · ")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Yalnız söylenecek şeylerin yazıldığını sınar: hiçbir şey yokken ve ikisi birden varken
    /// yazılana bakılır.
    /// Tests that only what there is to say is written: the text is looked at with nothing and with
    /// two things to say.
    #[test]
    fn the_note_says_only_what_there_is() {
        let tr = Locale::TURKISH;
        assert_eq!(sheet_note(0, None, 0, &tr), "");
        assert_eq!(
            sheet_note(0, Some(""), 2, &tr),
            "Önceki değer: Boş · Kaydedilmemiş satır: 2"
        );
    }
}
