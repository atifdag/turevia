use std::fmt;
use std::sync::Arc;

use turevia_validation::Kind;

use crate::pool::{Command, Lease, Options, Pool, Reply};
use crate::sql::Script;
use crate::write::Action;
use crate::{Driver, Error, Keyring, Result, Row, Select, Sql, Type, Value, Write};

/// Veritabanı. Kopyası aynı bağlantıları kullanır; uygulamada bir tane açılır ve dağıtılır.\
/// The database. A copy of it uses the same connections; one is opened in an app and handed around.
#[derive(Clone)]
pub struct Db {
    pool: Arc<Pool>,
    keys: Option<Keyring>,
}

impl fmt::Debug for Db {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Db")
    }
}

/// Birlikte yapılan işler: ya hepsi yazılır ya hiçbiri. [`Db::begin`] ile başlar,
/// [`commit`](Self::commit) ile yazılır; yazılmadan bırakılırsa geri alınır.\
/// Work done together: all of it is written or none of it. It starts with [`Db::begin`] and is
/// written with [`commit`](Self::commit); if it is let go without that, it is undone.
pub struct Work {
    lease: Option<Lease>,
    keys: Option<Keyring>,
    failed: Option<Kind>,
}

impl fmt::Debug for Work {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Work")
    }
}

