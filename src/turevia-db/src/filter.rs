use crate::sql::Script;
use crate::{Bind, Value};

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
    Empty(String),
    /// Yazının sütunda geçmesi; `true` ise başında.\
    /// The text occurs in the column; at its start if `true`.
    Find(String, Bind, bool),
    All(Vec<Filter>),
    Any(Vec<Filter>),
    Not(Box<Filter>),
}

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
