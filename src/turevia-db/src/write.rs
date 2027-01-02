use std::marker::PhantomData;

use crate::column::{About, Around};
use crate::filter::{Node, Sign};
use crate::select::within;
use crate::sql::{Script, whole};
use crate::table::{Plan, TENANT};
use crate::{
    AnyColumn, Bind, Column, Common, Error, Filter, Id, Keyring, Result, Row, Scope, Select,
    Stored, Tenanted, Type, Value,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Action {
    Insert,
    Update,
    UpdateAll,
    Delete,
    DeleteAll,
}

/// Kayıt ekleyen, değiştiren veya silen iş. [`Table::insert`](crate::Table::insert),
/// [`Table::update`](crate::Table::update) ve [`Table::delete`](crate::Table::delete) ile başlar,
/// [`Db::run`](crate::Db::run) ile yapılır.\
/// Work that adds, changes or deletes records. It starts with
/// [`Table::insert`](crate::Table::insert), [`Table::update`](crate::Table::update) and
/// [`Table::delete`](crate::Table::delete) and is done with [`Db::run`](crate::Db::run).
///
/// ```
/// use turevia_db::{Column, Id, Table};
///
/// const ID: Column<Id> = Column::new("id");
/// const NAME: Column<String> = Column::text("name", 120);
/// const VERSION: Column<i64> = Column::version("version");
/// const CUSTOMERS: Table = Table::new("customers", &[&ID, &NAME, &VERSION]);
///
/// let id = Id::new();
/// let add = CUSTOMERS.insert().set(&ID, id).set(&NAME, "Ada");
/// // Kayıt okunduğunda sürümü 1'di; başkası değiştirdiyse yazılmaz.
/// // The version of the record was 1 when it was read; it is not written if someone changed it.
/// let rename = CUSTOMERS.update(ID.is(id)).version(1).set(&NAME, "Ada Brook");
/// # let _ = (add, rename);
/// ```
#[derive(Debug, Clone)]
#[must_use]
pub struct Write<S: Scope = Common> {
    pub(crate) table: Plan,
    pub(crate) action: Action,
    pub(crate) filter: Filter,
    pub(crate) version: Option<i64>,
    sets: Vec<(About, Set)>,
    /// İşin adına yapıldığı kurum.\
    /// The tenant in whose name the work is done.
    owner: Option<Id>,
    scope: PhantomData<S>,
}

#[derive(Debug, Clone)]
enum Set {
    To(Value),
    Add(i64),
}

impl Write<Tenanted> {
    /// İşi bir kurumun kayıtlarıyla sınırlar; eklenen kayıt o kurumun olur.\
    /// Limits the work to the records of a tenant; a record that is added belongs to that tenant.
    pub(crate) fn of(&self, tenant: Id) -> Write {
        Write {
            table: self.table,
            action: self.action,
            filter: self.filter.clone(),
            version: self.version,
            sets: self.sets.clone(),
            owner: Some(tenant),
            scope: PhantomData,
        }
    }
}

impl<S: Scope> Write<S> {
    pub(crate) const fn new(table: Plan, action: Action, filter: Filter) -> Self {
        Self {
            table,
            action,
            filter,
            version: None,
            sets: Vec::new(),
            owner: None,
            scope: PhantomData,
        }
    }

    /// Sütuna yazılacak değer. Boş kalabilen sütuna `None` da verilir.\
    /// The value to write to a column. `None` can be given too for a column that can stay empty.
    pub fn set<T: Stored>(self, column: &Column<T>, value: impl Into<T>) -> Self {
        self.put(column, value.into().write())
    }

    /// Türü bilinmeyen sütuna yazılacak değer; değer sütunun türüne uymalıdır.\
    /// The value to write to a column whose type is not known; it must fit the type of the column.
    pub fn put(mut self, column: &dyn AnyColumn, value: Value) -> Self {
        self.sets.push((column.about(), Set::To(value)));
        self
    }

    /// Sütundaki sayıya ekler; eksi sayı düşer. Önce okumak gerekmediği için aynı anda gelen iki
    /// istek birbirinin sonucunu silmez.\
    /// Adds to the number in the column; a negative number lowers it. Since it need not be read first,
    /// two requests at the same time do not wipe out each other's result.
    pub fn add(mut self, column: &Column<i64>, by: i64) -> Self {
        self.sets.push((column.about(), Set::Add(by)));
        self
    }

    /// Kayıt okunduğunda taşıdığı sürüm. Kaydı bu sırada başkası değiştirdiyse iş yapılmaz ve
    /// “başkası değiştirdi” hatası döner.\
    /// The version the record had when it was read. If someone else changed the record in the meantime
    /// the work is not done and a “changed by someone else” error returns.
    pub const fn version(mut self, version: i64) -> Self {
        self.version = Some(version);
        self
    }

    /// Eklenen kaydın bütün sütunları ve değerleri, yanında tutulanlarla.\
    /// All columns and values of the record being added, with those kept next to them.
    fn whole(&self, keys: Option<&Keyring>) -> Result<Vec<(String, Bind)>> {
        self.known()?;
        let around = self.around(keys);
        let record = self.record(None)?;
        let mut all = Vec::new();
        if let Some(owner) = self.owner {
            let (value, kind) = (Value::Id(owner), Type::Id);
            all.push((TENANT.name().to_owned(), Bind { value, kind }));
        }
        for column in self.table.now() {
            let value = self.given(column, None);
            let bind = column.checked(value)?;
            let beside = column.beside(&bind.value, &around)?;
            all.push((
                column.name.to_owned(),
                column.ready(bind, &around, &record)?,
            ));
            all.extend(beside);
        }
        Ok(all)
    }

    const fn around<'a>(&self, keys: Option<&'a Keyring>) -> Around<'a> {
        Around {
            keys,
            table: self.table.name,
            owner: self.owner,
        }
    }

    /// Yazılan kaydın anahtarı. Eklenen kayıtta verilen değerlerden, değişende koşuldan okunur; şifreli değer
    /// yoksa boştur.\
    /// The key of the record being written. It is read from the given values for a record that is added and
    /// from the condition for one that changes; it is empty if there is no sealed value.
    fn record(&self, filter: Option<&Filter>) -> Result<Vec<Value>> {
        let sealed = |column: &About| column.sealed;
        if !self.table.now().any(|column| sealed(&column)) {
            return Ok(Vec::new());
        }
        let keys = self.table.keys();
        let keys: Vec<About> = keys.iter().filter_map(|key| self.table.find(key)).collect();
        let Some(filter) = filter else {
            let given = |key: About| Ok(key.checked(self.given(key, None))?.value);
            return keys.into_iter().map(given).collect();
        };
        let set = |key: &&About| self.sets.iter().any(|(one, _)| one.name == key.name);
        let table = self.table.name;
        if let Some(key) = keys.iter().find(set) {
            let text = format!(
                "{table}.{} cannot change; sealed values are bound to it",
                key.name
            );
            return Err(Error::wrong(text));
        }
        let sealed =
            |(column, set): &&(About, Set)| column.sealed && !matches!(set, Set::To(Value::Empty));
        let Some((column, _)) = self.sets.iter().find(sealed) else {
            return Ok(Vec::new());
        };
        let own = keys.iter().map(|key| pinned(filter, key.name).cloned());
        own.collect::<Option<_>>().ok_or_else(|| {
            let text = format!(
                "{table}.{} is sealed; the record to change must be given by its key",
                column.name
            );
            Error::wrong(text)
        })
    }

    /// Sütunun yazıldıktan sonraki değeri. `old`, değişen kayıttaki değeridir; kayıt ekleniyorsa `None`.\
    /// The value of a column after the write. `old` is its value in the record being changed; `None` if a
    /// record is being added.
    pub(crate) fn given(&self, column: About, old: Option<&Value>) -> Value {
        let mut value = old.cloned();
        for (_, set) in self.sets.iter().filter(|(one, _)| one.name == column.name) {
            value = Some(match (set, old) {
                (Set::To(value), _) => value.clone(),
                (Set::Add(by), Some(Value::Number(old))) => Value::Number(old.saturating_add(*by)),
                // Boş sayıya eklemek veritabanında da boş kalır.
                // Adding to an empty number stays empty in the database too.
                (Set::Add(_), Some(_)) => Value::Empty,
                (Set::Add(by), None) => Value::Number(*by),
            });
        }
        let default = || column.default.map_or(Value::Empty, |fixed| fixed.value());
        value.unwrap_or_else(default)
    }

    fn known(&self) -> Result<()> {
        let table = self.table.name;
        for (column, _) in &self.sets {
            if !self.table.now().any(|one| one.name == column.name) {
                return Err(Error::wrong(format!(
                    "{table} has no column named {}",
                    column.name
                )));
            }
        }
        Ok(())
    }

    /// Aynı tabloya eklenen kayıtların komutu.\
    /// The command that adds records to the same table.
    pub(crate) fn insert(rows: &[Self], script: &mut Script<'_>) -> Result<()> {
        let mut values = Vec::with_capacity(rows.len());
        for row in rows {
            values.push(row.whole(script.around.keys)?);
        }
        let Some(first) = values.first() else {
            return Ok(());
        };
        script.push("INSERT INTO ");
        script.name(rows[0].table.name);
        script.push(" (");
        script.list(first, |script, (name, _)| script.name(name));
        script.push(") VALUES ");
        script.list(&values, |script, row| {
            script.push("(");
            script.list(row, |script, (_, bind)| script.bind(bind.clone()));
            script.push(")");
        });
        Ok(())
    }

    /// Bir kaydın kaç değer gönderdiği.\
    /// How many values a record sends.
    pub(crate) fn width(&self) -> usize {
        let beside = |column: About| {
            1 + usize::from(column.searched.is_some())
                + usize::from(column.sorted.is_some())
                + usize::from(column.matched.is_some())
        };
        usize::from(self.owner.is_some()) + self.table.now().map(beside).sum::<usize>()
    }

    pub(crate) fn write(&self, script: &mut Script<'_>) -> Result<()> {
        match self.action {
            Action::Insert => return Self::insert(std::slice::from_ref(self), script),
            Action::Update | Action::UpdateAll => {
                self.known()?;
                if self.sets.is_empty() {
                    return Err(Error::wrong("nothing to change was given"));
                }
                script.push("UPDATE ");
                script.name(self.table.name);
                script.push(" SET ");
                let mut all = Vec::new();
                let around = self.around(script.around.keys);
                let record = self.record(Some(&self.filter))?;
                for (column, set) in &self.sets {
                    match set {
                        Set::To(value) => {
                            let bind = column.checked(value.clone())?;
                            let beside = column.beside(&bind.value, &around)?;
                            let bind = column.ready(bind, &around, &record)?;
                            all.push((column.name.to_owned(), bind, false));
                            all.extend(beside.into_iter().map(|(name, bind)| (name, bind, false)));
                        }
                        Set::Add(_) if column.sealed => {
                            let text =
                                format!("nothing can be added to the sealed {}", column.name);
                            return Err(Error::wrong(text));
                        }
                        Set::Add(by) => {
                            let bind = column.checked(Value::Number(*by))?;
                            all.push((column.name.to_owned(), bind, true));
                        }
                    }
                }
                if let Some(version) = self.table.now().find(|column| column.version) {
                    all.push((version.name.to_owned(), whole(1), true));
                }
                script.list(&all, |script, (name, bind, add)| {
                    script.name(name);
                    script.push(" = ");
                    if *add {
                        script.name(name);
                        script.push(" + ");
                    }
                    script.bind(bind.clone());
                });
            }
            Action::Delete | Action::DeleteAll => {
                script.push("DELETE FROM ");
                script.name(self.table.name);
            }
        }
        within(&self.table, &self.seen()?, self.owner, script);
        Ok(())
    }

    /// Koşul, verildiyse kaydın sürümüyle birlikte.\
    /// The condition, with the version of the record if it was given.
    fn seen(&self) -> Result<Filter> {
        let Some(version) = self.version else {
            return Ok(self.filter.clone());
        };
        let Some(column) = self.table.now().find(|column| column.version) else {
            return Err(Error::wrong(format!(
                "{} has no version column",
                self.table.name
            )));
        };
        let same = Column::<i64>::version(column.name).is(version);
        Ok(self.filter.clone().and(same))
    }
}

