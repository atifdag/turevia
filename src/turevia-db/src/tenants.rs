use std::collections::HashMap;
use std::fmt;
use std::pin::Pin;
use std::sync::{Arc, Mutex, PoisonError};

use turevia_validation::{Code, Kind};

use crate::{
    Column, Db, Error, Fixed, Id, Moved, Result, Row, Schema, Stamp, Stop, Table, Tenant, TenantDb,
};

const ID: Column<Id> = Column::new("id");
const ADDRESS: Column<String> = Column::text("address", 63).unique();
const NAME: Column<String> = Column::text("name", 200);
const OPEN: Column<bool> = Column::new("is_open").default(Fixed::Flag(true));
const ADDED: Column<Stamp> = Column::new("added");
const TENANTS: Table = Table::new("turevia_tenants", &[&ID, &ADDRESS, &NAME, &OPEN, &ADDED]);

/// Kurulumdaki kurumlar ve kayıtlarının nerede durduğu. Kayıtlar ya ortak tablolarda ya da her kurumun
/// kendi veritabanında durur; bunu uygulama açılırken bir kez seçersiniz, gerisi iki yolda da aynıdır.\
/// The tenants of the installation and where their records are. The records are either in shared tables or
/// in a database of each tenant's own; you choose it once while the app starts and the rest is the same
/// both ways.
///
/// ```
/// use turevia_db::{Across, Column, Id, Schema, TenantTable, Tenants};
///
/// const ID: Column<Id> = Column::new("id");
/// const NAME: Column<String> = Column::text("name", 120);
/// const CUSTOMERS: TenantTable = TenantTable::new("customers", &[&ID, &NAME]);
///
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
/// # let db = turevia_sqlite::memory();
/// let tenants = Tenants::shared(&db);
/// // Kurulum komutu kurumların listesini ve uygulamanın tablolarını kurar.
/// // The install command makes the list of tenants and the tables of the app.
/// for one in tenants.upgrade(&Schema::new("shop", &[&CUSTOMERS])).await? {
///     one.done?;
/// }
/// tenants.add("kuzey", "Kuzey Ltd.").await?;
/// tenants.add("guney", "Güney A.Ş.").await?;
///
/// // İstek geldiğinde kurum adresinden bulunur: kuzey.example.com
/// // When a request comes the tenant is found from its address: kuzey.example.com
/// let north = tenants.open(Across::Address("kuzey")).await?;
/// north.run(&CUSTOMERS.insert().set(&ID, Id::new()).set(&NAME, "Ada")).await?;
///
/// let south = tenants.open(Across::Address("guney")).await?;
/// assert_eq!(north.count(&CUSTOMERS.select()).await?, 1);
/// assert_eq!(south.count(&CUSTOMERS.select()).await?, 0);
/// # Ok(())
/// # }
/// ```
#[derive(Clone)]
pub struct Tenants {
    db: Db,
    own: Option<Arc<Own>>,
    watch: Option<Arc<Watch>>,
}

type Watch = dyn Fn(Opening) -> Pin<Box<dyn Future<Output = Result<()>> + Send>> + Send + Sync;
type Open = dyn Fn(&Tenant) -> Result<Db> + Send + Sync;

/// Kurumların kendi veritabanları; her biri ilk gerektiğinde açılır.\
/// The databases of the tenants' own; each is opened when it is first needed.
struct Own {
    open: Box<Open>,
    opened: Mutex<HashMap<Id, Db>>,
}

impl fmt::Debug for Tenants {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let place = if self.own.is_some() { "own" } else { "shared" };
        write!(f, "Tenants({place})")
    }
}

