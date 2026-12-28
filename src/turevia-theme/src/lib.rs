//! Turevia arayüzünün görünümü: temalar, renkler, ölçüler ve simgeler.
//!
//! Parçalar renk değeri değil, rengin görevini kullanır. Aynı tanımdan web, Android ve iPhone
//! karşılıkları üretilir.
//!
//! ```
//! use turevia_theme::{Color, Theme};
//!
//! assert_eq!(Theme::TUREVIA.light.surface, Color::hex("#FFFFFF"));
//! assert!(Theme::TUREVIA.check().is_ok());
//! ```

mod button;
mod color;
mod icon;
pub mod output;
pub mod size;
mod theme;
mod themes;

pub use button::{ButtonColors, ButtonKind, HOVER, PRESS};
pub use color::Color;
pub use icon::Icon;
pub use theme::{Colors, GLASS_COVER, Look, Theme, Unreadable};
