use std::fmt;

use crate::column::{About, check_name};
use crate::write::{Action, Write};
use crate::{AnyColumn, Filter, Select};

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
pub struct Table {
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

impl Table {
    /// Tablonun adı ve sütunları; ilk sütun anahtardır.\
    /// The name and the columns of a table; the first column is the key.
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
            name,
            columns,
            key: None,
            indexes: &[],
            since: 0,
            until: None,
        }
    }

    /// Anahtar birden çok sütundan oluşur; iki tabloyu birbirine bağlayan tabloda kullanılır.\
    /// The key is made of several columns; it is used in a table that ties two tables together.
    #[must_use]
    pub const fn key(mut self, columns: &'static [&'static str]) -> Self {
        self.key = Some(columns);
        self
    }

    /// Tablonun dizinleri. `unique` ve `links` verilen sütunların dizini kendiliğinden vardır.\
    /// The indexes of the table. Columns given `unique` and `links` have an index by themselves.
    #[must_use]
    pub const fn indexes(mut self, indexes: &'static [Index]) -> Self {
        self.indexes = indexes;
        self
    }

    /// Tablonun eklendiği sürüm.\
    /// The version the table was added in.
    #[must_use]
    pub const fn since(mut self, version: u32) -> Self {
        self.since = version;
        self
    }

    /// Tablonun çıkarıldığı sürüm; kayıtları da silinir.\
    /// The version the table was taken out in; its records are deleted too.
    #[must_use]
    pub const fn until(mut self, version: u32) -> Self {
        self.until = Some(version);
        self
    }

    /// Tablonun adı.\
    /// The name of the table.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// Kayıtları okuyan sorgu; koşul verilmezse hepsi gelir.\
    /// A query that reads records; all of them come if no condition is given.
    pub fn select(&self) -> Select {
        Select::new(*self)
    }

    /// Yeni kayıt ekler.\
    /// Adds a new record.
    pub fn insert(&self) -> Write {
        Write::new(*self, Action::Insert, Filter::all([]))
    }

    /// Koşulun gösterdiği tek kaydı değiştirir; kayıt yoksa “bulunamadı” hatası döner.\
    /// Changes the single record the condition points to; if there is none, a “not found” error
    /// returns.
    pub fn update(&self, one: Filter) -> Write {
        Write::new(*self, Action::Update, one)
    }

    /// Koşula uyan bütün kayıtları değiştirir; hiç kayıt olmaması hata değildir.\
    /// Changes all records that fit the condition; having no record is not an error.
    pub fn update_all(&self, filter: Filter) -> Write {
        Write::new(*self, Action::UpdateAll, filter)
    }

    /// Koşulun gösterdiği tek kaydı siler; kayıt yoksa “bulunamadı” hatası döner.\
    /// Deletes the single record the condition points to; if there is none, a “not found” error
    /// returns.
    pub fn delete(&self, one: Filter) -> Write {
        Write::new(*self, Action::Delete, one)
    }

    /// Koşula uyan bütün kayıtları siler.\
    /// Deletes all records that fit the condition.
    pub fn delete_all(&self, filter: Filter) -> Write {
        Write::new(*self, Action::DeleteAll, filter)
    }

    /// Yazı, [`searched`](crate::Column::searched) sütunlarından birinde geçiyor; listenin arama
    /// kutusu bununla çalışır. Boş yazı bütün kayıtları getirir.\
    /// The text occurs in one of the [`searched`](crate::Column::searched) columns; the search box of
    /// a list works with it. An empty text brings all records.
    pub fn search(&self, text: &str) -> Filter {
        if text.trim().is_empty() {
            return Filter::all([]);
        }
        let searched = self.now().filter(|column| column.searched.is_some());
        Filter::any(searched.map(|column| column.find(text, false)))
    }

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
}

impl fmt::Debug for Table {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Table({})", self.name)
    }
}
