use std::net::{IpAddr, SocketAddr};
use std::path::PathBuf;
use std::time::Duration;

/// Bir ayarın nasıl bir değer beklediği. Hata cümlesi ve örnek dosya bundan yazılır.\
/// What kind of value a setting expects. The error sentence and the sample file are written from it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Expected {
    /// Yazı.\
    /// Text.
    Text,
    /// Aralıktaki tam sayı; iki uç da geçerlidir.\
    /// A whole number in a range; both ends are valid.
    Number(i128, i128),
    /// `true` veya `false`.\
    /// `true` or `false`.
    YesNo,
    /// `30s`, `5m` veya `2h` gibi bir süre.\
    /// A duration such as `30s`, `5m` or `2h`.
    Duration,
    /// Sayılan değerlerden biri.\
    /// One of the listed values.
    Choice(Vec<String>),
}

/// Ayar dosyasından, ortamdan veya komut satırından okunabilen tür.\
/// A type that can be read from the settings file, the environment or the command line.
///
/// Yazı, tam sayı, `bool`, [`Duration`], [`PathBuf`], [`IpAddr`], [`SocketAddr`], [`Secret`],
/// bunların `Option` ve `Vec` hâli hazırdır. Uygulama kendi türünü de okutabilir:\
/// Text, whole numbers, `bool`, [`Duration`], [`PathBuf`], [`IpAddr`], [`SocketAddr`], [`Secret`]
/// and their `Option` and `Vec` forms are ready. The app can have its own type read too:
///
/// ```
/// use turevia_config::{Expected, Read};
///
/// #[derive(Debug, PartialEq)]
/// enum Mail { Off, Smtp }
///
/// impl Read for Mail {
///     fn expected() -> Expected {
///         Expected::Choice(vec!["off".into(), "smtp".into()])
///     }
///
///     fn read(text: &str) -> Option<Self> {
///         match text {
///             "off" => Some(Self::Off),
///             "smtp" => Some(Self::Smtp),
///             _ => None,
///         }
///     }
/// }
///
/// assert_eq!(Mail::read("smtp"), Some(Mail::Smtp));
/// ```
///
/// [`Secret`]: crate::Secret
pub trait Read: Sized + Send + Sync + 'static {
    /// Değer gizli mi? Gizli değer hata cümlesinde ve günlükte görünmez.\
    /// Is the value secret? A secret value is not seen in an error sentence or a log.
    const SECRET: bool = false;

    /// Beklenen değer.\
    /// The value expected.
    fn expected() -> Expected;

    /// Yazıyı okur; okunamıyorsa `None`.\
    /// Reads the text; `None` if it cannot be read.
    fn read(text: &str) -> Option<Self>;

    /// Ayar dosyasındaki listeyi okur. Yalnız `Vec` bunu kabul eder.\
    /// Reads a list in the settings file. Only `Vec` accepts it.
    #[must_use]
    fn read_list(_items: &[String]) -> Option<Self> {
        None
    }

    /// Ayar verilmemişse kullanılan değer; `None` ise ayar zorunludur. Yalnız `Option` bir değer
    /// verir.\
    /// The value used if the setting is not given; if it is `None` the setting is required. Only
    /// `Option` gives a value.
    #[must_use]
    fn absent() -> Option<Self> {
        None
    }
}

impl Read for String {
    fn expected() -> Expected {
        Expected::Text
    }

    fn read(text: &str) -> Option<Self> {
        Some(text.to_owned())
    }
}

impl Read for bool {
    fn expected() -> Expected {
        Expected::YesNo
    }

    fn read(text: &str) -> Option<Self> {
        text.parse().ok()
    }
}

impl Read for Duration {
    fn expected() -> Expected {
        Expected::Duration
    }

    fn read(text: &str) -> Option<Self> {
        let end = text.find(|sign: char| !sign.is_ascii_digit())?;
        let (count, unit) = text.split_at(end);
        let count: u64 = count.parse().ok()?;
        Some(match unit {
            "ms" => Self::from_millis(count),
            "s" => Self::from_secs(count),
            "m" => Self::from_secs(count.checked_mul(60)?),
            "h" => Self::from_secs(count.checked_mul(3_600)?),
            "d" => Self::from_secs(count.checked_mul(86_400)?),
            _ => return None,
        })
    }
}

macro_rules! numbers {
    ($($type:ty)*) => {
        $(impl Read for $type {
            fn expected() -> Expected {
                Expected::Number(i128::from(<$type>::MIN), i128::from(<$type>::MAX))
            }

            fn read(text: &str) -> Option<Self> {
                // `_` büyük sayıyı okunur yapar; ayar dosyasında da geçer.
                // `_` makes a large number readable; it is valid in the settings file too.
                text.replace('_', "").parse().ok()
            }
        })*
    };
}

numbers!(u8 u16 u32 u64 i8 i16 i32 i64);

macro_rules! texts {
    ($($type:ty)*) => {
        $(impl Read for $type {
            fn expected() -> Expected {
                Expected::Text
            }

            fn read(text: &str) -> Option<Self> {
                (!text.is_empty()).then(|| text.parse().ok())?
            }
        })*
    };
}

texts!(IpAddr PathBuf SocketAddr);

impl<T: Read> Read for Option<T> {
    const SECRET: bool = T::SECRET;

    fn expected() -> Expected {
        T::expected()
    }

    fn read(text: &str) -> Option<Self> {
        T::read(text).map(Some)
    }

    fn read_list(items: &[String]) -> Option<Self> {
        T::read_list(items).map(Some)
    }

    fn absent() -> Option<Self> {
        Some(None)
    }
}

/// Ortamda ve komut satırında öğeler virgülle ayrılır: `a.example.com,b.example.com`.\
/// In the environment and on the command line the items are separated by commas:
/// `a.example.com,b.example.com`.
impl<T: Read> Read for Vec<T> {
    const SECRET: bool = T::SECRET;

    fn expected() -> Expected {
        T::expected()
    }

    fn read(text: &str) -> Option<Self> {
        if text.is_empty() {
            return Some(Self::new());
        }
        text.split(',').map(|item| T::read(item.trim())).collect()
    }

    fn read_list(items: &[String]) -> Option<Self> {
        items.iter().map(|item| T::read(item)).collect()
    }
}
