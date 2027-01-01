//! Form alanlarının doğrulama kuralları: e-posta, telefon, T.C. kimlik numarası, sayı, para,
//! tarih ve ötekiler.\
//! Validation rules for form fields: email, phone, Turkish identity number, numbers, money, dates
//! and others.
//!
//! Kullanıcı bir alana ne yazdığını bilir ama uygulamanın sakladığı biçimi bilmez: “0312 000 00
//! 00” yazar, uygulama `+903120000000` saklar. Bu paket aradaki işi yapar. Yazılanı okur,
//! saklanacak değere çevirir, yanlışsa nedenini söyler. Ekran çizmez; aynı kural web sayfasında,
//! masaüstünde, telefonda ve sunucuda aynı sonucu verir.\
//! Users know what they typed into a field but not the form the app stores: they type “0312 000 00
//! 00” and the app stores `+903120000000`. This package does the work in between. It reads the
//! text, turns it into the value to store and, if it is wrong, says why. It draws no screen; the
//! same rule gives the same result on a web page, on the desktop, on a phone and on a server.
//!
//! # Yazılanı okumak / Reading what was typed
//! Bir yazıyı okuyan kurallar [`Rule`] arayüzünü uygular. [`read`](Rule::read) değeri veya hatayı
//! verir. Boş alan hata değildir, `Ok(None)` döner; alan zorunluysa [`require`] ile denetleyin.\
//! The rules that read a text implement the [`Rule`] interface. [`read`](Rule::read) gives the
//! value or the error. An empty field is not an error, `Ok(None)` comes back; if the field is
//! required, check it with [`require`].
//!
//! ```
//! use turevia_locale::Locale;
//! use turevia_validation::{Code, EmailRule, PhoneRule, Rule, require};
//!
//! let locale = Locale::TURKISH;
//! let phone = PhoneRule.read(&locale, "0312 000 00 00");
//! assert_eq!(phone, Ok(Some("+903120000000".to_owned())));
//! assert_eq!(PhoneRule.read(&locale, "0312").unwrap_err().code, Code::InvalidPhone);
//!
//! let email = EmailRule.read(&locale, "").unwrap();
//! assert_eq!(email, None);
//! assert_eq!(require(email).unwrap_err().code, Code::Required);
//! ```
//!
//! * Yazı ve iletişim: [`TextRule`], [`EmailRule`], [`PhoneRule`], [`IdentityNumberRule`].\
//!   Text and contact: [`TextRule`], [`EmailRule`], [`PhoneRule`], [`IdentityNumberRule`].
//! * Sayı ve para: [`NumberRule`], [`MoneyRule`].\
//!   Numbers and money: [`NumberRule`], [`MoneyRule`].
//! * Zaman: [`DateRule`], [`TimeRule`], [`DateTimeRule`].\
//!   Time: [`DateRule`], [`TimeRule`], [`DateTimeRule`].
//! * Renk: [`ColorRule`].\
//!   Color: [`ColorRule`].
//!
//! # Seçimi ve dosyayı denetlemek / Checking choices and files
//! Seçim sayısında ve dosyada okunacak bir yazı yoktur. Bu yüzden [`CountRule`] ve [`FileRule`],
//! [`Rule`] arayüzünü uygulamaz; doğrudan `check` ile çalışır.\
//! With a number of choices or a file there is no text to read. That is why [`CountRule`] and
//! [`FileRule`] do not implement the [`Rule`] interface; they work directly with `check`.
//!
//! ```
//! use turevia_validation::{Code, CountRule, FileRule};
//!
//! let days = CountRule::new().min(2);
//! assert_eq!(days.check(1).unwrap_err().code, Code::TooFew);
//!
//! let papers = FileRule::new().max_size(5_000_000).kinds(&["pdf"]);
//! assert_eq!(papers.check("offer.pdf", 120_000), Ok(()));
//! assert_eq!(papers.check("photo.png", 120_000).unwrap_err().code, Code::WrongFileType);
//! ```
//!
//! # Yazarken yardım / Help while typing
//! Kullanıcı yazarken [`edit`](Rule::edit) rakamları gruplar ve imleci yerinde tutar. Alandan
//! çıkınca [`tidy`](Rule::tidy) doğru yazıyı alışılmış biçime getirir. Okunamayan yazı hiçbir
//! zaman sessizce değiştirilmez; kullanıcı onu görür ve kendisi düzeltir.\
//! While the user types, [`edit`](Rule::edit) groups the digits and keeps the caret in place. When
//! the user leaves the field, [`tidy`](Rule::tidy) brings a correct text into the usual form. A
//! text that cannot be read is never changed silently; the user sees it and corrects it.
//!
//! ```
//! use turevia_locale::Locale;
//! use turevia_validation::{Input, PhoneRule, Rule};
//!
//! let locale = Locale::TURKISH;
//! let typed = PhoneRule.edit(&locale, &Input::at_end("0312"), Input::at_end("03125"));
//! assert_eq!(typed.text, "0312 5");
//! assert_eq!(PhoneRule.tidy(&locale, "0312 500 00 00"), "+90 312 500 00 00");
//! ```
//!
//! # Hata / Errors
//! Hata bir cümle değil, bir [`Code`] ve varsa aşılan sınırdır. Kullanıcının yazdığını taşımaz,
//! bu yüzden kayıtlara kişisel bilgi düşmez. Cümleyi kullanıcının dilinde uygulama gösterir.\
//! An error is not a sentence but a [`Code`] and the limit that was crossed, if any. It does not
//! carry what the user typed, so no personal information ends up in the logs. The app shows the
//! sentence in the language of the user.

mod caret;
mod choice;
mod color;
mod date;
mod email;
mod error;
mod identity;
mod money;
mod number;
mod phone;
mod rule;
mod text;
mod time;

pub use choice::{CountRule, FileRule};
pub use color::ColorRule;
pub use date::DateRule;
pub use email::EmailRule;
pub use error::{Code, Error, Limit};
pub use identity::IdentityNumberRule;
pub use money::MoneyRule;
pub use number::NumberRule;
pub use phone::PhoneRule;
pub use rule::{Input, Rule, require};
pub use text::TextRule;
pub use time::{DateTimeRule, TimeRule};
