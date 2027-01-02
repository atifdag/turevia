# Database

A table is defined once in the code. Queries are built with this definition and give the same result on PostgreSQL, SQL Server and SQLite. You do not prepare a query as text, and a value the user typed is never put into the command; it is sent separately.

For now the packages are taken from the repository instead of crates.io, and all of them must come from the same place. Add only the package of the database you will use:

```toml
[dependencies]
turevia-db = { git = "https://github.com/atifdag/turevia" }
turevia-locale = { git = "https://github.com/atifdag/turevia" }
turevia-sqlite = { git = "https://github.com/atifdag/turevia" }
turevia-postgres = { git = "https://github.com/atifdag/turevia" }
turevia-sqlserver = { git = "https://github.com/atifdag/turevia" }
```

## Defining a table, adding and listing records

```rust
use turevia_config::{Reader, Secret, Setting};
use turevia_db::{Address, Column, Db, Fixed, Id, Options, Result, Schema, Table};
use turevia_locale::Locale;

// The first column is the number of the record; the app makes the number.
const ID: Column<Id> = Column::new("id");
// A name that is searched and sorted with the English alphabet.
const NAME: Column<String> = Column::text("name", 120).searched().sorted(Locale::ENGLISH);
const EMAIL: Column<Option<String>> = Column::text("email", 200).unique();
// The amount is kept in cents: 1250 is written for 12.50.
const BALANCE: Column<i64> = Column::decimal("balance", 2).default(Fixed::Number(0));
// It goes up by one every time the record changes.
const VERSION: Column<i64> = Column::version("version");
const CUSTOMERS: Table = Table::new("customers", &[&ID, &NAME, &EMAIL, &BALANCE, &VERSION]);

const DATABASE: Setting<Secret> = Setting::new("database.address", "The address of the database.")
    .default("sqlite:shop.db");

fn open(text: &str) -> std::result::Result<Db, Box<dyn std::error::Error>> {
    let options = Options::default();
    // Which database is used is chosen at installation; the rest stays the same.
    Ok(match text.split_once(':') {
        Some(("sqlite", file)) => turevia_sqlite::open(file, options),
        Some(("postgres", _)) => {
            let address = Address::parse(text, turevia_postgres::PORT)?;
            turevia_postgres::open(&address, options)?
        }
        _ => {
            let address = Address::parse(text, turevia_sqlserver::PORT)?;
            turevia_sqlserver::open(&address, options)?
        }
    })
}

async fn add(db: &Db, name: &str, email: &str) -> Result<Id> {
    let id = Id::new();
    // The length and whether it is required are checked before it reaches the database.
    let row = CUSTOMERS.insert().set(&ID, id).set(&NAME, name).set(&EMAIL, email.to_owned());
    db.run(&row).await?;
    Ok(id)
}

async fn list(db: &Db, searched: &str, page: u64) -> Result<(u64, Vec<String>)> {
    let found = CUSTOMERS.select().filter(CUSTOMERS.search(searched));
    let total = db.count(&found).await?;
    let rows = db.read(&found.up(&NAME).page(page, 20)).await?;
    Ok((total, rows.iter().map(|row| row.get(&NAME)).collect()))
}

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let config = Reader::new(&[&DATABASE]).environment("SHOP").read()?;
    let _real = open(config.get(&DATABASE).reveal())?;
    // This example runs with a database in memory.
    let db = turevia_sqlite::memory();
    Schema::new("shop", &[&CUSTOMERS]).upgrade(&db).await?;

    add(&db, "Ada Bright", "a@example.com").await?;
    add(&db, "Carl Stone", "b@example.com").await?;
    assert_eq!(list(&db, "ADA", 1).await?, (1, vec!["Ada Bright".to_owned()]));
    Ok(())
}
```

- `searched` lets a column be searched without telling capitals and the letters “ı” and “i” apart. `sorted` sorts it with the alphabet of the language you give. A helper column is kept next to the column for each of them; the package fills these itself.
- Empty values come last in both directions. The table on the screen sorts the same way.
- When you give `page` the order is always completed, so no record is lost between pages.
- In a very large list `count_to(&query, 10_000)` stops counting at 10,000, and you show “more than 10,000” on the screen.
- Conditions are written with `is`, `less`, `at_least`, `is_one_of`, `is_empty`, `holds` and `starts_with`, and joined with `and`, `or` and `not`.
- When the ready queries are not enough, write your own command with `Sql`. The text of the command is fixed in the code and `value` adds the values. Do not change a searched or sorted column this way, because its helper columns would stay old.

