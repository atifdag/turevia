use turevia_locale::DateTime;

use crate::Stamp;

/// Bir bölgenin saati. Veritabanı anları dünya saatiyle tutar; ekrana yazarken ve güne göre süzerken
/// bölgenin saati bununla bulunur.\
/// The clock of a region. The database keeps moments in world time; the time of the region is found with
/// this when writing to the screen and when filtering by day.
///
/// ```
/// use turevia_db::{Stamp, Zone};
///
/// // Türkiye'nin saati dünya saatinden üç saat ileridir ve yıl içinde değişmez.
/// // The time of Türkiye is three hours ahead of world time and does not change within the year.
/// let turkey = Zone::fixed(3 * 60);
/// let moment = Stamp(1_798_885_727_773);
/// assert_eq!(moment.to_string(), "2027-01-02T10:28:47.773Z");
/// assert_eq!(turkey.date_time(moment).unwrap().to_string(), "2027-01-02T13:28");
/// assert_eq!(turkey.stamp("2027-01-02T13:28".parse().unwrap()).to_string(), "2027-01-02T10:28:00.000Z");
/// ```
#[derive(Debug, Clone, Copy)]
pub struct Zone(Ahead);

/// Bölge saatinin dünya saatinden kaç dakika ileride olduğu.\
/// How many minutes the time of the region is ahead of world time.
#[derive(Debug, Clone, Copy)]
enum Ahead {
    Fixed(i32),
    Changing(fn(Stamp) -> i32),
}

impl Zone {
    /// Dünya saati (UTC).\
    /// World time (UTC).
    pub const UTC: Self = Self::fixed(0);

    /// Saati yıl içinde değişmeyen bölge; `minutes` dünya saatinden kaç dakika ileride olduğudur, gerideyse
    /// eksidir.\
    /// A region whose clock does not change within the year; `minutes` is how far it is ahead of world time
    /// and is negative if it is behind.
    #[must_use]
    pub const fn fixed(minutes: i32) -> Self {
        Self(Ahead::Fixed(minutes))
    }

    /// Yaz saati uygulayan bölge. İşlev, verilen anda dünya saatinden kaç dakika ileride olunduğunu
    /// söyler; uygulama bunu kullandığı saat dilimi paketinden okur.\
    /// A region with summer time. The function tells how many minutes ahead of world time it is at the given
    /// moment; the app reads this from the time zone package it uses.
    #[must_use]
    pub const fn changing(minutes: fn(Stamp) -> i32) -> Self {
        Self(Ahead::Changing(minutes))
    }

    fn ahead(self, at: Stamp) -> i64 {
        let minutes = match self.0 {
            Ahead::Fixed(minutes) => minutes,
            Ahead::Changing(minutes) => minutes(at),
        };
        i64::from(minutes) * 60_000
    }

    /// Anın bu bölgedeki günü ve saati; takvimin dışındaysa `None`.\
    /// The day and time of the moment in this region; `None` outside the calendar.
    #[must_use]
    pub fn date_time(self, at: Stamp) -> Option<DateTime> {
        Stamp(at.0.saturating_add(self.ahead(at))).date_time()
    }

    /// Bölgenin gününe ve saatine karşılık gelen an. Saat geri alınırken iki kez yaşanan saatin ilki
    /// sayılır.\
    /// The moment that matches the day and time of the region. When the clock goes back, the first of the
    /// hour that happens twice is taken.
    #[must_use]
    pub fn stamp(self, moment: DateTime) -> Stamp {
        let local = Stamp::from(moment).0;
        // Fark, bulunmak istenen ana göre değişebilir. Bölgenin o günlerde geçtiği iki fark da denenir;
        // büyük olanı daha erken anı verir.
        // The difference may depend on the very moment that is looked for. Both differences the region has
        // around that day are tried; the larger one gives the earlier moment.
        let day = 24 * 60 * 60_000;
        let (before, after) = (
            self.ahead(Stamp(local - day)),
            self.ahead(Stamp(local + day)),
        );
        let fits = |ahead: i64| self.ahead(Stamp(local - ahead)) == ahead;
        let (large, small) = (before.max(after), before.min(after));
        // İleri alınırken atlanan saatin karşılığı yoktur; değişmeden önceki farkla hesaplanır.
        // An hour skipped when the clock goes forward has no match; it is counted with the difference
        // before the change.
        let ahead = [large, small].into_iter().find(|one| fits(*one));
        Stamp(local - ahead.unwrap_or(before))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Saati 28 Mart 2027, 01.00'de (dünya saati) bir saat ileri, 31 Ekim 2027, 01.00'de geri alan bölge.\
    /// A region that moves its clock one hour ahead at 01:00 world time on 28 March 2027 and back at 01:00
    /// on 31 October 2027.
    fn berlin(at: Stamp) -> i32 {
        let moment = |text: &str| Stamp::from(text.parse::<DateTime>().expect("an"));
        let summer = moment("2027-03-28T01:00")..moment("2027-10-31T01:00");
        if summer.contains(&at) { 120 } else { 60 }
    }

    /// Neyi: yaz saati değişirken günün ve saatin dünya saatine çevrilmesi. Niçin: bir saat kayarsa gece
    /// yarısına yakın kayıtlar yanlış günde listelenir. Nasıl: değişimden önceki, sonraki, atlanan ve iki kez
    /// yaşanan saatler çevrilir.\
    /// What: turning a day and time into world time while summer time changes. Why: if it slips by an hour,
    /// records near midnight are listed on the wrong day. How: the hours before and after the change, the
    /// skipped one and the one that happens twice are turned.
    #[test]
    fn summer_time_is_followed() {
        let zone = Zone::changing(berlin);
        for (local, world) in [
            ("2027-03-28T00:00", "2027-03-27T23:00"),
            ("2027-03-28T02:30", "2027-03-28T01:30"),
            ("2027-03-29T00:00", "2027-03-28T22:00"),
            ("2027-10-31T00:00", "2027-10-30T22:00"),
            ("2027-10-31T02:30", "2027-10-31T00:30"),
            ("2027-11-01T00:00", "2027-10-31T23:00"),
        ] {
            let stamp = zone.stamp(local.parse().expect("an"));
            let found = stamp.date_time().expect("takvimde");
            assert_eq!(found.to_string(), world, "{local}");
        }
        let winter = Stamp::from("2027-12-31T23:30".parse::<DateTime>().expect("an"));
        let shown = zone.date_time(winter).expect("takvimde");
        assert_eq!(shown.to_string(), "2028-01-01T00:30");
    }
}
