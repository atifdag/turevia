//! Dışa aktarma: tablodaki kayıtlar Excel dosyasına ve yazdırılacak rapora dönüşür.
//! Exporting: the records of a table become an Excel file and a report to print.
//!
//! ```
//! use turevia_data::{Cell, ColumnKind};
//! use turevia_export::Report;
//! use turevia_locale::Locale;
//! use turevia_messages::Words;
//!
//! let words = Words::of(&Locale::TURKISH);
//! let columns = [(words.title, ColumnKind::Text), (words.messages, ColumnKind::Number(0))];
//! let rows = [vec![Cell::from("Masa"), Cell::from(1_200)]];
//! let report = Report::new(words.folders, columns, rows);
//! assert_eq!(report.file_name("xlsx"), "Klasörler.xlsx");
//! assert!(report.xlsx(&Locale::TURKISH).starts_with(b"PK"));
//! ```

mod paper;
mod report;
mod xlsx;
mod zip;

pub use report::Report;

/// Excel dosyasının türü; indirirken tarayıcıya verilir.
/// The type of an Excel file; given to the browser when downloading.
pub const EXCEL_TYPE: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
