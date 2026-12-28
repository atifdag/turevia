//! Kitaptaki ve tanıtım sayfasındaki örnekleri test olarak derler. Yayımlanmaz.

#[cfg(doctest)]
mod pages {
    #[doc = include_str!("../../../README.md")]
    struct Home;
    #[doc = include_str!("../../../doc/userbook/tr/validation.md")]
    struct Turkish;
    #[doc = include_str!("../../../doc/userbook/en/validation.md")]
    struct English;
    #[doc = include_str!("../../../doc/userbook/ar/validation.md")]
    struct Arabic;
}
