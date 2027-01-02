//! Web, masaüstü ve telefon uygulamaları için arayüz kütüphanesinin giriş paketi.\
//! The entry package of a user interface library for web, desktop and phone apps.
//!
//! Turevia bir uygulamanın ekranını kuran parçaları, bu parçaların ortak davranışını ve
//! görünümünü birlikte verir. Kurallar bir kez yazılır: aynı form, aynı tablo ve aynı hata
//! cümlesi web sayfasında, bilgisayarda ve sunucuda aynı sonucu verir. Türkçe, İngilizce ve
//! Arapça hazır gelir.\
//! Turevia brings together the parts that make up the screen of an app, their shared behavior and
//! their look. The rules are written once: the same form, the same table and the same error message
//! give the same result on a web page, on a computer and on a server. Turkish, English and Arabic
//! are ready.
//!
//! # Kurulum / Setup
//! Bu paket tek başına bir şey kurmaz; yalnız adını yazdığınız özellikler gelir. Örneğin sunucuda
//! yalnız doğrulama gerekiyorsa ekran parçaları indirilmez.\
//! This package installs nothing on its own; only the features you name are brought in. For
//! example, if a server needs only validation, no screen parts are downloaded.
//!
//! ```toml
//! [dependencies]
//! turevia = { version = "0.1", features = ["messages"] }
//! ```
//!
//! # Özellikler / Features
//! * `locale`: sayı, para, tarih ve saat yazımı, her dilde arama ve sıralama.\
//!   `locale`: writing numbers, money, dates and times; searching and sorting in every language.
//! * `validation`: e-posta, telefon, T.C. kimlik numarası, tarih ve benzeri alanların kuralları.\
//!   `validation`: rules for email, phone, Turkish identity number, date and similar fields.
//! * `messages`: üç dilde hazır hata cümleleri ve “Kaydet” gibi ortak sözler.\
//!   `messages`: ready error messages and common words such as “Save” in three languages.
//! * `form`: alanların değeri, görünecek hatalar, gönderme ve adımlar.\
//!   `form`: the values of the fields, the errors to show, submitting and steps.
//! * `data` ve `export`: tablo, grafik, ağaç ve hesap tablosu; Excel'e aktarma ve yazdırma.\
//!   `data` and `export`: tables, charts, trees and sheets; exporting to Excel and printing.
//! * `shell` ve `screens`: gezinme, menüler ve komut paleti; takvim, iş panosu ve öteki hazır
//!   ekranlar.\
//!   `shell` and `screens`: navigation, menus and the command palette; calendar, task board and the
//!   other ready screens.
//! * `theme` ve `fonts`: temalar, renkler, ölçüler, simgeler ve yazı tipleri.\
//!   `theme` and `fonts`: themes, colors, sizes, icons and fonts.
//! * `web`: web sayfasının parçaları. `desktop`: Windows, macOS ve Linux parçaları; `gpu` onları
//!   ekran kartıyla çizer, `vault` oturum anahtarları için sistemin şifreli kasasını açar.\
//!   `web`: the parts of web pages. `desktop`: the parts for Windows, macOS and Linux; `gpu` draws
//!   them with the graphics card and `vault` opens the encrypted vault of the system for session keys.
//!
//! # Örnek / Example
//! Yazılan telefon numarasını okur, yanlışsa nedenini kullanıcının dilinde söyler:\
//! Reads the phone number that was typed and, if it is wrong, says why in the language of the user:
//!
//! ```
//! # #[cfg(feature = "messages")] {
//! use turevia::locale::Locale;
//! use turevia::messages::Messages;
//! use turevia::validation::{PhoneRule, Rule};
//!
//! let locale = Locale::ENGLISH;
//! let number = PhoneRule.read(&locale, "0312 000 00 00").unwrap();
//! assert_eq!(number.as_deref(), Some("+903120000000"));
//!
//! let error = PhoneRule.read(&locale, "0312").unwrap_err();
//! let sentence = Messages::of(&locale).text(&error, &locale).unwrap();
//! assert!(sentence.contains("+90 312 000 00 00"));
//! # }
//! ```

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
