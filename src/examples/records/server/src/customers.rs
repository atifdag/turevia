//! Müşteriler: tablosu, listesi ve kaydı.
//! The customers: their table, the list and the record.

use std::collections::{BTreeSet, HashMap};

use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::response::Response;
use gallery_common::{NAME_TAKEN, customer_form, customer_options, customer_table, many_customers};
use turevia_api::{read_form, read_query, write_answer};
use turevia_audit::AuditedWork;
use turevia_axum::{Fail, Language, Signed, begin, commit, json};
use turevia_data::{Answer, Cell, Row, Total};
use turevia_db::{Column, Db, Error, Filter, Id, Row as Found, Schema, Table, Work, Write};
use turevia_form::Values;
use turevia_locale::{Date, Locale};
use turevia_server::{Listing, Reply};
use turevia_validation::{Fault, Kind};

use crate::App;

// Müşteri bir kişidir; adı onun kişisel verisidir.
// A customer is a person; the name is their personal data.
const ID: Column<Id> = Column::new("id").person();
const NAME: Column<String> = Column::text("name", 60)
    .searched()
    .sorted(Locale::TURKISH)
    .unique()
    .personal();
const CITY: Column<String> = Column::text("city", 20);
const ORDERS: Column<Option<i64>> = Column::new("orders");
const TOTAL: Column<Option<i64>> = Column::decimal("total", 2);
const JOINED: Column<Option<Date>> = Column::new("joined");
const STATE: Column<String> = Column::text("state", 10);
const CUSTOMERS: Table = Table::new(
    "customers",
    &[&ID, &NAME, &CITY, &ORDERS, &TOTAL, &JOINED, &STATE],
);

pub fn schema() -> Schema {
    Schema::new("records", &[&CUSTOMERS])
}

/// Ekrandaki tablo ile veritabanındaki sütunların bağı. Burada olmayan sütun sorulamaz.
/// The link between the table on the screen and the columns in the database. A column that is not here
/// cannot be asked for.
pub fn listing() -> Listing {
    Listing::new(
        customer_table(),
        CUSTOMERS.select(),
        &[
            ("name", &NAME),
            ("city", &CITY),
            ("orders", &ORDERS),
            ("total", &TOTAL),
            ("joined", &JOINED),
            ("state", &STATE),
        ],
    )
}

/// Boş tabloyu 12.500 örnek müşteriyle doldurur.
/// Fills an empty table with 12,500 example customers.
pub async fn fill(db: &Db) -> Result<(), Error> {
    if db.count(&CUSTOMERS.select()).await? > 0 {
        return Ok(());
    }
    let rows = many_customers(12_500, &Locale::TURKISH).into_iter();
    let rows: Vec<Write> = rows
        .map(|row| {
            let mut write = CUSTOMERS.insert().set(&ID, Id::new());
            for (column, cell) in customer_table().defined().iter().zip(row.cells) {
                write = match (column.id(), cell) {
                    ("name", Cell::Text(name)) => write.set(&NAME, name),
                    ("city", Cell::Choice(id, _)) => write.set(&CITY, id),
                    ("state", Cell::Choice(id, _)) => write.set(&STATE, id),
                    ("orders", Cell::Number(count)) => write.set(&ORDERS, count),
                    ("total", Cell::Number(total)) => write.set(&TOTAL, total),
                    ("joined", Cell::Date(day)) => write.set(&JOINED, day),
                    _ => write,
                };
            }
            write
        })
        .collect();
    db.insert_all(&rows).await?;
    Ok(())
}

/// Veritabanındaki kaydı ekranın satırına çevirir; seçeneklerin yazısı kullanıcının dilindedir.
/// Turns the record in the database into a row of the screen; the texts of the options are in the
/// language of the user.
fn shown(locale: Locale) -> impl Fn(&Found) -> Row {
    let (cities, states) = (
        customer_options("city", &locale),
        customer_options("state", &locale),
    );
    let pick = |all: &[(String, String)], id: String| {
        let label = all.iter().find(|one| one.0 == id).map(|one| one.1.clone());
        Cell::choice(id, label.unwrap_or_default())
    };
    move |row| {
        Row::new(
            row.get(&ID).to_string(),
            [
                row.get(&NAME).into(),
                pick(&cities, row.get(&CITY)),
                row.get(&ORDERS).into(),
                row.get(&TOTAL).into(),
                row.get(&JOINED).into(),
                pick(&states, row.get(&STATE)),
            ],
        )
    }
}

/// Tablonun istediği sayfa.
/// The page the table wants.
pub async fn list(
    State(app): State<App>,
    Language(locale): Language,
    body: String,
) -> Result<Response, Fail> {
    let table = app.customers.table();
    let query = read_query(&body, table)?;
    let answer = app.customers.answer(&app.db, &query, shown(locale)).await?;
    Ok(json(200, write_answer(&answer, table)))
}

