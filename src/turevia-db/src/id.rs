use std::fmt;
use std::str::FromStr;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::Stamp;

/// Kayıt numarası. Uygulama üretir, veritabanına sorulmaz; üç veritabanında aynıdır. Yeni numara
/// eskisinden büyüktür, tahmin edilemez ve kaç kayıt olduğunu belli etmez. Yazımı UUID'dir.\
/// The number of a record. The app makes it without asking the database; it is the same in the three
/// databases. A new number is greater than an older one, cannot be guessed and does not tell how many
/// records there are. It is written as a UUID.
///
/// ```
/// use turevia_db::Id;
///
/// let (first, second) = (Id::new(), Id::new());
/// assert!(first < second);
/// assert_eq!(first.to_string().parse(), Ok(first));
/// ```
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Id([u8; 16]);

impl Id {
    /// Yeni numara. İçinde zaman ve rastgele sayı bulunur (UUID 7).\
    /// A new number. It holds the time and a random number (UUID 7).
    #[must_use]
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        // Zaman ve sıra birlikte tutulur: 48 bit milisaniye, 12 bit sıra. Aynı milisaniyede
        // üretilenler ve saati geri alınan bilgisayar da sırayı bozmaz.
        // The time and the order are kept together: 48 bits of milliseconds, 12 bits of order. Those
        // made in the same millisecond or on a computer whose clock was set back keep the order too.
        static LAST: AtomicU64 = AtomicU64::new(0);
        let now = u64::try_from(Stamp::now().0).unwrap_or(0) << 12;
        let next = |last: u64| now.max(last + 1);
        let last = LAST.try_update(Ordering::Relaxed, Ordering::Relaxed, |last| {
            Some(next(last))
        });
        let order = next(last.unwrap_or_else(|last| last));
        let random = getrandom::u64().unwrap_or(order.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let high = (order >> 12 << 16) | 0x7000 | (order & 0xFFF);
        let low = (random >> 2) | 0x8000_0000_0000_0000;
        let mut all = [0; 16];
        all[..8].copy_from_slice(&high.to_be_bytes());
        all[8..].copy_from_slice(&low.to_be_bytes());
        Self(all)
    }

    /// Veritabanında duran 16 baytından.\
    /// From the 16 bytes that stand in the database.
    #[must_use]
    pub const fn from_bytes(bytes: [u8; 16]) -> Self {
        Self(bytes)
    }

    /// Veritabanında duran 16 baytı.\
    /// The 16 bytes that stand in the database.
    #[must_use]
    pub const fn bytes(self) -> [u8; 16] {
        self.0
    }
}

impl fmt::Display for Id {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (at, byte) in self.0.iter().enumerate() {
            if matches!(at, 4 | 6 | 8 | 10) {
                f.write_str("-")?;
            }
            write!(f, "{byte:02x}")?;
        }
        Ok(())
    }
}

impl fmt::Debug for Id {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

/// Yazı bir kayıt numarası değil.\
/// The text is not a record number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseIdError;

impl fmt::Display for ParseIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("invalid_id")
    }
}

impl std::error::Error for ParseIdError {}

impl FromStr for Id {
    type Err = ParseIdError;

    fn from_str(text: &str) -> Result<Self, ParseIdError> {
        let mut all = [0_u8; 16];
        let signs: Vec<u8> = text.bytes().filter(|sign| *sign != b'-').collect();
        if signs.len() != 32 || !signs.iter().all(u8::is_ascii_hexdigit) {
            return Err(ParseIdError);
        }
        for (byte, pair) in all.iter_mut().zip(signs.chunks(2)) {
            let pair = std::str::from_utf8(pair).map_err(|_| ParseIdError)?;
            *byte = u8::from_str_radix(pair, 16).map_err(|_| ParseIdError)?;
        }
        Ok(Self(all))
    }
}
