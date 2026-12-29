//! Turevia'nın giriş paketi. Yalnız seçilen özelliklerin paketleri kurulur.
//! The entry package of Turevia. Only the packages of the chosen features are installed.

#[cfg(feature = "data")]
#[doc(inline)]
pub use turevia_data as data;
#[cfg(feature = "desktop")]
#[doc(inline)]
pub use turevia_desktop as desktop;
#[cfg(feature = "export")]
#[doc(inline)]
pub use turevia_export as export;
#[cfg(feature = "fonts")]
#[doc(inline)]
pub use turevia_fonts as fonts;
#[cfg(feature = "form")]
#[doc(inline)]
pub use turevia_form as form;
#[cfg(feature = "locale")]
#[doc(inline)]
pub use turevia_locale as locale;
#[cfg(feature = "messages")]
#[doc(inline)]
pub use turevia_messages as messages;
#[cfg(feature = "screens")]
#[doc(inline)]
pub use turevia_screens as screens;
#[cfg(feature = "shell")]
#[doc(inline)]
pub use turevia_shell as shell;
#[cfg(feature = "theme")]
#[doc(inline)]
pub use turevia_theme as theme;
#[cfg(feature = "validation")]
#[doc(inline)]
pub use turevia_validation as validation;
#[cfg(feature = "web")]
#[doc(inline)]
pub use turevia_web as web;
