//! Dışa aktarılacak dosyayı ve yazdırılacak sayfayı telefona verir.
//! Gives the phone the file to export and the page to print.

use turevia_export::{EXCEL_TYPE, Report};
use turevia_locale::Locale;

/// Telefonda dışa aktarılacak rapor. Dosyanın yerini kullanıcı telefonun kendi penceresinde seçer.
/// The report to export on the phone. The user chooses the place of the file in the phone's own
/// window.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PhoneReport {
    /// Uzantısı olmayan adı; yazdırma işinin adıdır.
    /// Its name without an extension; it is the name of the print job.
    pub title: String,
    /// Excel dosyasının uzantısıyla birlikte önerilen adı.
    /// The suggested name of the Excel file with its extension.
    pub file_name: String,
    /// Excel dosyasının türü.
    /// The type of the Excel file.
    pub media_type: String,
    /// Excel dosyası.
    /// The Excel file.
    pub excel: Vec<u8>,
    /// Yazdırılacak sayfa, HTML olarak.
    /// The page to print, as HTML.
    pub page: String,
}

impl PhoneReport {
    /// Raporu verilen dilde yazar.
    /// Writes the report in the given language.
    #[must_use]
    pub fn new(report: &Report, locale: &Locale) -> Self {
        Self {
            title: report.title().to_owned(),
            file_name: report.file_name("xlsx"),
            media_type: EXCEL_TYPE.to_owned(),
            excel: report.xlsx(locale),
            page: report.page(locale),
        }
    }
}
