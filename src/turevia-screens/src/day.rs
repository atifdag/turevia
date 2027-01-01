//! Kayıtların günlere bölünmesi.\
//! Dividing records into days.

use turevia_locale::{Date, DateTime, Locale};
use turevia_messages::{CalendarWords, Words};

/// Günün başlıkta yazan adı.\
/// The name of a day written in a heading.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DayName {
    /// Bugün.\
    /// Today.
    Today,
    /// Dün.\
    /// Yesterday.
    Yesterday,
    /// Başka bir gün.\
    /// Another day.
    On(Date),
}

impl DayName {
    /// Günün bugüne göre adı.\
    /// The name of the day as seen from today.
    #[must_use]
    pub fn of(day: Date, today: Date) -> Self {
        match today.number() - day.number() {
            0 => Self::Today,
            1 => Self::Yesterday,
            _ => Self::On(day),
        }
    }

    /// Kullanıcının gördüğü adı, örneğin “Dün” veya “6 Haziran 2026”.\
    /// The name the user sees, for example “Yesterday” or “6 June 2026”.
    #[must_use]
    pub fn text(self, locale: &Locale) -> String {
        let words = Words::of(locale);
        match self {
            Self::Today => words.today.to_owned(),
            Self::Yesterday => words.yesterday.to_owned(),
            Self::On(day) => {
                format!("{} {}", day.day(), CalendarWords::of(locale).month(day))
            }
        }
    }
}

/// Listede yazan zaman: bugünse saat, dünse “Dün”, daha eskiyse tarih.\
/// The time written in a list: the hour if today, “Yesterday” if so, otherwise the date.
///
/// ```
/// use turevia_locale::{DateTime, Locale};
/// use turevia_screens::short_moment;
///
/// let at: DateTime = "2026-05-06T14:30".parse()?;
/// let day = |days| at.date.add_days(days);
/// assert_eq!(short_moment(at, day(0), &Locale::TURKISH), "14:30");
/// assert_eq!(short_moment(at, day(1), &Locale::TURKISH), "Dün");
/// assert_eq!(short_moment(at, day(2), &Locale::TURKISH), "06.05.2026");
/// # Ok::<(), turevia_locale::ParseTimeError>(())
/// ```
#[must_use]
pub fn short_moment(at: DateTime, today: Option<Date>, locale: &Locale) -> String {
    match today.map(|today| DayName::of(at.date, today)) {
        Some(DayName::Today) => locale.times.format(at.time),
        Some(DayName::Yesterday) => Words::of(locale).yesterday.to_owned(),
        _ => locale.dates.format(at.date),
    }
}

/// Kayıtları günlere böler; yeni gün ve yeni kayıt üsttedir.\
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
