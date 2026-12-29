//! Veri parçalarının davranışı: tablonun sütunları, süzülmesi, sıralanması, sayfaları ve seçimi;
//! grafiğin ölçüleri ve okunan değerleri. Ekran çizmez.
//! The behaviour of the data parts: the columns, filtering, sorting, pages and selection of a
//! table; the measures and the read values of a chart. It draws no screen.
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

mod board;
mod cell;
mod chart;
mod clip;
mod column;
mod filter;
mod sheet;
mod sheet_work;
mod summary;
mod table;
mod tree;

pub use board::{BOARD_COLUMNS, Board, Tile, TileEdges, TileGrip, TileStep};
pub use cell::{Cell, Row};
pub use chart::{Bar, Chart, ChartKind, Entry, MOST_SERIES, Run, Series, Slice, Tick};
pub use column::{Column, ColumnKind};
pub use filter::Filter;
pub use sheet::{Sheet, SheetChanges, SheetColumn, SheetKey, SheetKind, SheetPlace};
pub use sheet_work::{SheetHeld, SheetWork};
pub use summary::{Change, trend};
pub use table::{Order, Query, Table};
pub use tree::{Below, Tree, TreeItem, TreeKey, TreeRow, hidden_steps, path};
