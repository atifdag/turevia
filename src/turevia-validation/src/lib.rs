//! Form alanlarının doğrulama kuralları.
//! Validation rules for form fields.
//!
//! Her kural [`Rule`] arayüzünü uygular: yazarken düzeltir, yazılanı saklanacak değere çevirir ve
//! kullanıcı alandan çıkınca düzgün biçimde gösterir. Ekranı bilmez.
//! Every rule implements the [`Rule`] interface: it corrects while typing, turns the text into the
//! value to store and shows it neatly when the user leaves the field. It does not know the screen.
//!
//! ```
//! use turevia_locale::Locale;
//! use turevia_validation::{Code, Rule, TextRule};
//!
//! let rule = TextRule::new().min(3);
//! assert_eq!(rule.read(&Locale::TURKISH, " Ada "), Ok(Some("Ada".to_owned())));
//! assert_eq!(rule.read(&Locale::TURKISH, "Al").unwrap_err().code, Code::TooShort);
//! ```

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
