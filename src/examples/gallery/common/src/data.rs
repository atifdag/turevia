//! Tablonun uydurma müşterileri.
//! The made-up customers of the table.

use turevia_data::{Answer, Cell, Column, Order, Query, Row, Table, Total, TreeItem};
use turevia_form::{Field, Form, Value, Values};
use turevia_locale::{Currency, Date, Locale};
use turevia_messages::{CalendarWords, Words};
use turevia_validation::{Code, DateRule, MoneyRule, NumberRule, TextRule};

use crate::GalleryTexts;

/// Aynı adla başka müşteri bulunduğunda sunucunun verdiği hata.
/// The error the server gives when there is another customer with the same name.
pub const NAME_TAKEN: Code = Code::Custom("name_taken");

const CUSTOMER_COLUMNS: [&str; 6] = ["name", "city", "orders", "total", "joined", "state"];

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
        _ => Words::of(locale).full_name,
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

/// Müşterinin eklendiği ve düzenlendiği form; `row` verilirse onun değerleriyle açılır.
/// The form where a customer is added and edited; if `row` is given it opens with its values.
#[must_use]
pub fn customer_form(locale: Locale, row: Option<&Row>) -> Form {
    let mut form = Form::new(
        locale,
        [
            Field::text_with("name", TextRule::new().min(3).max(60)).required(),
            Field::choice("city").required().check(known_city),
            Field::number("orders", NumberRule::new(0).min(0)),
            Field::money("total", MoneyRule::new(Currency::LIRA).min(0)),
            Field::date("joined", DateRule::new()),
            Field::checkbox("active"),
        ],
    );
    let Some(row) = row else {
        form.set("active", true);
        return form;
    };
    for (name, cell) in CUSTOMER_COLUMNS.into_iter().zip(&row.cells) {
        match cell {
            Cell::Choice(id, _) if name == "state" => form.set("active", id == "active"),
            Cell::Choice(id, _) => form.set(name, Value::Choice(id.clone())),
            Cell::Text(text) => form.set(name, text.clone()),
            Cell::Number(number) => form.set(name, *number),
            Cell::Date(day) => form.set(name, *day),
            _ => {}
        }
    }
    form
}

/// Form seçenekleri bilmez; sunucuya gelen isteği de denetlemek için listede olup olmadığına bakılır.
/// The form does not know the options; whether the choice is in the list is checked so that a request
/// that reaches the server is checked too.
fn known_city(value: &Value) -> Option<Code> {
    let Value::Choice(city) = value else {
        return None;
    };
    let all = customer_options("city", &Locale::ENGLISH);
    (!all.iter().any(|(id, _)| id == city)).then_some(Code::NotAccepted)
}

/// Formdan gelen kayıt.
/// The record that comes from the form.
#[must_use]
pub fn customer_row(id: String, values: &Values, locale: &Locale) -> Row {
    let state = if values.flag("active") {
        "active"
    } else {
        "passive"
    };
    let pick = |column: &str, id: &str| {
        let label = customer_options(column, locale)
            .into_iter()
            .find(|option| option.0 == id)
            .map(|option| option.1);
        Cell::choice(id, label.unwrap_or_default())
    };
    Row::new(
        id,
        [
            values.text("name").map(str::to_owned).into(),
            values.choice("city").map(|id| pick("city", id)).into(),
            values.number("orders").into(),
            values.number("total").into(),
            values.date("joined").into(),
            pick("state", state),
        ],
    )
}

/// Seçeneklerin yazısı dile göre yenilenmiş kayıt.
/// The record whose option texts are renewed for the language.
#[must_use]
pub fn customer_in(mut row: Row, locale: &Locale) -> Row {
    for (name, cell) in CUSTOMER_COLUMNS.into_iter().zip(&mut row.cells) {
        if let Cell::Choice(id, label) = cell
            && let Some(option) = customer_options(name, locale)
                .into_iter()
                .find(|option| option.0 == *id)
        {
            *label = option.1;
        }
    }
    row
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

/// İstenen sayıda müşteri; adlarının sonunda sıra numarası bulunur.
/// The wanted number of customers; each name ends with its number.
#[must_use]
pub fn many_customers(count: usize, locale: &Locale) -> Vec<Row> {
    let few = customers(locale);
    let one = |at: usize| {
        let mut row = few[at % few.len()].clone();
        row.id = format!("s{}", at + 1);
        if let Cell::Text(name) = &mut row.cells[0] {
            *name = format!("{name} {}", at + 1);
        }
        row
    };
    (0..count).map(one).collect()
}

/// Sunucu yerine geçen işlev: 12.500 müşteriden istenen sayfayı verir ve en çok 10.000 kayıt sayar.
/// Gerçek uygulamada bu soru sunucuya gider ve veritabanından yanıtlanır.
/// A function that stands in for a server: it gives the wanted page out of 12,500 customers and counts
/// at most 10,000 records. In a real app this query goes to the server and is answered from the
/// database.
#[must_use]
pub fn customer_server(query: &Query, locale: &Locale) -> Answer {
    answer(
        customer_table(),
        &many_customers(12_500, locale),
        query,
        locale,
    )
}

/// Sorunun yanıtı: istenen sayfa ve uyanların sayısı.
/// The answer of the query: the wanted page and the number of those that match.
pub(crate) fn answer(mut table: Table, rows: &[Row], query: &Query, locale: &Locale) -> Answer {
    const COUNTED: usize = 10_000;
    table.search(query.search.clone());
    for (column, filter) in &query.filters {
        table.set_filter(column, filter.clone());
    }
    for (column, order) in &query.sort {
        // İlk basış artan, ikinci basış azalan sıralar.
        // The first press sorts up and the second one down.
        table.press_heading(column, true);
        if *order == Order::Down {
            table.press_heading(column, true);
        }
    }
    let found = table.found(rows, locale);
    let page = found.iter().skip(query.skip).take(query.size);
    let page: Vec<Row> = page.map(|at| rows[*at].clone()).collect();
    Answer {
        more: query.skip + page.len() < found.len(),
        rows: page,
        total: if found.len() > COUNTED {
            Total::Over(COUNTED)
        } else {
            Total::Exact(found.len())
        },
    }
}

/// Uydurma belge arşivi. Yedekler, dal açılınca yüklenir.
/// A made-up archive of documents. The backups are loaded when the branch is opened.
#[must_use]
pub fn documents(locale: &Locale, loaded: bool) -> Vec<TreeItem> {
    let texts = GalleryTexts::of(locale);
    let months = CalendarWords::of(locale).months();
    let file = |number: i64| {
        let name = format!("{}-{number}.pdf", texts.invoice);
        TreeItem::leaf(format!("file-{number}"), name)
    };
    let month = |id: &str, at: usize, files: Vec<TreeItem>| TreeItem::branch(id, months[at], files);
    let this_year = [
        month("november", 10, vec![file(1_041)]),
        month("december", 11, vec![file(1_042), file(1_043)]),
    ];
    let old = [month("june", 5, vec![file(987)])];
    let archive = [
        TreeItem::branch("2025", "2025", old),
        TreeItem::branch("2026", "2026", this_year),
    ];
    let backups = if loaded {
        TreeItem::branch("backups", texts.backups, [file(1)])
    } else {
        TreeItem::later("backups", texts.backups)
    };
    vec![
        TreeItem::branch("archive", Words::of(locale).archive, archive),
        backups,
    ]
}
