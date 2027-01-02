//! Tablo, grafik, ağaç, pano ve hesap tablosunun ekran çizmeyen bölümü.\
//! The part of tables, charts, trees, boards and sheets that draws no screen.
//!
//! Bir listede arama yapmak, sütuna göre sıralamak, sayfa çevirmek veya bir grafiğin sütunlarını
//! ölçmek her ekranda aynı işin yeniden yazılmasını ister. Bu paket o işi bir kez yapar.
//! Kullanıcının seçimlerini tutar ve ekranda ne görüneceğini söyler; çizimi web, masaüstü veya
//! telefon parçası yapar. Ekranı olmayan bir programda, örneğin sunucuda da kullanılabilir.\
//! Searching a list, sorting by a column, turning pages or measuring the columns of a chart has to
//! be written again for every screen. This package does that work once. It keeps the choices of the
//! user and says what is to be seen on the screen; the web, desktop or phone part does the drawing.
//! It can also be used in a program without a screen, for example on a server.
//!
//! # Paketin bölümleri / What is inside
//! * [`Table`]: arama, filtre, sıralama, sayfalar, seçilen satırlar ve sütun ayarları.\
//!   [`Table`]: search, filters, sorting, pages, chosen rows and column settings.
//! * [`Remote`]: kayıtları sunucuda duran tablonun gelen sayfası, bekleyen sorusu ve hatası;
//!   [`Gather`] hepsini parça parça toplar.\
//!   [`Remote`]: the page that came, the waiting query and the fault of a table whose records are on a
//!   server; [`Gather`] collects them all part by part.
//! * [`Chart`]: sütun, çubuk, çizgi, alan ve halka grafiklerinin ölçüleri ve okunan değerleri.\
//!   [`Chart`]: the measures and the read values of column, bar, line, area and ring charts.
//! * [`Tree`]: açılıp kapanan dallar ve klavyeyle gezinme; [`path`] konum yolunu verir.\
//!   [`Tree`]: branches that open and close, and walking with the keyboard; [`path`] gives the path
//!   bar.
//! * [`Board`]: kutuları taşınan, boyu değişen ve gizlenen pano.\
//!   [`Board`]: a board whose boxes are moved, resized and hidden.
//! * [`Sheet`]: hücreleri yerinde düzenlenen ve değişiklikleri topluca kaydedilen hesap tablosu.\
//!   [`Sheet`]: a sheet whose cells are edited in place and whose changes are saved together.
//! * [`Change`] ve [`trend`]: özet kartındaki yüzde değişim ve küçük eğilim çizgisi.\
//!   [`Change`] and [`trend`]: the percent change and the small trend line of a summary card.
//!
//! # Tablo / Table
//! Kayıtlar uygulamada durur; tablo yalnız kullanıcının seçimlerini saklar. Sütunları tanımlayın,
//! kullanıcının yaptığını bildirin, sonra hangi satırların hangi sırayla görüneceğini sorun.
//! Türkçe adlar Türk alfabesine göre sıralanır: “Cem”, “Çınar”dan önce gelir.\
//! The records stay in the app; the table keeps only the choices of the user. Define the columns,
//! report what the user does, then ask which rows are seen and in what order. Turkish names are
//! sorted by the Turkish alphabet: “Cem” comes before “Çınar”.
//!
//! ```
//! use turevia_data::{Cell, Column, Row, Table};
//! use turevia_locale::Locale;
//!
//! let rows = [
//!     Row::new("1", [Cell::from("Çınar"), Cell::from(12)]),
//!     Row::new("2", [Cell::from("Cem"), Cell::from(40)]),
//!     Row::new("3", [Cell::from("Deniz"), Cell::from(7)]),
//! ];
//! let mut table = Table::new([Column::text("name"), Column::number("orders", 0)]);
//!
//! table.press_heading("name", false);
//! assert_eq!(table.found(&rows, &Locale::TURKISH), [1, 0, 2]);
//!
//! table.search("çın");
//! assert_eq!(table.found(&rows, &Locale::TURKISH), [0]);
//! ```
//!
//! # Grafik / Chart
//! Değerler tam sayı olarak verilir: iki basamaklı sayıda `1250`, 12,50 demektir. Grafik değer
//! çizgilerini yuvarlak sayılara koyar ve ekran okuyucunun okuyacağı cümleyi de hazırlar.\
//! The values are given as whole numbers: with two decimals `1250` means 12.50. The chart puts the
//! value lines at round numbers and also prepares the sentence a screen reader reads.
//!
//! ```
//! use turevia_data::{Chart, ChartKind, ColumnKind};
//! use turevia_locale::Locale;
//!
//! let chart = Chart::new(ChartKind::Columns, ColumnKind::Number(0), ["2025", "2026"])
//!     .with("Ada", [1_200, 3_400]);
//! assert_eq!(chart.say(1, &Locale::ENGLISH), "2026, Ada: 3,400");
//! ```

mod board;
mod cell;
mod chart;
mod clip;
mod column;
mod filter;
mod remote;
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
pub use remote::{Answer, Ask, Gather, Remote, Total};
pub use sheet::{Sheet, SheetChanges, SheetColumn, SheetKey, SheetKind, SheetPlace};
pub use sheet_work::{SheetHeld, SheetWork};
pub use summary::{Change, trend};
pub use table::{Order, Query, Table};
pub use tree::{Below, Tree, TreeItem, TreeKey, TreeRow, hidden_steps, path};
