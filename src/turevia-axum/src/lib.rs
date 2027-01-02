//! Turevia'nın Axum bağlantısı. Kendi yollarınızı Axum'un olağan yoluyla yazarsınız; bu paket her
//! sunucuda yinelenen parçaları verir.\
//! The Axum connection of Turevia. You write your own routes in the usual Axum way; this package gives
//! the parts that are repeated in every server.
//!
//! * [`Fail`]: hatanın yanıtı; `?` ile döner, ayrıntısı yalnız günlüğe yazılır.\
//!   [`Fail`]: the response of a fault; it is returned with `?` and its detail is written only to the
//!   log.
//! * [`requests`]: istek numarası, günlük satırı ve beklenmeyen hatanın yakalanması.\
//!   [`requests`]: the request number, the log line and catching an unexpected error.
//! * [`Language`]: kullanıcının dili.\
//!   [`Language`]: the language of the user.
//! * [`begin`] ve [`commit`]: yeniden gönderilen kayıt isteğini bir kez işlemek.\
//!   [`begin`] and [`commit`]: doing a save request that is sent again only once.
//!
//! # Örnek / Example
//! ```
//! use axum::extract::State;
//! use axum::http::HeaderMap;
//! use axum::response::Response;
//! use axum::{Router, middleware, routing::post};
//! use turevia_api::{read_query, write_answer};
//! use turevia_axum::{Fail, json, requests};
//! use turevia_data::{Cell, Column as Shown, Row, Table as Screen};
//! use turevia_db::{Column, Db, Id, Table};
//! use turevia_server::Listing;
//!
//! const ID: Column<Id> = Column::new("id");
//! const NAME: Column<String> = Column::text("name", 120).searched();
//! const CUSTOMERS: Table = Table::new("customers", &[&ID, &NAME]);
//!
//! #[derive(Clone)]
//! struct App {
//!     db: Db,
//!     customers: Listing,
//! }
//!
//! async fn list(State(app): State<App>, body: String) -> Result<Response, Fail> {
//!     let table = app.customers.table();
//!     let query = read_query(&body, table)?;
//!     let row = |row: &turevia_db::Row| {
//!         Row::new(row.get(&ID).to_string(), [Cell::from(row.get(&NAME))])
//!     };
//!     let answer = app.customers.answer(&app.db, &query, row).await?;
//!     Ok(json(200, write_answer(&answer, table)))
//! }
//!
//! fn app(db: Db) -> Router {
//!     let screen = Screen::new([Shown::text("name")]);
//!     let customers = Listing::new(screen, CUSTOMERS.select(), &[("name", &NAME)]);
//!     Router::new()
//!         .route("/customers/list", post(list))
//!         .layer(middleware::from_fn(requests))
//!         .with_state(App { db, customers })
//! }
//! ```

mod fail;
mod language;
mod once;
mod requests;

pub use fail::{Fail, json};
pub use language::Language;
pub use once::{begin, commit};
pub use requests::{REQUEST_NUMBER, requests};
