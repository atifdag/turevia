//! Turevia arayüzünün görünümü: temalar, renkler, ölçüler ve simgeler.
//! The look of the Turevia interface: themes, colors, sizes and icons.
//!
//! Parçalar renk değeri değil, rengin görevini kullanır. Aynı tanımdan web, Android ve iPhone
//! karşılıkları üretilir.
//! Parts use the role of a color, not its value. The web, Android and iPhone versions are generated
//! from the same definition.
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
mod series;
pub mod size;
mod theme;
mod themes;
mod tone;

pub use button::{ButtonColors, ButtonKind, HOVER, PRESS};
pub use color::Color;
pub use icon::Icon;
pub use series::{SERIES, SeriesColor};
pub use theme::{
    BAR_GLOW, BAR_TINT, Bar, BarColors, Colors, GLASS_COVER, Look, SCENE_COVER, Theme, Unreadable,
};
pub use tone::Tone;

/// Bahar temasının zemin fotoğrafı, WebP biçiminde. Sayfaya [`output::picture`] ile konur.
/// The ground photo of the Spring theme, in WebP. It is put on the page with [`output::picture`].
pub const SPRING_PICTURE: &[u8] = include_bytes!("../pictures/spring.webp");
