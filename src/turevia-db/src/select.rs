use std::marker::PhantomData;
use std::sync::Arc;

use crate::column::{About, Around};
use crate::sql::{Script, whole};
use crate::table::{Plan, TENANT};
use crate::{
    AnyColumn, Column, Common, Filter, Id, Keyring, Result, Scope, Stored, Tenanted, Value,
};

/// Bir tablonun kayıtlarını okuyan sorgu.\
/// A query that reads the records of a table.
///
/// ```
/// use turevia_db::{Column, Id, Table};
/// use turevia_locale::Locale;
///
/// const ID: Column<Id> = Column::new("id");
/// const NAME: Column<String> = Column::text("name", 120).searched().sorted(Locale::TURKISH);
/// const CUSTOMERS: Table = Table::new("customers", &[&ID, &NAME]);
///
/// // Aranan addaki müşterilerin ikinci sayfası, 20'şer.
/// // The second page of the customers with the searched name, 20 at a time.
/// let page = CUSTOMERS.select().filter(CUSTOMERS.search("ada")).up(&NAME).page(2, 20);
/// # let _ = page;
/// ```
#[derive(Debug, Clone)]
#[must_use]
pub struct Select<S: Scope = Common> {
    pub(crate) table: Plan,
    pub(crate) filter: Filter,
    /// Sorgunun adına yapıldığı kurum.\
    /// The tenant in whose name the query is made.
    owner: Option<Id>,
    order: Vec<(About, bool)>,
    only: Option<Vec<About>>,
    part: Option<(u64, u64)>,
    scope: PhantomData<S>,
}

impl Select<Tenanted> {
    /// Sorguyu bir kurumun kayıtlarıyla sınırlar.\
    /// Limits the query to the records of a tenant.
    pub(crate) fn of(&self, tenant: Id) -> Select {
        Select {
            table: self.table,
            filter: self.filter.clone(),
            owner: Some(tenant),
            order: self.order.clone(),
            only: self.only.clone(),
            part: self.part,
            scope: PhantomData,
        }
    }
}

impl Select {
    /// Kurumu daha önce belli olmuş sorgu.\
    /// A query whose tenant was set before.
    pub(crate) fn owned(table: Plan, owner: Option<Id>) -> Self {
        Self {
            owner,
            ..Self::new(table)
        }
    }
}

impl<S: Scope> Select<S> {
    pub(crate) fn new(table: Plan) -> Self {
        Self {
            table,
            filter: Filter::all([]),
            owner: None,
            order: Vec::new(),
            only: None,
            part: None,
            scope: PhantomData,
        }
    }

    /// Koşul ekler; önceki koşullar da geçerli kalır.\
    /// Adds a condition; the earlier ones stay valid too.
    pub fn filter(mut self, filter: Filter) -> Self {
        self.filter = self.filter.and(filter);
        self
    }

    /// Küçükten büyüğe sıralar. Birden çok kez verilirse ilki önce gelir; boşlar hep sondadır. Aynı
    /// değerdeki kayıtların sırası anahtarla belirlenir, böylece sayfalar arasında kayıt kaybolmaz.\
    /// Sorts from small to large. If given several times the first one comes first; empty ones are
    /// always last. The order of records with the same value is set by the key, so that no record is
    /// lost between pages.
    pub fn up<T: Stored>(self, column: &Column<T>) -> Self {
        self.sort(column, false)
    }

    /// Büyükten küçüğe sıralar.\
    /// Sorts from large to small.
    pub fn down<T: Stored>(self, column: &Column<T>) -> Self {
        self.sort(column, true)
    }

    /// Türü bilinmeyen bir sütuna göre sıralar; `down` ise büyükten küçüğe.\
    /// Sorts by a column whose type is not known; from large to small if `down`.
    ///
    /// # Panics
    ///
    /// Sütun şifreliyse durur; şifreli değerin sırası yoktur.\
    /// Stops if the column is sealed; an encrypted value has no order.
    pub fn sort(mut self, column: &dyn AnyColumn, down: bool) -> Self {
        let column = column.about();
        assert!(
            !column.sealed,
            "şifreli `{}` sütununa göre sıralanmaz",
            column.name
        );
        // Aynı sütun ikinci kez verilirse sıraya etkisi yoktur; SQL Server bunu kabul da etmez.
        // A column given a second time has no effect on the order, and SQL Server does not accept it.
        if !self.order.iter().any(|(one, _)| one.name == column.name) {
            self.order.push((column, down));
        }
        self
    }

