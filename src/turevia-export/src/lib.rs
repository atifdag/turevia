//! Tablodaki kayıtları Excel dosyasına ve yazdırılacak rapora çevirir.\
//! Turns the records of a table into an Excel file and a report to print.
//!
//! Kullanıcı listeyi başka bir yerde kullanmak istediğinde iki şey ister: Excel'de açılan bir
//! dosya veya kâğıda ya da PDF'e basılan bir sayfa. İkisi de aynı [`Report`] değerinden çıkar.
//! Excel kurulu olması gerekmez ve paket başka üreticinin paketine bağlı değildir; web
//! sayfasında, masaüstünde ve sunucuda çalışır.\
//! When users want to use a list somewhere else they want one of two things: a file that opens in
//! Excel, or a page printed on paper or as a PDF. Both come out of the same [`Report`] value. Excel
//! does not have to be installed and the package does not depend on packages by others; it works on
//! a web page, on the desktop and on a server.
//!
//! # Raporu kurmak / Building the report
//! * [`Report::of_table`]: ekrandaki tablodan. Seçili satır varsa yalnız onlar, yoksa aramada ve
//!   filtrede kalanlar girer; gizlenen sütun girmez.\
//!   [`Report::of_table`]: from the table on the screen. If rows are chosen only they go in,
//!   otherwise those left by the search and the filters; a hidden column does not go in.
//! * [`Report::of_sheet`]: hesap tablosundan, ekranda görünen hâliyle.\
//!   [`Report::of_sheet`]: from a sheet, as it is seen on the screen.
//! * [`Report::new`]: başlığını, sütunlarını ve satırlarını kendiniz vererek.\
//!   [`Report::new`]: by giving its title, columns and rows yourself.
//!
//! # Dosyayı ve sayfayı almak / Getting the file and the page
//! * [`Report::xlsx`] Excel dosyasının içeriğini verir. Sayı, para ve tarih yazı olarak değil
//!   kendi türüyle yazılır; Excel'de toplanabilir ve sıralanabilir.\
//!   [`Report::xlsx`] gives the content of the Excel file. Numbers, money and dates are written as
//!   their own kind and not as text, so they can be added up and sorted in Excel.
//! * [`Report::page`] yazdırma penceresini kendisi açan bir sayfa verir; PDF de oradan
//!   kaydedilir.\
//!   [`Report::page`] gives a page that opens the print window by itself; a PDF is saved from there
//!   too.
//! * [`Report::file_name`] başlıktan, her işletim sisteminde kaydedilebilen bir dosya adı kurar.\
//!   [`Report::file_name`] builds a file name from the title that can be saved on every operating
//!   system.
//!
//! ```
//! use turevia_data::{Cell, ColumnKind};
//! use turevia_export::Report;
//! use turevia_locale::Locale;
//! use turevia_messages::Words;
//!
//! let words = Words::of(&Locale::TURKISH);
//! let columns = [(words.title, ColumnKind::Text), (words.messages, ColumnKind::Number(0))];
//! let rows = [vec![Cell::from("A-100"), Cell::from(1_200)]];
//! let report = Report::new(words.folders, columns, rows);
//! assert_eq!(report.file_name("xlsx"), "Klasörler.xlsx");
//! assert!(report.xlsx(&Locale::TURKISH).starts_with(b"PK"));
//! assert!(report.page(&Locale::TURKISH).contains("1.200"));
//! ```

mod paper;
mod report;
mod xlsx;
mod zip;

pub use report::Report;

/// Excel dosyasının türü; indirirken tarayıcıya verilir.\
/// The type of an Excel file; given to the browser when downloading.
pub const EXCEL_TYPE: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