## Errors

An error of the database is sorted into the [common kinds of errors](faults.md) and turned into a `Fault`:

| What happened | Kind |
| --- | --- |
| A value that must be unique already exists | `AlreadyExists`; `column_name` tells which column is repeated |
| Other records use the record being deleted | `InUse` |
| The record, or the one it links to, does not exist | `NotFound` |
| Someone else changed the record written with `version` in the meantime | `ChangedByOther` |
| The value does not fit the column | `InvalidInput` |
| The connection was lost, the database is busy, the time ran out | `Temporary`; it can be tried again |

`update` and `delete` are for changing a single record; they give an error if there is none. For all records that fit a condition `update_all` and `delete_all` are used.

## Work done together

Either all of it is written or none of it:

```rust
use turevia_db::{Column, Db, Filter, Id, Result, Table};

const ID: Column<Id> = Column::new("id");
const BALANCE: Column<i64> = Column::decimal("balance", 2);
const ACCOUNTS: Table = Table::new("accounts", &[&ID, &BALANCE]);

async fn pay(db: &Db, from: Id, to: Id, amount: i64) -> Result<()> {
    let mut work = db.begin().await?;
    // If the balance is not enough no record is found and the work stops here.
    let enough = Filter::all([ID.is(from), BALANCE.at_least(amount)]);
    work.run(&ACCOUNTS.update(enough).add(&BALANCE, -amount)).await?;
    work.run(&ACCOUNTS.update(ID.is(to)).add(&BALANCE, amount)).await?;
    // If it stops before this line nothing is written.
    work.commit().await
}
```

If a command in between fails, the next commands do not run either and `commit` returns an error. `insert_all` adds many records together.

## Changing a table in a new version

You do not delete the definition and write it again; you add the version in which the change came. `since` is the version in which a column was added, `until` the one in which it was taken out. The version of the tables is the largest number in the definitions.

```rust
use turevia_db::{Column, Db, Id, Schema, Sql, Stop, Table};

const ID: Column<Id> = Column::new("id");
const NAME: Column<String> = Column::text("name", 120);
// It is taken out in the third version.
const PHONE: Column<Option<String>> = Column::text("phone", 20).until(3);
// It is added in the second version.
const MOBILE: Column<Option<String>> = Column::text("mobile", 20).since(2);
const CUSTOMERS: Table = Table::new("customers", &[&ID, &NAME, &PHONE, &MOBILE]);

fn schema() -> Schema {
    Schema::new("shop", &[&CUSTOMERS]).step(2, |work| {
        Box::pin(async move {
            // The old information is moved before the old column is taken out.
            let copy = Sql::new("UPDATE customers SET mobile = phone");
            work.run_sql(&copy).await.map(|_| ())
        })
    })
}

// It is called only from a command the administrator runs.
async fn update_tables(db: &Db) -> Result<(), Stop> {
    let moved = schema().upgrade(db).await?;
    println!("{} -> {}", moved.from, moved.to);
    Ok(())
}

// It is called while the app starts; the app does not start if the version is different.
async fn start(db: &Db) -> Result<(), Stop> {
    schema().check(db).await
}
```

- Each version is either written as a whole or undone. If it stops halfway run the command again; it goes on from the version it stopped at.
- A second update does not start at the same time; it stops without changing anything.
- `Stop::text` tells the person who installs what to do, in three languages.
- Give a `default` to a required column that is added later; old records get this value.
- Do not change the definition of a version you have published; add a new version. Old customers go through those versions one by one.
- Take a backup before an update.

## Which database

| Package | When |
| --- | --- |
| `turevia-sqlite` | An app that runs on one computer, a small installation and tests. It needs no separate server; the data is in a single file. |
| `turevia-postgres` | An app that several users or servers write to |
| `turevia-sqlserver` | If the organization already uses SQL Server |

- The address of a server looks like `postgres://user:password@host/database`; for SQL Server it starts with `sqlserver://`. An `@` in the password is written `%40`.
- The connection to a server on another computer is encrypted. If the organization has its own certificate add `?ca=/path/root.pem` to the end of the address. Turn encryption off with `?tls=off` only in a network you trust.
- On SQL Server turn on the `READ_COMMITTED_SNAPSHOT` setting of the database, so that readers do not wait for writers.
- The number of connections and the waiting times are changed with `Options`. A command that takes long falls into the log as a warning; the values in the command are not written.
- For another database write the types `Driver`, `Connection` and `Dialect` and pass them through the shared tests in the `suite` feature.
