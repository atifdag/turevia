//! Dillerin yazım alışkanlıkları: yön, sayı ve tarih yazımı, arama ve sıralama.
//! The writing habits of languages: direction, numbers and dates, search and sorting.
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
mod sort;
mod texts;
mod time;

pub use date::{Date, DateOrder, DateStyle, ParseDateError, Weekday};
pub use fill::{Plurals, Value, fill};
pub use locale::{Direction, Locale};
pub use number::{Amount, Currency, NumberStyle};
pub use sort::SortKey;
pub use texts::Texts;
#[doc(hidden)]
pub use texts::{check_known, find_text, read_texts, text_or};
pub use time::{DateTime, ParseTimeError, Time, TimeStyle};
