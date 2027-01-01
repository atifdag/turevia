//! Turevia arayüzünün görünümü: temalar, renkler, ölçüler ve simgeler.\
//! The look of the Turevia interface: themes, colors, sizes and icons.
//!
//! Bir ekranda renkleri tek tek yazmak, koyu görünümde okunmayan yazılar ve sayfadan sayfaya
//! değişen düğmeler demektir. Burada renk adıyla değil göreviyle seçilir: yazı, zemin, asıl iş,
//! hata. Tema değişince bütün ekran birlikte değişir. Web, Android ve iPhone karşılıkları aynı
//! tanımdan üretilir.\
//! Writing colors one by one on a screen means text that cannot be read in the dark look and
//! buttons that change from page to page. Here a color is chosen by its role and not by its name:
//! text, ground, main action, error. When the theme changes, the whole screen changes together. The
//! web, Android and iPhone versions are generated from the same definition.
//!
//! # Paketin bölümleri / What is inside
//! * [`Theme`]: altı hazır tema; her biri açık ve koyu. Uygulama kendi temasını da kurabilir.\
//!   [`Theme`]: six ready themes, each light and dark. The app can build its own theme too.
//! * [`Look`]: kullanıcının açık, koyu veya sistemle aynı seçimi.\
//!   [`Look`]: the user's choice of light, dark or the same as the system.
//! * [`Icon`]: simgeler. [`Tone`]: bilgi, başarı, uyarı ve hata renkleri.\
//!   [`Icon`]: the icons. [`Tone`]: the colors of information, success, warning and error.
//! * [`size`]: düğme, satır ve boşluk ölçüleri.\
//!   [`size`]: the sizes of buttons, rows and spaces.
//! * [`output`]: temanın CSS, Kotlin ve Swift karşılıkları.\
//!   [`output`]: the CSS, Kotlin and Swift versions of a theme.
//!
//! # Kendi temanız / Your own theme
//! Hazır bir temadan başlayın ve [`Theme::check`] ile her yazının zemininde okunduğunu
//! denetleyin. Aşağıdaki renk beyaz yazıyla okunmayacak kadar açıktır:\
//! Start from a ready theme and use [`Theme::check`] to see that every text can be read on its
//! ground. The color below is too light to be read with white text:
//!
//! ```
//! use turevia_theme::{Color, Theme};
//!
//! assert!(Theme::TUREVIA.check().is_ok());
//!
//! let mut mine = Theme { id: "mine", ..Theme::TUREVIA };
//! mine.light.accent = Color::hex("#FFE9A8");
//! assert!(mine.check().is_err());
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

/// Bahar temasının zemin fotoğrafı, WebP biçiminde. Sayfaya [`output::picture`] ile konur.\
/// The ground photo of the Spring theme, in WebP. It is put on the page with [`output::picture`].
pub const SPRING_PICTURE: &[u8] = include_bytes!("../pictures/spring.webp");
