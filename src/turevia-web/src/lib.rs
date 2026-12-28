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

#[cfg(test)]
mod tests {
    use super::*;

    /// Tanımsız bir değişken, tarayıcının bütün satırı sessizce atmasına yol açar.
    #[test]
    fn every_variable_in_the_style_has_one_meaning() {
        let variables = output::css(&[Theme::TUREVIA]);
        for used in include_str!("style.css").split("var(").skip(1) {
            let name = &used[..used.find([')', ',']).expect("kapanan ayraç")];
            if name.starts_with("--tv-") {
                let count = variables.matches(&format!("{name}:")).count();
                assert_eq!(count, 1, "{name}");
            }
        }
    }
}
