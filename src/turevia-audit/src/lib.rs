//! Değişiklik izi: kim, neyi, ne zaman ve neyden neye değiştirdi. İz, anlattığı değişiklikle aynı işte
//! yazılır; biri yazılamazsa öteki de yazılmaz.\
//! A record of changes: who changed what, when and from what to what. It is written in the same work as
//! the change it tells about; if one cannot be written the other is not either.
//!
//! Ekrandaki liste veritabanı olmadan çalışır. İzi yazan ve okuyan bölüm `database` özelliğiyle yalnız
//! sunucuda açılır.\
//! The list on the screen works without a database. The part that writes and reads the record is turned on
//! only on the server with the `database` feature.
//!
//! # Bölümler / Parts
//! - [`History`] ve [`Told`]: izin ekrandaki listesi ve yazıları.\
//!   [`History`] and [`Told`]: the list of the record on the screen and its texts.

#![cfg_attr(
    feature = "database",
    doc = r##"- [`Trail`]: izin nasıl tutulacağı ve denetlenmesi.\
  [`Trail`]: how the record is kept, and checking it.
- [`Who`] ve [`Event`]: işi yapan ve uygulamanın kendi olayları.\
  [`Who`] and [`Event`]: who does the work, and the app's own events.
- [`AuditedWork`]: izi kendiliğinden tutulan iş.\
  [`AuditedWork`]: work whose changes are recorded by themselves.
- [`Entry`], [`LISTED`] ve [`mod@column`]: izi okumak ve listelemek.\
  [`Entry`], [`LISTED`] and [`mod@column`]: reading and listing the record.
- [`schema`] ve [`tenant_schema`]: tablolar.\
  [`schema`] and [`tenant_schema`]: the tables.

# Örnek / Example
```
use turevia_audit::{Checked, Entry, Trail, Who, schema};
use turevia_db::{Column, Id, Schema, Table};

const ID: Column<Id> = Column::new("id");
const NAME: Column<String> = Column::text("name", 120);
const CUSTOMERS: Table = Table::new("customers", &[&ID, &NAME]);

# #[tokio::main(flavor = "current_thread")]
# async fn main() -> Result<(), Box<dyn std::error::Error>> {
# let db = turevia_sqlite::memory();
Schema::new("shop", &[&CUSTOMERS]).upgrade(&db).await?;
schema().upgrade(&db).await?;

let trail = Trail::new();
let id = Id::new();
let mut work = trail.begin(&db, &Who::user("user-7")).await?;
work.run(&CUSTOMERS.insert().set(&ID, id).set(&NAME, "Ada")).await?;
work.run(&CUSTOMERS.update(ID.is(id)).set(&NAME, "Ada Brook")).await?;
work.commit().await?;

// Neyden neye değiştiği kendiliğinden yazıldı.
// From what to what it changed was written by itself.
let last = db.one(&trail.entries()).await?;
let last = Entry::from(&last);
assert_eq!(last.number, 2);
assert_eq!(last.fields[0].before.as_deref(), Some("Ada"));
assert_eq!(last.fields[0].after.as_deref(), Some("Ada Brook"));
assert!(matches!(trail.check(&db, None).await?, Checked::Whole(_)));
# Ok(())
# }
```
"##
)]

#[cfg(feature = "database")]
mod check;
#[cfg(feature = "database")]
mod entry;
mod field;
mod history;
mod kind;
#[cfg(feature = "database")]
mod table;
#[cfg(feature = "database")]
mod trail;
#[cfg(feature = "database")]
mod who;
#[cfg(feature = "database")]
mod work;

#[cfg(feature = "database")]
pub use check::{Broken, Checked, Mark, ParseMarkError};
#[cfg(feature = "database")]
pub use entry::Entry;
pub use field::Field;
pub use history::{History, Told, name_rows, people_in, records_in};
pub use kind::WhoKind;
#[cfg(feature = "database")]
pub use table::{LISTED, column, schema, tenant_schema};
#[cfg(feature = "database")]
pub use trail::Trail;
#[cfg(feature = "database")]
pub use who::{Event, Who};
#[cfg(feature = "database")]
pub use work::AuditedWork;
