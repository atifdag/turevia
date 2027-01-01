//! Saat listesinin satırları.\
//! The rows of the list of times.

use turevia_locale::Time;

/// Listedeki saatlerin arası, dakika.\
/// Minutes between the times in the list.
const STEP: u16 = 15;

/// Listedeki saatler: gece yarısından başlayarak on beş dakikada bir.\
/// The times in the list: one every fifteen minutes, starting at midnight.
pub fn times() -> impl Iterator<Item = Time> {
    let minutes = (0..24 * 60).step_by(STEP.into());
    minutes.filter_map(|minute: u16| {
        let part = |value| u8::try_from(value).ok();
        Time::new(part(minute / 60)?, part(minute % 60)?)
    })
}

/// Saatin üstünde veya hemen öncesinde duran satır.\
/// The row at the time or just before it.
#[must_use]
pub fn time_row(time: Time) -> usize {
    (usize::from(time.hour()) * 60 + usize::from(time.minute())) / usize::from(STEP)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Liste açılınca yazılmış saat görünmeli. Listede olan, olmayan ve günün son saatinin satırı
    /// sorulur.
    /// The written time must be seen when the list opens. The row is asked for a time in the list,
    /// one not in it and the last one of the day.
    #[test]
    fn the_list_of_times_starts_at_the_row_of_the_time() {
        let all: Vec<_> = times().collect();
        assert_eq!(all.len(), 96);
        let at = |hour, minute| all[time_row(Time::new(hour, minute).unwrap())];
        assert_eq!(at(0, 0), all[0]);
        assert_eq!(at(9, 30), Time::new(9, 30).unwrap());
        assert_eq!(at(23, 59), Time::new(23, 45).unwrap());
    }
}
