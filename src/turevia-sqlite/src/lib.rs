//! `turevia-db` için SQLite bağlantısı. Veritabanı tek dosyada durur, ayrı bir sunucu istemez; tek
//! bilgisayarda çalışan uygulama, küçük kurulum ve sınama içindir.\
//! The SQLite connection for `turevia-db`. The database stands in a single file and needs no separate
//! server; it is for an app that runs on one computer, small installations and tests.
//!
//! # Örnek / Example
//! ```
//! use turevia_db::{Column, Id, Result, Schema, Table};
//!
//! const ID: Column<Id> = Column::new("id");
//! const NAME: Column<String> = Column::text("name", 120);
//! const CUSTOMERS: Table = Table::new("customers", &[&ID, &NAME]);
//!
//! # #[tokio::main(flavor = "current_thread")]
//! # async fn main() -> Result<()> {
//! let db = turevia_sqlite::memory();
//! Schema::new("shop", &[&CUSTOMERS]).upgrade(&db).await.expect("tablolar kurulur");
//! db.run(&CUSTOMERS.insert().set(&ID, Id::new()).set(&NAME, "Ada")).await?;
//! assert_eq!(db.count(&CUSTOMERS.select()).await?, 1);
//! # Ok(())
//! # }
//! ```
//!
//! Kesirli sayı SQLite'ta en küçük birimle durur: 12,50 sayısı dosyada 1250 görünür. Zamanın anı da
//! milisaniye sayısıdır.\
//! A number with decimals stands in SQLite in its smallest unit: 12.50 is seen as 1250 in the file. A
//! moment in time is a number of milliseconds too.

use std::ffi::OsString;
use std::fs::{File, TryLockError};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use rusqlite::config::DbConfig;
use rusqlite::ffi::{
    SQLITE_BUSY, SQLITE_CONSTRAINT_FOREIGNKEY, SQLITE_CONSTRAINT_PRIMARYKEY,
    SQLITE_CONSTRAINT_UNIQUE, SQLITE_LOCKED,
};
use rusqlite::{OpenFlags, params_from_iter, types};
use turevia_db::{
    Bind, Connection, Db, Dialect, Driver, Error, Id, Options, Result, Stamp, Type, Value, Wait,
};
use turevia_validation::Kind;

/// Dosyadaki veritabanı; dosya yoksa ilk işte oluşturulur. Yanında `-wal`, `-shm` ve `.lock` uzantılı
/// dosyalar da bulunur; yedek alırken uygulama kapatılır.\
/// A database in a file; if there is none it is made with the first work. Files ending in `-wal`,
/// `-shm` and `.lock` stand next to it too; the app is closed while a backup is taken.
#[must_use]
pub fn open(file: impl Into<PathBuf>, options: Options) -> Db {
    Db::new(Sqlite::File(file.into()), options)
}

/// Bellekte duran, kapanınca silinen veritabanı; sınamalar içindir.\
/// A database in memory that is gone when it closes; it is for tests.
#[must_use]
pub fn memory() -> Db {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let number = NEXT.fetch_add(1, Ordering::Relaxed);
    let name = format!("file:turevia-{number}?mode=memory&cache=shared");
    let memory = Sqlite::Memory {
        name,
        keeper: Mutex::default(),
        taken: Arc::default(),
    };
    Db::new(memory, Options::default())
}

enum Sqlite {
    File(PathBuf),
    Memory {
        name: String,
        /// Bellekteki veritabanı son bağlantıyla birlikte silinir; bu bağlantı onu ayakta tutar.\
        /// A database in memory is gone with its last connection; this connection keeps it alive.
        keeper: Mutex<Option<rusqlite::Connection>>,
        /// Tek başına çalışma hakkı alındı mı?\
        /// Is the right to work alone taken?
        taken: Arc<AtomicBool>,
    },
}

