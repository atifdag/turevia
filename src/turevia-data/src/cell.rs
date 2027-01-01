use std::cmp::Ordering;

use turevia_locale::{Date, DateTime, Locale, SortKey, Time};

use crate::ColumnKind;

/// Bir hücrenin değeri. Yazımını sütunun türü belirler.\
/// The value of a cell. The kind of the column decides how it is written.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum Cell {
    /// Değer yok.\
    /// No value.
    #[default]
    Empty,
    /// Metin.\
    /// Text.
    Text(String),
    /// Seçenek: değişmeyen kısa adı ve ekranda görünen yazısı.\
    /// An option: its short name, which never changes, and its text on the screen.
    Choice(String, String),
    /// Kesir basamakları dahil tam sayı; parada en küçük birim.\
    /// A whole number including the decimals; the smallest unit for money.
    Number(i64),
    /// Gün.\
    /// Day.
    Date(Date),
    /// Saat.\
    /// Time.
    Time(Time),
    /// Gün ve saat.\
    /// Day and time.
    DateTime(DateTime),
    /// Açık. Kapalı olan hücre boştur.\
    /// On. A cell that is off is empty.
    On,
}

impl Cell {
    /// Değer yok mu, yazısı boş mu?\
    /// Is there no value, or is its text empty?
    #[must_use]
    pub const fn is_blank(&self) -> bool {
        match self {
            Self::Empty => true,
            Self::Text(text) | Self::Choice(_, text) => text.is_empty(),
            _ => false,
        }
    }

    /// Seçenek hücresi.\
    /// An option cell.
    #[must_use]
    pub fn choice(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self::Choice(id.into(), label.into())
    }

    /// Değeri verilen dilin yazımıyla. Boş hücre boş yazı verir.\
    /// The value as the given language writes it. An empty cell gives an empty text.
    #[must_use]
    pub fn format(&self, kind: ColumnKind, locale: &Locale) -> String {
        match self {
            Self::Empty => String::new(),
            Self::Text(text) | Self::Choice(_, text) => text.clone(),
            Self::Number(value) => match kind {
                ColumnKind::Money(currency) => currency.format(*value, locale.numbers),
                ColumnKind::Number(decimals) => locale.numbers.format(*value, decimals),
                _ => locale.numbers.format(*value, 0),
            },
            Self::Date(day) => locale.dates.format(*day),
            Self::Time(time) => locale.times.format(*time),
            Self::DateTime(moment) => locale.format_date_time(*moment),
            Self::On => "1".to_owned(),
        }
    }

    /// Sıralamadaki yeri; boş hücrenin yeri yoktur.\
    /// Its place in the order; an empty cell has none.
    pub(crate) fn place(&self, locale: &Locale) -> Option<Place> {
        Some(match self {
            _ if self.is_blank() => return None,
            Self::Empty => return None,
            Self::Text(text) | Self::Choice(_, text) => Place::Text(locale.sort_key(text)),
            Self::Number(value) => Place::Number(*value),
            Self::Date(day) => Place::Date(*day),
            Self::Time(time) => Place::Time(*time),
            Self::DateTime(moment) => Place::DateTime(*moment),
            Self::On => Place::Number(1),
        })
    }
}

/// Hücrenin sıralamadaki yeri.\
/// The place of a cell in the order.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Place {
    Number(i64),
    Date(Date),
    DateTime(DateTime),
    Time(Time),
    Text(SortKey),
}

/// Boş hücre iki yönde de sondadır.\
/// An empty cell is last in both directions.
pub(crate) fn compare(one: Option<&Place>, other: Option<&Place>, descending: bool) -> Ordering {
    match (one, other) {
        (Some(one), Some(other)) if descending => other.cmp(one),
        (Some(one), Some(other)) => one.cmp(other),
        _ => other.is_some().cmp(&one.is_some()),
    }
}

macro_rules! from {
    ($($type:ty => $kind:ident)*) => {
        $(impl From<$type> for Cell {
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
}

impl<T: Into<Self>> From<Option<T>> for Cell {
    fn from(value: Option<T>) -> Self {
        value.map_or(Self::Empty, Into::into)
    }
}

/// Tablonun bir satırı. Hücreler sütunların tanımlandığı sıradadır.\
/// A row of the table. The cells are in the order in which the columns were defined.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Row {
    /// Kaydın değişmeyen kısa adı.\
    /// The short name of the record, which never changes.
    pub id: String,
    /// Hücreler.\
    /// The cells.
    pub cells: Vec<Cell>,
}

impl Row {
    /// Yeni satır.\
    /// A new row.
    #[must_use]
    pub fn new(id: impl Into<String>, cells: impl IntoIterator<Item = Cell>) -> Self {
        Self {
            id: id.into(),
            cells: cells.into_iter().collect(),
        }
    }
}
