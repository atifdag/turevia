use turevia_audit::{Trail, Who};
use turevia_db::{AnyColumn, Column, Db, Error, Result, Row, Schema, Table, TenantDb, TenantTable};
use turevia_validation::{Code, Kind};

use crate::current::One;
use crate::setting::{About, Bound, Held};
use crate::{Changes, Current, Settings};

const NAME: Column<String> = Column::text("name", 100);
const VALUE: Column<Option<String>> = Column::text("value", 2000);
const LIMITS: Column<Option<String>> = Column::long_text("limits");

const SYSTEM_COLUMNS: &[&dyn AnyColumn] = &[&NAME, &VALUE, &LIMITS];
const TENANT_COLUMNS: &[&dyn AnyColumn] = &[&NAME, &VALUE];
const SYSTEM: Table = Table::new("turevia_settings", SYSTEM_COLUMNS);
const TENANT: TenantTable = TenantTable::new("turevia_tenant_settings", TENANT_COLUMNS);

/// Sistemin ayarlarının tablosu. Her değişikliğin izi tutulduğu için
/// [`turevia_audit::schema`] tabloları da kurulur.\
/// The table of the settings of the system. Since every change is recorded, the tables of
/// [`turevia_audit::schema`] are made too.
#[must_use]
pub fn schema() -> Schema {
    Schema::new("turevia_settings", &[&SYSTEM])
}

/// Kurumların ayarlarının tablosu; [`turevia_audit::tenant_schema`] ile birlikte
/// [`Tenants::upgrade`](turevia_db::Tenants::upgrade) çağrısında kurulur.\
/// The table of the settings of the tenants; it is made together with [`turevia_audit::tenant_schema`] in
/// the [`Tenants::upgrade`](turevia_db::Tenants::upgrade) call.
#[must_use]
pub fn tenant_schema() -> Schema {
    Schema::new("turevia_tenant_settings", &[&TENANT])
}

fn row<'a>(rows: &'a [Row], name: &str) -> Option<&'a Row> {
    rows.iter().find(|row| row.get(&NAME) == name)
}

