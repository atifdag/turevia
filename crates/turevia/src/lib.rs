//! Turevia'nın giriş paketi. Yalnız seçilen özelliklerin paketleri kurulur.

#[cfg(feature = "locale")]
#[doc(inline)]
pub use turevia_locale as locale;
#[cfg(feature = "messages")]
#[doc(inline)]
pub use turevia_messages as messages;
#[cfg(feature = "validation")]
#[doc(inline)]
pub use turevia_validation as validation;
