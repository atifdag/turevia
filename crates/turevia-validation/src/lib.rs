//! Form alanlarının doğrulama kuralları.
//!
//! Her kural [`Rule`] arayüzünü uygular: yazarken düzeltir, yazılanı saklanacak değere çevirir ve
//! kullanıcı alandan çıkınca düzgün biçimde gösterir. Ekranı bilmez, başka pakete bağlı değildir.
//!
//! ```
//! use turevia_validation::{Code, Locale, Rule, TextRule};
//!
//! let rule = TextRule::new().min(3);
//! assert_eq!(rule.read(&Locale::TURKISH, " Ada "), Ok(Some("Ada".to_owned())));
//! assert_eq!(rule.read(&Locale::TURKISH, "Al").unwrap_err().code, Code::TooShort);
//! ```

mod date;
mod error;
mod letters;
mod locale;
mod number;
mod rule;
mod text;

pub use date::{Date, DateOrder, DateStyle};
pub use error::{Code, Error, Limit};
pub use locale::{Direction, Locale};
pub use number::NumberStyle;
pub use rule::{Rule, require};
pub use text::TextRule;
