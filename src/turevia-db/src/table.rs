use std::fmt;
use std::marker::PhantomData;

use crate::column::{About, check_name};
use crate::write::{Action, Write};
use crate::{AnyColumn, Column, Common, Filter, Id, Scope, Select, Tenanted, Type};

/// Bir tablonun tek tanımı. Tablo bundan oluşturulur, sonraki sürümlerde bundan değiştirilir ve
/// sorgular bundan kurulur. İlk sütun anahtardır.\
/// The single definition of a table. The table is made from it, changed from it in later versions,
/// and queries are built from it. The first column is the key.
///
/// ```
/// use turevia_db::{Column, Id, Index, Table};
///
/// const ID: Column<Id> = Column::new("id");
/// const NAME: Column<String> = Column::text("name", 120).searched();
/// const CITY: Column<Option<String>> = Column::text("city", 60);
///
/// const CUSTOMERS: Table =
///     Table::new("customers", &[&ID, &NAME, &CITY]).indexes(&[Index::on(&["city", "name"])]);
/// # let _ = CUSTOMERS;
/// ```
#[derive(Clone, Copy)]
pub struct Table<S: Scope = Common> {
    pub(crate) plan: Plan,
    scope: PhantomData<S>,
}

/// Kayıtları kurumlara ait olan tablo. Her satır kurumunu taşır; bu sütunu siz yazmazsınız, tanıma da
/// eklemezsiniz. Kayıtlara yalnız bir kurum adına açılan [`TenantDb`](crate::TenantDb) ile ulaşılır;
/// kurumu belli olmayan sorgu derlenmez./// A table whose records belong to tenants. Every row carries its tenant; you neither write that
/// column nor add it to the definition. The records are reached only with a
/// [`TenantDb`](crate::TenantDb) opened in the name of a tenant; a query without a tenant does not
/// compile.
///
/// Tek olması istenen değer kurumun içinde tektir; iki kurum aynı e-postayı kullanabilir. Anahtarı
/// [`Id`] olmayan tabloda anahtar da öyledir. `Id` ise bütün kurulumda tektir ve sunucuda üretilir;
/// kullanıcıdan alınmaz./// A value that must be unique is unique within the tenant; two tenants can use the same e-mail. So is
/// the key in a table whose key is not an [`Id`]. An `Id` is unique in the whole installation and is
/// made on the server; it is not taken from the user.
///
/// ```
/// use turevia_db::{Column, Id, Result, TenantDb, TenantTable};
///
/// const ID: Column<Id> = Column::new("id");
/// const NAME: Column<String> = Column::text("name", 120);
/// const CUSTOMERS: TenantTable = TenantTable::new("customers", &[&ID, &NAME]);
///
/// // Yalnız bu kurumun müşterileri gelir; koşulu erişim ekler.
/// // Only the customers of this tenant come; the access adds the condition.
/// async fn names(db: &TenantDb) -> Result<Vec<String>> {
///     let rows = db.read(&CUSTOMERS.select().up(&NAME)).await?;
///     Ok(rows.iter().map(|row| row.get(&NAME)).collect())
/// }
/// # let _ = names;
/// ```
///
/// Kurumu belli olmayan okuma derlenmez:\
/// Reading without a tenant does not compile:
///
/// ```compile_fail,E0308
/// # use turevia_db::{Column, Db, Id, Result, Row, TenantTable};
/// # const ID: Column<Id> = Column::new("id");
/// # const CUSTOMERS: TenantTable = TenantTable::new("customers", &[&ID]);
/// async fn all(db: &Db) -> Result<Vec<Row>> {
///     db.read(&CUSTOMERS.select()).await
/// }
/// ```
pub type TenantTable = Table<Tenanted>;

/// Bir kaydın kurumunu tutan sütun.\
/// The column that holds the tenant of a record.
pub(crate) const TENANT: Column<Id> = Column::new("tenant_id");

/// Tablonun, kime ait olduğundan bağımsız tanımı.\
/// The definition of a table, whomever it belongs to.
#[derive(Clone, Copy)]
pub struct Plan {
    pub(crate) owned: bool,
    pub(crate) name: &'static str,
    pub(crate) columns: &'static [&'static dyn AnyColumn],
    pub(crate) key: Option<&'static [&'static str]>,
    pub(crate) indexes: &'static [Index],
    pub(crate) since: u32,
    pub(crate) until: Option<u32>,
}

