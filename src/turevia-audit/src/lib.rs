//! Değişiklik izi: kim, neyi, ne zaman ve neyden neye değiştirdi. İz, anlattığı değişiklikle aynı işte
//! yazılır; biri yazılamazsa öteki de yazılmaz.\
//! A record of changes: who changed what, when and from what to what. It is written in the same work as
//! the change it tells about; if one cannot be written the other is not either.
//!
//! # Bölümler / Parts
//! * [`Trail`]: izin nasıl tutulacağı ve denetlenmesi.\
//!   [`Trail`]: how the record is kept, and checking it.
//! * [`Who`] ve [`Event`]: işi yapan ve uygulamanın kendi olayları.\
//!   [`Who`] and [`Event`]: who does the work, and the app's own events.
//! * [`AuditedWork`]: izi kendiliğinden tutulan iş.\
//!   [`AuditedWork`]: work whose changes are recorded by themselves.
//! * [`Entry`] ve [`mod@column`]: izi okumak ve listelemek.\
//!   [`Entry`] and [`mod@column`]: reading and listing the record.
//! * [`schema`] ve [`tenant_schema`]: tablolar.\
//!   [`schema`] and [`tenant_schema`]: the tables.
//!
//! # Örnek / Example
//! ```
//! use turevia_audit::{Checked, Entry, Trail, Who, schema};
//! use turevia_db::{Column, Id, Schema, Table};
//!
//! const ID: Column<Id> = Column::new("id");
//! const NAME: Column<String> = Column::text("name", 120);
//! const CUSTOMERS: Table = Table::new("customers", &[&ID, &NAME]);
//!
//! # #[tokio::main(flavor = "current_thread")]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let db = turevia_sqlite::memory();
//! Schema::new("shop", &[&CUSTOMERS]).upgrade(&db).await?;
//! schema().upgrade(&db).await?;
//!
//! let trail = Trail::new();
//! let id = Id::new();
//! let mut work = trail.begin(&db, &Who::user("user-7")).await?;
//! work.run(&CUSTOMERS.insert().set(&ID, id).set(&NAME, "Ada")).await?;
//! work.run(&CUSTOMERS.update(ID.is(id)).set(&NAME, "Ada Brook")).await?;
//! work.commit().await?;
//!
//! // Neyden neye değiştiği kendiliğinden yazıldı.
//! // From what to what it changed was written by itself.
//! let last = db.one(&trail.entries()).await?;
//! let last = Entry::from(&last);
//! assert_eq!(last.number, 2);
//! assert_eq!(last.fields[0].before.as_deref(), Some("Ada"));
//! assert_eq!(last.fields[0].after.as_deref(), Some("Ada Brook"));
//! assert!(matches!(trail.check(&db, None).await?, Checked::Whole(_)));
//! # Ok(())
//! # }
//! ```

mod check;
mod entry;
mod table;
mod trail;
mod who;
mod work;

pub use check::{Broken, Checked, Mark, ParseMarkError};
pub use entry::{Entry, Field};
pub use table::{column, schema, tenant_schema};
pub use trail::Trail;
pub use who::{Event, Who, WhoKind};
pub use work::AuditedWork;
