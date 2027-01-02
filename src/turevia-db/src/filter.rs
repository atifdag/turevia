use turevia_locale::{Date, DateTime, Time};

use turevia_validation::Kind;

use crate::column::About;
use crate::select::within;
use crate::sql::Script;
use crate::table::Plan;
use crate::{AnyColumn, Bind, Error, Type, Value, Zone};

/// Hangi kayıtların geleceğini söyleyen koşul. Sütunlardan kurulur ve birleştirilir; değerler
/// komutun yazısına eklenmez, ayrı gönderilir.\
/// A condition that says which records come. It is built from columns and joined together; the values
/// are not added to the text of the command but sent apart from it.
///
/// ```
/// use turevia_db::Column;
///
/// const NAME: Column<String> = Column::text("name", 120);
/// const BALANCE: Column<i64> = Column::decimal("balance", 2);
///
/// let owing = NAME.holds("ada").and(BALANCE.less(0));
/// # let _ = owing;
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub struct Filter(pub(crate) Node);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sign {
    Is,
    IsNot,
    Less,
    More,
    AtLeast,
    AtMost,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Node {
    Compare(String, Sign, Bind),
    OneOf(String, Vec<Bind>),
    /// Şifreli sütun değerlerden birine eşit; `true` ise hiçbirine eşit değil. Özet, anahtarlar belli olunca
    /// hesaplanır.\
    /// The sealed column is equal to one of the values; to none of them if `true`. The digest is made once
    /// the keys are known.
    Match(&'static str, bool, Vec<Value>),
    Empty(String),
    /// Yazının sütunda geçmesi; `true` ise başında.\
    /// The text occurs in the column; at its start if `true`.
    Find(String, Bind, bool),
    All(Vec<Filter>),
    Any(Vec<Filter>),
    Not(Box<Filter>),
    /// Değer, başka bir tablonun koşula uyan kayıtlarından birinde geçiyor.\
    /// The value occurs in one of the records of another table that fit the condition.
    Within(String, Box<Inner>),
}

/// Başka bir tabloya bakan koşulun iç sorgusu.\
/// The inner query of a condition that looks at another table.
#[derive(Debug, Clone)]
pub(crate) struct Inner {
    pub table: Plan,
    pub column: &'static str,
    pub filter: Filter,
}

impl PartialEq for Inner {
    fn eq(&self, other: &Self) -> bool {
        (self.table.name, self.column) == (other.table.name, other.column)
            && self.filter == other.filter
    }
}

impl Eq for Inner {}

impl Filter {
    /// Hepsi birden; liste boşsa bütün kayıtlar gelir.\
    /// All of them at once; if the list is empty all records come.
    pub fn all(filters: impl IntoIterator<Item = Self>) -> Self {
        Self(Node::All(filters.into_iter().collect()))
    }

    /// Herhangi biri; liste boşsa hiçbir kayıt gelmez.\
    /// Any of them; if the list is empty no record comes.
    pub fn any(filters: impl IntoIterator<Item = Self>) -> Self {
        Self(Node::Any(filters.into_iter().collect()))
    }

    /// İkisi birden.\
    /// Both of them.
    pub fn and(self, other: Self) -> Self {
        Self::all([self, other])
    }

    /// İkisinden biri.\
    /// One of the two.
    pub fn or(self, other: Self) -> Self {
        Self::any([self, other])
    }

    /// Koşulun tersi: koşulun getirmediği bütün kayıtlar, boş değerliler de.\
    /// The opposite of the condition: all records it does not bring, including those with empty
    /// values.
    #[allow(clippy::should_implement_trait)]
    pub fn not(self) -> Self {
        Self(Node::Not(Box::new(self)))
    }

    /// Türü çalışırken belli olan sütunda seçilen değerler; ekrandaki seçim filtresi bununla çevrilir.
    /// Değerler yazı olarak gelir ve sütunun türüne göre okunur. Okunamayan değer hiçbir kayda
    /// uymaz.\
    /// The chosen values in a column whose type is known only at run time; a choice filter on the
    /// screen is turned into this. The values come as text and are read by the type of the column. A
    /// value that cannot be read matches no record.
    pub fn chosen(column: &dyn AnyColumn, values: &[String]) -> Self {
        let about = column.about();
        let read = |text: &String| match about.kind {
            Type::Flag => text.parse().ok().map(Value::Flag),
            Type::Number(_) => text.parse().ok().map(Value::Number),
            Type::Text(_) => Some(Value::Text(
                text.trim_end_matches(' ').replace('\0', "\u{FFFD}"),
            )),
            Type::Id => text.parse().ok().map(Value::Id),
            _ => None,
        };
        about.one_of(values.iter().filter_map(read).collect())
    }

    /// Türü çalışırken belli olan sayı sütununda iki uç, uçlar içinde.\
    /// Two ends in a number column whose type is known only at run time, the ends included.
    ///
    /// # Panics
    ///
    /// Sütun sayı değilse durur.\
    /// Stops if the column is not a number.
    pub fn between(column: &dyn AnyColumn, first: Option<i64>, last: Option<i64>) -> Self {
        let about = column.about();
        let fits = matches!(about.kind, Type::Number(_));
        assert!(fits, "{} sütunu sayı değil", about.name);
        let end = |sign| move |value| about.compare(sign, Value::Number(value));
        let first = first.map(end(Sign::AtLeast));
        Self::all(first.into_iter().chain(last.map(end(Sign::AtMost))))
    }

    /// Türü çalışırken belli olan tarih sütununda iki gün, günler içinde. Saat de taşıyan sütunda son
    /// günün tamamı girer.\
    /// Two days in a date column whose type is known only at run time, the days included. In a column
    /// that carries a time too, the whole last day is in.
    ///
    /// # Panics
    ///
    /// Sütun tarih değilse durur. Dünya saatiyle saklanan an da kabul edilmez; gün, bölgenin saatine
    /// göre değişir ve [`days_in`](Self::days_in) ile aranır.\
    /// Stops if the column is not a date. A moment stored in world time is not accepted either; its day
    /// depends on the time of the region and is looked for with [`days_in`](Self::days_in).
    pub fn days(column: &dyn AnyColumn, first: Option<Date>, last: Option<Date>) -> Self {
        let about = column.about();
        let start = |day| DateTime::new(day, Time::new(0, 0).expect("gece yarısı"));
        let ends = match about.kind {
            Type::Date => [
                first.map(|day| (Sign::AtLeast, Value::Date(day))),
                last.map(|day| (Sign::AtMost, Value::Date(day))),
            ],
            Type::DateTime => {
                // Takvimin son gününden sonrası yoktur; o zaman üst uç aranmaz.
                // There is nothing after the last day of the calendar; no upper end is needed then.
                let next = last.and_then(|day| day.add_days(1));
                [
                    first.map(|day| (Sign::AtLeast, Value::DateTime(start(day)))),
                    next.map(|day| (Sign::Less, Value::DateTime(start(day)))),
                ]
            }
            _ => panic!("{} sütunu tarih değil", about.name),
        };
        let ends = ends.into_iter().flatten();
        Self::all(ends.map(|(sign, value)| about.compare(sign, value)))
    }

    /// [`days`](Self::days) gibi; dünya saatiyle saklanan an sütununda günler verilen bölgeye göre
    /// sayılır.\
    /// Like [`days`](Self::days); in a column of moments stored in world time, the days are counted by the
    /// given region.
    ///
    /// # Panics
    ///
    /// Sütun tarih veya an değilse durur.\
    /// Stops if the column is not a date or a moment.
    pub fn days_in(
        column: &dyn AnyColumn,
        first: Option<Date>,
        last: Option<Date>,
        zone: Zone,
    ) -> Self {
        let about = column.about();
        if about.kind != Type::Stamp {
            return Self::days(column, first, last);
        }
        let midnight = Time::new(0, 0).expect("gece yarısı");
        let start = |day| Value::Stamp(zone.stamp(DateTime::new(day, midnight)));
        let first = first.map(|day| about.compare(Sign::AtLeast, start(day)));
        let next = last.and_then(|day| day.add_days(1));
        let next = next.map(|day| about.compare(Sign::Less, start(day)));
        Self::all(first.into_iter().chain(next))
    }

    /// Yazı, verilen sütunlardan aranabilenlerin birinde geçiyor. Aranabilen sütun yoksa hiçbir kayıt
    /// uymaz; boş yazı hepsini getirir.\
    /// The text occurs in one of the given columns that can be searched. If none can be, no record
    /// matches; an empty text brings all.
    pub fn search(columns: &[&dyn AnyColumn], text: &str) -> Self {
        if text.trim().is_empty() {
            return Self::all([]);
        }
        let all = columns.iter().map(|column| column.about());
        let searched = all.filter(|column| column.searched.is_some());
        Self::any(searched.map(|column| column.find(text, false)))
    }

    /// Her kayıt gelir mi?\
    /// Does every record come?
    pub(crate) fn is_open(&self) -> bool {
        matches!(&self.0, Node::All(filters) if filters.iter().all(Self::is_open))
    }

    pub(crate) fn write(&self, script: &mut Script<'_>) {
        match &self.0 {
            Node::Compare(name, sign, bind) => {
                // Boş değer hiçbir değerle karşılaştırılamaz.
                // An empty value cannot be compared with any value.
                if bind.value == Value::Empty {
                    return script.push("1 = 0");
                }
                script.name(name);
                script.push(match sign {
                    Sign::Is => " = ",
                    Sign::IsNot => " <> ",
                    Sign::Less => " < ",
                    Sign::More => " > ",
                    Sign::AtLeast => " >= ",
                    Sign::AtMost => " <= ",
                });
                script.bind(bind.clone());
            }
            Node::OneOf(_, values) if values.is_empty() => script.push("1 = 0"),
            Node::OneOf(name, values) => {
                script.name(name);
                script.push(" IN (");
                script.list(values, |script, value| script.bind(value.clone()));
                script.push(")");
            }
            Node::Match(name, not, values) => {
                let mut digests = Vec::new();
                for value in values {
                    match script.around.digests(name, value) {
                        Ok(all) => digests.extend(all),
                        Err(error) => return script.fail(error),
                    }
                }
                if digests.is_empty() {
                    return script.push(if *not { "1 = 1" } else { "1 = 0" });
                }
                script.name(&format!("{name}_match"));
                script.push(if *not { " NOT IN (" } else { " IN (" });
                script.list(&digests, |script, digest| {
                    script.bind(Bind {
                        value: Value::Text(digest.clone()),
                        kind: About::MATCH_TYPE,
                    });
                });
                script.push(")");
            }
            Node::Empty(name) => {
                script.name(name);
                script.push(" IS NULL");
            }
            Node::Find(name, bind, first) => {
                let name = script.dialect.quote(name);
                let place = script.place(bind.clone());
                let found = script.dialect.find(&name, &place);
                script.push(&found);
                script.push(if *first { " = 1" } else { " > 0" });
            }
            Node::All(filters) => join(filters, " AND ", "1 = 1", script),
            Node::Any(filters) => join(filters, " OR ", "1 = 0", script),
            Node::Not(filter) => {
                // Boş değerle karşılaştırma ne doğru ne yanlıştır; burada yanlış sayılır, yoksa
                // tersi de o kaydı getirmezdi.
                // A comparison with an empty value is neither true nor false; here it counts as
                // false, otherwise its opposite would not bring that record either.
                script.push("CASE WHEN ");
                filter.write(script);
                script.push(" THEN 1 ELSE 0 END = 0");
            }
            Node::Within(name, inner) => {
                let (table, owner) = (script.around.table, script.around.owner);
                // Kurumun tablosu yalnız kurum adına çalışan sorgudan okunur; yoksa bütün kurumların kayıtları
                // karışırdı.
                // The table of a tenant is read only from a query made in the name of a tenant; otherwise the
                // records of all tenants would mix.
                if inner.table.owned != owner.is_some() {
                    let text =
                        format!("{} and {table} are not of the same owner", inner.table.name);
                    return script.fail(Error::new(Kind::Unexpected, text));
                }
                script.name(name);
                script.push(" IN (SELECT ");
                script.name(inner.column);
                script.push(" FROM ");
                script.name(inner.table.name);
                within(&inner.table, &inner.filter, owner, script);
                script.push(")");
                (script.around.table, script.around.owner) = (table, owner);
            }
        }
    }
}

fn join(filters: &[Filter], between: &str, none: &str, script: &mut Script<'_>) {
    match filters {
        [] => script.push(none),
        [one] => one.write(script),
        all => {
            for (at, filter) in all.iter().enumerate() {
                script.push(if at == 0 { "(" } else { between });
                filter.write(script);
            }
            script.push(")");
        }
    }
}
