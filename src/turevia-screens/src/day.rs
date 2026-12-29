//! Kayıtların günlere bölünmesi.
//! Dividing records into days.

use turevia_locale::Date;

/// Günün başlıkta yazan adı.
/// The name of a day written in a heading.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DayName {
    /// Bugün.
    /// Today.
    Today,
    /// Dün.
    /// Yesterday.
    Yesterday,
    /// Başka bir gün.
    /// Another day.
    On(Date),
}

impl DayName {
    /// Günün bugüne göre adı.
    /// The name of the day as seen from today.
    #[must_use]
    pub fn of(day: Date, today: Date) -> Self {
        match today.number() - day.number() {
            0 => Self::Today,
            1 => Self::Yesterday,
            _ => Self::On(day),
        }
    }
}

/// Kayıtları günlere böler; yeni gün ve yeni kayıt üsttedir.
/// Divides the records into days with the new day and the new record on top.
///
/// ```
/// use turevia_locale::DateTime;
/// use turevia_screens::{DayName, by_day};
///
/// let moment = |text: &str| text.parse::<DateTime>().unwrap();
/// let records = [moment("2026-12-24T17:20"), moment("2026-12-25T09:05"), moment("2026-12-25T10:42")];
/// let days = by_day(&records, |one| *one, records[2].date);
/// assert_eq!(days[0], (DayName::Today, vec![&records[2], &records[1]]));
/// assert_eq!(days[1].0, DayName::Yesterday);
/// ```
pub fn by_day<T>(
    records: &[T],
    at: impl Fn(&T) -> turevia_locale::DateTime,
    today: Date,
) -> Vec<(DayName, Vec<&T>)> {
    let mut all: Vec<&T> = records.iter().collect();
    all.sort_by_key(|one| std::cmp::Reverse(at(one)));
    let mut days: Vec<(DayName, Vec<&T>)> = Vec::new();
    for one in all {
        let name = DayName::of(at(one).date, today);
        match days.last_mut() {
            Some((last, own)) if *last == name => own.push(one),
            _ => days.push((name, vec![one])),
        }
    }
    days
}
