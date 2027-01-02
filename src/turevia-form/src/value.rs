//! Alanların saklanan değerleri.\
//! The stored values of the fields.

use std::fmt;

use turevia_locale::{Date, DateTime, Time};

use crate::File;

/// Bir alanın okunmuş değeri. Kişisel bilgi olabilir; hata ayıklama çıktısında görünmez.\
/// The value read from a field. It may be personal; it does not appear in debug output.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Value {
    /// Metin, e-posta, telefon, kimlik numarası veya renk.\
    /// Text, email, phone, identity number or color.
    Text(String),
    /// Kesir basamakları dahil tam sayı; parada en küçük birim.\
    /// A whole number including the decimals; the smallest unit for money.
    Number(i64),
    /// Gün.\
    /// Day.
    Date(Date),
    /// Saat.\
    /// Time.
    Time(Time),
    /// Tarih ve saat.\
    /// Date with time.
    DateTime(DateTime),
    /// Onay kutusu ve açma kapama.\
    /// Checkbox and switch.
    Flag(bool),
    /// Tek seçimde seçilen seçeneğin kısa adı.\
    /// The short name of the option chosen in a single choice.
    Choice(String),
    /// Çoklu seçimde seçilenlerin kısa adları.\
    /// The short names of the options chosen in a multiple choice.
    Choices(Vec<String>),
    /// Seçilen dosyalar.\
    /// The chosen files.
    Files(Vec<File>),
}

macro_rules! from {
    ($($type:ty => $kind:ident)*) => {
        $(impl From<$type> for Value {
            fn from(value: $type) -> Self {
                Self::$kind(value.into())
            }
        })*
    };
}

from! {
    String => Text
    &str => Text
    i64 => Number
    Date => Date
    Time => Time
    DateTime => DateTime
    bool => Flag
    Vec<String> => Choices
}

impl fmt::Debug for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Text(_) => "Text",
            Self::Number(_) => "Number",
            Self::Date(_) => "Date",
            Self::Time(_) => "Time",
            Self::DateTime(_) => "DateTime",
            Self::Flag(_) => "Flag",
            Self::Choice(_) => "Choice",
            Self::Choices(_) => "Choices",
            Self::Files(_) => "Files",
        })
    }
}

/// Formun okunmuş değerleri. Boş bırakılan alan `None` verir.\
/// The values read from the form. A field left empty gives `None`.
#[derive(Clone, PartialEq, Eq, Default)]
pub struct Values(pub(crate) Vec<(&'static str, Option<Value>)>);

/// Yalnız alanların adı yazılır; kullanıcının yazdığı, günlüğe düşmesin diye görünmez.\
/// Only the names of the fields are written; what the user typed is not shown, so that it does not
/// fall into a log.
impl std::fmt::Debug for Values {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let names = self.0.iter().map(|(name, _)| name);
        f.debug_tuple("Values")
            .field(&names.collect::<Vec<_>>())
            .finish()
    }
}

macro_rules! getters {
    ($($(#[$doc:meta])* $name:ident $kind:ident $type:ty = $value:ident => $give:expr;)*) => {
        $($(#[$doc])*
        #[must_use]
        pub fn $name(&self, name: &str) -> Option<$type> {
            match self.get(name)? {
                Value::$kind($value) => Some($give),
                _ => None,
            }
        })*
    };
}

impl Values {
    /// Alanın değeri; boşsa veya böyle bir alan yoksa `None`.\
    /// The value of the field; `None` if it is empty or there is no such field.
    #[must_use]
    pub fn get(&self, name: &str) -> Option<&Value> {
        let (_, value) = self.0.iter().find(|(one, _)| *one == name)?;
        value.as_ref()
    }

    /// Alanların adları ve değerleri, formdaki sırayla.\
    /// The names and values of the fields, in the order of the form.
    pub fn iter(&self) -> impl Iterator<Item = (&'static str, Option<&Value>)> {
        self.0.iter().map(|(name, value)| (*name, value.as_ref()))
    }

    getters! {
        /// Metin, e-posta, telefon, kimlik numarası veya renk.\
        /// Text, email, phone, identity number or color.
        text Text &str = value => value.as_str();
        /// Sayı veya tutar.\
        /// Number or amount.
        number Number i64 = value => *value;
        /// Gün.\
        /// Day.
        date Date Date = value => *value;
        /// Saat.\
        /// Time.
        time Time Time = value => *value;
        /// Tarih ve saat.\
        /// Date with time.
        date_time DateTime DateTime = value => *value;
        /// Seçilen seçenek.\
        /// The option chosen.
        choice Choice &str = value => value.as_str();
        /// Seçilen seçenekler.\
        /// The options chosen.
        choices Choices &[String] = value => value.as_slice();
        /// Seçilen dosyalar.\
        /// The files chosen.
        files Files &[File] = value => value.as_slice();
    }

    /// Kutu işaretli mi?\
    /// Is the box ticked?
    #[must_use]
    pub fn flag(&self, name: &str) -> bool {
        matches!(self.get(name), Some(Value::Flag(true)))
    }
}
