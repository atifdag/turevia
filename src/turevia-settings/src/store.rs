use turevia_audit::{Trail, Who};
use turevia_db::{
    Access, AnyColumn, Column, Db, Error, Result, Row, Schema, Scope, Select, Table, TenantDb,
    TenantTable,
};
use turevia_validation::{Code, Kind};

use crate::current::{One, Source};
use crate::setting::{About, Bound, Held};
use crate::{Changes, Current, Secret, Setting, Settings};

const NAME: Column<String> = Column::text("name", 100);
const VALUE: Column<Option<String>> = Column::text("value", 2000);
const LIMITS: Column<Option<String>> = Column::long_text("limits");

/// Gizli ayarın değeri.\
/// The value of a secret setting.
const SECRET: Column<Option<String>> = Column::text("secret", 2000).sealed().since(2);

const SYSTEM_COLUMNS: &[&dyn AnyColumn] = &[&NAME, &VALUE, &LIMITS, &SECRET];
const TENANT_COLUMNS: &[&dyn AnyColumn] = &[&NAME, &VALUE, &SECRET];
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

/// Gizli değeri bulunan ayarların adlarını bulur; değerler açılmaz.\
/// Finds the names of the settings that have a secret value; the values are not opened.
fn kept<S: Scope>(table: Table<S>) -> Select<S> {
    let own = table.select().filter(SECRET.is_empty().not());
    own.only(&[&NAME])
}

fn names(rows: &[Row]) -> Vec<String> {
    rows.iter().map(|row| row.get(&NAME)).collect()
}

