use crate::column::About;
use crate::{AnyColumn, Filter, Id, Row, Schema, Scope, Table, Type, Value, Write};

impl Schema {
    /// Kişi verisi taşıyan tablolar: [`Column::person`](crate::Column::person) sütunu olanlar. Gösterilen
    /// tablo, onu gösterenden önce gelir. Yalnız `S` kapsamındaki tablolar verilir.\
    /// The tables that hold data of a person: those with a [`Column::person`](crate::Column::person) column.
    /// A table that is pointed to comes before the one that points to it. Only the tables of scope `S` are
    /// given.
    #[must_use]
    pub fn of_persons<S: Scope>(&self) -> Vec<Table<S>> {
        let all = self.tables.iter();
        let all = all.filter(|table| table.owned == S::OWNED && table.until.is_none());
        all.filter(|table| table.now().any(|column| column.person))
            .map(|table| Table::of(*table))
            .collect()
    }
}

impl<S: Scope> Table<S> {
    /// Kullanımda olan sütunlar.\
    /// The columns that are in use.
    pub fn columns(&self) -> impl Iterator<Item = &'static dyn AnyColumn> + use<S> {
        let all = self.plan.columns.iter().copied();
        all.filter(|column| column.about().until.is_none())
    }

    /// Kişinin bu tablodaki kayıtları.\
    /// The records of the person in this table.
    ///
    /// # Panics
    ///
    /// Tabloda [`Column::person`](crate::Column::person) sütunu yoksa durur.\
    /// Stops if the table has no [`Column::person`](crate::Column::person) column.
    pub fn of_person(&self, person: Id) -> Filter {
        let column = self.plan.now().find(|column| column.person);
        let column = column.unwrap_or_else(|| panic!("{} tablosunda kişi yok", self.name()));
        column.one_of(vec![Value::Id(person)])
    }

    /// Kayıttaki kişisel değerleri kaldıran iş; kayıt yerinde kalır. Boş kalabilen sütun boşalır, öteki boş
    /// yazı olur. Tek olması gereken sütuna rastgele bir numara yazılır. Kaldıracak değer yoksa `None`.\
    /// The work that removes the personal values of a record; the record itself stays. A column that can stay
    /// empty is emptied, another one becomes an empty text. A random number is written to a column that must
    /// be unique. `None` if there is no value to remove.
    #[must_use]
    pub fn without_person(&self, row: &Row) -> Option<Write<S>> {
        let keys = self.plan.keys();
        let own = keys.iter().filter_map(|key| {
            let column = self.plan.find(key)?;
            Some(column.one_value(row.value(key)?.clone()))
        });
        let mut write = self.update(Filter::all(own));
        let mut some = false;
        for column in self.columns().filter(|column| column.is_personal()) {
            let about = column.about();
            let left = self.left(&about);
            let same = row.value(about.name) == Some(&left);
            if same || (left != Value::Empty && self.is_single(&about) && is_number(row, &about)) {
                continue;
            }
            some = true;
            write = write.put(column, left);
        }
        some.then_some(write)
    }

    /// Kişisel değerin yerine yazılan.\
    /// What is written in place of a personal value.
    fn left(&self, column: &About) -> Value {
        if column.optional {
            Value::Empty
        } else if self.is_single(column) {
            Value::Text(Id::new().to_string())
        } else {
            Value::Text(String::new())
        }
    }

    fn is_single(&self, column: &About) -> bool {
        let all = self.plan.indexes.iter().filter(|index| index.unique);
        column.unique
            || all
                .into_iter()
                .any(|index| index.columns.contains(&column.name))
    }
}

/// Değer daha önce kaldırılmış ve yerine numara yazılmış mı?\
/// Was the value removed before and a number written in its place?
fn is_number(row: &Row, column: &About) -> bool {
    match row.value(column.name) {
        Some(Value::Text(text)) => text.len() == 36 && text.parse::<Id>().is_ok(),
        _ => false,
    }
}

/// Silinen değerin yerine yazılan numara sığar mı?\
/// Does the number written in place of an erased value fit?
pub(crate) fn fits_number(column: &About) -> bool {
    match column.kind {
        Type::Text(most) => most >= 36,
        _ => true,
    }
}
