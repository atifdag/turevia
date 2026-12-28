//! Örnek uygulamanın telefonlardaki Rust bölümü.

use std::collections::HashMap;

use gallery_common::{GalleryTexts, LANGUAGES, PEOPLE, looks, themes};
use turevia_mobile::{Language, texts};

uniffi::setup_scaffolding!();

/// Kullanıcının seçebildiği bir şey.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Choice {
    /// Saklanan kısa adı.
    pub id: String,
    /// Ekrandaki adı.
    pub name: String,
}

/// Uydurma bir kişi.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Person {
    /// Adı.
    pub name: String,
    /// Dilin yazımıyla tutarı.
    pub amount: String,
}

/// Örnek uygulamanın yazıları, anahtarlarıyla.
#[must_use]
#[uniffi::export]
pub fn gallery_texts(language: &Language) -> HashMap<String, String> {
    texts::<GalleryTexts>(language)
}

/// Diller, kendi dillerindeki adlarıyla.
#[must_use]
#[uniffi::export]
pub fn language_choices() -> Vec<Choice> {
    let languages = LANGUAGES.iter();
    languages
        .map(|(locale, name)| choice(locale.id, name))
        .collect()
}

/// Temalar.
#[must_use]
#[uniffi::export]
pub fn theme_choices(language: &Language) -> Vec<Choice> {
    let themes = themes(&language.locale()).into_iter();
    themes
        .map(|(theme, name)| choice(theme.id, &name))
        .collect()
}

/// Açık, koyu veya sistemin görünümü.
#[must_use]
#[uniffi::export]
pub fn look_choices(language: &Language) -> Vec<Choice> {
    let looks = looks(&language.locale()).into_iter();
    looks.map(|(look, name)| choice(look.id(), &name)).collect()
}

/// Uydurma kişiler ve tutarları.
#[must_use]
#[uniffi::export]
pub fn people(language: &Language) -> Vec<Person> {
    let numbers = language.locale().numbers;
    let people = PEOPLE.iter();
    people
        .map(|(name, amount)| Person {
            name: (*name).to_owned(),
            amount: numbers.format(*amount, 2),
        })
        .collect()
}

fn choice(id: &str, name: &str) -> Choice {
    Choice {
        id: id.to_owned(),
        name: name.to_owned(),
    }
}