/// Tek kayıt; düzenleme penceresi bununla açılır.
/// A single record; the editing window opens with it.
pub async fn one(
    State(app): State<App>,
    Language(locale): Language,
    Path(id): Path<String>,
) -> Result<Response, Fail> {
    let select = CUSTOMERS.select().filter(ID.is(read_id(&id)?));
    let found = app.db.first(&select).await?;
    let found = found.ok_or_else(|| Fault::new(Kind::NotFound))?;
    let answer = Answer {
        rows: vec![shown(locale)(&found)],
        total: Total::Exact(1),
        more: false,
    };
    Ok(json(200, write_answer(&answer, app.customers.table())))
}

/// Yeni kayıt. Bağlantı kopup istek yeniden gelirse ikinci kez eklenmez.
/// A new record. If the connection drops and the request comes again it is not added twice.
pub async fn add(
    State(app): State<App>,
    Signed(own): Signed,
    headers: HeaderMap,
    body: String,
) -> Result<Response, Fail> {
    let slot = match begin(&app.keys, &own.account.to_string(), &headers, &body).await {
        Ok(slot) => slot,
        Err(response) => return Ok(response),
    };
    let values = read_form(&body, |locale| customer_form(locale, None))?;
    let id = Id::new();
    let mut work = app.trail.begin(&app.db, &own.who()).await?;
    refuse_taken(&mut work, &values, None).await?;
    work.run(&put(CUSTOMERS.insert().set(&ID, id), &values))
        .await?;
    let body = format!("{{\"id\":\"{id}\"}}");
    // İz, kayıt ve isteğin yanıtı aynı işte yazılır.
    // The record of changes, the customer and the response of the request are written in the same work.
    let work = work.seal().await?;
    commit(slot, work, Reply { status: 201, body }).await
}

/// Kaydı değiştirir.
/// Changes the record.
pub async fn change(
    State(app): State<App>,
    Signed(own): Signed,
    Path(id): Path<String>,
    body: String,
) -> Result<Response, Fail> {
    let id = read_id(&id)?;
    let values = read_form(&body, |locale| customer_form(locale, None))?;
    let mut work = app.trail.begin(&app.db, &own.who()).await?;
    refuse_taken(&mut work, &values, Some(id)).await?;
    // Kayıt bu sırada silindiyse “kayıt bulunamadı” yanıtı gider.
    // If the record was deleted meanwhile, the response is “record not found”.
    work.run(&put(CUSTOMERS.update(ID.is(id)), &values)).await?;
    work.commit().await?;
    Ok(json(200, "{}".to_owned()))
}

/// Verilen numaralı müşterilerin adları; silinmiş olan bulunmaz.
/// The names of the customers with the given numbers; one that was deleted is not found.
pub async fn names(db: &Db, ids: BTreeSet<&str>) -> Result<HashMap<String, String>, Error> {
    let ids = ids.into_iter().filter_map(|id| id.parse::<Id>().ok());
    let found = db
        .read(&CUSTOMERS.select().filter(ID.is_one_of(ids)))
        .await?;
    let pair = |row: &Found| (row.get(&ID).to_string(), row.get(&NAME));
    Ok(found.iter().map(pair).collect())
}

pub async fn delete(
    State(app): State<App>,
    Signed(own): Signed,
    Path(id): Path<String>,
) -> Result<Response, Fail> {
    let mut work = app.trail.begin(&app.db, &own.who()).await?;
    work.run(&CUSTOMERS.delete(ID.is(read_id(&id)?))).await?;
    work.commit().await?;
    Ok(json(200, "{}".to_owned()))
}

/// Yalnız sunucunun bilebildiği kural: aynı adla ikinci müşteri olmaz. Hata ad kutusunun altında
/// görünür.
/// A rule only the server can know: there is no second customer with the same name. The error is seen
/// below the name box.
async fn refuse_taken(
    work: &mut AuditedWork<Work>,
    values: &Values,
    own: Option<Id>,
) -> Result<(), Fail> {
    let name = values.text("name").unwrap_or_default();
    let others = own.map_or_else(|| Filter::all([]), |id| ID.is(id).not());
    let same = CUSTOMERS.select().filter(NAME.is(name).and(others));
    match work.read(&same).await?.first() {
        Some(_) => Err(Fault::new(Kind::InvalidInput)
            .field("name", turevia_validation::Error::new(NAME_TAKEN))
            .into()),
        None => Ok(()),
    }
}

/// Formun değerlerini sütunlara yazar.
/// Writes the values of the form into the columns.
fn put(write: Write, values: &Values) -> Write {
    let state = if values.flag("active") {
        "active"
    } else {
        "passive"
    };
    write
        .set(&NAME, values.text("name").unwrap_or_default())
        .set(&CITY, values.choice("city").unwrap_or_default())
        .set(&ORDERS, values.number("orders"))
        .set(&TOTAL, values.number("total"))
        .set(&JOINED, values.date("joined"))
        .set(&STATE, state)
}

/// Adresteki kısa ad; okunamıyorsa öyle bir kayıt yoktur.
/// The short name in the address; if it cannot be read there is no such record.
fn read_id(text: &str) -> Result<Id, Fail> {
    text.parse().map_err(|_| Fault::new(Kind::NotFound).into())
}
