//! Örnek uygulamanın telefonlardaki Rust bölümü.
//! The Rust part of the example app on phones.

use std::collections::HashMap;
use std::sync::Arc;

use gallery_common::{
    GalleryTexts, LANGUAGES, PEOPLE, STEPS, explain, field_help, field_label, field_options, looks,
    summary, themes,
};
use turevia_mobile::{Language, PhoneChange, PhoneChart, PhoneForm, texts};

uniffi::setup_scaffolding!();

/// Kullanıcının seçebildiği bir şey.
/// Something the user can choose.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Choice {
    /// Saklanan kısa adı.
    /// The short name that is stored.
    pub id: String,
    /// Ekrandaki adı.
    /// The name on the screen.
    pub name: String,
}

/// Uydurma bir kişi.
/// A made-up person.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Person {
    /// Adı.
    /// Name.
    pub name: String,
    /// Dilin yazımıyla tutarı.
    /// Amount, written the way the language does.
    pub amount: String,
}

/// Örnek uygulamanın yazıları, anahtarlarıyla.
/// Texts of the example app, by key.
#[must_use]
#[uniffi::export]
pub fn gallery_texts(language: &Language) -> HashMap<String, String> {
    texts::<GalleryTexts>(language)
}

/// Diller, kendi dillerindeki adlarıyla.
/// Languages, with their names in their own language.
#[must_use]
#[uniffi::export]
pub fn language_choices() -> Vec<Choice> {
    let languages = LANGUAGES.iter();
    languages
        .map(|(locale, name)| choice(locale.id, name))
        .collect()
}

/// Temalar.
/// Themes.
#[must_use]
#[uniffi::export]
pub fn theme_choices(language: &Language) -> Vec<Choice> {
    let themes = themes(&language.locale()).into_iter();
    themes
        .map(|(theme, name)| choice(theme.id, &name))
        .collect()
}

/// Açık, koyu veya sistemin görünümü.
/// Light, dark or the system's look.
#[must_use]
#[uniffi::export]
pub fn look_choices(language: &Language) -> Vec<Choice> {
    let looks = looks(&language.locale()).into_iter();
    looks.map(|(look, name)| choice(look.id(), &name)).collect()
}

/// Uydurma kişiler ve tutarları.
/// Made-up people and their amounts.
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

/// Örnek formun bir alanı.
/// A field of the example form.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SampleField {
    /// Formdaki adı.
    /// Its name in the form.
    pub name: String,
    /// Etiketi.
    /// Label.
    pub label: String,
    /// Açıklaması.
    /// Explanation.
    pub help: Option<String>,
    /// Seçenekleri.
    /// Options.
    pub options: Vec<Choice>,
}

/// Okunan bir bilgi.
/// A piece of information to read.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Detail {
    /// Etiketi.
    /// Label.
    pub label: String,
    /// Değeri.
    /// Value.
    pub value: String,
}

/// Bütün alan türlerini taşıyan boş örnek form.
/// The empty example form with every kind of field.
#[must_use]
#[uniffi::export]
pub fn sample_form(language: &Language) -> Arc<PhoneForm> {
    let form = gallery_common::sample_form(language.locale());
    Arc::new(PhoneForm::new(form).explain(explain))
}

/// Örnek formun bir adımındaki alanlar.
/// The fields in one step of the example form.
#[must_use]
#[uniffi::export]
pub fn sample_fields(step: i32, language: &Language) -> Vec<SampleField> {
    let locale = language.locale();
    let step = usize::try_from(step).ok().and_then(|step| STEPS.get(step));
    let names = step.into_iter().flat_map(|names| names.iter());
    let fields = names.map(|name| {
        let options = field_options(name, &locale).into_iter();
        SampleField {
            name: (*name).to_owned(),
            label: field_label(name, &locale).to_owned(),
            help: field_help(name, &locale).map(str::to_owned),
            options: options.map(|(id, name)| Choice { id, name }).collect(),
        }
    });
    fields.collect()
}

/// Örnek formdaki değerlerin özeti.
/// A summary of the values in the example form.
#[must_use]
#[uniffi::export]
pub fn sample_summary(form: &PhoneForm, language: &Language) -> Vec<Detail> {
    let values = form.with(|form| form.values());
    let rows = summary(&values, &language.locale()).into_iter();
    rows.map(|(label, value)| Detail { label, value }).collect()
}

/// Adı olan grafik.
/// A chart with a name.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct NamedChart {
    /// Başlığı.
    /// Title.
    pub title: String,
    /// Grafiği.
    /// Chart.
    pub chart: PhoneChart,
}

/// Bir özet kartı.
/// A summary card.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SummaryCard {
    /// Değerin adı.
    /// Name of the value.
    pub label: String,
    /// Yazılmış değer.
    /// The written value.
    pub value: String,
    /// Öncekine göre değişimi.
    /// Its change compared with the one before.
    pub change: Option<PhoneChange>,
    /// Eğilim çizgisinin değerleri.
    /// The values of the trend line.
    pub trend: Vec<i64>,
}

/// Her türden bir grafik.
/// One chart of every kind.
#[must_use]
#[uniffi::export]
pub fn sample_charts(language: &Language) -> Vec<NamedChart> {
    let locale = language.locale();
    let charts = gallery_common::charts(&locale).into_iter();
    let named = charts.map(|(title, chart)| NamedChart {
        title: title.to_owned(),
        chart: PhoneChart::new(&chart, &locale),
    });
    named.collect()
}

/// Üç özet kartı.
/// Three summary cards.
#[must_use]
#[uniffi::export]
pub fn sample_summaries(language: &Language) -> Vec<SummaryCard> {
    let all = gallery_common::summaries(&language.locale()).into_iter();
    let cards = all.map(|(label, value, change, trend)| SummaryCard {
        label,
        value,
        change: change.map(Into::into),
        trend,
    });
    cards.collect()
}

fn choice(id: &str, name: &str) -> Choice {
    Choice {
        id: id.to_owned(),
        name: name.to_owned(),
    }
}
