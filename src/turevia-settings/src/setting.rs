use std::marker::PhantomData;

use turevia_config::Secret;
use turevia_validation::{Code, Error, Limit};

/// Bir ayarın tanımı: kalıcı adı, türü, varsayılanı ve sınırı. Kodda bir kez yazılır; okuma, yazma ve form
/// aynı tanımı kullanır.\
/// The definition of a setting: its lasting name, its type, its default and its limit. It is written once in
/// the code; reading, writing and the form use the same definition.
///
/// ```
/// use turevia_settings::Setting;
///
/// const DUE_DAYS: Setting<i64> = Setting::number("invoice.due_days", 30).range(1, 365);
/// // Yüzde 18,50; en küçük birimle yazılır.
/// // 18.50 percent, written in the smallest unit.
/// const RATE: Setting<i64> = Setting::decimal("invoice.rate", 2, 1850).range(0, 10_000);
/// const REMIND: Setting<bool> = Setting::flag("mail.remind", true);
/// const SIGNATURE: Setting<String> = Setting::text("mail.signature", "", 200);
/// const CURRENCY: Setting<String> = Setting::choice("invoice.currency", &["TRY", "EUR"], "TRY");
/// # let _ = (DUE_DAYS, RATE, REMIND, SIGNATURE, CURRENCY);
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Setting<T> {
    about: About,
    kind: PhantomData<fn() -> T>,
}

/// Ayarın türden bağımsız tanımı.\
/// The definition of a setting without its Rust type.
#[derive(Debug, Clone, Copy)]
pub struct About {
    pub(crate) name: &'static str,
    pub(crate) shape: Shape,
    pub(crate) system: bool,
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum Shape {
    Flag(bool),
    Number {
        default: i64,
        decimals: u8,
        min: i64,
        max: i64,
    },
    Text {
        default: &'static str,
        most: u16,
    },
    Choice {
        default: &'static str,
        options: &'static [&'static str],
    },
    Secret {
        most: u16,
    },
}

/// Bir ayarın değeri.\
/// The value of a setting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Held {
    Flag(bool),
    Number(i64),
    Text(String),
    /// Gizli değer. Okunan değerlerde boştur; yalnız bir değer bulunduğunu söyler.\
    /// A secret value. It is empty in the values that are read; it only tells that there is one.
    Secret(Secret),
}

/// Sistemin kurumlara çizdiği sınır; koddaki sınırı yalnız daraltır.\
/// The limit the system sets for the tenants; it only narrows the one in the code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Bound {
    Range(i64, i64),
    Only(Vec<String>),
    Fixed,
}

const fn same(one: &str, other: &str) -> bool {
    let (one, other) = (one.as_bytes(), other.as_bytes());
    let mut at = 0;
    if one.len() != other.len() {
        return false;
    }
    while at < one.len() {
        if one[at] != other[at] {
            return false;
        }
        at += 1;
    }
    true
}

const fn count(text: &str) -> usize {
    let (signs, mut at, mut all) = (text.as_bytes(), 0, 0);
    while at < signs.len() {
        // Çok baytlı harfin devamı sayılmaz.
        // The rest of a letter of several bytes does not count.
        if signs[at] & 0b1100_0000 != 0b1000_0000 {
            all += 1;
        }
        at += 1;
    }
    all
}

impl<T> Setting<T> {
    const fn new(name: &'static str, shape: Shape) -> Self {
        let signs = name.as_bytes();
        let mut at = 0;
        while at < signs.len() {
            let sign = signs[at];
            let first = at == 0 || signs[at - 1] == b'.';
            let inner = sign.is_ascii_digit() || sign == b'_' || sign == b'.';
            assert!(
                sign.is_ascii_lowercase() || (!first && inner),
                "ayarın adı küçük harf, rakam, `_` ve noktadan oluşur"
            );
            at += 1;
        }
        assert!(
            at > 0 && at <= 100 && signs[at - 1] != b'.',
            "ayarın adı 1 ile 100 harf arasındadır"
        );
        let about = About {
            name,
            shape,
            system: false,
        };
        Self {
            about,
            kind: PhantomData,
        }
    }

    /// Ayarı yalnız sistem yöneticisi değiştirir; kurumun değeri olmaz.\
    /// Only the system administrator changes the setting; a tenant has no value of its own.
    #[must_use]
    pub const fn system(mut self) -> Self {
        self.about.system = true;
        self
    }

    /// Kalıcı adı.\
    /// Its lasting name.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.about.name
    }
}

