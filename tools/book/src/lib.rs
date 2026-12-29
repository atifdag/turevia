//! Kitaptaki ve tanıtım sayfasındaki örnekleri test olarak derler. Yayımlanmaz.
//! Compiles the examples in the book and on the introduction page as tests. It is not published.

#[cfg(doctest)]
include!(concat!(env!("OUT_DIR"), "/pages.rs"));
