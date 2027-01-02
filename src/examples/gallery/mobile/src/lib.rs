//! Örnek uygulamanın telefonlardaki Rust bölümü.
//! The Rust part of the example app on phones.

mod rules;
mod screens;
mod steps;

use std::collections::HashMap;
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use gallery_common::{
    GalleryTexts, LANGUAGES, NAME_TAKEN, PEOPLE, STEPS, customer_heading, customer_options,
    customer_row, customer_server, documents, explain, field_help, field_label, field_options,
    kept_prices, looks, price_heading, summary, themes,
};
use turevia_data::{Cell, Query, Remote, Row, Tree};
use turevia_mobile::{
    Language, PhoneChange, PhoneChart, PhoneFault, PhoneForm, PhoneSheet, PhoneTable, PhoneTree,
    texts,
};
use turevia_validation::{Error, Fault, Kind};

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
        let (label, help) = (field_label(name, &locale), field_help(name, &locale));
        sample_field(name, label, help, field_options(name, &locale))
    });
    fields.collect()
}

fn sample_field(
    name: &str,
    label: &str,
    help: Option<&str>,
    options: Vec<(String, String)>,
) -> SampleField {
    SampleField {
        name: name.to_owned(),
        label: label.to_owned(),
        help: help.map(str::to_owned),
        options: options
            .into_iter()
            .map(|(id, name)| Choice { id, name })
            .collect(),
    }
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

/// Uydurma müşterilerin listesi.
/// The list of the made-up customers.
#[must_use]
#[uniffi::export]
pub fn customer_table(language: &Language) -> Arc<PhoneTable> {
    let locale = language.locale();
    let table = PhoneTable::new(gallery_common::customer_table(), locale, customer_heading)
        .options(customer_options);
    table.fill(gallery_common::customers(&locale));
    Arc::new(table)
}

/// Kayıtlarını sunucudan isteyen büyük liste. Sunucunun yerine, kısa süre bekleyip yanıt veren bir
/// işlev geçer.
/// The large list that asks a server for its records. A function that waits a little and answers stands
/// in for the server.
#[must_use]
#[uniffi::export]
pub fn large_table(language: &Language) -> Arc<PhoneTable> {
    let locale = language.locale();
    let fetch = move |query: Query| {
        thread::sleep(Duration::from_millis(300));
        Ok(customer_server(&query, &locale))
    };
    let table = PhoneTable::new(gallery_common::customer_table(), locale, customer_heading)
        .options(customer_options)
        .from_server(Remote::new(), fetch);
    Arc::new(table)
}

/// Müşterinin eklendiği veya düzenlendiği form; kısa adı verilmeyen yeni müşteridir.
/// The form where a customer is added or edited; the one without a short name is a new customer.
#[must_use]
#[uniffi::export]
pub fn customer_form(
    language: &Language,
    table: &PhoneTable,
    id: Option<String>,
) -> Arc<PhoneForm> {
    let form = table.with(|_, rows| {
        let row = rows.iter().find(|row| Some(&row.id) == id.as_ref());
        gallery_common::customer_form(language.locale(), row)
    });
    Arc::new(PhoneForm::new(form).explain(explain))
}

/// Müşteri formunun alanları.
/// The fields of the customer form.
#[must_use]
#[uniffi::export]
pub fn customer_fields(language: &Language) -> Vec<SampleField> {
    let locale = language.locale();
    let fields = ["name", "city", "orders", "total", "joined", "active"].map(|name| {
        let label = match name {
            "active" => GalleryTexts::of(&locale).active,
            _ => customer_heading(name, &locale),
        };
        sample_field(name, label, None, customer_options(name, &locale))
    });
    fields.into()
}

/// Formdaki müşteriyi listeye yazar; yeni müşteri başa eklenir. Aynı adla başka müşteri varsa, sunucunun
/// yapacağı gibi alanın hatasını döndürür.
/// Writes the customer in the form into the list; a new customer is added at the start. If there is
/// another customer with the same name it returns the error of the field, as a server would.
#[uniffi::export]
pub fn save_customer(
    table: &PhoneTable,
    form: &PhoneForm,
    id: Option<String>,
) -> Option<Arc<PhoneFault>> {
    let (values, locale) = form.with(|form| (form.values(), *form.locale()));
    table.with(|_, rows| {
        let name = values.text("name").map(Cell::from);
        let same = |row: &Row| row.cells.first() == name.as_ref() && Some(&row.id) != id.as_ref();
        if rows.iter().any(same) {
            let fault = Fault::new(Kind::InvalidInput).field("name", Error::new(NAME_TAKEN));
            return Some(Arc::new(PhoneFault::new(fault)));
        }
        let place = rows.iter().position(|row| Some(&row.id) == id.as_ref());
        let id = id.unwrap_or_else(|| format!("new-{}", rows.len()));
        let row = customer_row(id, &values, &locale);
        match place {
            Some(place) => rows[place] = row,
            None => rows.insert(0, row),
        }
        None
    })
}

/// Müşteriyi listeden siler.
/// Deletes the customer from the list.
#[uniffi::export]
pub fn delete_customer(table: &PhoneTable, id: &str) {
    table.with(|_, rows| rows.retain(|row| row.id != id));
}

/// Üç ürünün düzenlenen fiyat listesi.
/// The editable price list of three products.
#[must_use]
#[uniffi::export]
pub fn price_sheet(language: &Language) -> Arc<PhoneSheet> {
    let locale = language.locale();
    let sheet = gallery_common::price_sheet(&locale);
    Arc::new(PhoneSheet::new(sheet, locale, price_heading))
}

/// Değişiklikleri kaydeder; sunucunun yanıtı taklittir.
/// Saves the changes; the answer of the server is imitated.
#[uniffi::export]
pub fn keep_prices(sheet: &PhoneSheet) {
    sheet.with(|sheet| sheet.set_rows(kept_prices(sheet)));
}

/// Uydurma belgelerin ağacı; yedekler daha yüklenmemiştir.
/// The tree of the made-up documents; the backups are not loaded yet.
#[must_use]
#[uniffi::export]
pub fn document_tree(language: &Language) -> Arc<PhoneTree> {
    let items = documents(&language.locale(), false);
    let mut tree = Tree::default();
    tree.choose("file-1042", &items);
    Arc::new(PhoneTree::new(tree, items))
}

/// Belgeleri verilen dilde yeniden yazar; `loaded`, yedeklerin geldiğini söyler.
/// Writes the documents again in the given language; `loaded` tells that the backups have come.
#[uniffi::export]
pub fn fill_documents(tree: &PhoneTree, language: &Language, loaded: bool) {
    tree.fill(documents(&language.locale(), loaded));
}

/// Turevia'nın lisansı.
/// The license of Turevia.
#[must_use]
#[uniffi::export]
pub fn license_text() -> String {
    include_str!("../../../../../LICENSE-MIT").to_owned()
}

fn choice(id: &str, name: &str) -> Choice {
    Choice {
        id: id.to_owned(),
        name: name.to_owned(),
    }
}
