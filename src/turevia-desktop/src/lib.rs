//! Bilgisayar uygulamaları için Iced ile yazılan ekran parçaları.
//! Screen parts for computer apps, written with Iced.
//!
//! Uygulama görünümü [`Ui`] ile bir kez kurar ve her parçaya verir. Iced klavye odağını ve ekran
//! okuyucuyu bilmediği için parçalar kendilerini [`Part`] ile tanıtır.
//! The app sets up the look once with [`Ui`] and gives it to every part. Iced does not know about
//! keyboard focus or screen readers, so the parts introduce themselves with [`Part`].

mod button;
mod focus;
mod layout;
mod part;
mod reader;
mod row;
mod screen;
mod segments;
mod system;
mod ui;

pub use button::Button;
pub use focus::{tab, tabs};
pub use part::Part;
pub use reader::{answer, read};
pub use row::Row;
pub use screen::Reader;
pub use segments::Segments;
pub use system::{Settings, glass, settings, system_locale};
pub use ui::Ui;

pub use accesskit::Role;
