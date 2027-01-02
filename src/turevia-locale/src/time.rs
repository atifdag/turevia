//! Saat, tarih ile saat ve yazımları.\
//! The time of day, date with time, and how they are written.

use std::fmt;
use std::str::FromStr;

use crate::letters::{is_invisible, plain_digits, trim};
use crate::{Date, Locale};

/// Dilin saat yazımı.\
/// How the language writes the time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeStyle {
    /// Saat ile dakikayı ayıran işaret.\
    /// The mark between the hour and the minute.
    pub separator: char,
    /// 12 saatlik yazımda öğleden önceki ve sonraki yarının işareti; 24 saatlik yazımda `None`.\
    /// The signs of the halves before and after noon in 12-hour form; `None` in 24-hour form.
    pub halves: Option<(&'static str, &'static str)>,
}

/// Günün bir dakikası. Saklanan yazımı `14:30` biçimindedir.\
/// A minute of the day. It is stored in the form `14:30`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct Time {
    hour: u8,
    minute: u8,
}

impl Time {
    /// 00:00 ile 23:59 arasındaki saat; dışındaysa `None`.\
    /// A time between 00:00 and 23:59; `None` outside it.
    #[must_use]
    pub const fn new(hour: u8, minute: u8) -> Option<Self> {
        if hour < 24 && minute < 60 {
            Some(Self { hour, minute })
        } else {
            None
        }
    }

    /// Saat, 0 ile 23 arasında.\
    /// The hour, between 0 and 23.
    #[must_use]
    pub const fn hour(self) -> u8 {
        self.hour
    }

    /// Dakika.\
    /// The minute.
    #[must_use]
    pub const fn minute(self) -> u8 {
        self.minute
    }

    /// Bu saat ötekinden sonra mı? `>` işaretinden farkı, sabitlerde de çalışmasıdır.\
    /// Is this time after the other? Unlike the `>` sign, it also works in constants.
    #[must_use]
    pub const fn is_after(self, other: Self) -> bool {
        self.hour as u16 * 60 + self.minute as u16 > other.hour as u16 * 60 + other.minute as u16
    }
}

impl fmt::Display for Time {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:02}:{:02}", self.hour, self.minute)
    }
}

/// Yazı, saklanan `14:30` biçiminde değil. Yazısı çevrilmiş bir cümle değil, `invalid_time` kısa
/// kodudur; kullanıcıya gösterilecek cümleyi uygulama seçer.\
/// The text is not in the stored form `14:30`. Its text is not a translated sentence but the short
/// code `invalid_time`; the app chooses the sentence shown to the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseTimeError;

impl fmt::Display for ParseTimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("invalid_time")
    }
}

impl std::error::Error for ParseTimeError {}

impl FromStr for Time {
    type Err = ParseTimeError;

    /// Yalnız saklanan biçimi okur: `14:30`.\
    /// Reads only the stored form: `14:30`.
    fn from_str(text: &str) -> Result<Self, ParseTimeError> {
        let style = TimeStyle {
            separator: ':',
            halves: None,
        };
        style
            .parse(text)
            .filter(|time| time.to_string() == text)
            .ok_or(ParseTimeError)
    }
}

impl TimeStyle {
    /// Saatin bu dildeki yazımı: `14:30` veya `2:30 PM`.\
    /// The time as this language writes it: `14:30` or `2:30 PM`.
    #[must_use]
    pub fn format(self, time: Time) -> String {
        let (hour, minute, mark) = (time.hour, time.minute, self.separator);
        match self.halves {
            None => format!("{hour:02}{mark}{minute:02}"),
            Some((before, after)) => {
                let half = if hour < 12 { before } else { after };
                format!("{}{mark}{minute:02} {half}", (hour + 11) % 12 + 1)
            }
        }
    }

    /// Saat ile dakikayı ayırabilen karakter mi?\
    /// Can the character separate the hour and the minute?
    #[must_use]
    pub fn is_separator(self, letter: char) -> bool {
        letter == self.separator || matches!(letter, ':' | '.')
    }

