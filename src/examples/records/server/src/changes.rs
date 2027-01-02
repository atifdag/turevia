//! Değişiklik izi: ekrandaki listesi ve satırlardaki adlar.
//! The record of changes: its list on the screen and the names in the rows.

use axum::extract::{Path, State};
use axum::response::Response;
use turevia_api::{read_query, write_answer};
use turevia_audit::{Entry, History, LISTED, Told, Trail, Who, column, name_rows, records_in};
use turevia_axum::{Fail, json};
use turevia_db::Zone;
use turevia_server::Listing;

use crate::{App, customers};

/// Saatler ve gün süzgeci bu bölgenin saatiyledir.
/// The times and the day filter are in the clock of this region.
const ZONE: Zone = Zone::fixed(3 * 60);

/// Değişikliği yapan. Örnekte giriş yapılmadığı için hep aynı kişidir.
/// The one who makes the change. As there is no signing in in the example it is always the same person.
pub fn who() -> Who {
    Who::user("ada")
}

pub fn listing(trail: &Trail) -> Listing {
    Listing::new(History::table(), trail.entries(), LISTED).zone(ZONE)
}

/// Bütün değişiklikler, yeni olan üstte.
/// All the changes with the new one on top.
pub async fn list(State(app): State<App>, body: String) -> Result<Response, Fail> {
    answer(&app, &app.changes, &body).await
}

/// Tek müşterinin geçmişi. Kaydı ekranın süzgeci değil, adres seçer.
/// The history of a single customer. The record is chosen by the address, not by a filter of the screen.
pub async fn of_customer(
    State(app): State<App>,
    Path(id): Path<String>,
    body: String,
) -> Result<Response, Fail> {
    let own = column::SUBJECT.is("customers").and(column::RECORD.is(id));
    answer(&app, &app.changes.only(own), &body).await
}

async fn answer(app: &App, listing: &Listing, body: &str) -> Result<Response, Fail> {
    let query = read_query(body, listing.table())?;
    let row = |found: &_| Entry::from(found).row(ZONE);
    let mut answer = listing.answer(&app.db, &query, row).await?;
    // İzde yalnız kaydın numarası durur; adlar tek sorguyla okunur.
    // Only the number of the record is in the record of changes; the names are read with one query.
    let names = customers::names(&app.db, records_in(&answer.rows, "customers")).await?;
    name_rows(&mut answer.rows, |told| match told {
        Told::Record {
            subject: "customers",
            id,
        } => names.get(id).cloned(),
        _ => None,
    });
    Ok(json(200, write_answer(&answer, listing.table())))
}
