# Connecting the table and the form to a server

If there are too many records to keep on the device, the table asks a server for the open page. A new query goes out as the search, filters, sorting and page change; while the user types it is sent when the typing stops, not at every letter. The form is checked again on the server with the same rules, and an error found by the server is seen below the right box.

| Package | What it does |
| --- | --- |
| `turevia-api` | Writes and reads the query, the answer and the form in the same way on both sides |
| `turevia-server` | Answers the query from the database and recognizes a repeated request |
| `turevia-axum` | Connects these to an Axum server |

For now the server packages are taken from the repository instead of crates.io, and all must come from the same place:

```toml
[dependencies]
turevia-api = { git = "https://github.com/atifdag/turevia" }
turevia-axum = { git = "https://github.com/atifdag/turevia" }
turevia-data = { git = "https://github.com/atifdag/turevia" }
turevia-db = { git = "https://github.com/atifdag/turevia" }
turevia-form = { git = "https://github.com/atifdag/turevia" }
turevia-locale = { git = "https://github.com/atifdag/turevia" }
turevia-server = { git = "https://github.com/atifdag/turevia" }
turevia-sqlite = { git = "https://github.com/atifdag/turevia" }
turevia-validation = { git = "https://github.com/atifdag/turevia" }
axum = { version = "0.8", default-features = false, features = ["http1", "tokio"] }
tokio = { version = "1", features = ["macros", "net", "rt-multi-thread"] }
```

## The shared definition

Put the table and the form in a package that both the server and the screen use. On this page that package is called `shop`.

```rust
use turevia_data::{Column, Table};
use turevia_form::{Field, Form};
use turevia_locale::{Currency, Locale};
use turevia_validation::{Code, MoneyRule, TextRule};

// An error only the server can know; its name is the same on both sides.
pub const NAME_TAKEN: Code = Code::Custom("name_taken");

// The table on the screen. The server accepts only the columns declared here.
pub fn customer_table() -> Table {
    Table::new([Column::text("name"), Column::money("limit", Currency::LIRA).filtered()])
}

// The form and its rules. Both the screen and the server run it.
pub fn customer_form(locale: Locale) -> Form {
    Form::new(
        locale,
        [
            Field::text_with("name", TextRule::new().min(3).max(60)).required(),
            Field::money("limit", MoneyRule::new(Currency::LIRA).min(0)),
        ],
    )
}
```

## Server

How tables are defined is told on the [Database](database.md) page.

```rust,no_run
use std::error::Error;
use std::time::Duration;

use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;
use axum::{Router, middleware, routing::post};
use shop::{NAME_TAKEN, customer_form, customer_table};
use turevia_api::{read_form, read_query, write_answer};
use turevia_axum::{Fail, begin, commit, json, requests};
use turevia_data::{Cell, Row};
use turevia_db::{Column, Db, Id, Options, Schema, Table};
use turevia_locale::Locale;
use turevia_server::{Keys, Listing, Reply};
use turevia_validation::{Fault, Kind};

const ID: Column<Id> = Column::new("id");
const NAME: Column<String> = Column::text("name", 60).searched().sorted(Locale::TURKISH).unique();
const LIMIT: Column<Option<i64>> = Column::decimal("credit_limit", 2);
const CUSTOMERS: Table = Table::new("customers", &[&ID, &NAME, &LIMIT]);

#[derive(Clone)]
struct App {
    db: Db,
    keys: Keys,
    customers: Listing,
}

async fn list(State(app): State<App>, body: String) -> Result<Response, Fail> {
    let table = app.customers.table();
    // A column that is not declared or not filterable and a page that is too large are refused.
    let query = read_query(&body, table)?;
    let row = |row: &turevia_db::Row| {
        let cells = [Cell::from(row.get(&NAME)), Cell::from(row.get(&LIMIT))];
        Row::new(row.get(&ID).to_string(), cells)
    };
    let answer = app.customers.answer(&app.db, &query, row).await?;
    Ok(json(200, write_answer(&answer, table)))
}

async fn add(State(app): State<App>, headers: HeaderMap, body: String) -> Result<Response, Fail> {
    // If the same request has come before, nothing is done; the first response is sent again.
    let slot = match begin(&app.keys, "", &headers, &body).await {
        Ok(slot) => slot,
        Err(response) => return Ok(response),
    };
    // The rules of the form run again here; a request that skips the screen is checked too.
    let values = read_form(&body, customer_form)?;
    let name = values.text("name").unwrap_or_default();
    let mut work = app.db.begin().await?;
    if work.first(&CUSTOMERS.select().filter(NAME.is(name))).await?.is_some() {
        // The error goes back with the name of the field and is seen below that box.
        let error = turevia_validation::Error::new(NAME_TAKEN);
        return Err(Fault::new(Kind::InvalidInput).field("name", error).into());
    }
    let id = Id::new();
    let row = CUSTOMERS.insert().set(&ID, id).set(&NAME, name).set(&LIMIT, values.number("limit"));
    work.run(&row).await?;
    // The record and the response are written together; if one cannot be written, neither is.
    commit(slot, work, Reply { status: 201, body: format!("{{\"id\":\"{id}\"}}") }).await
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let db = turevia_sqlite::open("shop.db", Options::default());
    Schema::new("shop", &[&CUSTOMERS]).upgrade(&db).await?;
    // The table of the request keys.
    turevia_server::schema().upgrade(&db).await?;
    let app = App {
        keys: Keys::database(&db, Duration::from_secs(24 * 60 * 60)),
        // The link between the column on the screen and the one in the database. A missing or wrong link is told at the start.
        customers: Listing::new(
            customer_table(),
            CUSTOMERS.select(),
            &[("name", &NAME), ("limit", &LIMIT)],
        ),
        db,
    };
    let routes = Router::new()
        .route("/customers", post(add))
        .route("/customers/list", post(list))
        // Gives each request a number, writes it to the log and catches an unexpected error.
        .layer(middleware::from_fn(requests))
        .with_state(app);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8090").await?;
    axum::serve(listener, routes).await?;
    Ok(())
}
```

