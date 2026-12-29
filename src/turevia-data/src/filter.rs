use turevia_locale::Date;

use crate::{Cell, ColumnKind};

/// Bir sütunun filtresi. Değeri seçilmemiş filtre bütün kayıtları geçirir.
/// The filter of a column. A filter without a chosen value lets every record through.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Filter {
    /// Verilen seçeneklerden biri; kısa adlarıyla.
    /// One of the given options, by their short names.
    OneOf(Vec<String>),
    /// En az ve en çok, ikisi de dahil.
    /// The smallest and the largest, both included.
    Between(Option<i64>, Option<i64>),
    /// İlk ve son gün, ikisi de dahil.
    /// The first and the last day, both included.
    Days(Option<Date>, Option<Date>),
}

impl Filter {
    /// Sütunun türüne uyan, değeri seçilmemiş filtre.
    /// The filter that fits the kind of the column, without a chosen value.
    pub(crate) fn empty(kind: ColumnKind) -> Self {
        match kind {
            ColumnKind::Number(_) | ColumnKind::Money(_) => Self::Between(None, None),
            ColumnKind::Date => Self::Days(None, None),
            _ => Self::OneOf(Vec::new()),
        }
    }

    /// Değeri seçilmemiş mi?
    /// Is no value chosen?
    #[must_use]
    pub fn is_empty(&self) -> bool {
        match self {
            Self::OneOf(all) => all.is_empty(),
            Self::Between(first, last) => first.is_none() && last.is_none(),
            Self::Days(first, last) => first.is_none() && last.is_none(),
        }
    }

    /// Hücre filtreden geçer mi?
    /// Does the cell pass the filter?
    #[must_use]
    pub fn passes(&self, cell: &Cell) -> bool {
        fn between<T: PartialOrd>(value: &T, first: Option<&T>, last: Option<&T>) -> bool {
            first.is_none_or(|first| value >= first) && last.is_none_or(|last| value <= last)
        }
        match (self, cell) {
            _ if self.is_empty() => true,
            (Self::OneOf(all), Cell::Choice(id, _)) => all.contains(id),
            (Self::Between(first, last), Cell::Number(value)) => {
                between(value, first.as_ref(), last.as_ref())
            }
            (Self::Days(first, last), Cell::Date(day)) => {
                between(day, first.as_ref(), last.as_ref())
            }
            _ => false,
        }
    }
}
