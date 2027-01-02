use crate::select::Row;
use crate::write::Action;
use crate::{Error, Id, Result, Scope, Select, Type, Value, Write};

/// Bir yazmanın bir kayıtta ne yaptığı; değişiklik izi bundan yazılır. [`Write::change`] verir.\
/// What a write does to a record; the record of changes is written from it. [`Write::change`] gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Change {
    /// Tablonun adı.\
    /// The name of the table.
    pub table: &'static str,
    /// Kaydın anahtarı; birden çok sütunsa aralarında `/` bulunur.\
    /// The key of the record; if it has several columns there is a `/` between them.
    pub record: String,
    /// Kaydın ait olduğu kişi; tabloda [`Column::person`](crate::Column::person) sütunu yoksa `None`.\
    /// The person the record belongs to; `None` if the table has no
    /// [`Column::person`](crate::Column::person) column.
    pub person: Option<Id>,
    /// Ne yapıldığı.\
    /// What was done.
    pub kind: ChangeKind,
    /// Değeri gerçekten değişen sütunlar.\
    /// The columns whose value really changed.
    pub fields: Vec<FieldChange>,
}

/// Kayda ne yapıldığı.\
/// What was done to a record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeKind {
    /// Eklendi.\
    /// It was added.
    Added,
    /// Değiştirildi.\
    /// It was changed.
    Changed,
    /// Silindi.\
    /// It was deleted.
    Deleted,
}

/// Bir sütunun eski ve yeni değeri.\
/// The old and the new value of a column.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct FieldChange {
    /// Sütunun adı.\
    /// The name of the column.
    pub name: &'static str,
    /// Türü; kesirli sayının basamağı buradan bilinir.\
    /// Its type; the decimals of a number are known from it.
    pub kind: Type,
    /// Değeri gizli mi? Gizli değer hiçbir çıktıya yazılmaz.\
    /// Is its value secret? A secret value is not written to any output.
    pub secret: bool,
    /// Değeri bir kişiye mi ait? Kişinin verisi silinince bu değer de silinir.\
    /// Does its value belong to a person? This value is erased too when the data of the person is erased.
    pub personal: bool,
    /// Eski değer; eklenen kayıtta boştur.\
    /// The old value; it is empty in a record that is added.
    pub before: Value,
    /// Yeni değer; silinen kayıtta boştur.\
    /// The new value; it is empty in a record that is deleted.
    pub after: Value,
}

impl<S: Scope> Write<S> {
    /// Değişecek veya silinecek kayıtları okuyan sorgu; kayıt ekleniyorsa `None`.\
    /// The query that reads the records to be changed or deleted; `None` if a record is being added.
    #[must_use]
    pub fn before(&self) -> Option<Select<S>> {
        let reads = self.action != Action::Insert;
        reads.then(|| Select::new(self.table).filter(self.filter.clone()))
    }