/// Koşulun tek değere bağladığı sütunun değeri.\
/// The value of a column the condition ties to a single value.
fn pinned<'a>(filter: &'a Filter, name: &str) -> Option<&'a Value> {
    match &filter.0 {
        Node::Compare(one, Sign::Is, bind) if one == name => Some(&bind.value),
        Node::All(all) => all.iter().find_map(|filter| pinned(filter, name)),
        _ => None,
    }
}

impl Write {
    /// SQLite tekrar eden sütunu dizindeki bütün sütunlarla söyler; paketin eklediği kurum sütunu
    /// uygulamaya gösterilmez.\
    /// SQLite tells the repeated column with all columns of the index; the tenant column the package adds
    /// is not shown to the app.
    pub(crate) fn told(&self, error: Error) -> Error {
        let own = error.column_name().and_then(|name| {
            let rest = name.strip_prefix(TENANT.name())?.strip_prefix('_')?;
            self.owner.is_some().then(|| rest.to_owned())
        });
        let error = match own {
            Some(column) => error.column(column),
            None => error,
        };
        // Tekliği özet sütunu sağlar; uygulamaya değerin sütunu söylenir.
        // The digest column keeps the value unique; the app is told the column of the value.
        let mut name = error.column_name().unwrap_or_default().to_owned();
        for column in self.table.now().filter(|column| column.matched.is_some()) {
            name = name.replace(&column.match_name(), column.name);
        }
        if error.column_name().is_some_and(|told| told != name) {
            error.column(name)
        } else {
            error
        }
    }