/// `Db` ve `Work` aynı işleri yapar; yalnız bağlantıyı nereden aldıkları ayrıdır.\
/// `Db` and `Work` do the same work; they differ only in where they take the connection from.
macro_rules! calls {
    ($own:ident, $($self:tt)+) => {
        /// Sorgunun kayıtları.\
        /// The records of a query.
        ///
        /// # Errors
        ///
        /// Veritabanına ulaşılamazsa veya sorgu yapılamazsa.\
        /// If the database cannot be reached or the query cannot be done.
        pub async fn read($($self)+, select: &Select) -> Result<Vec<Row>> {
            let columns = select.columns();
            let names = columns.iter().map(|column| column.name).collect();
            let kinds: Vec<Type> = columns.iter().map(|column| column.stored()).collect();
            let rows = $own.rows(names, &kinds, |script| {
                select.write(script);
                Ok(())
            });
            let mut rows = rows.await?;
            select.open(&mut rows, $own.keys.as_ref())?;
            Ok(rows)
        }

        /// Sorgunun ilk kaydı; yoksa `None`.\
        /// The first record of a query; `None` if there is none.
        ///
        /// # Errors
        ///
        /// Veritabanına ulaşılamazsa veya sorgu yapılamazsa.\
        /// If the database cannot be reached or the query cannot be done.
        pub async fn first($($self)+, select: &Select) -> Result<Option<Row>> {
            let first = select.clone().first(1);
            Ok($own.read(&first).await?.into_iter().next())
        }

        /// Sorgunun ilk kaydı; yoksa “bulunamadı” hatası.\
        /// The first record of a query; a “not found” error if there is none.
        ///
        /// # Errors
        ///
        /// Kayıt yoksa veya veritabanına ulaşılamazsa.\
        /// If there is no record or the database cannot be reached.
        pub async fn one($($self)+, select: &Select) -> Result<Row> {
            let found = $own.first(select).await?;
            found.ok_or_else(|| missing(select.table.name))
        }

        /// Koşula uyan kayıtların sayısı; sayfa ve sıra dikkate alınmaz.\
        /// The number of records that fit the condition; the page and the order are not looked at.
        ///
        /// # Errors
        ///
        /// Veritabanına ulaşılamazsa veya sorgu yapılamazsa.\
        /// If the database cannot be reached or the query cannot be done.
        pub async fn count($($self)+, select: &Select) -> Result<u64> {
            $own.number(|script| select.count(script, None)).await
        }

        /// Koşula uyan kayıtların sayısı, en çok `most`. Çok büyük listede bütün kayıtları saymaktan
        /// kurtarır; `most` dönerse “şu kadardan çok” denir.\
        /// The number of records that fit the condition, at most `most`. It saves counting all records
        /// of a very large list; if it returns `most`, “more than that” is said.
        ///
        /// # Errors
        ///
        /// Veritabanına ulaşılamazsa veya sorgu yapılamazsa.\
        /// If the database cannot be reached or the query cannot be done.
        pub async fn count_to($($self)+, select: &Select, most: u64) -> Result<u64> {
            $own.number(|script| select.count(script, Some(most))).await
        }

        /// Kendi yazdığınız komutun satırları; sütunları [`Sql::gives`] söyler.\
        /// The rows of a command you wrote yourself; its columns are told by [`Sql::gives`].
        ///
        /// # Errors
        ///
        /// Veritabanına ulaşılamazsa veya komut yapılamazsa.\
        /// If the database cannot be reached or the command cannot be done.
        pub async fn read_sql($($self)+, sql: &Sql) -> Result<Vec<Row>> {
            let names = sql.gives.iter().map(|column| column.name).collect();
            let kinds: Vec<Type> = sql.gives.iter().map(|column| column.kind).collect();
            $own.rows(names, &kinds, |script| sql.write(script)).await
        }

        /// Kendi yazdığınız komutu çalıştırır, etkilenen kayıt sayısını verir.\
        /// Runs a command you wrote yourself and gives the number of records it affected.
        ///
        /// # Errors
        ///
        /// Veritabanına ulaşılamazsa veya komut yapılamazsa.\
        /// If the database cannot be reached or the command cannot be done.
        pub async fn run_sql($($self)+, sql: &Sql) -> Result<u64> {
            $own.change(|script| sql.write(script)).await
        }

        /// Kaydı ekler, değiştirir veya siler; etkilenen kayıt sayısını verir.\
        /// Adds, changes or deletes a record and gives the number of records it affected.
        ///
        /// # Errors
        ///
        /// Kayıt zaten varsa, bulunamazsa, başkası değiştirdiyse, başka kayıtlar kullanıyorsa, değer
        /// sütuna uymuyorsa veya veritabanına ulaşılamazsa.\
        /// If the record already exists, is not found, was changed by someone else or is used by other
        /// records, if a value does not fit its column or if the database cannot be reached.
        pub async fn run($($self)+, write: &Write) -> Result<u64> {
            $own.tied(std::slice::from_ref(write)).await?;
            $own.single(std::slice::from_ref(write)).await?;
            let count = $own.change(|script| write.write(script)).await;
            let count = count.map_err(|error| write.told(error))?;
            if count > 0 || !matches!(write.action, Action::Update | Action::Delete) {
                return Ok(count);
            }
            // Kayıt duruyorsa değişmeme nedeni sürümüdür.
            // If the record is still there, its version is why it was not changed.
            if write.version.is_some() {
                if $own.count(&write.same()).await? > 0 {
                    let text = format!("{} was changed by someone else", write.table.name);
                    return Err(Error::new(Kind::ChangedByOther, text));
                }
            }
            Err(missing(write.table.name))
        }

        /// Yazılan kayıtların gösterdikleri aynı kurumda mı?\
        /// Are the records that the written ones point to in the same tenant?
        async fn tied($($self)+, rows: &[Write]) -> Result<()> {
            for (found, count) in Write::links(rows, $own.most_binds()?) {
                if $own.count(&found).await? < count {
                    return Err($own.failed(missing(found.table.name)));
                }
            }
            Ok(())
        }

        /// Anahtar değişirken yazılan değer eski anahtarla başka kayıtta da duruyor mu?\
        /// While the key is being changed, does the written value stand in another record with an old key?
        async fn single($($self)+, rows: &[Write]) -> Result<()> {
            if !$own.keys.as_ref().is_some_and(Keyring::has_older) {
                return Ok(());
            }
            for row in rows {
                let old = match row.action {
                    Action::Insert => None,
                    Action::Update | Action::UpdateAll => {
                        let Some(old) = $own.first(&row.same()).await? else {
                            continue;
                        };
                        Some(old)
                    }
                    Action::Delete | Action::DeleteAll => continue,
                };
                for (twin, column) in row.twins(old.as_ref()) {
                    if $own.count(&twin).await? > 0 {
                        let text = format!("{} already has the same {column}", row.table.name);
                        let error = Error::new(Kind::AlreadyExists, text).column(column);
                        return Err($own.failed(error));
                    }
                }
            }
            Ok(())
        }

        async fn number(
            $($self)+,
            write: impl FnOnce(&mut Script<'_>) + Send,
        ) -> Result<u64> {
            let write = |script: &mut Script<'_>| {
                write(script);
                Ok(())
            };
            let rows = $own.rows(Arc::from(["count"]), &[Type::Number(0)], write).await?;
            match rows.first().and_then(|row| row.values.first()) {
                Some(Value::Number(count)) => Ok(u64::try_from(*count).unwrap_or(0)),
                _ => Err(Error::wrong("the database did not count")),
            }
        }
    };
}