/// Aramayı ve sıralamayı hızlandıran, istenirse değerlerin birlikte tek olmasını sağlayan dizin.\
/// An index that speeds up searching and sorting and, if wanted, makes the values unique together.
#[derive(Debug, Clone, Copy)]
pub struct Index {
    pub(crate) columns: &'static [&'static str],
    pub(crate) unique: bool,
    pub(crate) since: u32,
    pub(crate) until: Option<u32>,
}

impl Index {
    /// Verilen sütunların dizini.\
    /// An index of the given columns.
    #[must_use]
    pub const fn on(columns: &'static [&'static str]) -> Self {
        Self {
            columns,
            unique: false,
            since: 0,
            until: None,
        }
    }

    /// Sütunların değerleri birlikte tek olur. Biri boşsa kayıt sayılmaz.\
    /// The values of the columns are unique together. A record with an empty one does not count.
    #[must_use]
    pub const fn unique(columns: &'static [&'static str]) -> Self {
        let mut all = Self::on(columns);
        all.unique = true;
        all
    }

    /// Dizinin eklendiği sürüm.\
    /// The version the index was added in.
    #[must_use]
    pub const fn since(mut self, version: u32) -> Self {
        self.since = version;
        self
    }

    /// Dizinin çıkarıldığı sürüm.\
    /// The version the index was taken out in.
    #[must_use]
    pub const fn until(mut self, version: u32) -> Self {
        self.until = Some(version);
        self
    }

    pub(crate) fn name(&self, table: &str) -> String {
        let start = if self.unique { "uq" } else { "ix" };
        format!("{start}_{table}_{}", self.columns.join("_"))
    }
}

impl<S: Scope> Table<S> {
    /// Tablonun adı ve sütunları; ilk sütun anahtardır. Kuruma ait tablo `TenantTable::new` ile
    /// kurulur.\
    /// The name and the columns of a table; the first column is the key. A table that belongs to tenants
    /// is made with `TenantTable::new`.
    ///
    /// # Panics
    ///
    /// Ad kurala uymuyorsa veya sütun verilmediyse durur.\
    /// Stops if the name does not follow the rule or no column is given.
    #[must_use]
    pub const fn new(name: &'static str, columns: &'static [&'static dyn AnyColumn]) -> Self {
        check_name(name);
        assert!(!columns.is_empty(), "tablonun sütunu yok");
        Self {
            plan: Plan {
                owned: S::OWNED,
                name,
                columns,
                key: None,
                indexes: &[],
                since: 0,
                until: None,
            },
            scope: PhantomData,
        }
    }

    /// Anahtar birden çok sütundan oluşur; iki tabloyu birbirine bağlayan tabloda kullanılır.\
    /// The key is made of several columns; it is used in a table that ties two tables together.
    #[must_use]
    pub const fn key(mut self, columns: &'static [&'static str]) -> Self {
        self.plan.key = Some(columns);
        self
    }

    /// Tablonun dizinleri. `unique` ve `links` verilen sütunların dizini kendiliğinden vardır.\
    /// The indexes of the table. Columns given `unique` and `links` have an index by themselves.
    #[must_use]
    pub const fn indexes(mut self, indexes: &'static [Index]) -> Self {
        self.plan.indexes = indexes;
        self
    }

    /// Tablonun eklendiği sürüm.\
    /// The version the table was added in.
    #[must_use]
    pub const fn since(mut self, version: u32) -> Self {
        self.plan.since = version;
        self
    }

    /// Tablonun çıkarıldığı sürüm; kayıtları da silinir.\
    /// The version the table was taken out in; its records are deleted too.
    #[must_use]
    pub const fn until(mut self, version: u32) -> Self {
        self.plan.until = Some(version);
        self
    }

