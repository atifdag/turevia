//! Uygulamanın ayarları. Her istek, ekranın göstereceği yeni değerleri döndürür.
//! The settings of the app. Every request returns the new values for the screen to show.

use axum::extract::{Path, State};
use axum::response::Response;
use gallery_common::rules;
use turevia_api::read_form;
use turevia_axum::{Fail, json};
use turevia_settings::Changes;
use turevia_validation::{Fault, Kind};

use crate::App;
use crate::changes::who;

pub async fn read(State(app): State<App>) -> Result<Response, Fail> {
    let now = rules().system(&app.db).await?;
    Ok(json(200, now.write()))
}

/// Formdaki değerlerden yalnız değişenleri yazar.
/// Writes only those of the values in the form that changed.
pub async fn save(State(app): State<App>, body: String) -> Result<Response, Fail> {
    let now = rules().system(&app.db).await?;
    let values = read_form(&body, |locale| now.form(locale))?;
    change(app, &now.changes(&values)).await
}

/// Sistemin kendi değerini bırakır; koddaki varsayılan değer geçerli olur.
/// Lets go of the own value of the system; the default value in the code is used then.
pub async fn back(State(app): State<App>, Path(name): Path<String>) -> Result<Response, Fail> {
    let changes = rules().reset(&name).ok_or_else(unknown)?;
    change(app, &changes).await
}

/// Kurumlar için sınır çizer veya kaldırır.
/// Sets or removes a limit for the tenants.
pub async fn limit(
    State(app): State<App>,
    Path(name): Path<String>,
    body: String,
) -> Result<Response, Fail> {
    let now = rules().system(&app.db).await?;
    if now
        .limit_form(&name, turevia_locale::Locale::ENGLISH)
        .is_none()
    {
        return Err(unknown().into());
    }
    let form = |locale| {
        now.limit_form(&name, locale)
            .unwrap_or_else(|| now.form(locale))
    };
    let values = read_form(&body, form)?;
    let changes = now.limits(&name, &values).ok_or_else(unknown)?;
    change(app, &changes).await
}

async fn change(app: App, changes: &Changes) -> Result<Response, Fail> {
    let settings = rules();
    settings
        .change_system(&app.db, &app.trail, &who(), changes)
        .await?;
    read(State(app)).await
}

fn unknown() -> Fault {
    Fault::new(Kind::NotFound)
}
