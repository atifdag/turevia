//! Modüller, izinler, roller, birimler ve menü. Kimin neyi yapabileceğine sunucuda tek bir yerde karar
//! verilir.\
//! Modules, permissions, roles, units and the menu. Who can do what is decided on the server in one place.
//!
//! İzinler, modüller ve hazır roller kodda bir kez bildirilir. Hangi modülün açık olduğu, kurumun kendi
//! rolleri ve kişilerin rolleri veritabanında durur; her değişikliğin izi tutulur.\
//! The permissions, the modules and the ready roles are declared once in the code. Which module is open, the roles
//! of the tenant itself and the roles of people are in the database; every change is recorded.
//!
//! # Bölümler / Parts
//! * [`Permission`], [`Module`], [`ReadyRole`] ve [`MenuRow`]: kodda bildirilenler. Ekranda da
//!   çalışırlar.\
//!   [`Permission`], [`Module`], [`ReadyRole`] and [`MenuRow`]: what is declared in the code. They work on the
//!   screen too.
//! * [`OwnAccess`]: kişinin izinleri ve menüsü; ekran düğmeyi ve satırı bununla gizler.\
//!   [`OwnAccess`]: the permissions and the menu of the person; the screen hides a button or a row with it.
//! * [`Book`]: yönetim ekranlarının kayıtları ve formları.\
//!   [`Book`]: the records and the forms of the management screens.
//! * `Guard`, `Actor` ve `Grant`: karar, kararı istenen kişi ve kaydın kapsamı; `database` özelliğiyle
//!   açılır.\
//!   `Guard`, `Actor` and `Grant`: the decision, the person it is asked for and the extent of the records; they are
//!   opened with the feature `database`.
//! * `Guard::with_tenants`: üyelik ve rollü davet; `account` özelliğiyle açılır.\
//!   `Guard::with_tenants`: membership and invitations with roles; opened with the feature `account`.
#![cfg_attr(
    feature = "database",
    doc = r#"
# Örnek / Example
```
use turevia_access::{Actor, Guard, MANAGE, Module, Permission, ReadyRole};
use turevia_audit::Who;
use turevia_db::Id;

const READ: Permission = Permission::new("customers.read");
const CHANGE: Permission = Permission::new("customers.change");
const SALES: Module = Module::new("sales").open().permissions(&[READ, CHANGE]).roles(&[
    ReadyRole::new("sales.reader", 10, &[READ.for_all()]),
]);

# #[tokio::main(flavor = "current_thread")]
# async fn main() -> Result<(), Box<dyn std::error::Error>> {
# let db = turevia_sqlite::memory();
turevia_audit::schema().upgrade(&db).await?;
turevia_access::schema().upgrade(&db).await?;
let guard = Guard::new(&[SALES, MANAGE]);

// Kurulumda ilk rol verilir; sonrakileri yönetici ekrandan verir.
// The first role is given while installing; the administrator gives the later ones from the screen.
let (setup, ada) = (Actor::trusted(Who::job("setup")), Id::new());
guard.set_roles(&db, &setup, ada, &["sales.reader".to_owned()]).await?;

let actor = Actor::account(ada);
guard.allow(&db, &actor, &READ).await?;
assert!(guard.allow(&db, &actor, &CHANGE).await.is_err());
# Ok(())
# }
```
"#
)]

mod book;
mod define;
#[cfg(feature = "account")]
mod desk;
#[cfg(feature = "database")]
mod grant;
#[cfg(feature = "database")]
mod guard;
#[cfg(feature = "database")]
mod modules;
#[cfg(feature = "account")]
mod person;
#[cfg(feature = "database")]
mod roles;
mod screen;
#[cfg(feature = "database")]
mod table;
#[cfg(feature = "database")]
mod units;

pub use book::{
    Book, BookInvite, BookMember, BookUnit, MenuChange, MenuLine, MenuPlace, ModuleState, Offer,
    OwnAccess, Role,
};
pub use define::{
    Extent, Give, MANAGE, MenuRow, Module, ParseExtentError, Permission, ReadyRole, manage,
};
#[cfg(feature = "account")]
pub use desk::Part;
#[cfg(feature = "database")]
pub use grant::{Grant, Records, Share};
#[cfg(feature = "database")]
pub use guard::{Actor, Guard, Rights};
#[cfg(feature = "account")]
pub use person::Invitation;
#[cfg(feature = "database")]
pub use roles::Member;
pub use screen::{Screen, Told, history_text};
#[cfg(feature = "database")]
pub use table::{TENANT_UNITS, UNITS, schema, tenant_schema};
#[cfg(feature = "database")]
pub use units::Unit;