/// Ayarların gizli olmayan değerlerini okur. Gizli değerler burada okunmaz; anahtarı verilmemiş
/// uygulamanın öteki ayarları da bu yüzden çalışır.\
/// Reads the values of the settings that are not secret. The secret ones are not read here; this is also why
/// the other settings of an app without keys work.
fn plain<S: Scope>(table: Table<S>) -> Select<S> {
    let limits = table.columns().any(|column| column.id() == LIMITS.name());
    let (own, all): (&[&dyn AnyColumn], &[&dyn AnyColumn]) =
        (&[&NAME, &VALUE], &[&NAME, &VALUE, &LIMITS]);
    table.select().only(if limits { all } else { own })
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
        let system = self.layer(db, SYSTEM).await?;
        Ok(self.join(&system, None))
    }

    /// Bir katmanın satırları ve gizli değeri bulunan ayarları.\
    /// The rows of a layer and the settings that have a secret value in it.
    async fn layer<A: Access>(&self, db: &A, table: Table<A::Scope>) -> Result<Layer> {
        let rows = db.read(&plain(table)).await?;
        let some = self.abouts().any(|about| about.shape.is_secret());
        let kept = if some {
            names(&db.read(&kept(table)).await?)
        } else {
            Vec::new()
        };
        Ok(Layer { rows, kept })
    }

    /// Bir kurumun değerleri. `db` kurumların listesini tutan ortak veritabanıdır.\
    /// The values of a tenant. `db` is the common database that keeps the list of tenants.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn tenant(&self, db: &Db, tenant: &TenantDb) -> Result<Current> {
        let system = self.layer(db, SYSTEM).await?;
        let own = self.layer(tenant, TENANT).await?;
        Ok(self.join(&system, Some(&own)))
    }

    /// Gizli ayarın sistemdeki değeri; girilmediyse `None`.\
    /// The value of a secret setting in the system; `None` if it was not entered.
    ///
    /// # Errors
    ///
    /// Veritabanı anahtarsız açıldıysa veya ulaşılamazsa.\
    /// If the database was opened without keys or cannot be reached.
    pub async fn system_secret(
        &self,
        db: &Db,
        setting: &Setting<Secret>,
    ) -> Result<Option<Secret>> {
        self.known(setting.name())?;
        revealed(db, SYSTEM, setting.name()).await
    }

    /// Gizli ayarın kurumda geçerli değeri: kurumun kendi değeri, yoksa sisteminki.\
    /// The value of a secret setting that is used in the tenant: its own value, otherwise that of the
    /// system.
    ///
    /// # Errors
    ///
    /// Veritabanı anahtarsız açıldıysa veya ulaşılamazsa.\
    /// If the database was opened without keys or cannot be reached.
    pub async fn tenant_secret(
        &self,
        db: &Db,
        tenant: &TenantDb,
        setting: &Setting<Secret>,
    ) -> Result<Option<Secret>> {
        self.known(setting.name())?;
        if self.tenant(db, tenant).await?.source(setting) == Source::Tenant {
            return revealed(tenant, TENANT, setting.name()).await;
        }
        revealed(db, SYSTEM, setting.name()).await
    }

    fn join(&self, system: &Layer, own: Option<&Layer>) -> Current {
        let one = |about: About| {
            let shared = row(&system.rows, about.name);
            let value = system.value(about);
            let bound = shared.and_then(|row| row.get(&LIMITS));
            let own = own.and_then(|own| own.value(about));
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
        let rows = work.read(&plain(SYSTEM)).await?;
        let kept = names(&work.read(&kept(SYSTEM)).await?);
        let mut names: Vec<_> = changes.values.iter().map(|(name, _)| *name).collect();
        names.extend(changes.bounds.iter().map(|(name, _)| *name));
        names.sort_unstable();
        names.dedup();
        for name in names {
            let about = self.known(name)?;
            let old = row(&rows, name);
            let given = changes.values.iter().find(|(one, _)| *one == name);
            let secret = about.shape.is_secret();
            let value = match given {
                _ if secret => None,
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
            let hidden = match given {
                Some((_, held)) => held.is_some(),
                None => kept.iter().any(|one| one == name),
            };
            let empty = value.is_none() && limits.is_none() && !(secret && hidden);
            let write = match (old, empty) {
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
            let write = match given {
                Some((_, held)) if secret && !empty => write.set(&SECRET, hide(held.as_ref())),
                _ => write,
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
        let rows = work.read(&plain(TENANT)).await?;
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
            let secret = about.shape.is_secret();
            let write = match (row(&rows, name), &value) {
                (None, None) => continue,
                (Some(_), None) => TENANT.delete(NAME.is(*name)),
                (Some(_), Some(_)) if secret => {
                    let change = TENANT.update(NAME.is(*name));
                    change.set(&SECRET, hide(held.as_ref()))
                }
                (None, Some(_)) if secret => {
                    let add = TENANT.insert().set(&NAME, *name);
                    add.set(&SECRET, hide(held.as_ref()))
                }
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

/// Bir katmandan okunanlar.\
/// What was read from a layer.
struct Layer {
    rows: Vec<Row>,
    kept: Vec<String>,
}

impl Layer {
    /// Ayarın bu katmandaki yazısı; gizli ayarda yalnız bir değer bulunduğu söylenir.\
    /// The text of the setting in this layer; for a secret one it only tells that there is a value.
    fn value(&self, about: About) -> Option<String> {
        if about.shape.is_secret() {
            let some = self.kept.iter().any(|name| name == about.name);
            return some.then(String::new);
        }
        row(&self.rows, about.name)?.get(&VALUE)
    }
}

/// Şifrelenip yazılacak değer.\
/// The value to be encrypted and written.
fn hide(held: Option<&Held>) -> Option<String> {
    match held {
        Some(Held::Secret(secret)) => Some(secret.reveal().to_owned()),
        _ => None,
    }
}

async fn revealed<A: Access>(db: &A, table: Table<A::Scope>, name: &str) -> Result<Option<Secret>> {
    let one = table.select().filter(NAME.is(name)).only(&[&NAME, &SECRET]);
    let row = db.first(&one).await?;
    Ok(row.and_then(|row| row.get(&SECRET)).map(Secret::new))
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
