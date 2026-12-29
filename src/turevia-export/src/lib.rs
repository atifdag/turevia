//! Dışa aktarma: tablodaki kayıtlar Excel dosyasına ve yazdırılacak rapora dönüşür.
//! Exporting: the records of a table become an Excel file and a report to print.
//!
//! ```
//! use turevia_data::{Cell, ColumnKind};
//! use turevia_export::Report;
//! use turevia_locale::Locale;
//!
//! let columns = [("Ürün", ColumnKind::Text), ("Adet", ColumnKind::Number(0))];
//! let rows = [vec![Cell::from("Masa"), Cell::from(1_200)]];
//! let report = Report::new("Stok", columns, rows);
//! assert_eq!(report.file_name("xlsx"), "Stok.xlsx");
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
