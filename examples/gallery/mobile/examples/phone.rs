//! Telefon uygulamasının Kotlin veya Swift kodunu ve kitaplığını hazırlar.

use gallery_common::GalleryTexts;
use turevia_phone::Phone;
use turevia_theme::Theme;

fn main() -> std::process::ExitCode {
    Phone::new("gallery-mobile", &Theme::ALL)
        .texts::<GalleryTexts>("io.github.atifdag.turevia.gallery", "GalleryTexts")
        .run()
}
