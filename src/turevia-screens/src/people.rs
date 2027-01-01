//! Etiketler ve kişiler.\
//! Labels and people.

/// Renkli kısa etiket. Rengi süstür, anlamı yazısındadır.\
/// A short colored label. Its color is decoration and its meaning is in its text.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Tag {
    /// Değişmeyen kısa adı.\
    /// Its short name that never changes.
    pub id: String,
    /// Yazısı.\
    /// Its text.
    pub label: String,
    /// Rengi, 0 ile 5 arasında bir sıra.\
    /// Its color, a place from 0 to 5.
    pub color: u8,
}

impl Tag {
    /// Etiketi kurar.\
    /// Builds the label.
    pub fn new(id: impl Into<String>, label: impl Into<String>, color: u8) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            color,
        }
    }
}

/// Kişinin adı ve varsa resmi.\
/// The name of a person and the picture if there is one.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Person {
    /// Adı.\
    /// The name.
    pub name: String,
    /// Resmin adresi.\
    /// The address of the picture.
    pub picture: Option<String>,
}

impl Person {
    /// Resimli kişi.\
    /// A person with a picture.
    pub fn pictured(name: impl Into<String>, picture: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            picture: Some(picture.into()),
        }
    }
}

impl<T: Into<String>> From<T> for Person {
    fn from(name: T) -> Self {
        Self {
            name: name.into(),
            picture: None,
        }
    }
}