fn missing(table: &str) -> Error {
    Error::new(Kind::NotFound, format!("no such record in {table}"))
}

async fn rows_on(
    lease: &mut Lease,
    keys: Option<&Keyring>,
    names: Arc<[&'static str]>,
    kinds: &[Type],
    write: impl FnOnce(&mut Script<'_>) -> Result<()> + Send,
) -> Result<Vec<Row>> {
    let pool = lease.pool();
    let mut script = Script::new(pool.driver.dialect(), keys);
    write(&mut script)?;
    check(&mut script)?;
    let Reply::Rows(rows) = lease.call(Command::Read(&script, kinds)).await? else {
        return Ok(Vec::new());
    };
    let row = |values| Row {
        names: Arc::clone(&names),
        values,
    };
    Ok(rows.into_iter().map(row).collect())
}

async fn change_on(
    lease: &mut Lease,
    keys: Option<&Keyring>,
    write: impl FnOnce(&mut Script<'_>) -> Result<()> + Send,
) -> Result<u64> {
    let pool = lease.pool();
    let mut script = Script::new(pool.driver.dialect(), keys);
    write(&mut script)?;
    check(&mut script)?;
    match lease.call(Command::Run(&script)).await? {
        Reply::Count(count) => Ok(count),
        _ => Ok(0),
    }
}

fn check(script: &mut Script<'_>) -> Result<()> {
    if let Some(error) = script.failed.take() {
        return Err(error);
    }
    let (count, most) = (script.binds.len(), script.dialect.most_binds());
    if count > most {
        let text = format!("a command sends at most {most} values, this one has {count}");
        return Err(Error::wrong(text));
    }
    Ok(())
}

impl Db {
    /// Veritabanı paketinin verdiği bağlantıyla açar. Bağlantı ilk işte kurulur; açılışta denemek için
    /// [`check`](Self::check) çağrılır.\
    /// Opens with the connection a database package gives. The connection is made with the first work;
    /// [`check`](Self::check) is called to try it at start-up.
    #[must_use]
    pub fn new(driver: impl Driver, options: Options) -> Self {
        Self {
            pool: Pool::new(Arc::new(driver), options),
            keys: None,
        }
    }

    /// Şifreli sütunların anahtarlarını verir. Şifreli sütunu olan tablo anahtarsız okunamaz ve yazılamaz.\
    /// Gives the keys of the sealed columns. A table with a sealed column cannot be read or written without
    /// keys.
    #[must_use]
    pub fn with_keys(mut self, keys: Keyring) -> Self {
        self.keys = Some(keys);
        self
    }

    /// Aynı veritabanına kendi bağlantılarını açan ikinci bir `Db`. Yoğun bir arka iş ana bağlantıları
    /// tüketmesin diye kullanılır; başka bir tokio çalıştırıcısındaki iş de bunu ister.\
    /// A second `Db` that opens its own connections to the same database. It is used so that a busy
    /// background job does not use up the main connections; work on another tokio runtime needs it
    /// too.
    #[must_use]
    pub fn separate(&self, options: Options) -> Self {
        Self {
            pool: Pool::new(Arc::clone(&self.pool.driver), options),
            keys: self.keys.clone(),
        }
    }

    /// Veritabanı yanıt veriyor mu? Açılışta ve sağlık denetiminde kullanılır.\
    /// Does the database answer? It is used at start-up and in health checks.
    ///
    /// # Errors
    ///
    /// Yanıt vermiyorsa.\
    /// If it does not answer.
    pub async fn check(&self) -> Result<()> {
        self.number(|script| script.push("SELECT 1"))
            .await
            .map(|_| ())
    }

    /// Birlikte yapılacak işi başlatır.\
    /// Starts work to be done together.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn begin(&self) -> Result<Work> {
        Work::on(self.lease().await?, self.keys.clone()).await
    }

    /// Çok sayıda kaydı birlikte ekler; biri eklenemezse hiçbiri eklenmez.\
    /// Adds many records together; if one cannot be added none is.
    ///
    /// # Errors
    ///
    /// [`run`](Self::run) gibi.\
    /// Like [`run`](Self::run).
    pub async fn insert_all(&self, rows: &[Write]) -> Result<u64> {
        let mut work = self.begin().await?;
        let count = work.insert_all(rows).await?;
        work.commit().await?;
        Ok(count)
    }

    pub(crate) async fn lease(&self) -> Result<Lease> {
        self.pool.lease().await
    }

    /// Havuzun dışında, yalnız bir iş için açılan bağlantı.\
    /// A connection outside the pool, opened for a single piece of work.
    pub(crate) async fn apart(&self) -> Result<Lease> {
        self.pool.apart().await
    }

    pub(crate) fn dialect(&self) -> &dyn crate::Dialect {
        self.pool.driver.dialect()
    }

    pub(crate) const fn keys(&self) -> Option<&Keyring> {
        self.keys.as_ref()
    }

    #[allow(clippy::unnecessary_wraps)]
    fn most_binds(&self) -> Result<usize> {
        Ok(self.dialect().most_binds())
    }

    #[allow(clippy::unused_self)]
    const fn failed(&self, error: Error) -> Error {
        error
    }

    async fn rows(
        &self,
        names: Arc<[&'static str]>,
        kinds: &[Type],
        write: impl FnOnce(&mut Script<'_>) -> Result<()> + Send,
    ) -> Result<Vec<Row>> {
        let keys = self.keys.as_ref();
        rows_on(&mut self.lease().await?, keys, names, kinds, write).await
    }

    async fn change(
        &self,
        write: impl FnOnce(&mut Script<'_>) -> Result<()> + Send,
    ) -> Result<u64> {
        change_on(&mut self.lease().await?, self.keys.as_ref(), write).await
    }

    calls! { self, &self }
}

impl Work {
    pub(crate) async fn on(mut lease: Lease, keys: Option<Keyring>) -> Result<Self> {
        if let Err(error) = lease.call(Command::Begin).await {
            lease.close();
            return Err(error);
        }
        Ok(Self {
            lease: Some(lease),
            keys,
            failed: None,
        })
    }

    /// Yapılan her şeyi birlikte yazar. Aradaki bir komut veritabanında başarısız olduysa hiçbir şey
    /// yazılmaz ve o hatanın türü döner.\
    /// Writes everything that was done together. If a command in between failed in the database nothing
    /// is written and the kind of that error returns.
    ///
    /// # Errors
    ///
    /// İş yazılamazsa; o zaman hepsi geri alınmıştır.\
    /// If the work cannot be written; all of it is undone then.
    pub async fn commit(self) -> Result<()> {
        self.end(true).await.map(|_| ())
    }

    /// Yapılan her şeyi geri alır. Bırakmak da aynı işi görür; bu çağrı bitmesini bekler.\
    /// Undoes everything that was done. Letting it go does the same; this call waits for the end.
    ///
    /// # Errors
    ///
    /// Bağlantı kesildiyse; iş yine yazılmamıştır.\
    /// If the connection was lost; the work is not written in that case either.
    pub async fn undo(self) -> Result<()> {
        self.end(false).await.map(|_| ())
    }

    pub(crate) async fn end(mut self, write: bool) -> Result<Lease> {
        let Some(mut lease) = self.lease.take() else {
            return Err(Error::new(Kind::Temporary, "the connection is closed"));
        };
        let failed = self.failed.filter(|_| write);
        let command = if write && failed.is_none() {
            Command::Commit
        } else {
            Command::Rollback
        };
        if let Err(error) = lease.call(command).await {
            lease.close();
            return Err(error);
        }
        match failed {
            Some(kind) => Err(Error::new(
                kind,
                "the work was undone because one of its commands had failed",
            )),
            None => Ok(lease),
        }
    }

    /// Çok sayıda kaydı ekler. Kayıtlar aynı tablonun olmalıdır; birkaçı tek komutla gönderilir.\
    /// Adds many records. They must belong to the same table; several are sent with one command.
    ///
    /// # Errors
    ///
    /// [`run`](Self::run) gibi; kayıtlar başka tablolarınsa veya ekleme değilse de.\
    /// Like [`run`](Self::run); also if the records belong to other tables or do not add.
    pub async fn insert_all(&mut self, rows: &[Write]) -> Result<u64> {
        let Some(first) = rows.first() else {
            return Ok(0);
        };
        let same = |row: &Write| row.action == Action::Insert && row.table.name == first.table.name;
        if !rows.iter().all(same) {
            return Err(Error::wrong("only records added to one table go together"));
        }
        self.tied(rows).await?;
        self.single(rows).await?;
        let most = self.most_binds()?;
        let part = (most / first.width()).clamp(1, 500);
        let mut count = 0;
        for rows in rows.chunks(part) {
            let done = self.change(|script| Write::insert(rows, script)).await;
            count += done.map_err(|error| first.told(error))?;
        }
        Ok(count)
    }

    fn lease(&mut self) -> Result<&mut Lease> {
        // Bir komut başarısız olunca iş bitmiştir; sonraki komut onun dışında yazılmamalıdır.
        // Once a command fails the work is over; the next command must not be written outside it.
        if let Some(kind) = self.failed {
            return Err(Error::new(
                kind,
                "an earlier command of the work had failed",
            ));
        }
        let lease = self.lease.as_mut();
        lease.ok_or_else(|| Error::new(Kind::Temporary, "the connection is closed"))
    }

    fn most_binds(&mut self) -> Result<usize> {
        Ok(self.lease()?.pool().driver.dialect().most_binds())
    }

    fn failed(&mut self, error: Error) -> Error {
        self.failed.get_or_insert(error.kind());
        error
    }

    fn note<T>(&mut self, done: Result<T>) -> Result<T> {
        // Sütuna uymayan değer veritabanına hiç gitmez; iş sürebilir.
        // A value that does not fit its column never reaches the database; the work can go on.
        if let Err(error) = &done
            && error.kind() != Kind::InvalidInput
        {
            self.failed.get_or_insert(error.kind());
        }
        done
    }

    async fn rows(
        &mut self,
        names: Arc<[&'static str]>,
        kinds: &[Type],
        write: impl FnOnce(&mut Script<'_>) -> Result<()> + Send,
    ) -> Result<Vec<Row>> {
        let keys = self.keys.clone();
        let done = rows_on(self.lease()?, keys.as_ref(), names, kinds, write).await;
        self.note(done)
    }

    pub(crate) async fn change(
        &mut self,
        write: impl FnOnce(&mut Script<'_>) -> Result<()> + Send,
    ) -> Result<u64> {
        let keys = self.keys.clone();
        let done = change_on(self.lease()?, keys.as_ref(), write).await;
        self.note(done)
    }

    /// Adı verilen tablo var mı?\
    /// Does the named table exist?
    pub(crate) async fn has_table(&mut self, name: &str) -> Result<bool> {
        let count = self
            .number(|script| {
                let place = script.place(crate::Bind {
                    value: Value::Text(name.to_owned()),
                    kind: Type::Text(60),
                });
                let text = script.dialect.tables(&place);
                script.push(&text);
            })
            .await?;
        Ok(count > 0)
    }

    calls! { self, &mut self }
}

impl Drop for Work {
    fn drop(&mut self) {
        let Some(mut lease) = self.lease.take() else {
            return;
        };
        // Geri alma arkada yapılır; bağlantı ancak ondan sonra havuza döner.
        // The undoing is done in the background; the connection goes back to the pool only after it.
        if !lease.is_busy()
            && let Ok(handle) = tokio::runtime::Handle::try_current()
        {
            handle.spawn(async move {
                if lease.call(Command::Rollback).await.is_err() {
                    lease.close();
                }
            });
        } else {
            lease.close();
        }
    }
}
