use turevia_form::{Field, Form};
use turevia_locale::{Date, Direction, Locale};
use turevia_validation::{DateRule, MoneyRule, NumberRule};

use crate::{Cell, ColumnKind};

/// Bir sütunun filtresi. Değeri seçilmemiş filtre bütün kayıtları geçirir.\
/// The filter of a column. A filter without a chosen value lets every record through.
///
/// ```
/// use turevia_data::{Cell, Filter};
///
/// let filter = Filter::Between(Some(10), Some(20));
/// assert!(filter.passes(&Cell::from(20)));
/// assert!(!filter.passes(&Cell::from(21)));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Filter {
    /// Verilen seçeneklerden biri; kısa adlarıyla.\
    /// One of the given options, by their short names.
    OneOf(Vec<String>),
    /// En az ve en çok, ikisi de dahil.\
    /// The smallest and the largest, both included.
    Between(Option<i64>, Option<i64>),
    /// İlk ve son gün, ikisi de dahil.\
    /// The first and the last day, both included.
    Days(Option<Date>, Option<Date>),
}

impl Filter {
    /// Sütunun türüne uyan, değeri seçilmemiş filtre.\
    /// The filter that fits the kind of the column, without a chosen value.
    pub(crate) fn empty(kind: ColumnKind) -> Self {
        match kind {
            ColumnKind::Number(_) | ColumnKind::Money(_) => Self::Between(None, None),
            ColumnKind::Date | ColumnKind::DateTime => Self::Days(None, None),
            _ => Self::OneOf(Vec::new()),
        }
    }

    /// Değeri seçilmemiş mi?\
    /// Is no value chosen?
    #[must_use]
    pub fn is_empty(&self) -> bool {
        match self {
            Self::OneOf(all) => all.is_empty(),
            Self::Between(first, last) => first.is_none() && last.is_none(),
            Self::Days(first, last) => first.is_none() && last.is_none(),
        }
    }

    /// Hücre filtreden geçer mi?\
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
            (Self::Days(first, last), Cell::DateTime(moment)) => {
                between(&moment.date, first.as_ref(), last.as_ref())
            }
            _ => false,
        }
    }

    /// Filtrenin değeri, etikette göründüğü gibi: “İzmir, Konya” veya “≥ 1.000”. `options` seçenek
    /// sütununun kısa adları ve yazılarıdır. Değeri seçilmemişse `None` verir.\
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

    /// Alt ve üst sınırın yazıldığı form, filtrenin değerleriyle dolu. Alanları `first` ve
    /// `last` adını taşır; seçenek filtresinin formu yoktur.\
    /// The form the lower and the upper limit are typed into, filled with the values of the filter.
    /// Its fields are named `first` and `last`; a filter of options has no form.
    #[must_use]
    pub fn form(&self, kind: ColumnKind, locale: Locale) -> Option<Form> {
        let field = |name| match kind {
            ColumnKind::Money(currency) => {
                Field::money(name, MoneyRule::new(currency).min(i64::MIN))
            }
            ColumnKind::Number(decimals) => {
                Field::number(name, NumberRule::new(decimals).min(i64::MIN))
            }
            _ => Field::date(name, DateRule::new()),
        };
        let mut form = Form::new(locale, [field("first"), field("last")]);
        match self {
            Self::OneOf(_) => return None,
            Self::Between(first, last) => {
                first.iter().for_each(|value| form.set("first", *value));
                last.iter().for_each(|value| form.set("last", *value));
            }
            Self::Days(first, last) => {
                first.iter().for_each(|value| form.set("first", *value));
                last.iter().for_each(|value| form.set("last", *value));
            }
        }
        Some(form)
    }

    /// [`Filter::form`] ile açılan forma yazılan filtre. Kuralına uymayan sınır boş sayılır.\
    /// The filter typed into a form opened with [`Filter::form`]. A limit that breaks its rule
    /// counts as empty.
    #[must_use]
    pub fn written(kind: ColumnKind, form: &Form) -> Self {
        let values = form.values();
        if kind.is_day() {
            Self::Days(values.date("first"), values.date("last"))
        } else {
            Self::Between(values.number("first"), values.number("last"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neyi: sınırların forma yazılıp aynı filtre olarak geri okunması. Niçin: etikete yeniden
    /// basan kullanıcı yazdığı sınırı görmelidir; eksi para da bir sınırdır. Nasıl: para ve gün
    /// filtresi forma açılıp geri okunur, sonra üst sınır değiştirilir.
    /// What: the limits are written into the form and read back as the same filter. Why: a user who
    /// presses the tag again must see the limit they typed; negative money is a limit too. How: a
    /// money and a day filter are opened as a form and read back, then the upper limit is changed.
    #[test]
    fn the_limits_are_typed_into_a_form() {
        let money = ColumnKind::Money(turevia_locale::Currency::LIRA);
        let filter = Filter::Between(Some(-500), None);
        let mut form = filter.form(money, Locale::TURKISH).unwrap();
        assert_eq!(Filter::written(money, &form), filter);
        form.write("last", "1.250,50".to_owned());
        let typed = Filter::Between(Some(-500), Some(125_050));
        assert_eq!(Filter::written(money, &form), typed);

        let days = Filter::Days(None, Date::new(2026, 3, 1));
        let form = days.form(ColumnKind::Date, Locale::ENGLISH).unwrap();
        assert_eq!(Filter::written(ColumnKind::Date, &form), days);
        // Gün ile saat, saatine bakılmadan günle süzülür.
        // A day with a time is filtered by day, without looking at the time.
        let late = Cell::DateTime("2026-03-01T23:59".parse().unwrap());
        assert_eq!(Filter::written(ColumnKind::DateTime, &form), days);
        assert!(days.passes(&late));
        assert!(!Filter::Days(Date::new(2026, 3, 2), None).passes(&late));
        let choice = Filter::empty(ColumnKind::Choice);
        assert!(choice.form(ColumnKind::Choice, Locale::ENGLISH).is_none());
    }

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
