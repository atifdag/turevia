use std::fmt;
use std::sync::Arc;

use crate::{Db, Id, Options, Result, Row, Select, Sql, Tenanted, Work, Write};

/// Bir kurum. Yalnız veritabanındaki kurum kaydından kurulur; elde olması, o kurumun gerçekten kayıtlı
/// olduğunu gösterir.\
/// A tenant. It is built only from the record of the tenant in the database; having one shows that the
/// tenant is really registered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tenant {
    pub(crate) id: Id,
    pub(crate) address: String,
    pub(crate) name: String,
    pub(crate) open: bool,
}

impl Tenant {
    /// Numarası. Değişmez; kuruma ayrı veritabanı ve klasör adı bundan türetilir.\
    /// Its number. It does not change; the name of a separate database and folder is derived from it.
    #[must_use]
    pub const fn id(&self) -> Id {
        self.id
    }

    /// Adresteki kısa adı, örneğin `acme`.\
    /// Its short name in the address, such as `acme`.
    #[must_use]
    pub fn address(&self) -> &str {
        &self.address
    }

    /// Ekranda görünen adı.\
    /// Its name on the screen.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Açık mı? Kapalı kurumun adına çalışılamaz.\
    /// Is it open? Nothing can be done in the name of a closed tenant.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }
}

/// Bir kurum adına açılan veritabanı. Okunan, değiştirilen ve silinen her kayıt bu kurumundur; eklenen
/// kayıt da bu kurumun olur. [`Tenants::open`](crate::Tenants::open) ile alınır.\
/// The database opened in the name of a tenant. Every record that is read, changed and deleted belongs
/// to this tenant, and so does a record that is added. It is taken with
/// [`Tenants::open`](crate::Tenants::open).
///
/// Başka kurumun kaydına giden istek, hiç olmayan kayda giden istekle aynı yanıtı alır.\
/// A request for a record of another tenant gets the same answer as one for a record that does not
/// exist.
#[derive(Clone)]
pub struct TenantDb {
    db: Db,
    tenant: Arc<Tenant>,
}

/// Bir kurum adına birlikte yapılan işler. [`TenantDb::begin`] ile başlar; [`Work`] gibi davranır.\
/// Work done together in the name of a tenant. It starts with [`TenantDb::begin`] and behaves like
/// [`Work`].
pub struct TenantWork {
    work: Work,
    tenant: Arc<Tenant>,
}

impl fmt::Debug for TenantDb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "TenantDb({})", self.tenant.id)
    }
}

impl fmt::Debug for TenantWork {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "TenantWork({})", self.tenant.id)
    }
}

