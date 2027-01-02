# Keeping tenants apart

If several organizations use the same app, a record of one must never be seen by another in any way. Each of these organizations is called a tenant. You define a table that belongs to tenants with `TenantTable`. It is reached only with a `TenantDb` opened in the name of a tenant; a query without a tenant does not compile. You do not write the condition for the tenant; the package adds it to every read, change and delete.

```toml
[dependencies]
turevia-db = { git = "https://github.com/atifdag/turevia" }
turevia-sqlite = { git = "https://github.com/atifdag/turevia" }
```

## An app with two tenants

```rust
use turevia_db::{Across, Column, Id, Result, Schema, TenantDb, TenantTable, Tenants};

const ID: Column<Id> = Column::new("id");
// An e-mail is unique within the tenant; two tenants can have the same e-mail.
const EMAIL: Column<String> = Column::text("email", 200).unique();
const CUSTOMERS: TenantTable = TenantTable::new("customers", &[&ID, &EMAIL]);
// It can point only to a customer of the same tenant.
const CUSTOMER: Column<Id> = Column::new("customer").links_tenant(&CUSTOMERS);
const ORDERS: TenantTable = TenantTable::new("orders", &[&ID, &CUSTOMER]);

fn schema() -> Schema {
    Schema::new("shop", &[&CUSTOMERS, &ORDERS])
}

// The condition for the tenant is not written; only the customers of this tenant come.
async fn emails(db: &TenantDb) -> Result<Vec<String>> {
    let rows = db.read(&CUSTOMERS.select().up(&EMAIL)).await?;
    Ok(rows.iter().map(|row| row.get(&EMAIL)).collect())
}

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let db = turevia_sqlite::memory();
    let tenants = Tenants::shared(&db);
    // The install command makes the list of tenants and the tables.
    for one in tenants.upgrade(&schema()).await? {
        one.done?;
    }
    tenants.add("kuzey", "Kuzey Ltd.").await?;
    tenants.add("guney", "Güney A.Ş.").await?;

    // The tenant is found from the address of the request: kuzey.example.com
    let north = tenants.open(Across::Address("kuzey")).await?;
    let south = tenants.open(Across::Address("guney")).await?;
    let id = Id::new();
    let ada = CUSTOMERS.insert().set(&ID, id).set(&EMAIL, "ada@example.com");
    north.run(&ada).await?;
    assert_eq!(emails(&north).await?, ["ada@example.com"]);
    assert!(emails(&south).await?.is_empty());

    // An order cannot be written for a customer of the other tenant, and that customer cannot be deleted.
    let order = ORDERS.insert().set(&ID, Id::new()).set(&CUSTOMER, id);
    assert!(south.run(&order).await.is_err());
    assert!(south.run(&CUSTOMERS.delete(ID.is(id))).await.is_err());
    Ok(())
}
```

- A request for a record of another tenant gets the same “record not found” answer as one for a record that does not exist. So nobody learns that the record exists either.
- Make the record number (`Id`) on the server and do not take it from the user. The number is unique in the whole installation.
- In a table whose key is a code instead of a number, the code is unique within the tenant.
- Tables everyone uses, such as a list of cities, stay a `Table` and are read with `Db`.
- Work done together starts with `TenantDb::begin`; the rest is as on the [Database](database.md) page.

## Shared tables or separate databases

You choose once while the app starts. Your queries are the same both ways.

| Way | When |
| --- | --- |
| `Tenants::shared` | Many small tenants. There is a single database; it is easy to install, back up and update. |
| `Tenants::separate` | If a tenant wants its data kept apart or is very large. Each tenant is backed up separately; updates go tenant by tenant. |