/// Kurum ayrımını aşan yolların tamamı. Bir kurumun kayıtlarına yalnız bunlardan biriyle ulaşılır ve hangi
/// yolun kullanıldığı günlüğe yazılır; listeye yol eklenemez.\
/// All the ways that go across tenants. The records of a tenant are reached only by one of these and the
/// way used is written to the log; no way can be added to the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Across<'a> {
    /// Kurumu adresinden bulmak. Kişiyi henüz tanımayan giriş ekranı da bunu kullanır.\
    /// Finding the tenant from its address. The sign-in screen, which does not know the person yet, uses
    /// it too.
    Address(&'a str),
    /// Kurumun numarası, sunucunun kendi sakladığı bir kayıttan geliyor: oturum veya sıradaki iş gibi.
    /// İstekle gelen numara burada kullanılmaz.\
    /// The number of the tenant comes from a record the server itself keeps, such as a session or a
    /// waiting job. A number that came with a request is not used here.
    Record(Id),
    /// Destek veren kişi kurumun kayıtlarına bakıyor. Kapalı kurum da açılır. Nedeni günlüğe ve
    /// [`Tenants::watched`] ile seçilen yere yazılır.\
    /// A person who gives support looks at the records of the tenant. A closed tenant opens too. The
    /// reason is written to the log and to the place chosen with [`Tenants::watched`].
    Support {
        /// Bakılan kurum.\
        /// The tenant that is looked at.
        tenant: Id,
        /// Bakan kişinin kayıt numarası.\
        /// The record number of the person who looks.
        who: &'a str,
        /// Neden bakıldığı, örneğin talebin numarası.\
        /// Why it is looked at, for example the number of the request.
        reason: &'a str,
    },
}

/// Destek için açılmak üzere olan kurum; [`Tenants::watched`] görür.\
/// A tenant that is about to be opened for support; [`Tenants::watched`] sees it.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Opening {
    /// Kurum adına erişim.\
    /// The access in the name of the tenant.
    pub db: TenantDb,
    /// Bakan kişinin kayıt numarası.\
    /// The record number of the person who looks.
    pub who: String,
    /// Neden bakıldığı.\
    /// Why it is looked at.
    pub reason: String,
}

/// Güncellenen bir veritabanı.\
/// A database that was updated.
#[derive(Debug)]
#[non_exhaustive]
pub struct TenantUpgrade {
    /// Veritabanının kurumu; bütün kurumların ortak veritabanıysa `None`.\
    /// The tenant of the database; `None` if it is the database all tenants share.
    pub tenant: Option<Tenant>,
    /// Yapılan güncelleme veya durduran neden.\
    /// The update that was done or the reason that stopped it.
    pub done: Result<Moved, Stop>,
}

/// Bir veritabanının sürümü.\
/// The version of a database.
#[derive(Debug)]
#[non_exhaustive]
pub struct TenantVersion {
    /// Veritabanının kurumu; bütün kurumların ortak veritabanıysa `None`.\
    /// The tenant of the database; `None` if it is the database all tenants share.
    pub tenant: Option<Tenant>,
    /// Tabloların sürümü; hiç kurulmadıysa 0.\
    /// The version of the tables; 0 if they were never made.
    pub version: Result<u32>,
}

impl Tenants {
    /// Bütün kurumlar aynı veritabanını ve aynı tabloları paylaşır; her satır kurumunu taşır. Kurulumu ve
    /// yedeği en kolay yoldur.\
    /// All tenants share the same database and the same tables; every row carries its tenant. It is the
    /// easiest way to install and back up.
    #[must_use]
    pub fn shared(db: &Db) -> Self {
        Self {
            db: db.clone(),
            own: None,
            watch: None,
        }
    }

    /// Her kurumun kendi veritabanı olur; `db` yalnız kurumların listesini tutar. `open`, kurumun
    /// veritabanını açar ve her kurum için bir kez çağrılır. Veritabanının adı, hiç değişmeyen
    /// [`Tenant::id`]'den türetilir; boş veritabanını kurulumu yapan açar.\
    /// Each tenant has a database of its own; `db` only keeps the list of tenants. `open` opens the
    /// database of a tenant and is called once for each. The name of the database is derived from
    /// [`Tenant::id`], which never changes; the empty database is made by the person who installs.
    ///
    /// ```
    /// use turevia_db::{Options, Tenants};
    ///
    /// # let db = turevia_sqlite::memory();
    /// let tenants = Tenants::separate(&db, |tenant| {
    ///     Ok(turevia_sqlite::open(format!("data/{}.db", tenant.id()), Options::default()))
    /// });
    /// # let _ = tenants;
    /// ```
    #[must_use]
    pub fn separate(db: &Db, open: impl Fn(&Tenant) -> Result<Db> + Send + Sync + 'static) -> Self {
        let own = Own {
            open: Box::new(open),
            opened: Mutex::default(),
        };
        Self {
            db: db.clone(),
            own: Some(Arc::new(own)),
            watch: None,
        }
    }