    /// Yalnız bu sütunlar okunur; büyük kayıtta listeyi hızlandırır.\
    /// Only these columns are read; it speeds up a list of large records.
    pub fn only(mut self, columns: &[&dyn AnyColumn]) -> Self {
        self.only = Some(columns.iter().map(|column| column.about()).collect());
        self
    }

    /// 1'den başlayan sayfa ve sayfadaki kayıt sayısı.\
    /// The page, starting from 1, and the number of records on a page.
    pub fn page(self, page: u64, size: u64) -> Self {
        self.part(page.saturating_sub(1).saturating_mul(size), size)
    }

    /// İlk kayıtlar.\
    /// The first records.
    pub fn first(self, count: u64) -> Self {
        self.part(0, count)
    }

    /// Atlanacak ve okunacak kayıt sayısı.\
    /// How many records to skip and how many to read.
    pub fn part(mut self, skip: u64, take: u64) -> Self {
        self.part = Some((skip, take));
        self
    }

    /// Okunan sütunlar. Şifreli değer kaydın anahtarı olmadan açılmaz; anahtar istenmediyse de okunur.\
    /// The columns that are read. A sealed value does not open without the key of the record; the key is read
    /// even if it was not asked for.
    pub(crate) fn columns(&self) -> Vec<About> {
        let mut all = self
            .only
            .clone()
            .unwrap_or_else(|| self.table.now().collect());
        if all.iter().any(|column| column.sealed) {
            let keys = self.table.keys();
            let keys = keys.into_iter().filter_map(|key| self.table.find(key));
            let owner = (self.table.owned && self.owner.is_none()).then(|| TENANT.about());
            for column in keys.chain(owner) {
                if !all.iter().any(|one| one.name == column.name) {
                    all.push(column);
                }
            }
        }
        all
    }

    /// Okunan satırlardaki şifreli değerleri açar.\
    /// Opens the sealed values in the rows that were read.
    pub(crate) fn open(&self, rows: &mut [Row], keys: Option<&Keyring>) -> Result<()> {
        let columns = self.columns();
        let sealed = columns.iter().enumerate().filter(|(_, one)| one.sealed);
        let sealed: Vec<_> = sealed.collect();
        if sealed.is_empty() {
            return Ok(());
        }
        for row in rows {
            let given = |name: &str| row.value(name).cloned().unwrap_or(Value::Empty);
            let record: Vec<Value> = self.table.keys().into_iter().map(given).collect();
            let owner = self.owner.or_else(|| match row.value(TENANT.name()) {
                Some(Value::Id(owner)) => Some(*owner),
                _ => None,
            });
            let table = self.table.name;
            let around = Around { keys, table, owner };
            for (at, column) in &sealed {
                if let Value::Bytes(bytes) = &row.values[*at] {
                    row.values[*at] = around.keys()?.open(&around.place(column, &record), bytes)?;
                }
            }
        }
        Ok(())
    }

    fn head(&self, script: &mut Script<'_>, what: &str) {
        script.push("SELECT ");
        script.push(what);
        script.push(" FROM ");
        script.name(self.table.name);
        within(&self.table, &self.filter, self.owner, script);
    }

