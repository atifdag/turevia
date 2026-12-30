//! Bilgisayar uygulamaları için Iced ile yazılan ekran parçaları.
//! Screen parts for computer apps, written with Iced.
//!
//! Uygulama görünümü [`Ui`] ile bir kez kurar ve her parçaya verir. Iced klavye odağını ve ekran
//! okuyucuyu bilmediği için parçalar kendilerini [`Part`] ile tanıtır.
//! The app sets up the look once with [`Ui`] and gives it to every part. Iced does not know about
//! keyboard focus or screen readers, so the parts introduce themselves with [`Part`].

mod app_frame;
mod app_layout;
mod bar;
mod board;
mod button;
mod calendar;
mod cells;
mod chart;
mod choice;
mod color_box;
mod dialog;
mod entry;
#[cfg(feature = "export")]
mod export;
mod files;
mod filter_bar;
mod focus;
mod form;
mod frame;
mod grid;
mod layout;
mod list;
mod local;
mod long_text;
mod look_menu;
mod menu;
mod motion;
mod nav;
mod notice;
mod opener;
mod over;
mod page;
mod palette;
mod panes;
mod part;
mod popup;
mod range;
mod reader;
mod row;
mod screen;
mod segments;
mod sheet;
mod sheet_cells;
mod short;
mod shortcuts;
mod status;
mod system;
mod table;
mod tabs;
mod text_box;
mod tiles;
mod transfer;
mod tree;
mod ui;
mod watch;
mod window;
mod wrap;

pub use app_frame::AppFrame;
pub use bar::Tool;
pub use board::BoardView;
pub use button::Button;
pub use calendar::{DateBox, DayLimits, Moment};
pub use chart::ChartView;
pub use choice::{Checkbox, Checks, Options, Radios};
pub use color_box::ColorBox;
pub use dialog::Dialog;
pub use entry::{EntryScreen, SignIn, SignInForm, SplashScreen};
pub use files::{FileEvent, FilePicker};
pub use filter_bar::FilterBar;
pub use focus::{focus, tab, tabs};
pub use form::{FormAnswer, FormEvent, FormField, FormView, add_files};
pub use frame::Naming;
pub use grid::Grid;
pub use list::{SearchChecks, SearchSelect, Select};
pub use long_text::LongText;
pub use menu::{ContextMenu, MenuButton, MenuItem, SplitButton};
pub use notice::{Notice, NoticeEvent, Notices};
pub use page::Collapse;
pub use panes::PanelView;
pub use part::Part;
pub use range::Range;
pub use reader::{answer, read};
pub use row::Row;
pub use screen::Reader;
pub use segments::Segments;
pub use sheet::SheetView;
#[cfg(feature = "export")]
pub use system::Export;
pub use system::{Settings, glass, settings, system_locale};
pub use table::TableView;
pub use tabs::Tabs;
pub use text_box::{PasswordBox, TextBox};
pub use transfer::Transfer;
pub use tree::TreeView;
pub use ui::Ui;
pub use window::{WindowWork, window_settings};

pub use accesskit::Role;