```rust
use turevia_db::{Db, Options, Result, Schema, Stop, TenantDb, Tenants};

fn tenants(common: &Db) -> Tenants {
    Tenants::separate(common, |tenant| {
        // The number of a tenant never changes; its file stays the same even if its address changes.
        let file = format!("data/{}.db", tenant.id());
        Ok(turevia_sqlite::open(file, Options::default()))
    })
}

// If one tenant cannot be updated the others go on. When the command is run again only the remaining ones are updated.
async fn update_tables(tenants: &Tenants, schema: &Schema) -> std::result::Result<(), Stop> {
    for one in tenants.upgrade(schema).await? {
        let name = one.tenant.as_ref().map_or("-", |tenant| tenant.name());
        match one.done {
            Ok(moved) => println!("{name}: {} -> {}", moved.from, moved.to),
            Err(stop) => println!("{name}: {stop}"),
        }
    }
    Ok(())
}

// An app that does not want to separate tenants uses the same packages with a single one.
async fn single(common: &Db) -> Result<TenantDb> {
    Tenants::shared(common).only("Kuzey Ltd.").await
}
```

- With separate databases the common database only keeps the list of tenants. The empty database is made by the person who installs; an SQLite file is made by itself.
- Call `upgrade` after adding a tenant with `add`; the tables of the new tenant are made.
- `versions` shows which tenant is at which version.
- A common table that a tenant's table links to must be in the same `Schema`. With separate databases each tenant has a copy of it.

## The ways that open a tenant

The records of a tenant are reached in only three ways; no way can be added to the list. Every opening is written to the log.

| Way | Where |
| --- | --- |
| `Across::Address` | From the address of a request, from the sign-in screen |
| `Across::Record` | From a record the server keeps, such as a session or a waiting job |
| `Across::Support` | While a person who gives support is looking; who it is and the reason are written to the log and, if wanted, to the [record of changes](audit.md) |

- Do not use a tenant number that came from the screen or a request with `Across::Record`; the user could change the number and open another tenant.
- Finding a tenant from the address does not mean that the person may work in it. Check separately that the person is a user of that tenant.
- A tenant closed with `set_open` cannot be reached right away and gives the same answer as one that does not exist. Its records stay; the support way still opens it.

## A command you write yourself

The package cannot add the condition to a command you write with `Sql`. You put the number of the tenant in with `tenant`; a command without it does not run.

```rust
use turevia_db::{Column, Result, Sql, TenantDb};

const CITY: Column<String> = Column::text("city", 60);
const COUNT: Column<i64> = Column::new("count");

async fn by_city(db: &TenantDb) -> Result<Vec<(String, i64)>> {
    // If you join several tables, compare the tenant_id column of each one.
    let sql = Sql::new("SELECT city, COUNT(*) AS count FROM customers WHERE tenant_id = ")
        .tenant()
        .text(" GROUP BY city ORDER BY city")
        .gives(&[&CITY, &COUNT]);
    let rows = db.read_sql(&sql).await?;
    Ok(rows.iter().map(|row| (row.get(&CITY), row.get(&COUNT))).collect())
}
```

## Lists and repeated requests

`Listing` is built with a tenant's table too; you take the answer with a `TenantDb`. Write `keys.tenant(&db)` to use the request keys in the name of the tenant. If the keys are in the database, also make the table of `turevia_server::tenant_schema()` with `tenants.upgrade` in the install command. These parts are explained on the page [Connecting the table and the form to a server](records.md).

```rust
use axum::http::HeaderMap;
use axum::response::Response;
use turevia_axum::{Fail, begin, commit};
use turevia_db::{Across, Column, Id, TenantTable, Tenants};
use turevia_server::{Keys, Reply};

const ID: Column<Id> = Column::new("id");
const ORDERS: TenantTable = TenantTable::new("orders", &[&ID]);

async fn add(
    tenants: Tenants,
    keys: Keys,
    headers: HeaderMap,
    body: String,
) -> Result<Response, Fail> {
    // A request that comes from kuzey.example.com belongs to the tenant Kuzey.
    let host = headers.get("host").and_then(|host| host.to_str().ok());
    let address = host.and_then(|host| host.split('.').next()).unwrap_or_default();
    let db = tenants.open(Across::Address(address)).await?;
    // If the same key comes in another tenant, it does not get this response.
    let slot = match begin(&keys.tenant(&db), "user-7", &headers, &body).await {
        Ok(slot) => slot,
        Err(response) => return Ok(response),
    };
    let id = Id::new();
    let mut work = db.begin().await?;
    work.run(&ORDERS.insert().set(&ID, id)).await?;
    let body = format!("{{\"id\":\"{id}\"}}");
    commit(slot, work, Reply { status: 201, body }).await
}
```
