//! Akışı telefonun ekranına açar.
//! Opens the timeline to the phone's screen.

use turevia_locale::{Date, Locale};
use turevia_messages::Words;
use turevia_screens::{Change, Moment, by_day};

use crate::PhonePerson;
use crate::people::told;

/// Akışın bir günü.
/// A day of the timeline.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct StreamDay {
    /// Günün adı.
    /// The name of the day.
    pub title: String,
    /// Kayıtları, yeni olan üstte.
    /// Its records with the new one on top.
    pub records: Vec<StreamRecord>,
}

/// Akıştaki bir kayıt.
/// A record in the timeline.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct StreamRecord {
    /// Simgesinin kısa adı.
    /// The short name of its icon.
    pub icon: String,
    /// Simgenin renginin türü.
    /// The kind of the color of the icon.
    pub tone: String,
    /// Ne olduğu.
    /// What happened.
    pub title: String,
    /// Saati.
    /// The time.
    pub time: String,
    /// Yapan kişi.
    /// The person who did it.
    pub person: Option<PhonePerson>,
    /// İlgili kaydın kısa adı.
    /// The short name of the related record.
    pub record_id: Option<String>,
    /// İlgili kaydın başlığı.
    /// The title of the related record.
    pub record_title: Option<String>,
    /// Değişen değerler.
    /// The values that changed.
    pub changes: Vec<StreamChange>,
    /// Yorum.
    /// The comment.
    pub comment: Option<String>,
}

/// Kayıtta değişen bir değer.
/// A value that changed in a record.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct StreamChange {
    /// Neyin değiştiği.
    /// What changed.
    pub label: String,
    /// Eski değer; yoksa boştur.
    /// The old value; empty if there is none.
    pub before: String,
    /// Yeni değer.
    /// The new value.
    pub after: String,
    /// Ekran okuyucunun okuduğu.
    /// What the screen reader reads.
    pub told: String,
}

/// Kayıtları günlere böler; yeni gün ve yeni kayıt üsttedir.
/// Divides the records into days with the new day and the new record on top.
#[must_use]
pub fn stream_days(records: &[Moment], today: Date, locale: &Locale) -> Vec<StreamDay> {
    let days = by_day(records, |one| one.at, today).into_iter();
    days.map(|(day, records)| StreamDay {
        title: day.text(locale),
        records: records.into_iter().map(|one| record(one, locale)).collect(),
    })
    .collect()
}

fn record(own: &Moment, locale: &Locale) -> StreamRecord {
    let words = Words::of(locale);
    let change = |change: &Change| {
        let before = match change.before.as_str() {
            "" => String::new(),
            before => format!("{}: {before}", words.changed_from),
        };
        let after = format!("{}: {}", words.changed_to, change.after);
        StreamChange {
            label: change.label.clone(),
            before: change.before.clone(),
            after: change.after.clone(),
            told: format!("{}: {}", change.label, told([before, after])),
        }
    };
    let (id, title) = own.record.clone().unzip();
    StreamRecord {
        icon: own.icon.id().to_owned(),
        tone: own.tone.id().to_owned(),
        title: own.title.clone(),
        time: locale.times.format(own.at.time),
        person: own.person.as_ref().map(Into::into),
        record_id: id,
        record_title: title,
        changes: own.changes.iter().map(change).collect(),
        comment: own.comment.clone(),
    }
}

#[cfg(test)]
mod tests {
    use turevia_theme::Icon;

    use super::*;

    /// Neyi: günlerin adı ve değişen değerin okunuşu. Niçin: üstü çizili eski değeri gören anlar,
    /// ekran okuyucu ise hangisinin yeni olduğunu yazıdan öğrenir. Nasıl: iki güne düşen iki kayıt
    /// verilir.
    /// What: the names of the days and how a changed value is read. Why: a person who sees the crossed
    /// old value understands it, but a screen reader learns which one is new from the text. How: two
    /// records on two days are given.
    #[test]
    fn the_days_are_named_and_a_change_is_told() {
        let at = |text: &str| text.parse().unwrap();
        let old = Moment::new(Icon::Add, "ekledi", at("2026-12-24T17:20"));
        let new = Moment::new(Icon::Edit, "değiştirdi", at("2026-12-25T09:05"))
            .change("Durum", "Bekliyor", "Sürüyor")
            .change("Not", "", "Acele");
        let today = Date::new(2026, 12, 25).unwrap();
        let days = stream_days(&[old, new], today, &Locale::TURKISH);
        assert_eq!(
            (days[0].title.as_str(), days[1].title.as_str()),
            ("Bugün", "Dün")
        );
        let changes = &days[0].records[0].changes;
        assert_eq!(
            changes[0].told,
            "Durum: Eski değer: Bekliyor, Yeni değer: Sürüyor"
        );
        assert_eq!(changes[1].told, "Not: Yeni değer: Acele");
    }
}
