//! Uygulamanın veritabanıyla konuşan katmanı. Tablo bir kez tanımlanır; sorgu yazı yazmadan kurulur ve
//! PostgreSQL, SQL Server ve SQLite'ta aynı sonucu verir.\
//! The layer with which an app talks to its database. A table is defined once; a query is built
//! without writing SQL and gives the same result on PostgreSQL, SQL Server and SQLite.
//!
//! Bu paket hiçbir veritabanına bağlanmaz; bağlantıyı `turevia-postgres`, `turevia-sqlserver` ve
//! `turevia-sqlite` açar. Hangisinin kullanılacağı uygulama açılırken de seçilebilir.\
//! This package does not connect to any database; `turevia-postgres`, `turevia-sqlserver` and
//! `turevia-sqlite` open the connection. Which one is used can also be chosen while the app starts.
//!
//! # Bölümler / Parts
//! * [`Column`], [`Table`] ve [`Index`]: tabloların tek tanımı.\
//!   [`Column`], [`Table`] and [`Index`]: the single definition of tables.
//! * [`Db`] ve [`Work`]: okuma, yazma ve birlikte yapılan iş.\
//!   [`Db`] and [`Work`]: reading, writing and work done together.
//! * [`Select`], [`Filter`], [`Write`] ve [`Sql`]: sorgular.\
//!   [`Select`], [`Filter`], [`Write`] and [`Sql`]: queries.
//! * [`Schema`]: tabloları yeni sürüme geçirmek.\
//!   [`Schema`]: moving the tables to a new version.
//! * [`TenantTable`], [`Tenants`] ve [`TenantDb`]: kurumların kayıtlarını birbirinden ayırmak.\
//!   [`TenantTable`], [`Tenants`] and [`TenantDb`]: keeping the records of tenants apart.
//! * [`Keyring`] ve [`Column::sealed`]: veritabanında şifreli duran sütunlar.\
//!   [`Keyring`] and [`Column::sealed`]: columns that are encrypted in the database.
//! * [`Driver`], [`Connection`] ve [`Dialect`]: yeni bir veritabanı paketi yazmak.\
//!   [`Driver`], [`Connection`] and [`Dialect`]: writing a new database package.
//!
//! # Örnek / Example
//! ```
//! use turevia_db::{Column, Db, Id, Result, Table};
//! use turevia_locale::Locale;
//!
//! const ID: Column<Id> = Column::new("id");
//! const NAME: Column<String> = Column::text("name", 120).searched().sorted(Locale::TURKISH);
//! const BALANCE: Column<i64> = Column::decimal("balance", 2);
//! const CUSTOMERS: Table = Table::new("customers", &[&ID, &NAME, &BALANCE]);
//!
//! async fn pay(db: &Db, from: Id, to: Id, amount: i64) -> Result<()> {
//!     // İkisi birlikte yazılır; biri olmazsa öteki de olmaz.
//!     // Both are written together; if one fails the other does not happen either.
//!     let mut work = db.begin().await?;
//!     work.run(&CUSTOMERS.update(ID.is(from)).add(&BALANCE, -amount)).await?;
//!     work.run(&CUSTOMERS.update(ID.is(to)).add(&BALANCE, amount)).await?;
//!     work.commit().await
//! }
//!
//! async fn names(db: &Db, searched: &str) -> Result<Vec<String>> {
//!     let page = CUSTOMERS.select().filter(CUSTOMERS.search(searched)).up(&NAME).page(1, 20);
//!     Ok(db.read(&page).await?.iter().map(|row| row.get(&NAME)).collect())
//! }
//! # let _ = (pay, names);
//! ```

mod access;
mod address;
mod change;
mod clock;
mod column;
mod db;
mod driver;
mod error;
mod filter;
mod id;
mod person;
mod pool;
mod reseal;
mod schema;
mod scope;
mod seal;
mod select;
mod sql;
mod stamp;
#[cfg(feature = "suite")]
pub mod suite;
mod table;
mod tenant;
mod tenants;
mod value;
mod write;
mod zone;

pub use access::{Access, Together};
pub use address::{Address, ParseAddressError};
pub use change::{Change, ChangeKind, FieldChange};
pub use clock::Clock;
pub use column::{AnyColumn, Column, Fixed};
pub use db::{Db, Work};
pub use driver::{Connection, Dialect, Driver, Wait};
pub use error::{Error, Result};
pub use filter::Filter;
pub use id::{Id, ParseIdError};
pub use pool::Options;
pub use reseal::{Resealed, TenantReseal};
pub use schema::{Moved, Schema, Stop};
pub use scope::{Common, Scope, Tenanted};
pub use seal::Keyring;
pub use select::{Row, Select};
pub use sql::Sql;
pub use stamp::Stamp;
pub use table::{AnyTable, Index, Table, TenantTable};
pub use tenant::{Tenant, TenantDb, TenantWork};
pub use tenants::{Across, Opening, TenantUpgrade, TenantVersion, Tenants};
pub use value::{Bind, Shape, Stored, Type, Value};
pub use write::Write;
pub use zone::Zone;
