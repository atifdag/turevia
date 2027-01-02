//! Kitaptaki ve tanıtım sayfasındaki örnekleri test olarak derler. Yayımlanmaz.
//! Compiles the examples in the book and on the introduction page as tests. It is not published.

mod customers;

pub use customers::{NAME_TAKEN, customer_form, customer_table};

/// Kitaptaki uygulamanın yazıları. Örnek uygulamanın yazı takımıdır; kitap için ayrı çeviri dosyası
/// tutulmaz.
/// Texts of the app in the book. They are the text set of the example app; no separate
/// translation file is kept for the book.
pub use gallery_common::GalleryTexts as ShopTexts;

#[cfg(doctest)]
include!(concat!(env!("OUT_DIR"), "/pages.rs"));
