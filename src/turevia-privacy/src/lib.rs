//! Kişisel veri. Tablolarda kişisel diye işaretlenen sütunlar üzerinden bir kişinin bütün verisini dışa
//! verir ve siler; kişinin hangi metne ne zaman rıza verdiğini kaydeder.\
//! Personal data. It exports and erases all the data of a person over the columns marked as personal in the
//! tables, and records which text the person consented to and when.
//!
//! Silme, değişiklik izini bozmaz: kimin neyi ne zaman değiştirdiği durur, kişisel değerler gider ve kişinin
//! yerinde yalnız numarası kalır.\
//! Erasing does not break the record of changes: who changed what and when stays, the personal values go and
//! only the number of the person is left in their place.
//!
//! # Bölümler / Parts
//! * [`People`]: kişi verisi taşıyan tablolar; dışa verme ve silme.\
//!   [`People`]: the tables that hold data of persons; exporting and erasing.
//! * [`Consents`] ve [`Consent`]: açık rıza.\
//!   [`Consents`] and [`Consent`]: consent.
//!
//! # Örnek / Example
//! ```
//! use turevia_audit::{Trail, Who};
//! use turevia_db::{Column, Id, Schema, Table};
//! use turevia_privacy::People;
//!
//! const ID: Column<Id> = Column::new("id").person();
//! const NAME: Column<String> = Column::text("name", 120).personal();
//! const PHONE: Column<Option<String>> = Column::text("phone", 20).personal();
//! const CITY: Column<String> = Column::text("city", 60);
//! const CUSTOMERS: Table = Table::new("customers", &[&ID, &NAME, &PHONE, &CITY]);
//!
//! # #[tokio::main(flavor = "current_thread")]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let db = turevia_sqlite::memory();
//! let shop = Schema::new("shop", &[&CUSTOMERS]);
//! turevia_audit::schema().upgrade(&db).await?;
//! shop.upgrade(&db).await?;
//!
//! let ada = Id::new();
//! let add = CUSTOMERS.insert().set(&ID, ada).set(&NAME, "Ada").set(&CITY, "Ankara");
//! db.run(&add).await?;
//!
//! let people = People::of(&shop);
//! assert!(people.export(&db, ada).await?.json().contains("Ada"));
//!
//! people.erase(&db, &Trail::new(), &Who::user("user-1"), ada).await?;
//! let row = db.one(&CUSTOMERS.select()).await?;
//! assert_eq!((row.get(&NAME), row.get(&CITY)), (String::new(), "Ankara".to_owned()));
//! # Ok(())
//! # }
//! ```

mod consent;
mod people;

pub use consent::{Answer, Consent, Consents, schema, tenant_schema};
pub use people::{Erased, Export, ExportRecord, ExportTable, People};
