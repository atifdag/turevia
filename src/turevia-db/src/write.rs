use crate::column::About;
use crate::sql::{Script, whole};
use crate::{AnyColumn, Bind, Column, Error, Filter, Result, Stored, Table, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Action {
    Insert,
    Update,
    UpdateAll,
    Delete,
    DeleteAll,
}

/// Kayıt ekleyen, değiştiren veya silen iş. [`Table::insert`], [`Table::update`] ve
/// [`Table::delete`] ile başlar, [`Db::run`](crate::Db::run) ile yapılır.\
/// Work that adds, changes or deletes records. It starts with [`Table::insert`], [`Table::update`]
/// and [`Table::delete`] and is done with [`Db::run`](crate::Db::run).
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
pub struct Write {
    pub(crate) table: Table,
    pub(crate) action: Action,
    pub(crate) filter: Filter,
    pub(crate) version: Option<i64>,
    sets: Vec<(About, Set)>,
}

#[derive(Debug, Clone)]
enum Set {
    To(Value),
    Add(i64),
}

impl Write {
    pub(crate) const fn new(table: Table, action: Action, filter: Filter) -> Self {
        Self {
            table,
            action,
            filter,
            version: None,
            sets: Vec::new(),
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
    fn whole(&self) -> Result<Vec<(String, Bind)>> {
        self.known()?;
        let mut all = Vec::new();
        for column in self.table.now() {
            let given = self
                .sets
                .iter()
                .rev()
                .find(|(one, _)| one.name == column.name);
            let value = match given {
                Some((_, Set::To(value))) => value.clone(),
                Some((_, Set::Add(by))) => Value::Number(*by),
                None => column.default.map_or(Value::Empty, |fixed| fixed.value()),
            };
            let bind = column.checked(value)?;
            let beside = column.beside(&bind.value);
            all.push((column.name.to_owned(), bind));
            all.extend(beside);
        }
        Ok(all)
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
            values.push(row.whole()?);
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
            1 + usize::from(column.searched.is_some()) + usize::from(column.sorted.is_some())
        };
        self.table.now().map(beside).sum()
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
                for (column, set) in &self.sets {
                    match set {
                        Set::To(value) => {
                            let bind = column.checked(value.clone())?;
                            let beside = column.beside(&bind.value);
                            all.push((column.name.to_owned(), bind, false));
                            all.extend(beside.into_iter().map(|(name, bind)| (name, bind, false)));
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
        let filter = self.seen()?;
        if !filter.is_open() {
            script.push(" WHERE ");
            filter.write(script);
        }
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