    /// Yazılan saat. Dil 12 saatlik yazsa da işaretsiz yazı 24 saatlik okunur.\
    /// The time written. Text without a sign is read as 24-hour even if the language uses 12.
    #[must_use]
    pub fn parse(self, text: &str) -> Option<Time> {
        let mut text = plain_digits(trim(text)).to_lowercase();
        text.retain(|letter| !is_invisible(letter));
        let (own_before, own_after) = self.halves.unwrap_or(("am", "pm"));
        let signs = [(own_before, 0), (own_after, 12), ("am", 0), ("pm", 12)];
        let half = signs.iter().find_map(|(sign, hours)| {
            let rest = text.strip_suffix(&sign.to_lowercase())?;
            Some((rest.trim_end().to_owned(), *hours))
        });
        let (digits, half) = match half {
            Some((rest, hours)) => (rest, Some(hours)),
            None => (text, None),
        };
        let (hour, minute) = digits.split_once(|letter| self.is_separator(letter))?;
        let is_number = |part: &str| part.chars().all(|letter| letter.is_ascii_digit());
        if !(1..=2).contains(&hour.len()) || minute.len() != 2 {
            return None;
        }
        if !is_number(hour) || !is_number(minute) {
            return None;
        }
        let hour: u8 = hour.parse().ok()?;
        let hour = match half {
            Some(_) if !(1..=12).contains(&hour) => return None,
            Some(hours) => hour % 12 + hours,
            None => hour,
        };
        Time::new(hour, minute.parse().ok()?)
    }
}

/// Bir gün ve o günün bir dakikası. Saat dilimi taşımaz. Saklanan yazımı `2026-12-25T14:30`
/// biçimindedir.\
/// A day and a minute of that day. It carries no time zone. It is stored in the form
/// `2026-12-25T14:30`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DateTime {
    /// Gün.\
    /// Day.
    pub date: Date,
    /// Saat.\
    /// Time.
    pub time: Time,
}

impl DateTime {
    /// Günü ve saati birleştirir.\
    /// Joins the day and the time.
    #[must_use]
    pub const fn new(date: Date, time: Time) -> Self {
        Self { date, time }
    }

    /// 1970'ten bu yana geçen milisaniyenin gün ve saat karşılığı. `offset`, yerin o andaki saat farkıdır,
    /// dakikayla; Türkiye için 180.\
    /// The day and time of the milliseconds since 1970. `offset` is the difference of the place's clock at that
    /// moment, in minutes; 180 for Türkiye.
    ///
    /// ```
    /// use turevia_locale::{DateTime, Locale};
    ///
    /// let moment = DateTime::from_unix(1_798_750_800_000, 180).unwrap();
    /// assert_eq!(Locale::TURKISH.format_date_time(moment), "01.01.2027 00:00");
    /// ```
    #[must_use]
    pub fn from_unix(milliseconds: i64, offset: i32) -> Option<Self> {
        let minutes = milliseconds.div_euclid(60_000) + i64::from(offset);
        let days = i32::try_from(minutes.div_euclid(24 * 60)).ok()?;
        let of_day = minutes.rem_euclid(24 * 60);
        let part = |value: i64| u8::try_from(value).ok();
        let time = Time::new(part(of_day / 60)?, part(of_day % 60)?)?;
        let date = Date::new(1970, 1, 1)?.add_days(days)?;
        Some(Self::new(date, time))
    }

    /// Bu an ötekinden sonra mı? `>` işaretinden farkı, sabitlerde de çalışmasıdır.\
    /// Is this moment after the other? Unlike the `>` sign, it also works in constants.
    #[must_use]
    pub const fn is_after(self, other: Self) -> bool {
        self.date.is_after(other.date)
            || !other.date.is_after(self.date) && self.time.is_after(other.time)
    }
}

impl fmt::Display for DateTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}T{}", self.date, self.time)
    }
}

/// Yazı, saklanan `2026-12-25T14:30` biçiminde değil; tarihi, saati veya ikisi birden yanlıştır.
/// Yazısı çevrilmiş bir cümle değil, `invalid_date_time` kısa kodudur; kullanıcıya gösterilecek
/// cümleyi uygulama seçer.\
/// The text is not in the stored form `2026-12-25T14:30`; its date, its time or both are wrong. Its
/// text is not a translated sentence but the short code `invalid_date_time`; the app chooses the
/// sentence shown to the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseDateTimeError;

impl fmt::Display for ParseDateTimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("invalid_date_time")
    }
}

impl std::error::Error for ParseDateTimeError {}

impl FromStr for DateTime {
    type Err = ParseDateTimeError;

    /// Yalnız saklanan biçimi okur: `2026-12-25T14:30`.\
    /// Reads only the stored form: `2026-12-25T14:30`.
    fn from_str(text: &str) -> Result<Self, ParseDateTimeError> {
        let (date, time) = text.split_once('T').ok_or(ParseDateTimeError)?;
        let date = date.parse().map_err(|_| ParseDateTimeError)?;
        let time = time.parse().map_err(|_| ParseDateTimeError)?;
        Ok(Self::new(date, time))
    }
}

