use std::fmt;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use turevia_locale::{Date, DateTime, Time};

/// 1 Ocak 1970'in gün sırası.\
/// The order of the day 1 January 1970.
const FIRST_DAY: i32 = 719_162;
const DAY: i64 = 86_400_000;

/// Zamanın bir anı, 1970'ten bu yana geçen milisaniye olarak. Saat diliminden etkilenmez; kaydın ne
/// zaman eklendiği gibi bilgiler bununla tutulur.\
/// A moment in time, as the milliseconds since 1970. It does not depend on a time zone; information
/// such as when a record was added is kept with it.
///
/// ```
/// use turevia_db::Stamp;
///
/// assert_eq!(Stamp(1_798_885_727_773).to_string(), "2027-01-02T10:28:47.773Z");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Stamp(pub i64);

impl Stamp {
    /// Şu an.\
    /// Now.
    #[must_use]
    pub fn now() -> Self {
        let now = SystemTime::now().duration_since(UNIX_EPOCH);
        Self(now.map_or(0, |now| i64::try_from(now.as_millis()).unwrap_or(i64::MAX)))
    }

    /// Bu kadar süre sonrası.\
    /// The moment this much later.
    #[must_use]
    pub fn after(self, wait: Duration) -> Self {
        Self(
            self.0
                .saturating_add(wait.as_millis().try_into().unwrap_or(i64::MAX)),
        )
    }

    /// Bu kadar süre öncesi.\
    /// The moment this much earlier.
    #[must_use]
    pub fn before(self, wait: Duration) -> Self {
        Self(
            self.0
                .saturating_sub(wait.as_millis().try_into().unwrap_or(i64::MAX)),
        )
    }

    /// Bu anın dünya saatiyle (UTC) günü ve saati; takvimin dışındaysa `None`.\
    /// The day and time of this moment in world time (UTC); `None` outside the calendar.
    #[must_use]
    pub fn date_time(self) -> Option<DateTime> {
        let day = i32::try_from(self.0.div_euclid(DAY)).ok()?;
        let date = Date::new(1, 1, 1)?.add_days(day.checked_add(FIRST_DAY)?)?;
        let minutes = self.0.rem_euclid(DAY) / 60_000;
        let time = Time::new(
            u8::try_from(minutes / 60).ok()?,
            u8::try_from(minutes % 60).ok()?,
        )?;
        Some(DateTime::new(date, time))
    }
}

impl From<DateTime> for Stamp {
    /// Gün ve saat dünya saati (UTC) sayılır.\
    /// The day and time are taken as world time (UTC).
    fn from(moment: DateTime) -> Self {
        let days = i64::from(moment.date.number() - FIRST_DAY);
        let minutes = i64::from(moment.time.hour()) * 60 + i64::from(moment.time.minute());
        Self(days * DAY + minutes * 60_000)
    }
}

impl fmt::Display for Stamp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Some(moment) = self.date_time() else {
            return write!(f, "{}", self.0);
        };
        let rest = self.0.rem_euclid(60_000);
        let (date, time) = (moment.date, moment.time);
        write!(f, "{date}T{time}:{:02}.{:03}Z", rest / 1000, rest % 1000)
    }
}
