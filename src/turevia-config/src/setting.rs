use std::any::Any;
use std::marker::PhantomData;

use crate::{Expected, Read};

/// Bir ayarın tanımı: adı, ne işe yaradığı, türü ve varsayılanı.\
/// The definition of a setting: its name, what it is for, its type and its default.
///
/// Ad küçük harf, rakam ve `_` ile yazılır; bölümler noktayla ayrılır. `database.address` ayar
/// dosyasında `[database]` bölümündeki `address` satırıdır, ortamda `SHOP_DATABASE_ADDRESS`,
/// komut satırında `--database.address` olur.\
/// The name is written with lowercase letters, digits and `_`; the sections are separated by dots.
/// `database.address` is the `address` line of the `[database]` section in the settings file,
/// `SHOP_DATABASE_ADDRESS` in the environment and `--database.address` on the command line.
#[derive(Debug)]
pub struct Setting<T> {
    name: &'static str,
    about: &'static str,
    default: Option<&'static str>,
    kind: PhantomData<fn() -> T>,
}

impl<T: Read> Setting<T> {
    /// Varsayılanı olmayan ayar; `T` bir `Option` değilse zorunludur. `about`, örnek ayar
    /// dosyasında görünen açıklamadır.\
    /// A setting without a default; it is required unless `T` is an `Option`. `about` is the
    /// explanation seen in the sample settings file.
    ///
    /// # Panics
    ///
    /// Adda izin verilmeyen bir işaret varsa durur.\
    /// Stops if the name has a sign that is not allowed.
    #[must_use]
    pub const fn new(name: &'static str, about: &'static str) -> Self {
        let signs = name.as_bytes();
        assert!(!signs.is_empty(), "ayarın adı boş olamaz");
        let mut at = 0;
        let mut after_dot = true;
        while at < signs.len() {
            let sign = signs[at];
            let letter = sign.is_ascii_lowercase() || (sign.is_ascii_digit() && !after_dot);
            assert!(
                letter || (!after_dot && matches!(sign, b'_' | b'.')),
                "ayarın adı küçük harf, rakam, `_` ve bölümleri ayıran `.` ile yazılır"
            );
            after_dot = sign == b'.';
            at += 1;
        }
        assert!(!after_dot, "ayarın adı noktayla bitemez");
        Self {
            name,
            about,
            default: None,
            kind: PhantomData,
        }
    }

    /// Verilmediğinde kullanılan değer, ayar dosyasında yazılacağı gibi.\
    /// The value used when none is given, as it would be written in the settings file.
    #[must_use]
    pub const fn default(mut self, text: &'static str) -> Self {
        self.default = Some(text);
        self
    }

    /// Ayarın adı.\
    /// The name of the setting.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.name
    }
}

pub(crate) type Held = Box<dyn Any + Send + Sync>;

/// Bir kaynakta bulunan değer.\
/// A value found in a source.
#[derive(Clone)]
pub(crate) enum Found {
    One(String),
    Many(Vec<String>),
}

mod sealed {
    pub trait Sealed {}
    impl<T: crate::Read> Sealed for super::Setting<T> {}
}

/// Türü ne olursa olsun bir ayar tanımı; [`Reader::new`](crate::Reader::new) listesinde kullanılır.\
/// The definition of a setting whatever its type is; it is used in the list of
/// [`Reader::new`](crate::Reader::new).
pub trait Define: Sync + sealed::Sealed {
    #[doc(hidden)]
    fn about(&self) -> About;
    #[doc(hidden)]
    #[allow(private_interfaces)]
    fn take(&self, found: &Found) -> Option<Held>;
    #[doc(hidden)]
    #[allow(private_interfaces)]
    fn without(&self) -> Option<Held>;
}

#[doc(hidden)]
#[derive(Clone)]
pub struct About {
    pub(crate) name: &'static str,
    pub(crate) text: &'static str,
    pub(crate) default: Option<&'static str>,
    pub(crate) required: bool,
    pub(crate) secret: bool,
    pub(crate) expected: Expected,
}

impl<T: Read> Define for Setting<T> {
    fn about(&self) -> About {
        About {
            name: self.name,
            text: self.about,
            default: self.default,
            required: self.default.is_none() && T::absent().is_none(),
            secret: T::SECRET,
            expected: T::expected(),
        }
    }

    #[allow(private_interfaces)]
    fn take(&self, found: &Found) -> Option<Held> {
        let value = match found {
            Found::One(text) => T::read(text),
            Found::Many(items) => T::read_list(items),
        };
        value.map(|value| Box::new(value) as Held)
    }

    #[allow(private_interfaces)]
    fn without(&self) -> Option<Held> {
        match self.default {
            Some(text) => self.take(&Found::One(text.to_owned())),
            None => T::absent().map(|value| Box::new(value) as Held),
        }
    }
}