    /// Tablonun adı.\
    /// The name of the table.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.plan.name
    }

    /// Kayıtları okuyan sorgu; koşul verilmezse hepsi gelir.\
    /// A query that reads records; all of them come if no condition is given.
    pub fn select(&self) -> Select<S> {
        Select::new(self.plan)
    }

    /// Yeni kayıt ekler.\
    /// Adds a new record.
    pub fn insert(&self) -> Write<S> {
        Write::new(self.plan, Action::Insert, Filter::all([]))
    }

    /// Koşulun gösterdiği tek kaydı değiştirir; kayıt yoksa “bulunamadı” hatası döner.\
    /// Changes the single record the condition points to; if there is none, a “not found” error
    /// returns.
    pub fn update(&self, one: Filter) -> Write<S> {
        Write::new(self.plan, Action::Update, one)
    }

    /// Koşula uyan bütün kayıtları değiştirir; hiç kayıt olmaması hata değildir.\
    /// Changes all records that fit the condition; having no record is not an error.
    pub fn update_all(&self, filter: Filter) -> Write<S> {
        Write::new(self.plan, Action::UpdateAll, filter)
    }

    /// Koşulun gösterdiği tek kaydı siler; kayıt yoksa “bulunamadı” hatası döner.\
    /// Deletes the single record the condition points to; if there is none, a “not found” error
    /// returns.
    pub fn delete(&self, one: Filter) -> Write<S> {
        Write::new(self.plan, Action::Delete, one)
    }

    /// Koşula uyan bütün kayıtları siler.\
    /// Deletes all records that fit the condition.
    pub fn delete_all(&self, filter: Filter) -> Write<S> {
        Write::new(self.plan, Action::DeleteAll, filter)
    }

    /// Yazı, [`searched`](crate::Column::searched) sütunlarından birinde geçiyor; listenin arama
    /// kutusu bununla çalışır. Boş yazı bütün kayıtları getirir.\
    /// The text occurs in one of the [`searched`](crate::Column::searched) columns; the search box of
    /// a list works with it. An empty text brings all records.
    pub fn search(&self, text: &str) -> Filter {
        if text.trim().is_empty() {
            return Filter::all([]);
        }
        let searched = self.plan.now().filter(|column| column.searched.is_some());
        Filter::any(searched.map(|column| column.find(text, false)))
    }
}

impl<S: Scope> Table<S> {
    pub(crate) const fn of(plan: Plan) -> Self {
        let scope = PhantomData;
        Self { plan, scope }
    }
}

impl Plan {
    /// Bütün sütunlar, çıkarılmış olanlar da.\
    /// All columns, including those taken out.
    pub(crate) fn abouts(&self) -> impl Iterator<Item = About> + use<> {
        self.columns.iter().map(|column| column.about())
    }

    /// Son sürümde bulunan sütunlar.\
    /// The columns that are in the last version.
    pub(crate) fn now(&self) -> impl Iterator<Item = About> + use<> {
        self.abouts().filter(|column| column.until.is_none())
    }

    pub(crate) fn keys(&self) -> Vec<&'static str> {
        let first = self.columns[0].about().name;
        self.key.map_or_else(|| vec![first], <[_]>::to_vec)
    }

    pub(crate) fn find(&self, name: &str) -> Option<About> {
        self.abouts().find(|column| column.name == name)
    }

    /// Anahtarı, bütün kurulumda tek olan bir kayıt numarası mı?\
    /// Is its key a record number that is unique in the whole installation?
    pub(crate) fn has_id(&self) -> bool {
        let keys = self.keys();
        let id = |name: &str| self.find(name).is_some_and(|one| one.kind == Type::Id);
        keys.len() == 1 && id(keys[0])
    }

    /// Veritabanındaki anahtar. Kayıt numarası değilse kurum da anahtara girer; iki kurum aynı kodu
    /// kullanabilir.\
    /// The key in the database. If it is not a record number the tenant is part of it too; two tenants
    /// can use the same code.
    pub(crate) fn full_keys(&self) -> Vec<About> {
        let owner = (self.owned && !self.has_id()).then(|| TENANT.about());
        let own = self.keys().into_iter().filter_map(|key| self.find(key));
        owner.into_iter().chain(own).collect()
    }
}

impl<S: Scope> fmt::Debug for Table<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.plan.fmt(f)
    }
}

impl fmt::Debug for Plan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Table({})", self.name)
    }
}

/// Kime ait olursa olsun bir tablo; [`Schema::new`](crate::Schema::new) listesinde kullanılır.\
/// A table, whomever it belongs to; it is used in the list of [`Schema::new`](crate::Schema::new).
pub trait AnyTable: Sync + sealed::Sealed {
    #[doc(hidden)]
    fn plan(&self) -> Plan;
}

impl<S: Scope> AnyTable for Table<S> {
    fn plan(&self) -> Plan {
        self.plan
    }
}

mod sealed {
    pub trait Sealed {}
    impl<S: crate::Scope> Sealed for super::Table<S> {}
}