    /// Anahtar değişirken aynı değerin eski anahtarla yazılmış ikinci kaydını arayan sorgular. Dizin yalnız
    /// özetleri karşılaştırır, aynı değerin iki anahtardaki özeti ise ayrıdır. `old`, değişen kaydın şimdiki
    /// hâlidir.\
    /// Queries that look for a second record of the same value written with an old key while the key is being
    /// changed. The index only compares digests, and the digests of the same value with two keys differ. `old`
    /// is the record being changed as it is now.
    pub(crate) fn twins(&self, old: Option<&Row>) -> Vec<(Select, &'static str)> {
        let table = self.table;
        let single = table.now().filter(|column| column.unique);
        let single = single.map(|column| vec![column.name]);
        let given = table.indexes.iter();
        let given = given.filter(|index| index.unique && index.until.is_none());
        let given = given.map(|index| index.columns.to_vec());
        let mut all = Vec::new();
        for names in single.chain(given) {
            let columns: Vec<About> = names.iter().filter_map(|name| table.find(name)).collect();
            let Some(sealed) = columns.iter().find(|column| column.matched.is_some()) else {
                continue;
            };
            let set = |column: &About| self.sets.iter().any(|(one, _)| one.name == column.name);
            if old.is_some() && !columns.iter().any(set) {
                continue;
            }
            let value = |column: &About| {
                let old = old.and_then(|row| row.value(column.name));
                column
                    .checked(self.given(*column, old))
                    .map(|bind| bind.value)
            };
            let values: Result<Vec<Value>> = columns.iter().map(value).collect();
            // Uymayan değeri yazma kendisi reddeder; boş değer tekliğe girmez.
            // A value that does not fit is refused by the write itself; an empty one does not count.
            let Some(values) = values.ok().filter(|all| !all.contains(&Value::Empty)) else {
                continue;
            };
            let same = columns.iter().zip(values);
            let same = Filter::all(same.map(|(column, value)| column.compare(Sign::Is, value)));
            let others = match old {
                Some(_) => same.and(self.filter.clone().not()),
                None => same,
            };
            all.push((Select::owned(table, self.owner).filter(others), sealed.name));
        }
        all
    }

