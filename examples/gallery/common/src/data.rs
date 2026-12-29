//! Tablonun uydurma müşterileri.
//! The made-up customers of the table.

use turevia_data::{Cell, Column, Row, Table};
use turevia_locale::{Currency, Date, Locale};

use crate::GalleryTexts;

/// Müşteri tablosunun sütunları.
/// The columns of the customer table.
#[must_use]
pub fn customer_table() -> Table {
    Table::new([
        Column::text("name"),
        Column::choice("city").filtered(),
        Column::number("orders", 0).filtered(),
        Column::money("total", Currency::LIRA).filtered().hidden(),
        Column::date("joined").filtered(),
        Column::choice("state").filtered(),
    ])
    .with_sizes([10, 25, 50, 100])
}

/// Sütunun başlığı.
/// The heading of the column.
#[must_use]
pub fn customer_heading(column: &str, locale: &Locale) -> &'static str {
    let texts = GalleryTexts::of(locale);
    match column {
        "city" => texts.city,
        "orders" => texts.orders,
        "total" => texts.total,
        "joined" => texts.joined,
        "state" => texts.state,
        _ => texts.name,
    }
}

/// Seçenek sütunlarının seçenekleri.
/// The options of the choice columns.
#[must_use]
pub fn customer_options(column: &str, locale: &Locale) -> Vec<(String, String)> {
    let texts = GalleryTexts::of(locale);
    let all: &[(&str, &str)] = match column {
        "city" => &[
            ("ankara", texts.ankara),
            ("bursa", texts.bursa),
            ("edirne", texts.edirne),
            ("izmir", texts.izmir),
            ("konya", texts.konya),
            ("mersin", texts.mersin),
        ],
        "state" => &[("active", texts.active), ("passive", texts.passive)],
        _ => &[],
    };
    let owned = |(id, label): &(&str, &str)| ((*id).to_owned(), (*label).to_owned());
    all.iter().map(owned).collect()
}

/// Altmış müşteri. Seçeneklerin yazısı verilen dildedir.
/// Sixty customers. The texts of the options are in the given language.
#[must_use]
pub fn customers(locale: &Locale) -> Vec<Row> {
    const FIRST: [&str; 12] = [
        "Arda", "Defne", "Işık", "Ekin", "Kerem", "Mina", "Nil", "Umut", "Çağrı", "İnci", "Öykü",
        "Şirin",
    ];
    const LAST: [&str; 5] = ["Acar", "Aydan", "Demir", "Kaya", "Yalman"];
    let cities = customer_options("city", locale);
    let states = customer_options("state", locale);
    let pick = |all: &[(String, String)], at: usize| {
        let (id, label) = &all[at % all.len()];
        Cell::choice(id.as_str(), label.as_str())
    };
    (0..60_usize)
        .map(|at| {
            let number = i64::try_from(at).unwrap_or_default();
            let orders = number * 37 % 97;
            let day = Date::new(2026, 1, 5).and_then(|day| day.add_days(at as i32 * 5));
            let name = format!("{} {}", FIRST[at % 12], LAST[at % 5]);
            Row::new(
                format!("c{}", at + 1),
                [
                    name.into(),
                    pick(&cities, at * 7 + at / 6),
                    orders.into(),
                    (orders * 12_345).into(),
                    day.filter(|_| at % 11 != 10).into(),
                    pick(&states, usize::from(at % 3 == 0)),
                ],
            )
        })
        .collect()
}