/// Tek başına çalışma hakkının durduğu yer.\
/// Where the right to work alone stands.
enum Lock {
    File(PathBuf),
    Memory(Arc<AtomicBool>),
}

/// Alınmış hak; bırakılınca düşer.\
/// A right that was taken; it is given up when it is let go.
enum Held {
    File { _file: File },
    Memory(Arc<AtomicBool>),
}

impl Drop for Held {
    fn drop(&mut self) {
        if let Self::Memory(taken) = self {
            taken.store(false, Ordering::Release);
        }
    }
}

/// Başka bir yazma sürerken en çok ne kadar bekleneceği.\
/// How long to wait at most while another write is going on.
const WAIT: Duration = Duration::from_secs(5);

fn connect(place: &Path, file: bool) -> rusqlite::Result<rusqlite::Connection> {
    let flags = OpenFlags::default() | OpenFlags::SQLITE_OPEN_URI;
    let connection = rusqlite::Connection::open_with_flags(place, flags)?;
    connection.busy_timeout(WAIT)?;
    // Komutla değil ayarla açılır; bellekteki veritabanında komut, süren yazmayı beklemeden düşer.
    // It is turned on by a setting, not by a command; on a database in memory a command fails without
    // waiting for the write that is going on.
    connection.set_db_config(DbConfig::SQLITE_DBCONFIG_ENABLE_FKEY, true)?;
    if file {
        // Yazma sürerken okuyanlar beklemez; bellekteki veritabanında bu düzen yoktur.
        // Readers do not wait while a write goes on; a database in memory does not have this mode.
        connection.pragma_update_and_check(None, "journal_mode", "WAL", |_| Ok(()))?;
        connection.pragma_update(None, "synchronous", "NORMAL")?;
    }
    Ok(connection)
}

impl Driver for Sqlite {
    fn dialect(&self) -> &dyn Dialect {
        &Language
    }

    fn connect(&self) -> Wait<'_, Box<dyn Connection>> {
        Box::pin(async move {
            let (place, lock) = match self {
                Self::File(file) => {
                    let mut lock = OsString::from(file);
                    lock.push(".lock");
                    (file.clone(), Lock::File(lock.into()))
                }
                Self::Memory {
                    name,
                    keeper,
                    taken,
                } => {
                    let place = PathBuf::from(name);
                    let mut keeper = keeper.lock().unwrap_or_else(|error| error.into_inner());
                    if keeper.is_none() {
                        *keeper = Some(connect(&place, false).map_err(|error| turned(&error, ""))?);
                    }
                    (place, Lock::Memory(Arc::clone(taken)))
                }
            };
            let file = matches!(lock, Lock::File(_));
            let connection =
                aside(move || connect(&place, file).map_err(|error| turned(&error, "")));
            Ok(Box::new(Open {
                connection: Some(connection.await?),
                place: lock,
                lock: None,
            }) as Box<dyn Connection>)
        })
    }

    fn most_connections(&self) -> Option<usize> {
        matches!(self, Self::Memory { .. }).then_some(1)
    }
}

/// SQLite beklerken iş parçacığını tutar; bu yüzden ayrı bir parçacıkta çalışır.\
/// SQLite holds its thread while it waits; so it runs on a separate one.
async fn aside<T: Send + 'static>(work: impl FnOnce() -> Result<T> + Send + 'static) -> Result<T> {
    let done = tokio::task::spawn_blocking(work).await;
    done.map_err(|error| Error::new(Kind::Unexpected, error))?
}

struct Open {
    /// İş sürerken bağlantı o işin elindedir.\
    /// While work is going on the connection is in the hands of that work.
    connection: Option<rusqlite::Connection>,
    place: Lock,
    lock: Option<Held>,
}