    /// Koşulun gösterdiği kayıtlar, sürümüne bakılmadan.\
    /// The records the condition points to, without looking at their version.
    pub(crate) fn same(&self) -> Select {
        Select::owned(self.table, self.owner).filter(self.filter.clone())
    }

    /// Yazılan kayıtların aynı kurumda gösterdiği kayıtları bulan sorgular ve bulunması gereken sayılar.
    /// Veritabanının bağ kuralı yalnız kaydın var olduğuna bakar, kimin olduğuna bakmaz. Kaydın kurumu hiç
    /// değişmediği için önceden bakmak yeter; bu sırada silinen kaydı bağ kuralı yakalar.\
    /// Queries that find the records the written ones point to in the same tenant, and how many must be
    /// found. The link rule of the database only looks at whether the record exists, not at whose it is.
    /// Since the tenant of a record never changes, looking beforehand is enough; a record deleted in the
    /// meantime is caught by the link rule.
    pub(crate) fn links(rows: &[Self], most: usize) -> Vec<(Select, u64)> {
        let Some((first, owner)) = rows.first().and_then(|row| Some((row, row.owner?))) else {
            return Vec::new();
        };
        let mut all = Vec::new();
        for column in first.table.now() {
            let Some(link) = column.link.filter(|link| link.owned) else {
                continue;
            };
            let given = |name: &'static str| {
                rows.iter().filter_map(move |row| {
                    let set = row.sets.iter().rev().find(|(one, _)| one.name == name);
                    match set {
                        Some((_, Set::To(Value::Id(id)))) => Some(*id),
                        _ => None,
                    }
                })
            };
            let mut ids: Vec<Id> = given(column.name).collect();
            ids.sort_unstable();
            ids.dedup();
            let key = link.keys()[0];
            if link.name == first.table.name && first.action == Action::Insert {
                // Birlikte eklenen kayıtlar birbirini gösterebilir.
                // Records added together can point to each other.
                let mut own: Vec<Id> = given(key).collect();
                own.sort_unstable();
                ids.retain(|id| own.binary_search(id).is_err());
            }
            for part in ids.chunks(most.saturating_sub(1).clamp(1, 500)) {
                let filter = Column::<Id>::new(key).is_one_of(part.iter().copied());
                let found = Select::owned(*link, Some(owner)).filter(filter);
                all.push((found, part.len() as u64));
            }
        }
        all
    }
}
