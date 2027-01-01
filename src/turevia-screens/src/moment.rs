//! Akıştaki kayıtlar.\
//! The records of the timeline.

use turevia_locale::DateTime;
use turevia_theme::{Icon, Tone};

use crate::Person;

/// Kayıtta değişen bir değer.\
/// A value that changed in a record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// Neyin değiştiği.\
    /// What changed.
    pub label: String,
    /// Eski değer. Boşsa yalnız yenisi yazar.\
    /// The old value. If it is empty only the new one is written.
    pub before: String,
    /// Yeni değer.\
    /// The new value.
    pub after: String,
}

/// Akıştaki bir kayıt.\
/// A record in the timeline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Moment {
    /// Simgesi.\
    /// Its icon.
    pub icon: Icon,
    /// Simgenin rengi.\
    /// The color of the icon.
    pub tone: Tone,
    /// Ne olduğu.\
    /// What happened.
    pub title: String,
    /// Olduğu an.\
    /// The moment it happened.
    pub at: DateTime,
    /// Yapan kişi; resmi ve adı yazar.\
    /// The person who did it; the picture and the name are shown.
    pub person: Option<Person>,
    /// İlgili kaydın kısa adı ve başlığı. Akışın `on_open` işlevi varsa düğme olur.\
    /// The short name and the title of the related record. It is a button if the timeline has
    /// `on_open`.
    pub record: Option<(String, String)>,
    /// Kişinin yazdığı yorum.\
    /// The comment the person wrote.
    pub comment: Option<String>,
    /// Değişen değerler.\
    /// The values that changed.
    pub changes: Vec<Change>,
}

impl Moment {
    /// Kaydı kurar.\
    /// Builds the record.
    pub fn new(icon: Icon, title: impl Into<String>, at: DateTime) -> Self {
        Self {
            icon,
            tone: Tone::Plain,
            title: title.into(),
            at,
            person: None,
            record: None,
            comment: None,
            changes: Vec::new(),
        }
    }

    /// Simgenin rengini verir.\
    /// Gives the color of the icon.
    #[must_use]
    pub fn tone(self, tone: Tone) -> Self {
        Self { tone, ..self }
    }

    /// Yapan kişiyi verir.\
    /// Gives the person who did it.
    #[must_use]
    pub fn person(self, person: impl Into<Person>) -> Self {
        Self {
            person: Some(person.into()),
            ..self
        }
    }

    /// İlgili kaydın kısa adını ve başlığını verir.\
    /// Gives the short name and the title of the related record.
    #[must_use]
    pub fn record(self, id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            record: Some((id.into(), title.into())),
            ..self
        }
    }

    /// Kişinin yorumunu verir.\
    /// Gives the comment of the person.
    #[must_use]
    pub fn comment(self, comment: impl Into<String>) -> Self {
        Self {
            comment: Some(comment.into()),
            ..self
        }
    }

    /// Değişen bir değer ekler.\
    /// Adds a value that changed.
    #[must_use]
    pub fn change(
        mut self,
        label: impl Into<String>,
        before: impl Into<String>,
        after: impl Into<String>,
    ) -> Self {
        self.changes.push(Change {
            label: label.into(),
            before: before.into(),
            after: after.into(),
        });
        self
    }
}