impl Setting<bool> {
    /// Açık veya kapalı.\
    /// On or off.
    ///
    /// # Panics
    ///
    /// Ad kurala uymuyorsa durur; öteki türlerde de böyledir.\
    /// Stops if the name does not follow the rule; the same goes for the other types.
    #[must_use]
    pub const fn flag(name: &'static str, default: bool) -> Self {
        Self::new(name, Shape::Flag(default))
    }
}

impl Setting<i64> {
    /// Tam sayı.\
    /// A whole number.
    #[must_use]
    pub const fn number(name: &'static str, default: i64) -> Self {
        Self::decimal(name, 0, default)
    }

    /// Kesirli sayı. Değer en küçük birimle verilir: iki basamakta 18,50 sayısı 1850 olur.\
    /// A number with decimals. The value is given in the smallest unit: with two decimals 18.50 becomes
    /// 1850.
    ///
    /// # Panics
    ///
    /// Basamak 9'dan çoksa durur.\
    /// Stops if there are more than 9 decimals.
    #[must_use]
    pub const fn decimal(name: &'static str, decimals: u8, default: i64) -> Self {
        assert!(decimals <= 9, "basamak en çok 9'dur");
        let shape = Shape::Number {
            default,
            decimals,
            min: i64::MIN,
            max: i64::MAX,
        };
        Self::new(name, shape)
    }

    /// En küçük ve en büyük değer.\
    /// The smallest and the largest value.
    ///
    /// # Panics
    ///
    /// Varsayılan değer sınırın dışındaysa durur.\
    /// Stops if the default is outside the limit.
    #[must_use]
    pub const fn range(mut self, least: i64, most: i64) -> Self {
        if let Shape::Number {
            default, decimals, ..
        } = self.about.shape
        {
            assert!(
                least <= default && default <= most,
                "varsayılan değer sınırın dışında"
            );
            self.about.shape = Shape::Number {
                default,
                decimals,
                min: least,
                max: most,
            };
        }
        self
    }
}

impl Setting<String> {
    /// En çok `most` harflik metin; boş kalabilir.\
    /// Text of at most `most` letters; it can stay empty.
    ///
    /// # Panics
    ///
    /// Uzunluk 1 ile 2000 arasında değilse veya varsayılan değer sığmıyorsa durur.\
    /// Stops if the length is not between 1 and 2000 or the default does not fit.
    #[must_use]
    pub const fn text(name: &'static str, default: &'static str, most: u16) -> Self {
        assert!(
            most >= 1 && most <= 2000,
            "uzunluk 1 ile 2000 arasında olur"
        );
        assert!(count(default) <= most as usize, "varsayılan değer sığmıyor");
        Self::new(name, Shape::Text { default, most })
    }

    /// Seçeneklerden biri. Seçenekler kalıcı kısa adlardır; ekrandaki yazılarını uygulama verir.\
    /// One of the options. The options are lasting short names; the app gives their texts on the screen.
    ///
    /// # Panics
    ///
    /// Varsayılan değer seçeneklerin içinde değilse veya seçenekte virgül varsa durur.\
    /// Stops if the default is not one of the options or there is a comma in an option.
    #[must_use]
    pub const fn choice(
        name: &'static str,
        options: &'static [&'static str],
        default: &'static str,
    ) -> Self {
        let (mut at, mut found) = (0, false);
        while at < options.len() {
            let signs = options[at].as_bytes();
            let mut sign = 0;
            while sign < signs.len() {
                assert!(signs[sign] != b',', "seçenekte virgül olmaz");
                sign += 1;
            }
            found = found || same(options[at], default);
            at += 1;
        }
        assert!(found, "varsayılan değer seçeneklerden biri olmalı");
        Self::new(name, Shape::Choice { default, options })
    }
}