impl Open {
    fn act<T: Send + 'static>(
        &mut self,
        text: &str,
        work: impl FnOnce(&rusqlite::Connection, &str) -> rusqlite::Result<T> + Send + 'static,
    ) -> Wait<'_, T> {
        let connection = self.connection.take();
        let text = text.to_owned();
        Box::pin(async move {
            let Some(connection) = connection else {
                return Err(Error::new(Kind::Temporary, "the connection is closed"));
            };
            let act = move || {
                let done = work(&connection, &text).map_err(|error| turned(&error, &text));
                Ok((connection, done))
            };
            let (connection, done) = aside(act).await?;
            self.connection = Some(connection);
            done
        })
    }

    fn say(&mut self, text: &'static str) -> Wait<'_, ()> {
        self.act(text, |connection, text| connection.execute_batch(text))
    }
}

impl Connection for Open {
    fn run<'a>(&'a mut self, text: &'a str, binds: &'a [Bind]) -> Wait<'a, u64> {
        let values: Vec<_> = binds.iter().map(|bind| written(&bind.value)).collect();
        self.act(text, move |connection, text| {
            let mut command = connection.prepare_cached(text)?;
            let count = command.execute(params_from_iter(values))?;
            Ok(u64::try_from(count).unwrap_or(0))
        })
    }

    fn read<'a>(
        &'a mut self,
        text: &'a str,
        binds: &'a [Bind],
        kinds: &'a [Type],
    ) -> Wait<'a, Vec<Vec<Value>>> {
        let values: Vec<_> = binds.iter().map(|bind| written(&bind.value)).collect();
        let kinds = kinds.to_vec();
        self.act(text, move |connection, text| {
            let mut command = connection.prepare_cached(text)?;
            let mut rows = command.query(params_from_iter(values))?;
            let mut all = Vec::new();
            while let Some(row) = rows.next()? {
                let value = |(at, kind): (usize, &Type)| {
                    let found = row.get_ref(at)?;
                    read(found, *kind).ok_or_else(|| {
                        let (name, kind) = (format!("{kind:?}"), found.data_type());
                        rusqlite::Error::InvalidColumnType(at, name, kind)
                    })
                };
                let values: rusqlite::Result<_> = kinds.iter().enumerate().map(value).collect();
                all.push(values?);
            }
            Ok(all)
        })
    }

    fn begin(&mut self) -> Wait<'_, ()> {
        // Yazma hakkı baştan alınır; iki iş önce okuyup sonra yazmak isterken birbirini kilitlemez.
        // The right to write is taken at the start; two pieces of work that read first and then want
        // to write do not lock each other.
        self.say("BEGIN IMMEDIATE")
    }

    fn commit(&mut self) -> Wait<'_, ()> {
        self.say("COMMIT")
    }

    fn rollback(&mut self) -> Wait<'_, ()> {
        self.act("ROLLBACK", |connection, text| {
            // Bazı hatalarda SQLite işi kendisi geri almıştır.
            // After some errors SQLite has already undone the work itself.
            if connection.is_autocommit() {
                return Ok(());
            }
            connection.execute_batch(text)
        })
    }

    fn lock<'a>(&'a mut self, _name: &'a str) -> Wait<'a, bool> {
        Box::pin(async move {
            let place = match &self.place {
                Lock::File(place) => place,
                Lock::Memory(taken) => {
                    let free = !taken.swap(true, Ordering::AcqRel);
                    self.lock = free.then(|| Held::Memory(Arc::clone(taken)));
                    return Ok(free);
                }
            };
            let failed = |error: std::io::Error| Error::new(Kind::Unexpected, error);
            let mut options = File::options();
            let file = options.create(true).truncate(false).write(true).open(place);
            let file = file.map_err(failed)?;
            match file.try_lock() {
                Ok(()) => {
                    self.lock = Some(Held::File { _file: file });
                    Ok(true)
                }
                Err(TryLockError::WouldBlock) => Ok(false),
                Err(TryLockError::Error(error)) => Err(failed(error)),
            }
        })
    }

    fn unlock<'a>(&'a mut self, _name: &'a str) -> Wait<'a, ()> {
        self.lock = None;
        Box::pin(async { Ok(()) })
    }

    fn is_broken(&self) -> bool {
        self.connection.is_none()
    }
}