impl Settings {
    /// Sistemin değerleri. Kurum ayrımı olmayan uygulama yalnız bunu kullanır.\
    /// The values of the system. An app that does not separate tenants uses only this.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn system(&self, db: &Db) -> Result<Current> {
        let system = db.read(&SYSTEM.select()).await?;
        Ok(self.join(&system, None))
    }

    /// Bir kurumun değerleri. `db` kurumların listesini tutan ortak veritabanıdır.\
    /// The values of a tenant. `db` is the common database that keeps the list of tenants.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn tenant(&self, db: &Db, tenant: &TenantDb) -> Result<Current> {
        let system = db.read(&SYSTEM.select()).await?;
        let own = tenant.read(&TENANT.select()).await?;
        Ok(self.join(&system, Some(&own)))
    }

    fn join(&self, system: &[Row], own: Option<&[Row]>) -> Current {
        let one = |about: About| {
            let shared = row(system, about.name);
            let value = shared.and_then(|row| row.get(&VALUE));
            let bound = shared.and_then(|row| row.get(&LIMITS));
            let own = own.and_then(|own| row(own, about.name)?.get(&VALUE));
            let bound = bound.as_deref().map(Bound::read);
            One::find(about, value.as_deref(), bound, own.as_deref())
        };
        Current {
            all: self.abouts().map(one).collect(),
            tenant: own.is_some(),
        }
    }

    /// Sistemin değerlerini ve kurumlara çizdiği sınırları değiştirir; her değişiklik ize yazılır.\
    /// Changes the values of the system and the limits it sets for the tenants; every change is recorded.
    ///
    /// # Errors
    ///
    /// Ayar tanımlı değilse, değer koddaki sınıra uymuyorsa veya sistemin kendi değeri çizilen sınırın
    /// dışında kalıyorsa; ayarın adı hatadadır. Veritabanına ulaşılamazsa da.\
    /// If the setting is not defined, the value does not fit the limit in the code or the value of the
    /// system itself falls outside the limit being set; the name of the setting is in the error. Also if the
    /// database cannot be reached.
    pub async fn change_system(
        &self,
        db: &Db,
        trail: &Trail,
        who: &Who,
        changes: &Changes,
    ) -> Result<()> {
        let mut work = trail.begin(db, who).await?;
        let rows = work.read(&SYSTEM.select()).await?;
        let mut names: Vec<_> = changes.values.iter().map(|(name, _)| *name).collect();
        names.extend(changes.bounds.iter().map(|(name, _)| *name));
        names.sort_unstable();
        names.dedup();
        for name in names {
            let about = self.known(name)?;
            let old = row(&rows, name);
            let given = changes.values.iter().find(|(one, _)| *one == name);
            let value = match given {
                Some((_, Some(held))) => Some(about.shape.write(held)),
                Some((_, None)) => None,
                None => old.and_then(|row| row.get(&VALUE)),
            };
            let bound = match changes.bounds.iter().find(|(one, _)| *one == name) {
                Some((_, bound)) => bound.clone(),
                None => old
                    .and_then(|row| row.get(&LIMITS))
                    .as_deref()
                    .map(Bound::read),
            };
            if let Some((_, Some(held))) = given {
                checked(about, held, None)?;
            }
            // Kurumların uyacağı sınıra sistemin değeri de uyar; yoksa kendi değeri olmayan kurum sınırın
            // dışında kalırdı.
            // The value of the system fits the limit the tenants follow too; otherwise a tenant without a
            // value of its own would be outside the limit.
            let used = One::find(about, value.as_deref(), None, None).held();
            checked(about, &used, bound.as_ref())?;
            let limits = bound.as_ref().map(Bound::text);
            let write = match (old, value.is_none() && limits.is_none()) {
                (None, true) => continue,
                (Some(_), true) => SYSTEM.delete(NAME.is(name)),
                (Some(_), false) => SYSTEM
                    .update(NAME.is(name))
                    .set(&VALUE, value)
                    .set(&LIMITS, limits),
                (None, false) => SYSTEM
                    .insert()
                    .set(&NAME, name)
                    .set(&VALUE, value)
                    .set(&LIMITS, limits),
            };
            work.run(&write).await?;
        }
        work.commit().await
    }

    /// Kurumun değerlerini değiştirir; her değişiklik o kurumun izine yazılır.\
    /// Changes the values of a tenant; every change is written to the record of that tenant.
    ///
    /// # Errors
    ///
    /// Ayar tanımlı değilse, kuruma kapalıysa veya değer sınırın dışındaysa; ayarın adı hatadadır.
    /// Veritabanına ulaşılamazsa da.\
    /// If the setting is not defined, is closed to the tenant or the value is outside the limit; the name
    /// of the setting is in the error. Also if the database cannot be reached.
    pub async fn change_tenant(
        &self,
        db: &Db,
        tenant: &TenantDb,
        trail: &Trail,
        who: &Who,
        changes: &Changes,
    ) -> Result<()> {
        if let Some((name, _)) = changes.bounds.first() {
            return Err(closed(name));
        }
        let system = self.system(db).await?;
        let mut work = trail.begin(tenant, who).await?;
        let rows = work.read(&TENANT.select()).await?;
        for (name, held) in &changes.values {
            let about = self.known(name)?;
            let bound = system.all.iter().find(|one| one.about.name == *name);
            let bound = bound.and_then(|one| one.bound.as_ref());
            if about.system || bound == Some(&Bound::Fixed) {
                return Err(closed(name));
            }
            if let Some(held) = held {
                checked(about, held, bound)?;
            }
            let value = held.as_ref().map(|held| about.shape.write(held));
            let write = match (row(&rows, name), &value) {
                (None, None) => continue,
                (Some(_), None) => TENANT.delete(NAME.is(*name)),
                (Some(_), Some(_)) => TENANT.update(NAME.is(*name)).set(&VALUE, value),
                (None, Some(_)) => TENANT.insert().set(&NAME, *name).set(&VALUE, value),
            };
            work.run(&write).await?;
        }
        work.commit().await
    }

    fn known(&self, name: &str) -> Result<About> {
        let found = self.abouts().find(|about| about.name == name);
        found.ok_or_else(|| {
            let text = format!("the setting {name} is not in the list");
            Error::new(Kind::Unexpected, text)
        })
    }
}

fn checked(about: About, held: &Held, bound: Option<&Bound>) -> Result<()> {
    let done = about.shape.check(held, bound);
    done.map_err(|error| Error::refused(about.name, error))
}

/// Kurumun değiştiremeyeceği ayar.\
/// A setting the tenant cannot change.
fn closed(name: &str) -> Error {
    Error::refused(name, turevia_validation::Error::new(Code::NotAccepted))
}
