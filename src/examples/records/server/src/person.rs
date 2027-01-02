//! Bir müşterinin kişisel verisini verme ve silme.
//! Giving and erasing the personal data of a customer.

use axum::extract::{Path, State};
use axum::response::Response;
use turevia_axum::{Fail, Signed, json};
use turevia_db::Id;
use turevia_validation::{Fault, Kind};

use crate::App;

/// Müşterinin bütün verisi, kendisine verilecek biçimde.
/// All the data of the customer, in the form it is given to them.
pub async fn export(State(app): State<App>, Path(id): Path<String>) -> Result<Response, Fail> {
    let export = app.people.export(&app.db, person(&id)?).await?;
    Ok(json(200, export.json()))
}

/// Müşterinin verisini tablolardan ve değişiklik izinden siler; kaydı, adı olmadan kalır.
/// Erases the data of the customer from the tables and the record of changes; the record stays without the
/// name.
pub async fn erase(
    State(app): State<App>,
    Signed(own): Signed,
    Path(id): Path<String>,
) -> Result<Response, Fail> {
    let person = person(&id)?;
    app.people
        .erase(&app.db, &app.trail, &own.who(), person)
        .await?;
    Ok(json(200, "{}".to_owned()))
}

fn person(id: &str) -> Result<Id, Fault> {
    id.parse().map_err(|_| Fault::new(Kind::NotFound))
}
