# Record of changes

The record of changes keeps who changed which record, when and from what to what. `turevia-audit` writes it in the same work as the change: if the record cannot be written the change is undone too. The app writes its usual query; the package finds the old and the new value itself.

```toml
[dependencies]
turevia-audit = { git = "https://github.com/atifdag/turevia", features = ["database"] }
turevia-db = { git = "https://github.com/atifdag/turevia" }
turevia-sqlite = { git = "https://github.com/atifdag/turevia" }
```

## The first entry

```rust
use turevia_audit::{Entry, Trail, Who, column};
use turevia_db::{Column, Id, Schema, Table};

const ID: Column<Id> = Column::new("id");
const NAME: Column<String> = Column::text("name", 120);
const LIMIT: Column<i64> = Column::decimal("credit_limit", 2);
// For a secret column only the fact that it changed is written, not its value.
const TAX: Column<String> = Column::text("tax_number", 11).secret();
const CUSTOMERS: Table = Table::new("customers", &[&ID, &NAME, &LIMIT, &TAX]);

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db = turevia_sqlite::memory();
    // The tables of the record are made with their own version.
    Schema::new("shop", &[&CUSTOMERS]).upgrade(&db).await?;
    turevia_audit::schema().upgrade(&db).await?;

    // How the record is kept is chosen once while the app starts.
    let trail = Trail::new();
    let id = Id::new();
    let mut work = trail.begin(&db, &Who::user("user-7")).await?;
    let add = CUSTOMERS.insert().set(&ID, id).set(&NAME, "Ada");
    work.run(&add.set(&LIMIT, 1250).set(&TAX, "1234567890")).await?;
    work.run(&CUSTOMERS.update(ID.is(id)).set(&LIMIT, 5000)).await?;
    // The changes and their record last together. If this is not called both are undone.
    work.commit().await?;

    // The history of a record, the newest first.
    let own = column::RECORD.is(id.to_string());
    for row in db.read(&trail.entries().filter(own).first(20)).await? {
        let entry = Entry::from(&row);
        println!("{} {} {}", entry.number, entry.at, entry.action);
        for field in &entry.fields {
            println!("  {}: {:?} -> {:?}", field.name, field.before, field.after);
        }
    }
    Ok(())
}
```

- Give the number of the person's record, not their name or e-mail. Define a column whose value must never be seen in the record with `secret` and a personal column with `personal`; a personal value goes from the record too [when the data of the person is erased](privacy.md#giving-and-erasing-the-data-of-a-person).
- A number with decimals is written with them: `12.50`. Of a text longer than 2000 letters only the start is written, and for raw data only the fact that it changed.
- Always change a recorded table this way. A change made directly with `Db` is not recorded.
- With `work.quiet()` you make an unimportant change, such as raising a counter, or run a command you wrote yourself, within the same work and without an entry.
- Recorded work in the same tenant waits for each other; this is why the numbers leave no gaps. Keep the work short and do not call outside services in between.

## The app's own event

Downloading a report or signing in does not change a record, but it may have to be in the record of changes.

```rust
use turevia_audit::{Event, Trail, Who};
use turevia_db::{Db, Result};

async fn downloaded(db: &Db, trail: &Trail, user: &str, request: &str) -> Result<()> {
    // If the number of the request is given, the same request is found in the log too.
    let who = Who::user(user).request(request);
    let event = Event::new("report_downloaded").about("reports", "sales").with("month", "2027-01");
    trail.note(db, &who, event).await
}
```

Add an event that is to be written together with a change with `work.note`.

## What is written

| Choice | Result |
| --- | --- |
| `Trail::new()` | Values are written and the entries are tied together |
| `.without_values()` | Only who did what, in which record and when are written |
| `.without_chain()` | The entries are not tied together; one that was tampered with cannot be caught, only a missing number is found |

## Finding an entry that was tampered with

Every entry carries the digest of the one before it. If an entry is deleted or changed by hand in the database, the check tells it and where it is. Call the check from a command the administrator runs or from a scheduled job.

```rust
use turevia_audit::{Checked, Mark, Trail};
use turevia_db::{Result, TenantDb};

// The mark given by the last check goes into the next one.
async fn check(db: &TenantDb, trail: &Trail, kept: Option<Mark>) -> Result<Option<Mark>> {
    match trail.check(db, kept.as_ref()).await? {
        // Keep this mark outside the database.
        Checked::Whole(mark) => Ok(Some(mark)),
        Checked::Broken(how) => {
            eprintln!("{}: {how}", db.tenant().name());
            Ok(None)
        }
    }
}
```

The digest has no secret key. A person who can write to the database and knows this code can compute the whole record again; only a mark kept outside the database catches them. A mark is turned into text with `to_string` and read with `parse`.

