//! Dillerin yazım alışkanlıkları: yön, sayı ve tarih yazımı, arama.
//!
//! ```
//! use turevia_locale::{Date, Locale};
//!
//! let day = Date::new(2026, 12, 25).unwrap();
//! assert_eq!(Locale::TURKISH.numbers.format(123_450, 2), "1.234,50");
//! assert_eq!(Locale::TURKISH.dates.format(day), "25.12.2026");
//! ```

mod date;
pub mod letters;
mod locale;
mod number;
pub mod search;

pub use date::{Date, DateOrder, DateStyle, ParseDateError};
pub use locale::{Direction, Locale};
pub use number::{Amount, NumberStyle};
