//! Uygulamanın ayarları. Her ayarın adı, türü, varsayılanı ve sınırı kodda bir kez tanımlanır; değeri
//! kurumdan, yoksa sistemden, o da yoksa koddaki varsayılandan okunur.\
//! The settings of an app. The name, type, default and limit of each setting are defined once in the code;
//! its value is read from the tenant, otherwise from the system, otherwise from the default in the code.
//!
//! Tanımlar, değerler, form ve ayar ekranının bölümleri ekranda da çalışır. Veritabanı bölümü `database` özelliğiyle yalnız sunucuda
//! açılır.\
//! The definitions, the values, the form and the parts of the settings screen work on the screen too. The database part is turned on only on
//! the server with the `database` feature.
//!
//! # Bölümler / Parts
//! * [`Setting`] ve [`Settings`]: ayarın tanımı ve uygulamanın ayar listesi.\
//!   [`Setting`] and [`Settings`]: the definition of a setting and the list of settings of the app.
//! * [`Current`]: okunan değerler, onların formu ve ayar ekranı.\
//!   [`Current`]: the values that were read, their form and the settings screen.
//! * [`Changes`]: yapılacak değişiklikler ve sistemin kurumlara çizdiği sınırlar.\
//!   [`Changes`]: the changes to be made and the limits the system sets for the tenants.

#![cfg_attr(
    feature = "database",
    doc = r#"
# Örnek / Example
```
use turevia_audit::{Trail, Who};
use turevia_settings::{Changes, Setting, Settings, Source};

const DUE_DAYS: Setting<i64> = Setting::number("invoice.due_days", 30).range(1, 365);
const REMIND: Setting<bool> = Setting::flag("mail.remind", true);

# #[tokio::main(flavor = "current_thread")]
# async fn main() -> Result<(), Box<dyn std::error::Error>> {
# let db = turevia_sqlite::memory();
turevia_audit::schema().upgrade(&db).await?;
turevia_settings::schema().upgrade(&db).await?;

let settings = Settings::new(&[&DUE_DAYS, &REMIND]);
assert_eq!(settings.system(&db).await?.get(&DUE_DAYS), 30);

let (trail, who) = (Trail::new(), Who::user("user-1"));
let changes = Changes::new().set(&DUE_DAYS, 45);
settings.change_system(&db, &trail, &who, &changes).await?;

let now = settings.system(&db).await?;
assert_eq!((now.get(&DUE_DAYS), now.source(&DUE_DAYS)), (45, Source::System));
assert_eq!(now.source(&REMIND), Source::Default);

let wrong = Changes::new().set(&DUE_DAYS, 400);
let refused = settings.change_system(&db, &trail, &who, &wrong).await.unwrap_err();
assert_eq!(refused.column_name(), Some("invoice.due_days"));
# Ok(())
# }
```
"#
)]

mod changes;
mod current;
mod screen;
mod setting;
#[cfg(feature = "database")]
mod store;

use setting::About;

pub use changes::Changes;
pub use current::{Current, Source};
pub use screen::Told;
pub use setting::{AnySetting, Kept, Setting};
#[cfg(feature = "database")]
pub use store::{schema, tenant_schema};
pub use turevia_config::Secret;

/// Uygulamanın ayar listesi. Listede olmayan ayar okunamaz ve yazılamaz. Her modül kendi listesini verir ve
/// [`and`](Self::and) ile eklenir.\
/// The list of settings of an app. A setting that is not in the list cannot be read or written. Each module
/// gives its own list and is added with [`and`](Self::and).
///
/// ```
/// use turevia_settings::{AnySetting, Setting, Settings};
///
/// const DUE_DAYS: Setting<i64> = Setting::number("invoice.due_days", 30).range(1, 365);
/// const REMIND: Setting<bool> = Setting::flag("mail.remind", true);
/// const INVOICE: &[&dyn AnySetting] = &[&DUE_DAYS];
/// const MAIL: &[&dyn AnySetting] = &[&REMIND];
///
/// let settings = Settings::new(INVOICE).and(MAIL);
/// # let _ = settings;
/// ```
#[derive(Debug, Clone)]
pub struct Settings(Vec<About>);

impl Settings {
    /// Verilen ayarlar; formda da bu sırayla dururlar.\
    /// The given settings; they stand in this order in the form too.
    ///
    /// # Panics
    ///
    /// Aynı ad iki kez verilirse durur.\
    /// Stops if the same name is given twice.
    #[must_use]
    pub fn new(all: &[&dyn AnySetting]) -> Self {
        Self(Vec::new()).and(all)
    }

    /// Başka bir modülün ayarlarını ekler.\
    /// Adds the settings of another module.
    ///
    /// # Panics
    ///
    /// [`new`](Self::new) gibi.\
    /// Like [`new`](Self::new).
    #[must_use]
    pub fn and(mut self, all: &[&dyn AnySetting]) -> Self {
        for one in all {
            let about = one.about();
            let known = self.0.iter().any(|other| other.name == about.name);
            assert!(!known, "{} ayarı iki kez tanımlı", about.name);
            self.0.push(about);
        }
        self
    }

    fn abouts(&self) -> impl Iterator<Item = About> {
        self.0.iter().copied()
    }
}