impl Setting<Secret> {
    /// Parola ve hizmet anahtarı gibi gizli ayar; en çok `most` harftir. Değeri veritabanında şifreli durur;
    /// ekranda, günlükte ve değişiklik izinde görünmez, yalnız girilip girilmediği bilinir. Değeri
    /// [`Changes::secret`](crate::Changes::secret) yazar,
    /// [`Settings::system_secret`](crate::Settings::system_secret) ve
    /// [`Settings::tenant_secret`](crate::Settings::tenant_secret) okur. Veritabanı
    /// [`Db::with_keys`](https://docs.rs/turevia-db) ile açılmalıdır.\
    /// A secret setting such as a password or the key of a service, of at most `most` letters. Its value is
    /// encrypted in the database; it does not show on the screen, in the log or in the record of changes,
    /// only whether it was entered is known. [`Changes::secret`](crate::Changes::secret) writes the value,
    /// [`Settings::system_secret`](crate::Settings::system_secret) and
    /// [`Settings::tenant_secret`](crate::Settings::tenant_secret) read it. The database must be opened
    /// with [`Db::with_keys`](https://docs.rs/turevia-db).
    ///
    /// # Panics
    ///
    /// Uzunluk 1 ile 2000 arasında değilse durur.\
    /// Stops if the length is not between 1 and 2000.
    #[must_use]
    pub const fn secret(name: &'static str, most: u16) -> Self {
        assert!(
            most >= 1 && most <= 2000,
            "uzunluk 1 ile 2000 arasında olur"
        );
        Self::new(name, Shape::Secret { most })
    }
}

impl AnySetting for Setting<Secret> {
    fn about(&self) -> About {
        self.about
    }
}

impl Shape {
    pub(crate) const fn is_secret(self) -> bool {
        matches!(self, Self::Secret { .. })
    }

    pub(crate) fn default(self) -> Held {
        match self {
            Self::Flag(default) => Held::Flag(default),
            Self::Number { default, .. } => Held::Number(default),
            Self::Text { default, .. } | Self::Choice { default, .. } => {
                Held::Text(default.to_owned())
            }
            Self::Secret { .. } => Held::Secret(Secret::new("")),
        }
    }

    /// Saklanan yazıyı okur; türe uymuyorsa `None`.\
    /// Reads a stored text; `None` if it does not fit the type.
    pub(crate) fn read(self, text: &str) -> Option<Held> {
        Some(match self {
            Self::Flag(_) => Held::Flag(text.parse().ok()?),
            Self::Number { decimals, .. } => Held::Number(number(text, decimals)?),
            Self::Text { .. } | Self::Choice { .. } => Held::Text(text.to_owned()),
            Self::Secret { .. } => Held::Secret(Secret::new("")),
        })
    }

    pub(crate) fn write(self, held: &Held) -> String {
        match (self, held) {
            (Self::Number { decimals, .. }, Held::Number(value)) => written(*value, decimals),
            (_, Held::Flag(flag)) => flag.to_string(),
            (_, Held::Number(number)) => number.to_string(),
            (_, Held::Text(text)) => text.clone(),
            // Gizli değerin yazısı hiçbir yere gitmez.
            // The text of a secret value goes nowhere.
            (_, Held::Secret(_)) => String::new(),
        }
    }

    /// Değer koddaki sınıra ve verildiyse sistemin sınırına uyuyor mu?\
    /// Does the value fit the limit in the code and, if given, the one of the system?
    pub(crate) fn check(self, held: &Held, bound: Option<&Bound>) -> Result<(), Error> {
        match (self, held) {
            (Self::Flag(_), Held::Flag(_)) => {}
            (
                Self::Number {
                    decimals, min, max, ..
                },
                Held::Number(value),
            ) => {
                let (least, most) = bounds((min, max), bound);
                let limit = |value| Limit::Number { value, decimals };
                if *value < least {
                    return Err(Error::with_limit(Code::TooSmall, limit(least)));
                }
                if *value > most {
                    return Err(Error::with_limit(Code::TooLarge, limit(most)));
                }
            }
            (Self::Text { most, .. }, Held::Text(text)) => {
                if text.chars().count() > usize::from(most) {
                    let limit = Limit::Length(most.into());
                    return Err(Error::with_limit(Code::TooLong, limit));
                }
            }
            (Self::Choice { options, .. }, Held::Text(text)) => {
                let open = match bound {
                    Some(Bound::Only(open)) => open.iter().any(|one| one == text),
                    _ => true,
                };
                if !(open && options.contains(&text.as_str())) {
                    return Err(Error::new(Code::NotAccepted));
                }
            }
            (Self::Secret { most }, Held::Secret(secret)) => {
                if secret.reveal().chars().count() > usize::from(most) {
                    let limit = Limit::Length(most.into());
                    return Err(Error::with_limit(Code::TooLong, limit));
                }
            }
            _ => return Err(Error::new(Code::NotAccepted)),
        }
        Ok(())
    }
}

/// Sayının iki sınırı; sistemin sınırı koddakini genişletemez.\
/// The two limits of a number; the limit of the system cannot widen the one in the code.
pub(crate) fn bounds((min, max): (i64, i64), bound: Option<&Bound>) -> (i64, i64) {
    match bound {
        Some(Bound::Range(least, most)) => (min.max(*least), max.min(*most)),
        _ => (min, max),
    }
}

