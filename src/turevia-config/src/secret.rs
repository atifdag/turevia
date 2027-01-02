use std::fmt;

use crate::{Expected, Read};

/// Gizli değer: parola, anahtar veya parola taşıyan adres. Hiçbir çıktıda görünmez; değeri yalnız
/// [`reveal`](Self::reveal) verir.\
/// A secret value: a password, a key or an address that carries a password. It is not seen in any
/// output; only [`reveal`](Self::reveal) gives the value.
///
/// ```
/// use turevia_config::Secret;
///
/// let key = Secret::new("s3cret");
/// assert_eq!(format!("{key} {key:?}"), "*** ***");
/// assert_eq!(key.reveal(), "s3cret");
/// ```
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    /// Değeri gizler.\
    /// Hides the value.
    #[must_use]
    pub fn new(value: impl Into<String>) -> Self {
        Self(value.into())
    }

    /// Değerin kendisi. Yalnız kullanılacağı yerde çağrılır; sonucu günlüğe yazılmaz.\
    /// The value itself. It is called only where the value is used; the result is not written to a
    /// log.
    #[must_use]
    pub fn reveal(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("***")
    }
}

impl fmt::Display for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("***")
    }
}

impl Read for Secret {
    const SECRET: bool = true;

    fn expected() -> Expected {
        Expected::Text
    }

    fn read(text: &str) -> Option<Self> {
        (!text.is_empty()).then(|| Self::new(text))
    }
}
