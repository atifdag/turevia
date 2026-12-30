//! Kişileri, etiketleri ve durum işaretlerini telefonun ekranına açar.
//! Opens people, labels and state marks to the phone's screen.

use turevia_locale::{Date, Locale};
use turevia_screens::{Person, Slides, Tag};
use turevia_theme::{SERIES, Tone};

use crate::Day;

/// Kişinin adı ve varsa resmi.
/// The name of a person and the picture if there is one.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PhonePerson {
    /// Adı.
    /// The name.
    pub name: String,
    /// Resmin adresi.
    /// The address of the picture.
    #[uniffi(default = None)]
    pub picture: Option<String>,
}

impl From<&Person> for PhonePerson {
    fn from(person: &Person) -> Self {
        Self {
            name: person.name.clone(),
            picture: person.picture.clone(),
        }
    }
}

/// Verilen genişliğe yan yana sığan kart sayısı.
/// The number of cards that fit side by side in the given width.
#[must_use]
#[uniffi::export]
pub fn cards_beside(count: u32, room: f32, gap: f32) -> u32 {
    let fits = Slides::beside(count as usize, room, gap);
    u32::try_from(fits).unwrap_or(1)
}

/// Renkli kısa etiket.
/// A short colored label.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PhoneTag {
    /// Kısa adı.
    /// The short name.
    pub id: String,
    /// Yazısı.
    /// Its text.
    pub label: String,
    /// Renginin, grafik serilerinin renkleri arasındaki sırası.
    /// The place of its color among the colors of the chart series.
    pub color: i32,
}

impl From<&Tag> for PhoneTag {
    fn from(tag: &Tag) -> Self {
        Self {
            id: tag.id.clone(),
            label: tag.label.clone(),
            color: series(tag.color),
        }
    }
}

/// Renkli kısa durum: adı ve renginin türü (`info`, `success` gibi).
/// A short colored state: its name and the kind of its color (such as `info`, `success`).
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct StateMark {
    /// Kullanıcının gördüğü adı.
    /// The name the user sees.
    pub name: String,
    /// Renginin türü.
    /// The kind of its color.
    pub tone: String,
}

impl StateMark {
    pub(crate) fn new(name: &str, tone: Tone) -> Self {
        Self {
            name: name.to_owned(),
            tone: tone.id().to_owned(),
        }
    }
}

/// Rengin serideki yeri; olmayan renk başa döner.
/// The place of the color in the series; a color that does not exist goes round to the start.
pub(crate) fn series(color: u8) -> i32 {
    crate::chart::number(usize::from(color) % SERIES.len())
}

/// Verilen gün; verilmezse yok.
/// The given day; none if it is not given.
pub(crate) fn given(day: Option<Day>) -> Option<Date> {
    day.and_then(Day::date)
}

/// Sözlerin arasına virgül koyar, boş olanları atlar.
/// Puts commas between the words and leaves out the empty ones.
pub(crate) fn told(parts: impl IntoIterator<Item = String>) -> String {
    let parts: Vec<_> = parts.into_iter().filter(|part| !part.is_empty()).collect();
    parts.join(", ")
}

/// Sayılı cümle, örneğin “Yorum: 3”.
/// A sentence with a number, for example “Comments: 3”.
pub(crate) fn counted(text: &str, locale: &Locale, count: usize) -> String {
    let count = i64::try_from(count).unwrap_or(i64::MAX);
    turevia_locale::fill(text, locale, &[("count", count.into())])
}