impl Locale {
    /// Tarih ile saatin bu dildeki yazımı: `25.12.2026 14:30`.\
    /// Date and time as this language writes them: `25.12.2026 14:30`.
    #[must_use]
    pub fn format_date_time(&self, moment: DateTime) -> String {
        let (date, time) = (
            self.dates.format(moment.date),
            self.times.format(moment.time),
        );
        format!("{date} {time}")
    }

    /// Yazılan tarih ve saat; aralarında boşluk bulunur.\
    /// The date and time written; there is a space between them.
    #[must_use]
    pub fn parse_date_time(&self, text: &str) -> Option<DateTime> {
        let text = trim(text);
        let spaces = text.match_indices(char::is_whitespace);
        spaces
            .filter_map(|(at, _)| {
                let date = self.dates.parse(text[..at].trim_end_matches(','))?;
                Some(DateTime::new(date, self.times.parse(&text[at..])?))
            })
            .next()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn time(hour: u8, minute: u8) -> Time {
        Time::new(hour, minute).unwrap()
    }

    /// Gece yarısı ile öğle 12 saatlik yazımda kolay karışır ve randevu yarım gün kayar. Dört saat
    /// üç dilde yazılıp geri okunur, geçersiz yazımlar reddedilir.
    /// Midnight and noon are easily mixed up in the 12-hour style, moving an appointment by half a
    /// day. Four times are written and read back in three languages, and invalid styles are
    /// refused.
    #[test]
    fn times_follow_the_locale() {
        for (locale, morning, midnight, noon, evening) in [
            (Locale::TURKISH, "09:05", "00:00", "12:00", "14:30"),
            (
                Locale::ENGLISH,
                "9:05 AM",
                "12:00 AM",
                "12:00 PM",
                "2:30 PM",
            ),
            (Locale::ARABIC, "9:05 ص", "12:00 ص", "12:00 م", "2:30 م"),
        ] {
            for (text, value) in [
                (morning, time(9, 5)),
                (midnight, time(0, 0)),
                (noon, time(12, 0)),
                (evening, time(14, 30)),
            ] {
                assert_eq!(locale.times.format(value), text);
                assert_eq!(locale.times.parse(text), Some(value), "{text}");
            }
            assert_eq!(locale.times.parse("14.30"), Some(time(14, 30)));
            assert_eq!(locale.times.parse(" ١٤:٣٠ "), Some(time(14, 30)));
        }
        assert_eq!(Locale::ENGLISH.times.parse("2:30pm"), Some(time(14, 30)));
        for text in [
            "24:00", "9", "9:5", "13:00 PM", "0:10 AM", "1430", "9:60", ":30", "+9:30",
        ] {
            assert_eq!(Locale::ENGLISH.times.parse(text), None, "{text}");
        }
    }

    /// Tarih ile saat birlikte de her dilde aynı ana dönmeli. Aynı an üç dilde ve saklama biçiminde
    /// yazılıp okunur, önce ve sonra karşılaştırması denenir.
    /// Date and time together must come back to the same moment in every language. The same moment
    /// is written and read in three languages and in the stored form, and before and after are
    /// compared.
    #[test]
    fn a_moment_is_written_read_and_stored() {
        let moment = DateTime::new(Date::new(2026, 12, 5).unwrap(), time(14, 30));
        for (locale, text) in [
            (Locale::TURKISH, "05.12.2026 14:30"),
            (Locale::ENGLISH, "12/05/2026 2:30 PM"),
            (Locale::ARABIC, "05/12/2026 2:30 م"),
        ] {
            assert_eq!(locale.format_date_time(moment), text);
            assert_eq!(locale.parse_date_time(text), Some(moment), "{text}");
        }
        let turkish = Locale::TURKISH;
        assert_eq!(turkish.parse_date_time("5 12 2026, 14.30"), Some(moment));
        assert_eq!(turkish.parse_date_time("05.12.2026"), None);
        assert_eq!(moment.to_string(), "2026-12-05T14:30");
        assert_eq!("2026-12-05T14:30".parse(), Ok(moment));
        for wrong in ["2026-12-05T9:30", "2026-02-30T14:30", "2026-12-05"] {
            let error = wrong.parse::<DateTime>().unwrap_err();
            assert_eq!(error.to_string(), "invalid_date_time", "{wrong}");
        }
        assert_eq!("9:30".parse::<Time>(), Err(ParseTimeError));
        assert!(moment.is_after(DateTime::new(moment.date, time(14, 29))));
        assert!(!moment.is_after(moment));
    }
}