/// İki türün ortak işleri; kurum koşulu burada eklenir ve asıl bağlantıya verilir.\
/// The work the two types share; the condition of the tenant is added here and the work is given to the
/// connection behind.
macro_rules! calls {
    ($own:ident, $inner:ident, $($self:tt)+) => {
        /// Adına çalışılan kurum.\
        /// The tenant in whose name the work is done.
        #[must_use]
        pub fn tenant(&self) -> &Tenant {
            &self.tenant
        }

        /// Sorgunun bu kurumdaki kayıtları.\
        /// The records of a query in this tenant.
        ///
        /// # Errors
        ///
        /// [`Db::read`] gibi.\
        /// Like [`Db::read`].
        pub async fn read($($self)+, select: &Select<Tenanted>) -> Result<Vec<Row>> {
            $own.$inner.read(&select.of($own.tenant.id)).await
        }

        /// Sorgunun ilk kaydı; yoksa `None`.\
        /// The first record of a query; `None` if there is none.
        ///
        /// # Errors
        ///
        /// [`Db::first`] gibi.\
        /// Like [`Db::first`].
        pub async fn first($($self)+, select: &Select<Tenanted>) -> Result<Option<Row>> {
            $own.$inner.first(&select.of($own.tenant.id)).await
        }

        /// Sorgunun ilk kaydı; yoksa “bulunamadı” hatası.\
        /// The first record of a query; a “not found” error if there is none.
        ///
        /// # Errors
        ///
        /// [`Db::one`] gibi.\
        /// Like [`Db::one`].
        pub async fn one($($self)+, select: &Select<Tenanted>) -> Result<Row> {
            $own.$inner.one(&select.of($own.tenant.id)).await
        }

        /// Koşula uyan kayıtların bu kurumdaki sayısı.\
        /// The number of records in this tenant that fit the condition.
        ///
        /// # Errors
        ///
        /// [`Db::count`] gibi.\
        /// Like [`Db::count`].
        pub async fn count($($self)+, select: &Select<Tenanted>) -> Result<u64> {
            $own.$inner.count(&select.of($own.tenant.id)).await
        }

        /// Koşula uyan kayıtların bu kurumdaki sayısı, en çok `most`.\
        /// The number of records in this tenant that fit the condition, at most `most`.
        ///
        /// # Errors
        ///
        /// [`Db::count_to`] gibi.\
        /// Like [`Db::count_to`].
        pub async fn count_to($($self)+, select: &Select<Tenanted>, most: u64) -> Result<u64> {
            $own.$inner.count_to(&select.of($own.tenant.id), most).await
        }

        /// Kaydı bu kurumda ekler, değiştirir veya siler; etkilenen kayıt sayısını verir.\
        /// Adds, changes or deletes a record in this tenant and gives the number of records it
        /// affected.
        ///
        /// # Errors
        ///
        /// [`Db::run`] gibi. Başka kurumun kaydını gösteren bağ da “bulunamadı” hatası verir.\
        /// Like [`Db::run`]. A link that points to a record of another tenant gives a “not found”
        /// error too.
        pub async fn run($($self)+, write: &Write<Tenanted>) -> Result<u64> {
            $own.$inner.run(&write.of($own.tenant.id)).await
        }

        /// Çok sayıda kaydı bu kuruma birlikte ekler.\
        /// Adds many records to this tenant together.
        ///
        /// # Errors
        ///
        /// [`Db::insert_all`] gibi.\
        /// Like [`Db::insert_all`].
        pub async fn insert_all($($self)+, rows: &[Write<Tenanted>]) -> Result<u64> {
            let rows: Vec<Write> = rows.iter().map(|row| row.of($own.tenant.id)).collect();
            $own.$inner.insert_all(&rows).await
        }

        /// Kendi yazdığınız komutun satırları. Komut kurumunu [`Sql::tenant`] ile taşımalıdır.\
        /// The rows of a command you wrote yourself. The command must carry its tenant with
        /// [`Sql::tenant`].
        ///
        /// # Errors
        ///
        /// Komut kurumunu taşımıyorsa; gerisi [`Db::read_sql`] gibi.\
        /// If the command does not carry its tenant; the rest like [`Db::read_sql`].
        pub async fn read_sql($($self)+, sql: &Sql) -> Result<Vec<Row>> {
            $own.$inner.read_sql(&sql.of($own.tenant.id)?).await
        }

        /// Kendi yazdığınız komutu çalıştırır, etkilenen kayıt sayısını verir. Komut kurumunu
        /// [`Sql::tenant`] ile taşımalıdır.\
        /// Runs a command you wrote yourself and gives the number of records it affected. The command
        /// must carry its tenant with [`Sql::tenant`].
        ///
        /// # Errors
        ///
        /// Komut kurumunu taşımıyorsa; gerisi [`Db::run_sql`] gibi.\
        /// If the command does not carry its tenant; the rest like [`Db::run_sql`].
        pub async fn run_sql($($self)+, sql: &Sql) -> Result<u64> {
            $own.$inner.run_sql(&sql.of($own.tenant.id)?).await
        }
    };
}

impl TenantDb {
    pub(crate) fn new(db: Db, tenant: Tenant) -> Self {
        let tenant = Arc::new(tenant);
        Self { db, tenant }
    }

    /// Aynı kurum adına, kendi bağlantılarını açan ikinci bir erişim; [`Db::separate`] gibi.\
    /// A second access in the name of the same tenant that opens its own connections; like
    /// [`Db::separate`].
    #[must_use]
    pub fn separate(&self, options: Options) -> Self {
        Self {
            db: self.db.separate(options),
            tenant: Arc::clone(&self.tenant),
        }
    }

    /// Bu kurum adına birlikte yapılacak işi başlatır.\
    /// Starts work to be done together in the name of this tenant.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn begin(&self) -> Result<TenantWork> {
        Ok(TenantWork {
            work: self.db.begin().await?,
            tenant: Arc::clone(&self.tenant),
        })
    }

    calls! { self, db, &self }
}

impl TenantWork {
    /// Yapılan her şeyi birlikte yazar; [`Work::commit`] gibi.\
    /// Writes everything that was done together; like [`Work::commit`].
    ///
    /// # Errors
    ///
    /// İş yazılamazsa; o zaman hepsi geri alınmıştır.\
    /// If the work cannot be written; all of it is undone then.
    pub async fn commit(self) -> Result<()> {
        self.work.commit().await
    }

    /// Yapılan her şeyi geri alır; [`Work::undo`] gibi.\
    /// Undoes everything that was done; like [`Work::undo`].
    ///
    /// # Errors
    ///
    /// Bağlantı kesildiyse; iş yine yazılmamıştır.\
    /// If the connection was lost; the work is not written in that case either.
    pub async fn undo(self) -> Result<()> {
        self.work.undo().await
    }

    calls! { self, work, &mut self }
}