- Searching is done in the columns that are `searched`. Sorting and filtering work in the columns that the table on the screen allows.
- Matching records are counted up to 10,000. If there are more, the user sees “10,000+” and the “Last page” button is off. Change the limit with `count_to`; `count_to(usize::MAX)` counts them all.
- If the user may see only some records, use `app.customers.only(filter)`. Only those records enter the list and the count.
- `Keys` keeps a key for the time you give. With one server `Keys::memory` is enough; if there are several servers use `Keys::database`. A request that sends no key is handled as usual.
- The second value of `begin` is the owner of the request. In an app with sign-in give the short name of the user, so that the key of one user does not bring the response of another.
- If you do not use Axum, `read_query`, `write_answer`, `read_form` and `Listing` work in the same way with another library. You check the request key yourself with `Keys::take`.

## Web

```rust
use gloo_net::http::Request;
use leptos::prelude::*;
use shop::{NAME_TAKEN, ShopTexts, customer_table};
use turevia::data::{Answer, Query, Remote};
use turevia::validation::Fault;
use turevia::web::{ExportRecords, FilterBar, Records, TableView, text, use_locale};
use turevia_api::{Own, read_answer, read_fault, write_query};

const OWN: Own<'_> = Own { kinds: &[], codes: &[NAME_TAKEN] };

// Sends the query of the table and reads the answer.
async fn customers(query: Query) -> Result<Answer, Fault> {
    // If no response came the status is zero; the user sees the “try again” button.
    let lost = |_| read_fault(0, "", OWN);
    let request = Request::post("/customers/list").body(write_query(&query)).map_err(lost)?;
    let response = request.send().await.map_err(lost)?;
    let (status, body) = (response.status(), response.text().await.map_err(lost)?);
    if response.ok() { read_answer(&body, &customer_table()) } else { Err(read_fault(status, &body, OWN)) }
}

#[component]
fn Customers() -> impl IntoView {
    let locale = use_locale();
    let table = RwSignal::new(customer_table());
    // Asks for the first page, and again when the search, filters, sorting or page change.
    let records = Records::new(table, Remote::new(), customers);
    let title = text(|t: &ShopTexts| t.customers);
    let heading = move |column| {
        let texts = ShopTexts::of(&locale.get());
        if column == "limit" { texts.price } else { texts.customers }.to_owned()
    };
    view! {
        <FilterBar table heading />
        <TableView label=title table records heading>
            // Asks the server for all records that pass the filters and writes them to a file.
            <ExportRecords title records heading />
        </TableView>
    }
}
```

- While loading, the table fades; when an error comes its sentence and a “Try again” button stand in place of the content.
- For a “Show more” button in place of the page buttons, give `Remote::growing()`.
- `ExportRecords` asks for at most 50,000 records; change the limit with `most`. If the limit is passed the user is told that the file is not complete.

The save request can be repeated when the connection drops. Thanks to the request key the server does not add the same record twice:

```rust
use gloo_net::http::Request;
use leptos::prelude::*;
use leptos::task::spawn_local;
use shop::{NAME_TAKEN, ShopTexts, customer_form};
use turevia::messages::Words;
use turevia::validation::{Error, Fault};
use turevia::web::{
    Actions, Button, FormField, FormView, Notice, Records, text, use_locale, use_notices,
};
use turevia_api::{Own, REQUEST_KEY, new_request_key, read_fault, write_form};

const OWN: Own<'_> = Own { kinds: &[], codes: &[NAME_TAKEN] };

async fn add(body: String, key: String) -> Result<(), Fault> {
    let lost = |_| read_fault(0, "", OWN);
    let request = Request::post("/customers").header(REQUEST_KEY, &key).body(body).map_err(lost)?;
    let response = request.send().await.map_err(lost)?;
    let (status, body) = (response.status(), response.text().await.map_err(lost)?);
    if response.ok() { Ok(()) } else { Err(read_fault(status, &body, OWN)) }
}

#[component]
fn AddCustomer(records: Records) -> impl IntoView {
    let (locale, notices) = (use_locale(), use_notices());
    let form = RwSignal::new(customer_form(locale.get_untracked()));
    // The values sent last and their key. If the same values are sent again the key does not change.
    let sent = StoredValue::new((String::new(), String::new()));
    let save = move |_| {
        let body = form.with_untracked(write_form);
        if sent.with_value(|(last, _)| *last != body) {
            sent.set_value((body, new_request_key()));
        }
        let (body, key) = sent.get_value();
        spawn_local(async move {
            match add(body, key).await {
                Ok(()) => {
                    form.update(|form| form.finish(true));
                    // The open page is asked for again so that the new record is seen in the list.
                    records.reload();
                }
                // Field errors are written below the boxes; the rest is seen in a notice.
                Err(fault) => {
                    if form.try_update(|form| form.receive(&fault)) == Some(false) {
                        notices.show(Notice::fault(&fault, &locale.get_untracked()));
                    }
                }
            }
        });
    };
    // The sentence of the app's own error, in the language of the user.
    let explain = move |error: Error| {
        (error.code == NAME_TAKEN).then(|| ShopTexts::of(&locale.get()).name_taken.to_owned())
    };
    view! {
        <FormView id="customer" form on_submit=save explain>
            <FormField name="name" label=text(|w: &Words| w.full_name) />
            <FormField name="limit" label=text(|t: &ShopTexts| t.price) />
            <Actions>
                <Button label=text(|w: &Words| w.save) submit=true />
            </Actions>
        </FormView>
    }
}
```

## Desktop

```rust
use iced::{Element, Task};
use shop::{ShopTexts, customer_table};
use turevia::data::{Answer, Ask, Query, Remote, Table};
use turevia::desktop::{FilterBar, TableView, Ui, ask_records};
use turevia::validation::Fault;
use turevia_api::{Own, read_answer, read_fault, write_query};

// You send the request with the HTTP library you use; if no response came the status is zero.
async fn post(path: &str, body: String) -> (u16, String) {
    let _ = (path, body);
    (0, String::new())
}

async fn customers(query: Query) -> Result<Answer, Fault> {
    let (status, body) = post("/customers/list", write_query(&query)).await;
    if status == 200 {
        read_answer(&body, &customer_table())
    } else {
        Err(read_fault(status, &body, Own::default()))
    }
}

#[derive(Clone)]
enum Message {
    Table(Box<Table>),
    Answer(Box<(Ask, Result<Answer, Fault>)>),
    Retry,
    More,
}

struct Customers {
    table: Table,
    remote: Remote,
}

impl Customers {
    fn new() -> (Self, Task<Message>) {
        let mut own = Self { table: customer_table(), remote: Remote::new() };
        // The first page is asked for when the screen opens.
        let ask = own.remote.ask(&own.table);
        (own, send(ask))
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        // Each step can give a new query for the server; if it gives none, nothing is done.
        let ask = match message {
            Message::Table(table) => {
                self.table = *table;
                self.remote.ask(&self.table)
            }
            Message::Answer(answer) => {
                let (ask, answer) = *answer;
                self.remote.receive(&mut self.table, &ask, answer)
            }
            Message::Retry => self.remote.retry(),
            Message::More => self.remote.load_more(),
        };
        send(ask)
    }

    fn view(&self, ui: &Ui) -> Element<'_, Message> {
        let texts = ShopTexts::of(&ui.locale);
        let heading = move |column: &str| {
            if column == "limit" { texts.price } else { texts.customers }.to_owned()
        };
        let change = |table| Message::Table(Box::new(table));
        let rows = self.remote.rows();
        let filters = FilterBar::new(ui, &self.table, heading, change);
        let table = TableView::new(ui, texts.customers, &self.table, rows, heading, change)
            // Waiting, the error, “try again” and the page buttons come from here.
            .remote(&self.remote, Message::Retry, Message::More);
        ui.column(vec![filters.into(), table.into()]).into()
    }
}

fn send(ask: Option<Ask>) -> Task<Message> {
    ask_records(ask, customers).map(|answer| Message::Answer(Box::new(answer)))
}
```

