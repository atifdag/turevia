use crate::column::{About, Around};
use crate::filter::{Node, Sign};
use crate::schema::Any;
use crate::table::{Plan, TENANT};
use crate::{
    AnyColumn, Bind, Db, Error, Filter, Keyring, Result, Row, Schema, Select, Tenant, Tenants,
    Type, Value,
};
use turevia_validation::Kind;

/// Anahtar değişiminde ne yapıldığı.\
/// What was done while the key was changed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct Resealed {
    /// Bakılan kayıtların sayısı.\
    /// The number of records that were looked at.
    pub seen: u64,
    /// Yeni anahtarla yeniden yazılan kayıtların sayısı. Sıfırsa eski anahtar artık gerekmez.\
    /// The number of records that were written again with the new key. If it is zero the old key is no longer
    /// needed.
    pub changed: u64,
}

/// Bir veritabanındaki anahtar değişiminin sonucu.\
/// The result of changing the key in one database.
#[derive(Debug)]
#[non_exhaustive]
pub struct TenantReseal {
    /// Veritabanı bir kuruma ayrıysa o kurum; ortak veritabanında `None`.\
    /// The tenant if the database belongs to one; `None` for the shared database.
    pub tenant: Option<Tenant>,
    /// Ne yapıldığı.\
    /// What was done.
    pub done: Result<Resealed>,
}

/// Bir turda okunan kayıt sayısı.\
/// How many records are read in one round.
const PART: u64 = 200;
/// Aynı kayıtların kaç kez yeniden deneneceği.\
/// How many times the same records are tried again.
const TRIES: u32 = 20;

impl Schema {
    /// Eski anahtarla şifrelenmiş değerleri geçerli anahtarla yeniden şifreler. Uygulama çalışırken
    /// yapılabilir. Yarıda kesilirse yeniden çağrılır; yeni anahtara geçmiş kayıtlar atlanır.\
    /// Encrypts the values that were encrypted with an old key again with the current one. It can be done
    /// while the app is running. If it is cut off in the middle it is called again; the records that have
    /// moved to the new key are skipped.
    ///
    /// Önce bütün sunuculara yeni anahtar verilir; yoksa yeni değeri okuyamayan sunucu kalır. Eski anahtar
    /// ancak iş bir kez daha çalışıp hiçbir kaydı değiştirmeyince silinir.\
    /// First give the new key to all servers; otherwise a server is left that cannot read the new values.
    /// Delete the old key only after the work has run once more and changed no record.
    ///
    /// ```no_run
    /// # async fn example(db: turevia_db::Db, schema: turevia_db::Schema) -> turevia_db::Result<()> {
    /// use turevia_db::Keyring;
    ///
    /// let db = db.with_keys(Keyring::change_file("/var/lib/shop/keys")?);
    /// let done = schema.reseal(&db).await?;
    /// println!("{} / {}", done.changed, done.seen);
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// Anahtar verilmediyse, bir değerin anahtarı listede yoksa veya veritabanına ulaşılamazsa.\
    /// If no keys were given, the key of a value is not in the list or the database cannot be reached.
    pub async fn reseal(&self, db: &Db) -> Result<Resealed> {
        let mut all = Resealed::default();
        for table in self.tables.iter().filter(|table| table.until.is_none()) {
            let sealed: Vec<About> = table.now().filter(|column| column.sealed).collect();
            if sealed.is_empty() {
                continue;
            }
            let around = Around {
                keys: db.keys(),
                table: table.name,
                owner: None,
            };
            let done = reseal(db, table, &sealed, around.keys()?).await?;
            all.seen += done.seen;
            all.changed += done.changed;
            let name = table.name;
            tracing::info!(table = name, done.seen, done.changed, "the key was changed");
        }
        Ok(all)
    }
}

impl Tenants {
    /// Anahtarı bütün kurumların veritabanlarında değiştirir; ortak veritabanında iş bir kez yapılır. Bir
    /// veritabanındaki hata ötekileri durdurmaz. Ayrıntısı [`Schema::reseal`] belgesindedir.\
    /// Changes the key in the databases of all tenants; in a shared database the work is done once. An error
    /// in one database does not stop the others. The details are in the documentation of
    /// [`Schema::reseal`].
    ///
    /// # Errors
    ///
    /// Kurum listesi okunamazsa.\
    /// If the list of tenants cannot be read.
    pub async fn reseal(&self, schema: &Schema) -> Result<Vec<TenantReseal>> {
        let mut all = Vec::new();
        for (tenant, db) in self.places().await? {
            let done = match db {
                Ok(db) => schema.reseal(&db).await,
                Err(error) => Err(error),
            };
            all.push(TenantReseal { tenant, done });
        }
        Ok(all)
    }
}

/// Sütunu açmadan, olduğu gibi okumak için.\
/// For reading a column as it is, without opening it.
const fn raw(column: About) -> Any {
    Any(About {
        kind: column.stored(),
        sealed: false,
        sorted: None,
        searched: None,
        matched: None,
        ..column
    })
}

