//! Dışa aktarmanın sonucu: dosyanın yeri veya neden yazılamadığı.
//! The result of exporting: the place of the file, or why it could not be written.

use turevia::desktop::Export;
use turevia::export::Report;
use turevia::locale::Locale;

/// Raporu verir ve kullanıcıya yazılacak sözü döndürür; yazdırma penceresi açıldıysa söz yoktur.
/// Gives the report and returns what to write to the user; if the print window opened there is
/// nothing to say.
pub fn give(export: Export, report: &Report, locale: &Locale) -> String {
    match export.give(report, locale) {
        Ok(path) => path.map_or_else(String::new, |path| path.display().to_string()),
        Err(error) => error.to_string(),
    }
}