fn written(value: &Value) -> types::Value {
    match value {
        Value::Flag(flag) => types::Value::Integer((*flag).into()),
        Value::Number(number) => types::Value::Integer(*number),
        Value::Text(text) => types::Value::Text(text.clone()),
        Value::Date(date) => types::Value::Text(date.to_string()),
        Value::Time(time) => types::Value::Text(time.to_string()),
        Value::DateTime(moment) => types::Value::Text(moment.to_string()),
        Value::Stamp(stamp) => types::Value::Integer(stamp.0),
        Value::Id(id) => types::Value::Blob(id.bytes().to_vec()),
        Value::Bytes(bytes) => types::Value::Blob(bytes.clone()),
        _ => types::Value::Null,
    }
}

fn read(value: types::ValueRef<'_>, kind: Type) -> Option<Value> {
    let text = || value.as_str().ok();
    let number = || value.as_i64().ok();
    Some(match kind {
        _ if value.data_type() == types::Type::Null => Value::Empty,
        Type::Flag => Value::Flag(number()? != 0),
        Type::Number(_) => Value::Number(number()?),
        Type::Text(_) | Type::LongText => Value::Text(text()?.to_owned()),
        Type::Date => Value::Date(text()?.parse().ok()?),
        Type::Time => Value::Time(text()?.parse().ok()?),
        Type::DateTime => Value::DateTime(text()?.parse().ok()?),
        Type::Stamp => Value::Stamp(Stamp(number()?)),
        Type::Id => Value::Id(Id::from_bytes(value.as_blob().ok()?.try_into().ok()?)),
        Type::Bytes => Value::Bytes(value.as_blob().ok()?.to_vec()),
        _ => return None,
    })
}

/// SQLite'ın hatasını ortak türe çevirir.\
/// Turns an error of SQLite into the common kind.
fn turned(error: &rusqlite::Error, command: &str) -> Error {
    let code = error.sqlite_extended_error_code().unwrap_or(0);
    let text = error.to_string();
    match code {
        SQLITE_CONSTRAINT_PRIMARYKEY => Error::new(Kind::AlreadyExists, text),
        SQLITE_CONSTRAINT_UNIQUE => {
            // “UNIQUE constraint failed: customers.city, customers.name”
            let names = text.rsplit_once(": ").map_or("", |(_, names)| names);
            let names = names
                .split(", ")
                .map(|one| one.rsplit('.').next().unwrap_or(one));
            let column = names.collect::<Vec<_>>().join("_");
            Error::new(Kind::AlreadyExists, text).column(column)
        }
        SQLITE_CONSTRAINT_FOREIGNKEY => Error::new(Error::link(command), text),
        code if matches!(code & 0xFF, SQLITE_BUSY | SQLITE_LOCKED) => {
            Error::new(Kind::Temporary, text)
        }
        _ => Error::new(Kind::Unexpected, text),
    }
}

/// SQLite'ın dili.\
/// The language of SQLite.
struct Language;

impl Dialect for Language {
    fn place(&self, number: usize) -> String {
        format!("?{number}")
    }

    fn column(&self, kind: Type) -> String {
        let name = match kind {
            Type::Flag | Type::Number(_) | Type::Stamp => "INTEGER",
            Type::Id | Type::Bytes => "BLOB",
            _ => "TEXT",
        };
        name.to_owned()
    }

    fn number(&self, number: i64, _kind: Type) -> String {
        number.to_string()
    }

    fn find(&self, text: &str, sought: &str) -> String {
        format!("instr({text}, {sought})")
    }

    fn after_table(&self) -> &'static str {
        " STRICT"
    }

    fn tables(&self, place: &str) -> String {
        format!("SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = {place}")
    }

    fn most_binds(&self) -> usize {
        32_766
    }
}