    /// Kurum destek için her açıldığında önce bu iş yapılır; yapılamazsa kurum açılmaz. Değişiklik izi
    /// tutan uygulama bunu izin kendisiyle bağlar.\
    /// This work is done first every time a tenant is opened for support; if it cannot be done the tenant
    /// is not opened. An app that keeps a record of changes connects this to that record.
    #[must_use]
    pub fn watched<F>(mut self, watch: impl Fn(Opening) -> F + Send + Sync + 'static) -> Self
    where
        F: Future<Output = Result<()>> + Send + 'static,
    {
        self.watch = Some(Arc::new(move |opening| Box::pin(watch(opening))));
        self
    }

    /// Kurumların listesini tutan tablo. [`upgrade`](Self::upgrade) onu kendisi kurar.\
    /// The table that keeps the list of tenants. [`upgrade`](Self::upgrade) makes it by itself.
    #[must_use]
    pub fn schema() -> Schema {
        Schema::new("turevia_tenants", &[&TENANTS])
    }

    /// Yeni kurum. `address` adresteki kısa adıdır: küçük harf, rakam ve tire; başka kurumda
    /// kullanılamaz. Kurumların veritabanı ayrıysa ardından [`upgrade`](Self::upgrade) çağrılır ve yeni
    /// kurumun tabloları kurulur.\
    /// A new tenant. `address` is its short name in the address: small letters, digits and hyphens; it
    /// cannot be used by another tenant. If the tenants have separate databases
    /// [`upgrade`](Self::upgrade) is called afterwards and makes the tables of the new tenant.
    ///
    /// # Errors
    ///
    /// Adres kurala uymuyorsa, kullanılıyorsa veya ad boşsa; sütunun adı hatadadır.\
    /// If the address does not follow the rule or is in use, or if the name is empty; the name of the
    /// column is in the error.
    pub async fn add(&self, address: &str, name: &str) -> Result<Tenant> {
        let tenant = Tenant {
            id: Id::new(),
            address: checked(address)?,
            name: filled(name)?,
            open: true,
        };
        let row = TENANTS.insert().set(&ID, tenant.id);
        let row = row
            .set(&ADDRESS, tenant.address.clone())
            .set(&NAME, tenant.name.clone());
        self.db.run(&row.set(&ADDED, Stamp::now())).await?;
        Ok(tenant)
    }

    /// Kurumun adresini ve adını değiştirir; kayıtları yerinde kalır.\
    /// Changes the address and the name of a tenant; its records stay where they are.
    ///
    /// # Errors
    ///
    /// [`add`](Self::add) gibi; kurum yoksa da.\
    /// Like [`add`](Self::add); also if there is no such tenant.
    pub async fn change(&self, tenant: Id, address: &str, name: &str) -> Result<()> {
        let change = TENANTS.update(ID.is(tenant));
        let change = change.set(&ADDRESS, checked(address)?);
        self.db.run(&change.set(&NAME, filled(name)?)).await?;
        Ok(())
    }

    /// Kurumu açar veya kapatır. Kapalı kurumun kayıtları durur ama adına çalışılamaz; yalnız
    /// [`Across::Support`] ile bakılır.\
    /// Opens or closes a tenant. The records of a closed tenant stay but nothing can be done in its name;
    /// it is looked at only with [`Across::Support`].
    ///
    /// # Errors
    ///
    /// Kurum yoksa veya veritabanına ulaşılamazsa.\
    /// If there is no such tenant or the database cannot be reached.
    pub async fn set_open(&self, tenant: Id, open: bool) -> Result<()> {
        let change = TENANTS.update(ID.is(tenant)).set(&OPEN, open);
        self.db.run(&change).await.map(|_| ())
    }

    /// Kurulumdaki bütün kurumlar, kapalı olanlar da; adres sırasıyla. Yalnız listeleri verir, kayıtlarına
    /// ulaştırmaz.\
    /// All tenants of the installation, including the closed ones, in the order of their addresses. It
    /// gives only the list and does not reach their records.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn all(&self) -> Result<Vec<Tenant>> {
        let rows = self.db.read(&TENANTS.select().up(&ADDRESS)).await?;
        Ok(rows.iter().map(read).collect())
    }