async fn reseal(db: &Db, table: &Plan, sealed: &[About], keys: &Keyring) -> Result<Resealed> {
    let own: Vec<Any> = table.full_keys().into_iter().map(raw).collect();
    let mut columns: Vec<Any> = table.full_keys().into_iter().map(raw).collect();
    if table.owned && !own.iter().any(|key| key.0.name == TENANT.name()) {
        columns.push(raw(TENANT.about()));
    }
    columns.extend(sealed.iter().copied().map(raw));
    let columns: Vec<&dyn AnyColumn> = columns.iter().map(|one| one as &dyn AnyColumn).collect();
    let mut done = Resealed::default();
    let mut last: Option<Row> = None;
    let mut tries = 0;
    loop {
        let after = last.as_ref().map(|row| after(&own, row));
        let mut page = Select::new(*table)
            .filter(after.unwrap_or_else(|| Filter::all([])))
            .only(&columns)
            .first(PART);
        for key in &own {
            page = page.sort(key, false);
        }
        let rows = db.read(&page).await?;
        let mut missed = false;
        let mut work = db.begin().await?;
        let mut changed = 0;
        for row in &rows {
            let Some(sets) = fresh(table, sealed, row, keys)? else {
                continue;
            };
            let count = work
                .change(|script| {
                    script.push("UPDATE ");
                    script.name(table.name);
                    script.push(" SET ");
                    script.list(&sets, |script, (_, all)| {
                        script.list(all, |script, (name, bind)| {
                            script.name(name);
                            script.push(" = ");
                            script.bind(bind.clone());
                        });
                    });
                    script.push(" WHERE ");
                    // Kaydı bu arada uygulama değiştirdiyse yazılmaz; sonraki turda yeniden okunur.
                    // If the app changed the record in the meantime it is not written; it is read again in
                    // the next round.
                    let keys = own.iter().map(|key| key.0);
                    let old = sets.iter().map(|(column, _)| raw(*column).0);
                    for (at, column) in keys.chain(old).enumerate() {
                        script.push(if at == 0 { "" } else { " AND " });
                        script.name(column.name);
                        script.push(" = ");
                        script.bind(Bind {
                            value: row.value(column.name).cloned().unwrap_or(Value::Empty),
                            kind: column.kind,
                        });
                    }
                    Ok(())
                })
                .await?;
            changed += count;
            missed |= count == 0;
        }
        work.commit().await?;
        done.changed += changed;
        if missed {
            tries += 1;
            if tries == TRIES {
                let text = format!("the records of {} keep changing", table.name);
                return Err(Error::new(Kind::ChangedByOther, text));
            }
            continue;
        }
        tries = 0;
        done.seen += rows.len() as u64;
        if (rows.len() as u64) < PART {
            return Ok(done);
        }
        last = rows.into_iter().next_back();
    }
}

type Sets = Vec<(About, Vec<(String, Bind)>)>;

/// Kaydın eski anahtarla duran sütunlarının yeni değerleri; hepsi yeniyse `None`.\
/// The new values of the columns of the record that stand with an old key; `None` if all are new.
fn fresh(table: &Plan, sealed: &[About], row: &Row, keys: &Keyring) -> Result<Option<Sets>> {
    let owner = match row.value(TENANT.name()) {
        Some(Value::Id(owner)) => Some(*owner),
        _ => None,
    };
    let around = Around {
        keys: Some(keys),
        table: table.name,
        owner,
    };
    let record = table.keys().into_iter();
    let record: Vec<Value> = record.filter_map(|key| row.value(key).cloned()).collect();
    let mut all = Vec::new();
    for column in sealed {
        let Some(Value::Bytes(old)) = row.value(column.name) else {
            continue;
        };
        if keys.is_current(old) {
            continue;
        }
        let value = keys.open(&around.place(column, &record), old)?;
        let beside = column.beside(&value, &around)?;
        let (kind, name) = (column.kind, column.name.to_owned());
        let own = column.ready(Bind { value, kind }, &around, &record)?;
        all.push((
            *column,
            std::iter::once((name, own)).chain(beside).collect(),
        ));
    }
    Ok((!all.is_empty()).then_some(all))
}

/// Anahtarı, verilen satırın anahtarından sonra gelen kayıtlar. Kayıt atlayarak okumak, arada eklenen ve
/// silinen kayıtlar yüzünden bazılarını kaçırırdı.\
/// The records whose key comes after the key of the given row. Reading by skipping records would miss some
/// because of the ones added and deleted in between.
fn after(keys: &[Any], row: &Row) -> Filter {
    let value = |key: &Any| row.value(key.0.name).cloned().unwrap_or(Value::Empty);
    let compare = |key: &Any, sign| {
        let (value, kind): (_, Type) = (value(key), key.0.kind);
        Filter(Node::Compare(
            key.0.name.to_owned(),
            sign,
            Bind { value, kind },
        ))
    };
    Filter::any((0..keys.len()).map(|at| {
        let same = keys[..at].iter().map(|key| compare(key, Sign::Is));
        Filter::all(same.chain([compare(&keys[at], Sign::More)]))
    }))
}
