//! Uygulamayı sınamak için araçlar. Yalnız sınamada kullanılır; `[dev-dependencies]` altına eklenir.\
//! Tools for testing an app. They are used only in tests; the package is added under
//! `[dev-dependencies]`.
//!
//! # Bölümler / Parts
//! * [`Samples`]: kurallardan geçen uydurma kişi, kuruluş, adres, telefon, IBAN, tutar ve tarih.\
//!   [`Samples`]: made-up people, organizations, addresses, phones, IBANs, amounts and dates that pass
//!   the rules.
//! * [`Outbox`]: gönderilen e-posta ve SMS'i okumaya yarayan sahte kutu.\
//!   [`Outbox`]: a fake box for reading the emails and SMS messages that were sent.
//! * [`clock`]: elle ilerletilen saat.\
//!   [`clock`]: a clock moved by hand.
//! * `TestDatabase`: her sınamaya boş bir veritabanı; `database` özelliğiyle gelir.\
//!   `TestDatabase`: an empty database for each test; it comes with the `database` feature.
//! * `desktop`: masaüstü ekranını bellekte açıp klavye, fare ve ekran okuyucuyla kullanmak; `desktop`
//!   özelliğiyle gelir.\
//!   `desktop`: opening a desktop screen in memory and using it by keyboard, mouse and screen reader;
//!   it comes with the `desktop` feature.

#[cfg(feature = "database")]
mod database;
#[cfg(feature = "desktop")]
pub mod desktop;
mod names;
mod outbox;
mod samples;

use turevia_db::{Clock, Stamp};

#[cfg(feature = "database")]
pub use database::TestDatabase;
pub use outbox::{Channel, Outbox, Sent};
pub use samples::{Person, Samples};

/// 2 Ocak 2026, 09.00'da duran saat. [`Clock::advance`] ile ilerler; süresi dolan oturum gibi işler
/// beklemeden sınanır.\
/// A clock that stands at 9:00 on 2 January 2026. It moves with [`Clock::advance`]; things such as a
/// session whose time runs out are tested without waiting.
///
/// ```
/// use std::time::Duration;
///
/// let clock = turevia_testing::clock();
/// let start = clock.now();
/// clock.advance(Duration::from_secs(15 * 60));
/// assert_eq!(clock.now(), start.after(Duration::from_secs(15 * 60)));
/// ```
#[must_use]
pub fn clock() -> Clock {
    Clock::stopped(Stamp(1_767_344_400_000))
}