## An app with tenants

- `trail.begin` also works with a `TenantDb` opened in the name of a tenant. The record of each tenant is separate and numbered from 1. Make its tables with `turevia_audit::tenant_schema()` in the `tenants.upgrade` call.
- The record of work that belongs to no tenant, such as adding one, is in the tables of `turevia_audit::schema()`.
- To write by itself which tenants a support person opened, watch the tenants:

```rust
use turevia_audit::Trail;
use turevia_db::{Across, Id, Result, TenantDb, Tenants};

async fn look(tenants: Tenants, trail: &Trail, tenant: Id, who: &str) -> Result<TenantDb> {
    // The opening is written to the record of that tenant; if it cannot be written the tenant is not opened.
    let tenants = trail.watch(tenants);
    tenants.open(Across::Support { tenant, who, reason: "#41" }).await
}
```

## Answering the list on the server

The ready list is filtered by person, action, section, record and day. The screen and the server use the same definition: `History::table`.

```rust
use turevia_api::{read_query, write_answer};
use turevia_audit::{Entry, History, LISTED, Told, Trail, name_rows};
use turevia_axum::Fail;
use turevia_db::{Db, Zone};
use turevia_server::Listing;

// The times and the day filter are in the clock of this region: three hours ahead of world time.
const ZONE: Zone = Zone::fixed(3 * 60);

async fn changes(db: &Db, trail: &Trail, body: &str) -> Result<String, Fail> {
    let listing = Listing::new(History::table(), trail.entries(), LISTED).zone(ZONE);
    let query = read_query(body, listing.table())?;
    let mut answer = listing.answer(db, &query, |row| Entry::from(row).row(ZONE)).await?;
    // Only numbers are in the record of changes. The app reads the names from its own table and writes them.
    name_rows(&mut answer.rows, |told| match told {
        Told::User("user-7") => Some("Ada".to_owned()),
        _ => None,
    });
    Ok(write_answer(&answer, listing.table()))
}
```

- `people_in` and `records_in` give the numbers in the rows, so the names are read with one query.
- For the history of a single record narrow the list on the server: `listing.only(column::SUBJECT.is("customers").and(column::RECORD.is(id)))`. A filter of the screen does not stand in for permission.
- In an app with tenants the same code works with a `TenantDb` instead of `Db`; the list shows only the changes of that tenant.
- Use `Zone::changing` for a region with summer time and `Zone::fixed` for one whose clock does not change.

## Showing the list

On the screen use the package without the `database` feature. The app gives the readable text of the short names; for what it does not know the ready text is seen, and if there is none, the short name.

```rust
use leptos::prelude::*;
use turevia::data::{Answer, Query, Remote, Row};
use turevia::validation::{Fault, Kind};
use turevia::web::{HistoryView, Records, use_locale};
use turevia_audit::{History, Told};

fn history() -> History {
    let history = History::new(|told, _| {
        let text = match told {
            Told::Subject("customers") => "Customers",
            Told::Field { name: "credit_limit", .. } => "Credit limit",
            _ => return None,
        };
        Some(text.to_owned())
    });
    // The sections that are in the filter even if they are not in the list at the moment.
    history.subjects(&["customers"])
}

// The request is sent here.
async fn ask(query: Query) -> Result<Answer, Fault> {
    let _ = query;
    Err(Fault::new(Kind::Temporary))
}

#[component]
fn Changes() -> impl IntoView {
    let locale = use_locale();
    let table = RwSignal::new(History::table());
    let records = Records::new(table, Remote::growing(), ask);
    let options = move |column: &'static str| {
        let rows = records.with(|remote| remote.rows().to_vec());
        table.with(|table| history().options(column, table, &rows, &locale.get()))
    };
    let moments = move |rows: Vec<Row>| history().moments(&rows, &locale.get());
    let heading = move |column: &'static str| History::heading(column, &locale.get());
    view! { <HistoryView records moments heading options /> }
}
```

| Platform | Part |
| --- | --- |
| Web | `HistoryView` |
| Desktop | `HistoryView::new(…).filters(heading, options)` |
| Android | `TureviaHistory(table)` |
| iPhone | `TureviaHistory(table)` |

- On the page of a record turn the filters off: give `filters` as `false` on the web and on phones, and do not call `filters` on the desktop.
- `on_open` gives the record that was pressed; `History::pressed` splits it into the section and the number.
- On a phone the table is built on the Rust side with `PhoneTable::new(History::table(), …).moments(…).from_server(…)`.
- To show the changes of settings in a readable way use [`Settings::history_text`](settings.md).

## Repeated requests

An app that uses request keys ends the work with `work.seal()` and writes what it returns together with the response: `commit(slot, work.seal().await?, reply)`. So the record, its entry and the response last together.
