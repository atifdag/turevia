//! Web için ekran parçaları.
//!
//! Aynı parça sunucuda ve tarayıcıda çizilir. Uygulama Leptos'un `csr`, `ssr` veya `hydrate`
//! özelliğini kendisi seçer, [`style`] metnini sayfaya ekler ve parçaları [`ThemeRoot`] içine
//! koyar.

mod button;
mod layout;
mod segments;
mod tooltip;

pub use button::*;
pub use layout::*;
pub use segments::*;
pub use tooltip::*;

use turevia_theme::{Theme, output};

/// Temaların ve parçaların stili. İlk tema, seçim yapılmamışsa kullanılır.
///
/// # Panics
///
/// Temanın kısa adında küçük harf, rakam ve tireden, yazı tipinin adında harf, rakam, boşluk ve
/// tireden başka karakter varsa durur.
#[must_use]
pub fn style(themes: &[Theme]) -> String {
    output::css(themes) + include_str!("style.css")
}
