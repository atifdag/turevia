use turevia_locale::{Date, DateTime, Time};

use crate::{Id, Stamp};

/// Veritabanında duran bir değer.\
/// A value that stands in a database.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Value {
    /// Değer yok.\
    /// There is no value.
    Empty,
    /// Evet veya hayır.\
    /// Yes or no.
    Flag(bool),
    /// Sayı. Kesirli sütunda en küçük birimle tutulur: iki basamakta 12,50 sayısı 1250 olur.\
    /// A number. In a column with decimals it is kept in the smallest unit: with two decimals 12.50
    /// becomes 1250.
    Number(i64),
    /// Metin.\
    /// Text.
    Text(String),
    /// Gün.\
    /// A day.
    Date(Date),
    /// Saat ve dakika.\
    /// An hour and a minute.
    Time(Time),
    /// Gün ve saat; saat dilimi taşımaz.\
    /// A day and a time; it carries no time zone.
    DateTime(DateTime),
    /// Zamanın her yerde aynı olan anı.\
    /// A moment that is the same everywhere.
    Stamp(Stamp),
    /// Kayıt numarası.\
    /// The number of a record.
    Id(Id),
    /// Ham bilgi; küçük resim ve şifreli yazı gibi.\
    /// Raw data, such as a small picture or an encrypted text.
    Bytes(Vec<u8>),
}

/// Sütunun türü. Hangi veritabanında hangi türe karşılık geldiğini o veritabanının paketi bilir.\
/// The type of a column. The package of a database knows which of its types stands for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Type {
    /// Evet veya hayır.\
    /// Yes or no.
    Flag,
    /// Sayı ve kesir basamaklarının sayısı; 0 ise tam sayı.\
    /// A number and how many decimals it has; 0 is a whole number.
    Number(u8),
    /// En çok bu kadar harflik metin.\
    /// Text of at most this many letters.
    Text(u16),
    /// Uzunluğu sınırsız metin.\
    /// Text without a length limit.
    LongText,
    /// Gün.\
    /// A day.
    Date,
    /// Saat ve dakika.\
    /// An hour and a minute.
    Time,
    /// Gün ve saat.\
    /// A day and a time.
    DateTime,
    /// Zamanın bir anı.\
    /// A moment in time.
    Stamp,
    /// Kayıt numarası.\
    /// The number of a record.
    Id,
    /// Ham bilgi.\
    /// Raw data.
    Bytes,
}

/// Rust türünün hangi sütuna yazılabileceği.\
/// Which column a Rust type can be written to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
#[allow(missing_docs)]
pub enum Shape {
    Flag,
    Number,
    Text,
    Date,
    Time,
    DateTime,
    Stamp,
    Id,
    Bytes,
}

/// Sütunda saklanabilen tür. `bool`, `i64`, `String`, [`Date`], [`Time`], [`DateTime`], [`Stamp`],
/// [`Id`], `Vec<u8>` ve boş olabilen sütun için bunların `Option` hâli hazırdır. Uygulama kendi
/// seçenek türünü de ekler.\
/// A type that can be stored in a column. `bool`, `i64`, `String`, [`Date`], [`Time`], [`DateTime`],
/// [`Stamp`], [`Id`], `Vec<u8>` and, for a column that can be empty, their `Option` forms are ready.
/// The app adds its own choice type as well.
///
/// ```
/// use turevia_db::{Column, Shape, Stored, Value};
///
/// #[derive(Clone, Copy, PartialEq, Debug)]
/// enum State {
///     Open,
///     Done,
/// }
///
/// impl Stored for State {
///     const SHAPE: Shape = Shape::Text;
///     type Plain = Self;
///
///     fn write(self) -> Value {
///         let name = match self {
///             Self::Open => "open",
///             Self::Done => "done",
///         };
///         Value::Text(name.to_owned())
///     }
///
///     fn read(value: Value) -> Option<Self> {
///         match value {
///             Value::Text(name) if name == "open" => Some(Self::Open),
///             Value::Text(name) if name == "done" => Some(Self::Done),
///             _ => None,
///         }
///     }
/// }
///
/// const STATE: Column<State> = Column::text("state", 10);
/// # let _ = STATE;
/// ```
pub trait Stored: Sized + Send + 'static {
    /// Yazılabileceği sütun.\
    /// The column it can be written to.
    const SHAPE: Shape;
    /// Sütun boş kalabilir mi?\
    /// Can the column stay empty?
    const OPTIONAL: bool = false;
    /// Koşulda karşılaştırılan tür; `Option<T>` için `T`, ötekiler için kendisi.\
    /// The type compared in a condition; `T` for `Option<T>`, itself for the others.
    type Plain: Stored;

    /// Değere çevirir.\
    /// Turns it into a value.
    fn write(self) -> Value;

    /// Değerden okur; değer bu türe uymuyorsa `None`.\
    /// Reads it from a value; `None` if the value does not fit this type.
    fn read(value: Value) -> Option<Self>;
}

macro_rules! stored {
    ($($type:ty => $name:ident,)*) => {$(
        impl Stored for $type {
            const SHAPE: Shape = Shape::$name;
            type Plain = Self;

            fn write(self) -> Value {
                Value::$name(self)
            }

            fn read(value: Value) -> Option<Self> {
                match value {
                    Value::$name(value) => Some(value),
                    _ => None,
                }
            }
        }
    )*};
}

stored! {
    bool => Flag,
    i64 => Number,
    String => Text,
    Date => Date,
    Time => Time,
    DateTime => DateTime,
    Stamp => Stamp,
    Id => Id,
    Vec<u8> => Bytes,
}

impl<T: Stored<Plain = T>> Stored for Option<T> {
    const SHAPE: Shape = T::SHAPE;
    const OPTIONAL: bool = true;
    type Plain = T;

    fn write(self) -> Value {
        self.map_or(Value::Empty, T::write)
    }

    fn read(value: Value) -> Option<Self> {
        match value {
            Value::Empty => Some(None),
            value => T::read(value).map(Some),
        }
    }
}

/// Komutla birlikte, yazının dışında gönderilen değer. Türü, boş değerde de veritabanına söylenir.\
/// A value sent with a command, outside its text. Its type is told to the database even when it is
/// empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bind {
    /// Değer.\
    /// The value.
    pub value: Value,
    /// Türü.\
    /// Its type.
    pub kind: Type,
}
