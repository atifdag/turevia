//! Dillerin yazım alışkanlıkları: yön, sayı ve tarih yazımı, arama.
//! The writing habits of languages: direction, numbers and dates, and search.
//!
//! ```
//! use turevia_locale::{Date, Locale};
//!
//! let day = Date::new(2026, 12, 25).unwrap();
//! assert_eq!(Locale::TURKISH.numbers.format(123_450, 2), "1.234,50");
//! assert_eq!(Locale::TURKISH.dates.format(day), "25.12.2026");
//! ```

mod date;
mod fill;
pub mod letters;
mod locale;
mod number;
pub mod search;
mod texts;

pub use date::{Date, DateOrder, DateStyle, ParseDateError};
pub use fill::{Plurals, Value, fill};
pub use locale::{Direction, Locale};
pub use number::{Amount, NumberStyle};
pub use texts::Texts;
#[doc(hidden)]
pub use texts::{check_known, check_texts, find_text, text_or};
