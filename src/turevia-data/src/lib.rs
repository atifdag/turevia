//! Veri parçalarının davranışı: tablonun sütunları, süzülmesi, sıralanması, sayfaları ve seçimi.
//! Ekran çizmez.
//! The behaviour of the data parts: the columns, filtering, sorting, pages and selection of a
//! table. It draws no screen.
//!
//! ```
//! use turevia_data::{Cell, Column, Row, Table};
//! use turevia_locale::Locale;
//!
//! let rows = [
//!     Row::new("1", [Cell::from("Çınar"), Cell::from(12)]),
//!     Row::new("2", [Cell::from("Cem"), Cell::from(40)]),
//! ];
//! let mut table = Table::new([Column::text("name"), Column::number("orders", 0)]);
//! table.press_heading("name", false);
//! assert_eq!(table.found(&rows, &Locale::TURKISH), [1, 0]);
//! ```

mod cell;
mod column;
mod filter;
mod table;

pub use cell::{Cell, Row};
pub use column::{Column, ColumnKind};
pub use filter::Filter;
pub use table::{Order, Query, Table};
