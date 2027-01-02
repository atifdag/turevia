//! Uydurma değişiklik izi. Gerçek uygulamada satırlar sunucudaki izden gelir.
//! A made-up record of changes. In a real app the rows come from the record on the server.

use turevia_audit::{History, Told};
use turevia_data::{Answer, Cell, Query, Row, Table};
use turevia_locale::Locale;

use crate::{
    GalleryTexts, TEAM, answer, customer_heading, customer_options, many_customers, rule_history,
};

/// Listenin durumunu tutan tablo.
/// The table that keeps the state of the list.
#[must_use]
pub fn history_table() -> Table {
    History::table()
}

/// İzdeki kısa adların ekrandaki yazıları.
/// The texts of the short names of the record on the screen.
#[must_use]
pub fn history() -> History {
    const SUBJECTS: &[&str] = &["customers", "turevia_settings"];
    History::new(|told, locale| {
        if let Some(text) = rule_history(told, locale) {
            return Some(text);
        }
        let texts = GalleryTexts::of(locale);
        let text = match told {
            Told::Subject("customers") => texts.customers.to_owned(),
            Told::Job("night_backup") => texts.task_backup.to_owned(),
            Told::Field {
                subject: "customers",
                name,
            } => customer_heading(name, locale).to_owned(),
            Told::User("ada") => TEAM[0].0.to_owned(),
            Told::Value {
                subject: "customers",
                name,
                value,
                ..
            } => {
                let options = customer_options(name, locale);
                options.into_iter().find(|(id, _)| id == value)?.1
            }
            _ => return None,
        };
        Some(text)
    })
    .subjects(SUBJECTS)
}

/// Sunucu yerine geçen işlev: 120 değişiklikten istenen bölümü verir, yeni olan üsttedir.
/// A function that stands in for a server: it gives the wanted part out of 120 changes, the new one on top.
#[must_use]
pub fn history_server(query: &Query, locale: &Locale) -> Answer {
    let customers = many_customers(120, locale);
    let rows: Vec<Row> = customers.iter().enumerate().map(changed).collect();
    answer(history_table(), &rows, query, locale)
}

/// Sırası verilen değişiklik; ondaki kişi, iş ve değerler sırayla döner.
/// The change with the given place; its person, action and values go round in order.
fn changed((at, customer): (usize, &Row)) -> Row {
    let small = u8::try_from(at).unwrap_or(0);
    // Günde altı değişiklik, yeni olandan geriye doğru.
    // Six changes a day, from the new one backwards.
    let time = crate::at(25 - small / 6, 17 - small % 6, small % 10 * 6);
    let (action, fields) = match at % 4 {
        0 => ("changed", CITY),
        1 => ("added", ADDED),
        2 => ("changed", STATE),
        _ => ("deleted", "[]"),
    };
    let (who, name, kind) = match TEAM.get(at % (TEAM.len() + 1)) {
        Some((name, _)) => (*name, *name, "user"),
        None => ("night_backup", "", "job"),
    };
    let name_of = match customer.cells.first() {
        Some(Cell::Text(name)) => name.as_str(),
        _ => "",
    };
    Row::new(
        format!("{}", 120 - at),
        [
            Cell::DateTime(time),
            Cell::choice(who, name),
            Cell::choice(action, ""),
            Cell::choice("customers", ""),
            Cell::choice(customer.id.as_str(), name_of),
            Cell::from(kind),
            Cell::from(fields),
        ],
    )
}

/// Süzgecin başlığı.
/// The title of a filter.
#[must_use]
pub fn history_heading(column: &str, locale: &Locale) -> String {
    History::heading(column, locale)
}

/// Süzgecin seçenekleri. Kişiler ve kayıtlar son değişikliklerden gelir; gerçek uygulamada onları da sunucu
/// söyler.
/// The options of a filter. The people and the records come from the latest changes; in a real app the
/// server tells them too.
#[must_use]
pub fn history_options(column: &str, locale: &Locale) -> Vec<(String, String)> {
    let table = history_table();
    let latest = history_server(&table.query(), locale);
    history().options(column, &table, &latest.rows, locale)
}

const CITY: &str = r#"[{"name":"city","before":"konya","after":"izmir"}]"#;
const STATE: &str = r#"[{"name":"state","before":"active","after":"passive"},{"name":"orders","before":"12","after":"14"}]"#;
const ADDED: &str = r#"[{"name":"city","after":"ankara"},{"name":"orders","after":"0"}]"#;
