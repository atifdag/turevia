use turevia_locale::{Date, Direction, Locale};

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

    /// Filtrenin değeri, etikette göründüğü gibi: “İzmir, Konya” veya “≥ 1.000”. `options` seçenek
    /// sütununun kısa adları ve yazılarıdır. Değeri seçilmemişse `None` verir.
    /// The value of the filter as seen in its tag: “İzmir, Konya” or “≥ 1.000”. `options` are the
    /// short names and the texts of a choice column. It gives `None` if no value is chosen.
    #[must_use]
    pub fn describe(
        &self,
        kind: ColumnKind,
        options: &[(String, String)],
        locale: &Locale,
    ) -> Option<String> {
        let limits = |first: Option<String>, last: Option<String>| match (first, last) {
            (Some(first), Some(last)) => Some(format!("{first} – {last}")),
            (Some(first), None) => Some(format!("≥ {first}")),
            (None, Some(last)) => Some(format!("≤ {last}")),
            (None, None) => None,
        };
        match self {
            Self::OneOf(chosen) => {
                let label = |id: &String| {
                    let found = options.iter().find(|(one, _)| one == id);
                    found.map_or(id.as_str(), |(_, label)| label).to_owned()
                };
                let names: Vec<_> = chosen.iter().map(label).collect();
                let comma = match locale.direction {
                    Direction::RightToLeft => "، ",
                    Direction::LeftToRight => ", ",
                };
                (!names.is_empty()).then(|| names.join(comma))
            }
            Self::Between(first, last) => {
                let write = |value: i64| Cell::from(value).format(kind, locale);
                limits(first.map(write), last.map(write))
            }
            Self::Days(first, last) => {
                let write = |day| locale.dates.format(day);
                limits(first.map(write), last.map(write))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neyi: filtrenin etikette yazan değeri. Niçin: yanlış yazılan sınır, kullanıcıya listede neden
    /// bazı kayıtların olmadığını yanlış anlatır. Nasıl: seçenek, sayı ve gün filtreleri tek ve çift
    /// sınırla yazdırılır.
    /// What: the value of a filter written in its tag. Why: a limit written wrong misleads the user
    /// about why some records are not in the list. How: choice, number and day filters are written
    /// with one limit and with both.
    #[test]
    fn a_tag_tells_the_value_of_its_filter() {
        let options = vec![
            ("konya".to_owned(), "Konya".to_owned()),
            ("izmir".to_owned(), "İzmir".to_owned()),
        ];
        let tell = |filter: Filter, kind| filter.describe(kind, &options, &Locale::TURKISH);
        let chosen = |ids: &[&str]| Filter::OneOf(ids.iter().map(|&id| id.to_owned()).collect());
        assert_eq!(tell(chosen(&[]), ColumnKind::Choice), None);
        assert_eq!(
            tell(chosen(&["izmir", "konya"]), ColumnKind::Choice).unwrap(),
            "İzmir, Konya"
        );
        let number = ColumnKind::Number(0);
        assert_eq!(
            tell(Filter::Between(Some(1_000), None), number).unwrap(),
            "≥ 1.000"
        );
        assert_eq!(
            tell(Filter::Between(Some(1), Some(5)), number).unwrap(),
            "1 – 5"
        );
        let day = Date::new(2026, 5, 3);
        assert_eq!(
            tell(Filter::Days(None, day), ColumnKind::Date).unwrap(),
            "≤ 03.05.2026"
        );
    }
}