impl Bound {
    pub(crate) fn text(&self) -> String {
        match self {
            Self::Range(least, most) => format!("range:{least},{most}"),
            Self::Only(open) => format!("only:{}", open.join(",")),
            Self::Fixed => "fixed".to_owned(),
        }
    }

    /// Okunamayan sınır, ayarı kuruma kapatır; gevşek davranmaz.\
    /// A limit that cannot be read closes the setting to the tenant; it does not become loose.
    pub(crate) fn read(text: &str) -> Self {
        let range = text.strip_prefix("range:").and_then(|rest| {
            let (least, most) = rest.split_once(',')?;
            Some(Self::Range(least.parse().ok()?, most.parse().ok()?))
        });
        let only = || {
            let rest = text.strip_prefix("only:")?;
            Some(Self::Only(rest.split(',').map(str::to_owned).collect()))
        };
        range.or_else(only).unwrap_or(Self::Fixed)
    }
}

fn written(value: i64, decimals: u8) -> String {
    if decimals == 0 {
        return value.to_string();
    }
    let sign = if value < 0 { "-" } else { "" };
    let (value, unit) = (value.unsigned_abs(), 10_u64.pow(decimals.into()));
    let width = usize::from(decimals);
    format!("{sign}{}.{:0>width$}", value / unit, value % unit)
}

fn number(text: &str, decimals: u8) -> Option<i64> {
    let (whole, rest) = text.split_once('.').unwrap_or((text, ""));
    if rest.len() != usize::from(decimals) || !rest.bytes().all(|sign| sign.is_ascii_digit()) {
        return None;
    }
    format!("{whole}{rest}").parse().ok()
}

/// Ayarda durabilen tür: `bool`, `i64` ve `String`.\
/// A type that can stand in a setting: `bool`, `i64` and `String`.
pub trait Kept: sealed::Sealed + 'static {}

macro_rules! kept {
    ($($type:ty => $name:ident)*) => {$(
        impl sealed::Sealed for $type {
            fn give(held: &Held) -> Option<Self> {
                match held {
                    Held::$name(value) => Some(value.clone()),
                    _ => None,
                }
            }

            fn take(self) -> Held {
                Held::$name(self)
            }
        }
        impl Kept for $type {}
    )*};
}

kept! {
    bool => Flag
    i64 => Number
    String => Text
}

/// Türü ne olursa olsun bir ayar; listelerde kullanılır.\
/// A setting whatever its type is; it is used in lists.
pub trait AnySetting: Sync + sealed::Any {
    #[doc(hidden)]
    fn about(&self) -> About;
}

impl<T: Kept> AnySetting for Setting<T> {
    fn about(&self) -> About {
        self.about
    }
}

pub(crate) mod sealed {
    use super::Held;

    pub trait Sealed: Sized {
        fn give(held: &Held) -> Option<Self>;
        fn take(self) -> Held;
    }

    pub trait Any {}
    impl<T: super::Kept> Any for super::Setting<T> {}
    impl Any for super::Setting<super::Secret> {}
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neden: saklanan değer okunurken değişirse ayar sessizce yanlış olur. Nasıl: sınırdaki sayılar yazılıp
    /// geri okunur, bozuk yazıların okunmadığına bakılır.\
    /// Why: if a stored value changes while it is read the setting becomes wrong silently. How: numbers at
    /// the edges are written and read back, and broken texts must not be read.
    #[test]
    fn numbers_are_read_as_they_were_written() {
        for (value, decimals, text) in [
            (1850, 2, "18.50"),
            (-5, 2, "-0.05"),
            (0, 3, "0.000"),
            (i64::MIN, 0, "-9223372036854775808"),
            (i64::MAX, 9, "9223372036.854775807"),
            (i64::MIN, 2, "-92233720368547758.08"),
        ] {
            assert_eq!(written(value, decimals), text);
            assert_eq!(number(text, decimals), Some(value));
        }
        for (text, decimals) in [("18.5", 2), ("1,5", 1), ("", 0), ("1.-5", 2), ("x", 0)] {
            assert_eq!(number(text, decimals), None, "{text}");
        }
        for bound in [
            Bound::Range(-1, 5),
            Bound::Only(vec!["a".into(), "b".into()]),
            Bound::Fixed,
        ] {
            assert_eq!(Bound::read(&bound.text()), bound);
        }
        assert_eq!(Bound::read("range:1"), Bound::Fixed);
    }
}