    /// Numaraları verilen kurumlar; kapalı olanlar da. Kişinin üye olduğu kurumları listelemek içindir.\
    /// The tenants with the given numbers, including the closed ones. It is for listing the tenants a person
    /// is a member of.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn some(&self, ids: &[Id]) -> Result<Vec<Tenant>> {
        let mut all = Vec::new();
        // Bir komuta sığacak kadar parça parça okunur.
        // They are read in parts that fit into one command.
        for part in ids.chunks(500) {
            let part = ID.is_one_of(part.iter().copied());
            let part = TENANTS.select().filter(part).up(&ADDRESS);
            all.extend(self.db.read(&part).await?.iter().map(read));
        }
        Ok(all)
    }

    /// Bir kurum adına erişim açar. Kurumun kaydı her seferinde veritabanından okunur; böylece kapatılan
    /// kurum hemen erişilmez olur.\
    /// Opens an access in the name of a tenant. The record of the tenant is read from the database every
    /// time, so a closed tenant cannot be reached right away.
    ///
    /// # Errors
    ///
    /// Kurum yoksa veya kapalıysa aynı “bulunamadı” hatası; veritabanına ulaşılamazsa veya destek açılışı
    /// [`watched`](Self::watched) ile yazılamazsa da hata.\
    /// The same “not found” error if there is no such tenant or it is closed; also an error if the
    /// database cannot be reached or an opening for support cannot be written with
    /// [`watched`](Self::watched).
    pub async fn open(&self, across: Across<'_>) -> Result<TenantDb> {
        let way = match across {
            Across::Address(_) => "address",
            Across::Record(_) => "record",
            Across::Support { .. } => "support",
        };
        let one = match across {
            Across::Address(address) => ADDRESS.is(plain(address)),
            Across::Record(tenant) | Across::Support { tenant, .. } => ID.is(tenant),
        };
        let found = self.db.first(&TENANTS.select().filter(one)).await?;
        let closed_too = matches!(across, Across::Support { .. });
        let found = found.as_ref().map(read);
        let Some(tenant) = found.filter(|tenant| tenant.open || closed_too) else {
            return Err(Error::new(Kind::NotFound, "no such open tenant"));
        };
        let db = TenantDb::new(self.place(&tenant)?, tenant);
        let tenant = db.tenant().id();
        if let Across::Support { who, reason, .. } = across {
            tracing::info!(%tenant, way, who, reason, "a tenant was opened");
            if let Some(watch) = &self.watch {
                let (db, who, reason) = (db.clone(), who.to_owned(), reason.to_owned());
                watch(Opening { db, who, reason }).await?;
            }
        } else {
            tracing::debug!(%tenant, way, "a tenant was opened");
        }
        Ok(db)
    }

    /// Kurum ayrımı istemeyen uygulamanın tek kurumu. Yoksa verilen adla eklenir; sonra hep aynı kurum
    /// gelir.\
    /// The single tenant of an app that does not want to separate tenants. It is added with the given name
    /// if there is none; afterwards the same tenant always comes.
    ///
    /// ```
    /// use turevia_db::Tenants;
    ///
    /// # #[tokio::main(flavor = "current_thread")]
    /// # async fn main() -> Result<(), Box<dyn std::error::Error>> {
    /// # let db = turevia_sqlite::memory();
    /// # Tenants::schema().upgrade(&db).await?;
    /// let own = Tenants::shared(&db).only("Kuzey Ltd.").await?;
    /// assert_eq!(own.tenant().name(), "Kuzey Ltd.");
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// Kurulumda birden çok kurum varsa veya veritabanına ulaşılamazsa.\
    /// If there are several tenants in the installation or the database cannot be reached.
    pub async fn only(&self, name: &str) -> Result<TenantDb> {
        if self.all().await?.is_empty() {
            match self.add("main", name).await {
                // İkinci sunucu aynı anda açılmış ve kurumu o eklemiş olabilir.
                // A second server may have started at the same time and added the tenant.
                Err(error) if error.kind() != Kind::AlreadyExists => return Err(error),
                _ => {}
            }
        }
        match self.all().await?.as_slice() {
            [one] => self.open(Across::Record(one.id)).await,
            _ => Err(Error::wrong("the installation has more than one tenant")),
        }
    }

    /// Kurumların listesinin durduğu veritabanı.\
    /// The database where the list of tenants is.
    #[cfg(feature = "suite")]
    pub(crate) fn list(&self) -> Db {
        self.db.clone()
    }

    /// Kurumun kayıtlarının durduğu veritabanı.\
    /// The database where the records of the tenant are.
    fn place(&self, tenant: &Tenant) -> Result<Db> {
        let Some(own) = &self.own else {
            return Ok(self.db.clone());
        };
        let mut opened = own.opened.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(db) = opened.get(&tenant.id) {
            return Ok(db.clone());
        }
        let db = (own.open)(tenant)?;
        opened.insert(tenant.id, db.clone());
        Ok(db)
    }

    /// Uygulamanın tablolarının durduğu bütün veritabanları.\
    /// All databases where the tables of the app are.
    pub(crate) async fn places(&self) -> Result<Vec<(Option<Tenant>, Result<Db>)>> {
        if self.own.is_none() {
            return Ok(vec![(None, Ok(self.db.clone()))]);
        }
        let all = self.all().await?.into_iter();
        let place = |tenant| {
            let db = self.place(&tenant);
            (Some(tenant), db)
        };
        Ok(all.map(place).collect())
    }

    /// Kurumların listesini ve verilen tabloları beklenen sürüme getirir; yöneticinin çalıştırdığı komuttan
    /// çağrılır. Veritabanları ayrıysa bütün kurumlar sırayla gezilir: biri güncellenemezse ötekiler sürer
    /// ve hangisinin neden kaldığı sonuçta görünür. Yeniden çalıştırılınca yalnız kalanlar güncellenir.\
    /// Brings the list of tenants and the given tables to the expected version; it is called from a command
    /// the administrator runs. If the databases are separate all tenants are gone through one after
    /// another: if one cannot be updated the others go on, and the result shows which one was left and why.
    /// When it is run again only the remaining ones are updated.
    ///
    /// # Errors
    ///
    /// Kurumların listesi güncellenemez veya okunamazsa.\
    /// If the list of tenants cannot be updated or read.
    pub async fn upgrade(&self, schema: &Schema) -> Result<Vec<TenantUpgrade>, Stop> {
        Self::schema().upgrade(&self.db).await?;
        let mut all = Vec::new();
        for (tenant, db) in self.places().await? {
            let done = match db {
                Ok(db) => schema.upgrade(&db).await,
                Err(error) => Err(error.into()),
            };
            all.push(TenantUpgrade { tenant, done });
        }
        Ok(all)
    }

    /// Hangi kurumun veritabanının hangi sürümde olduğu.\
    /// Which version the database of each tenant is at.
    ///
    /// # Errors
    ///
    /// Kurumların listesi okunamazsa.\
    /// If the list of tenants cannot be read.
    pub async fn versions(&self, schema: &Schema) -> Result<Vec<TenantVersion>> {
        let mut all = Vec::new();
        for (tenant, db) in self.places().await? {
            let version = match db {
                Ok(db) => schema.found(&db).await,
                Err(error) => Err(error),
            };
            all.push(TenantVersion { tenant, version });
        }
        Ok(all)
    }
}

fn read(row: &Row) -> Tenant {
    Tenant {
        id: row.get(&ID),
        address: row.get(&ADDRESS),
        name: row.get(&NAME),
        open: row.get(&OPEN),
    }
}

/// Adreste büyük küçük harf ayrılmaz.\
/// Capitals make no difference in an address.
fn plain(address: &str) -> String {
    address.trim().to_ascii_lowercase()
}

fn checked(address: &str) -> Result<String> {
    let address = plain(address);
    let refuse = |code| {
        let error = turevia_validation::Error::new(code);
        Err(Error::refused(ADDRESS.name(), error))
    };
    let sign = |one: u8| one.is_ascii_lowercase() || one.is_ascii_digit() || one == b'-';
    if address.is_empty() {
        return refuse(Code::Required);
    }
    let edge = address.starts_with('-') || address.ends_with('-');
    if address.len() > 63 || edge || !address.bytes().all(sign) {
        return refuse(Code::NotAccepted);
    }
    Ok(address)
}

fn filled(name: &str) -> Result<String> {
    let name = name.trim();
    if name.is_empty() {
        let error = turevia_validation::Error::new(Code::Required);
        return Err(Error::refused(NAME.name(), error));
    }
    Ok(name.to_owned())
}