- To write all records to a file, ask for all of them with `all_records` and prepare the report with `Report::of_answer`.
- If the text of the records changes with the language, ask for them again with `remote.reload(&table)`.

## Android and iPhone

The query goes out from the Rust part; the screen waits, shows the error and turns the pages:

```rust,ignore
// src/lib.rs
use std::sync::Arc;

use shop::{NAME_TAKEN, ShopTexts, customer_form, customer_table};
use turevia::data::{Query, Remote};
use turevia_api::{Own, read_answer, read_fault, write_query};
use turevia_mobile::{Language, PhoneForm, PhoneTable};

#[uniffi::export]
pub fn basket_table(language: &Language) -> Arc<PhoneTable> {
    // `post` is your own function that sends the request and waits for the response; the screen calls it in the background.
    let fetch = |query: Query| {
        let (status, body) = post("/customers/list", write_query(&query));
        if status == 200 {
            read_answer(&body, &customer_table())
        } else {
            Err(read_fault(status, &body, Own::default()))
        }
    };
    let table = PhoneTable::new(customer_table(), language.locale(), |column, locale| {
        let texts = ShopTexts::of(locale);
        if column == "limit" { texts.price } else { texts.customers }
    });
    Arc::new(table.from_server(Remote::new(), fetch))
}

#[uniffi::export]
pub fn join_form(language: &Language) -> Arc<PhoneForm> {
    // The sentence of the app's own error, in the language of the user.
    let form = PhoneForm::new(customer_form(language.locale())).explain(|error, locale| {
        (error.code == NAME_TAKEN).then(|| ShopTexts::of(locale).name_taken.to_owned())
    });
    Arc::new(form)
}
```

```kotlin
package com.example.shop

import androidx.compose.runtime.Composable
import io.github.atifdag.turevia.Turevia
import io.github.atifdag.turevia.TureviaButton
import io.github.atifdag.turevia.TureviaExport
import io.github.atifdag.turevia.TureviaFilterBar
import io.github.atifdag.turevia.TureviaTableView
import io.github.atifdag.turevia.rememberTureviaTable

@Composable
fun Customers(texts: ShopTexts) {
    // Pages are asked for by themselves when the screen opens and while the user searches.
    val table = rememberTureviaTable(::basketTable)
    TureviaFilterBar(table)
    TureviaTableView(
        texts.basket,
        table,
        // Asks the server for all records that pass the filters and writes them to a file.
        tools = { TureviaExport(texts.basket, table) },
    )
    // Call this after adding or deleting a record too.
    TureviaButton(Turevia.words.retry, { table.reload() })
}
```

```swift
import SwiftUI
import Turevia

struct Customers: View {
    @Environment(\.turevia) private var turevia
    // Pages are asked for by themselves when the screen opens and while the user searches.
    @State private var table = TureviaTable { basketTable(language: $0) }
    let texts: ShopTexts

    var body: some View {
        TureviaFilterBar(table)
        // Asks the server for all records that pass the filters and writes them to a file.
        TureviaTableView(
            texts.basket, table: table,
            tools: { TureviaExport(texts.basket, table: table) }
        )
        // Call this after adding or deleting a record too.
        TureviaButton(turevia.words.retry) { table.reload() }
    }
}
```

- `reload`, `retry` and `loadMore` run in the background; the screen does not freeze.
- Sending the form is as on the [Handling errors](faults.md#android-and-iphone) page. In Rust, `form.with(|form| write_form(form))` gives the text of the form.

## A working example

`src/examples/records` in the repository does everything on this page: it keeps 12,500 customers in SQLite, and lists, adds, edits and deletes them. Run the server first in the `src` folder, then the screen in the `src/examples/records/web` folder:

```bash
cargo run -p records-server -- customers.db
```

```bash
trunk serve
```

The example opens with a sign-in: the email is `ada@example.com` and the password is `mavi kedi dokuz tepe`. The link for a forgotten password is written in the window where the server runs, not sent by email.