    /// Yazmanın bir kayıttaki değişikliği. `before`, [`before`](Self::before) sorgusunun o kaydı okuduğu
    /// satırdır; kayıt ekleniyorsa `None` verilir. Sürüm sütunu, aynı kalan değerler ve eklenen veya silinen
    /// kaydın anahtarı sayılmaz.\
    /// What the write changes in a record. `before` is the row in which the [`before`](Self::before) query
    /// read that record; `None` is given if a record is being added. The version column, the values that stay
    /// the same and the key of a record that is added or deleted do not count.
    ///
    /// ```
    /// use turevia_db::{ChangeKind, Column, Id, Table, Value};
    ///
    /// const ID: Column<Id> = Column::new("id");
    /// const NAME: Column<String> = Column::text("name", 120);
    /// const CUSTOMERS: Table = Table::new("customers", &[&ID, &NAME]);
    ///
    /// # fn main() -> turevia_db::Result<()> {
    /// let add = CUSTOMERS.insert().set(&ID, Id::new()).set(&NAME, "Ada");
    /// let change = add.change(None)?;
    /// assert_eq!(change.kind, ChangeKind::Added);
    /// assert_eq!(change.fields[0].after, Value::Text("Ada".to_owned()));
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    ///
    /// Yazılacak değer sütuna uymuyorsa veya kayıt satırı verilmemişse.\
    /// If a value to be written does not fit its column or the row of the record is not given.
    pub fn change(&self, before: Option<&Row>) -> Result<Change> {
        let kind = match self.action {
            Action::Insert => ChangeKind::Added,
            Action::Update | Action::UpdateAll => ChangeKind::Changed,
            Action::Delete | Action::DeleteAll => ChangeKind::Deleted,
        };
        if before.is_none() && kind != ChangeKind::Added {
            return Err(Error::wrong("the record before the change was not given"));
        }
        let mut fields = Vec::new();
        let mut keys = Vec::new();
        let mut person = None;
        for column in self.table.now() {
            let old = before.and_then(|row| row.value(column.name)).cloned();
            let old = old.unwrap_or(Value::Empty);
            let new = match kind {
                ChangeKind::Deleted => Value::Empty,
                ChangeKind::Added => column.checked(self.given(column, None))?.value,
                ChangeKind::Changed => column.checked(self.given(column, Some(&old)))?.value,
            };
            if column.person {
                person = match (&old, &new) {
                    (Value::Id(id), _) | (_, Value::Id(id)) => Some(*id),
                    _ => None,
                };
            }
            let key = self.table.keys().contains(&column.name);
            if key {
                let known = if kind == ChangeKind::Added {
                    &new
                } else {
                    &old
                };
                keys.push((column.name, known.written(column.kind)));
            }
            // Eklenen ve silinen kaydın anahtarı `record` içinde yazar; alanlar arasında yinelenmez.
            // The key of an added or a deleted record is in `record`; it is not repeated among the fields.
            let told = key && kind != ChangeKind::Changed;
            if old != new && !column.version && !told {
                fields.push(FieldChange {
                    name: column.name,
                    kind: column.kind,
                    secret: column.secret,
                    personal: column.personal,
                    before: old,
                    after: new,
                });
            }
        }
        let key = |name| keys.iter().find(|(one, _)| one == name);
        let record = self.table.keys();
        let record = record.iter().filter_map(|name| Some(&key(name)?.1));
        Ok(Change {
            table: self.table.name,
            record: record.cloned().collect::<Vec<_>>().join("/"),
            person,
            kind,
            fields,
        })
    }
}

impl Value {
    /// Değerin yazısı: gün `2027-01-02`, iki basamaklı sayı `12.50` biçimindedir. Boş değer ve ham bilgi
    /// için boş yazı döner.\
    /// The value as text: a day looks like `2027-01-02` and a number with two decimals like `12.50`. An
    /// empty text returns for an empty value and for raw data.
    ///
    /// ```
    /// use turevia_db::{Type, Value};
    ///
    /// assert_eq!(Value::Number(1250).written(Type::Number(2)), "12.50");
    /// assert_eq!(Value::Number(-5).written(Type::Number(2)), "-0.05");
    /// ```
    #[must_use]
    pub fn written(&self, kind: Type) -> String {
        match self {
            Self::Empty | Self::Bytes(_) => String::new(),
            Self::Flag(flag) => flag.to_string(),
            Self::Number(number) => match kind {
                Type::Number(decimals) if decimals > 0 => {
                    let sign = if *number < 0 { "-" } else { "" };
                    let (number, unit) = (number.unsigned_abs(), 10_u64.pow(decimals.into()));
                    let (whole, rest) = (number / unit, number % unit);
                    format!("{sign}{whole}.{rest:0>width$}", width = decimals.into())
                }
                _ => number.to_string(),
            },
            Self::Text(text) => text.clone(),
            Self::Date(date) => date.to_string(),
            Self::Time(time) => time.to_string(),
            Self::DateTime(moment) => moment.to_string(),
            Self::Stamp(stamp) => stamp.to_string(),
            Self::Id(id) => id.to_string(),
        }
    }
}