    pub(crate) fn write(&self, script: &mut Script<'_>) {
        let quote = |column: &About| script.dialect.quote(column.name);
        let columns: Vec<_> = self.columns().iter().map(quote).collect();
        self.head(script, &columns.join(", "));
        let mut order = Vec::new();
        for (column, down) in &self.order {
            let quoted = script.dialect.quote(column.name);
            if let Some((_, _)) = column.sorted {
                let sort = script.dialect.quote(&column.sort_name());
                order.push(script.dialect.order(&sort, *down, column.optional));
                order.push(script.dialect.order(&quoted, *down, false));
            } else {
                order.push(script.dialect.order(&quoted, *down, column.optional));
            }
        }
        let keys = self.table.keys();
        let chosen = |name: &&str| !self.order.iter().any(|(column, _)| column.name == *name);
        if self.part.is_some() || !self.order.is_empty() {
            let down = self.order.last().is_some_and(|(_, down)| *down);
            for name in keys.into_iter().filter(chosen) {
                let quoted = script.dialect.quote(name);
                order.push(script.dialect.order(&quoted, down, false));
            }
        }
        if !order.is_empty() {
            script.push(" ORDER BY ");
            script.push(&order.join(", "));
        }
        if let Some((skip, take)) = self.part {
            let (skip, take) = (script.place(whole(skip)), script.place(whole(take)));
            let part = script.dialect.part(&skip, &take);
            script.push(" ");
            script.push(&part);
        }
    }

    /// Koşula uyan kayıtların sayısı; `most` verilirse ondan fazlası sayılmaz.\
    /// The number of records that fit the condition; if `most` is given no more than that are
    /// counted.
    pub(crate) fn count(&self, script: &mut Script<'_>, most: Option<u64>) {
        let Some(most) = most else {
            return self.head(script, &script.dialect.count());
        };
        let key = self.table.keys()[0];
        let key = script.dialect.quote(key);
        script.push("SELECT ");
        script.push(&script.dialect.count());
        script.push(" FROM (");
        self.head(script, &key);
        script.push(" ORDER BY ");
        script.push(&key);
        script.push(" ");
        let (skip, take) = (script.place(whole(0)), script.place(whole(most)));
        let part = script.dialect.part(&skip, &take);
        script.push(&part);
        script.push(") AS counted");
    }
}

/// Koşulu yazar; kurum belliyse öteki koşullar ne olursa olsun yalnız onun kayıtları kalır.\
/// Writes the condition; if the tenant is known only its records remain whatever the other conditions
/// are.
pub(crate) fn within(table: &Plan, filter: &Filter, owner: Option<Id>, script: &mut Script<'_>) {
    script.around.table = table.name;
    script.around.owner = owner;
    if let Some(owner) = owner {
        script.push(" WHERE ");
        TENANT.is(owner).write(script);
        if !filter.is_open() {
            script.push(" AND (");
            filter.write(script);
            script.push(")");
        }
    } else if !filter.is_open() {
        script.push(" WHERE ");
        filter.write(script);
    }
}

/// Okunan bir kayıt.\
/// A record that was read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub(crate) names: Arc<[&'static str]>,
    pub(crate) values: Vec<Value>,
}

impl Row {
    /// Sütunun değeri.\
    /// The value of a column.
    ///
    /// ```
    /// use turevia_db::{Column, Id, Row};
    ///
    /// const ID: Column<Id> = Column::new("id");
    /// const NAME: Column<String> = Column::text("name", 120);
    ///
    /// struct Customer {
    ///     id: Id,
    ///     name: String,
    /// }
    ///
    /// impl From<&Row> for Customer {
    ///     fn from(row: &Row) -> Self {
    ///         Self { id: row.get(&ID), name: row.get(&NAME) }
    ///     }
    /// }
    /// ```
    ///
    /// # Panics
    ///
    /// Sütun sorguda okunmadıysa veya duran değer türüne uymuyorsa durur; ikisi de kodun hatasıdır.\
    /// Stops if the column was not read by the query or the value that stands there does not fit its
    /// type; both are errors of the code.
    #[must_use]
    pub fn get<T: Stored>(&self, column: &Column<T>) -> T {
        let name = column.name();
        let Some(value) = self.value(name) else {
            panic!("{name} sütunu bu sorguda okunmadı");
        };
        let Some(value) = T::read(value.clone()) else {
            panic!("{name} sütunundaki değer türüne uymuyor");
        };
        value
    }

    /// Adı verilen sütunun değeri; sütun okunmadıysa `None`.\
    /// The value of the named column; `None` if the column was not read.
    #[must_use]
    pub fn value(&self, name: &str) -> Option<&Value> {
        let at = self.names.iter().position(|one| *one == name)?;
        self.values.get(at)
    }
}
