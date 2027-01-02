//! Sayı, para, tarih ve saati kullanıcının diliyle yazmak ve okumak; her dilde aramak ve
//! sıralamak.\
//! Writing and reading numbers, money, dates and times in the language of the user; searching and
//! sorting in every language.
//!
//! Aynı sayı Türkçede `1.234,50`, İngilizcede `1,234.50` yazılır. Türkçede “ı” ile “i” ayrı
//! harftir, Arapça sağdan sola okunur. Bu farklar gözden kaçınca kullanıcı yanlış tutar görür
//! veya aradığını bulamaz. Bu paket farkları tek yerde toplar: Türkçe, İngilizce ve Arapça
//! hazırdır, uygulama başka dil de ekleyebilir. Başka üreticinin paketine bağlı değildir.\
//! The same number is written `1.234,50` in Turkish and `1,234.50` in English. In Turkish “ı” and
//! “i” are different letters, and Arabic is read from right to left. When these differences are
//! missed, users see a wrong amount or cannot find what they search for. This package gathers the
//! differences in one place: Turkish, English and Arabic are ready and the app can add other
//! languages. It does not depend on packages by others.
//!
//! # Paketin bölümleri / What is inside
//! * [`Locale`]: bir dilin yönü ve bütün yazım alışkanlıkları; işe buradan başlanır.\
//!   [`Locale`]: the direction and all the writing habits of a language; this is where to start.
//! * [`NumberStyle`] ve [`Currency`]: sayı ve para yazımı.\
//!   [`NumberStyle`] and [`Currency`]: writing numbers and money.
//! * [`Money`]: para hesabı; toplama, yüzde, paylara bölme ve kur çevirme.\
//!   [`Money`]: arithmetic with money; sums, percentages, splitting and exchange rates.
//! * [`Date`], [`Time`] ve [`DateTime`]: gün, saat ve ikisi birlikte.\
//!   [`Date`], [`Time`] and [`DateTime`]: a day, a time of day and the two together.
//! * [`WorkDays`]: iş günü ve vade hesabı.\
//!   [`WorkDays`]: counting work days and due dates.
//! * [`search`] ve [`SortKey`]: büyük küçük harfe takılmayan arama ve dilin alfabesine göre
//!   sıralama.\
//!   [`search`] and [`SortKey`]: searching that does not stumble over capital letters, and sorting
//!   by the alphabet of the language.
//! * [`texts!`] ve [`fill`]: çeviri dosyaları ve içine değer konan yazılar.\
//!   [`texts!`] and [`fill`]: translation files and texts with values put into them.
//!
//! # Yazmak ve okumak / Writing and reading
//! Sayılar tam sayı olarak verilir: iki basamakta `123450`, 1.234,50 demektir. Böylece para
//! hesabında yuvarlama hatası olmaz.\
//! Numbers are given as whole numbers: with two decimals `123450` means 1,234.50. This way there
//! are no rounding errors in money.
//!
//! ```
//! use turevia_locale::{Currency, Date, Locale};
//!
//! let day = Date::new(2026, 12, 25).unwrap();
//! let (tr, en) = (Locale::TURKISH, Locale::ENGLISH);
//! assert_eq!(tr.numbers.format(123_450, 2), "1.234,50");
//! assert_eq!(en.numbers.format(123_450, 2), "1,234.50");
//! assert_eq!(Currency::LIRA.format(123_450, tr.numbers), "₺1.234,50");
//! assert_eq!(tr.dates.format(day), "25.12.2026");
//! assert_eq!(tr.dates.parse("25.12.2026"), Some(day));
//! ```
//!
//! # Aramak ve sıralamak / Searching and sorting
//! ```
//! use turevia_locale::{Locale, search};
//!
//! let found = search::find("IŞIK", "ışık");
//! assert!(found.is_some());
//!
//! let mut names = ["Çınar", "Deniz", "Cem"];
//! names.sort_by_key(|name| Locale::TURKISH.sort_key(name));
//! assert_eq!(names, ["Cem", "Çınar", "Deniz"]);
//! ```

mod date;
mod fill;
pub mod letters;
mod locale;
mod money;
mod number;
pub mod search;
mod sort;
mod texts;
mod time;
mod work_days;

pub use date::{Date, DateOrder, DateStyle, ParseDateError, Weekday};
pub use fill::{Plurals, Value, fill};
pub use locale::{Direction, Locale};
pub use money::{Factor, Money, MoneyError, Rounding};
pub use number::{Amount, Currency, NumberStyle};
pub use sort::SortKey;
pub use texts::Texts;
#[doc(hidden)]
pub use texts::{check_known, find_text, read_texts, text_or};
pub use time::{DateTime, ParseDateTimeError, ParseTimeError, Time, TimeStyle};
pub use work_days::WorkDays;
