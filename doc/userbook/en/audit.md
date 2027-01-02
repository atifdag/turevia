# Record of changes

The record of changes keeps who changed which record, when and from what to what. `turevia-audit` writes it in the same work as the change: if the record cannot be written the change is undone too. The app writes its usual query; the package finds the old and the new value itself.

```toml
[dependencies]
turevia-audit = { git = "https://github.com/atifdag/turevia" }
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

- Give the number of the person's record, not their name or e-mail. Since entries cannot be deleted they should not carry personal information; define columns such as an identity number with `secret`.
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

## Lists and repeated requests

- A `Listing` is built with the `trail.entries()` query; the columns in `turevia_audit::column` are given for filtering and sorting.
- An app that uses request keys ends the work with `work.seal()` and writes what it returns together with the response: `commit(slot, work.seal().await?, reply)`. So the record, its entry and the response last together.
