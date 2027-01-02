//! Uygulamanın ayar ekranını telefona açar.
//! Opens the settings screen of an app to the phone.

use turevia_screens::{SettingGroup, SettingLine};

use crate::TableOption;

/// Ayar ekranının bir bölümü.
/// A part of the settings screen.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SettingPart {
    /// Başlığı.
    /// Its title.
    pub title: String,
    /// Ayarları.
    /// Its settings.
    pub settings: Vec<SettingRow>,
}

/// Ayar ekranının bir satırı; değeri formdadır.
/// A row of the settings screen; its value is in the form.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SettingRow {
    /// Formdaki alanın adı.
    /// The name of the field in the form.
    pub name: String,
    /// Başlığı.
    /// Its title.
    pub label: String,
    /// Açıklaması.
    /// Its explanation.
    pub help: Option<String>,
    /// Seçenekleri.
    /// Its options.
    pub options: Vec<TableOption>,
    /// Değerin nereden geldiği ve varsa kurumlara çizilen sınır.
    /// Where the value comes from and the limit set for the tenants, if there is one.
    pub note: String,
    /// Kendi değerini bırakan düğmenin yazısı; kendi değeri yoksa düğme de yoktur.
    /// The text of the button that lets go of the own value; without an own value there is no button
    /// either.
    pub back: Option<String>,
    /// Kurumlara sınır çizilebilir mi?
    /// Can a limit be set for the tenants?
    pub limited: bool,
}

/// Ayar ekranının bölümlerini telefon için hazırlar.
/// Prepares the parts of the settings screen for the phone.
#[must_use]
pub fn setting_parts(groups: Vec<SettingGroup>) -> Vec<SettingPart> {
    let parts = groups.into_iter().map(|group| SettingPart {
        title: group.title,
        settings: group.settings.into_iter().map(row).collect(),
    });
    parts.collect()
}

fn row(line: SettingLine) -> SettingRow {
    let limited = line.limit.is_some();
    let notes = [Some(line.source), line.limit].into_iter().flatten();
    let notes: Vec<_> = notes.filter(|note| !note.is_empty()).collect();
    SettingRow {
        name: line.name.to_owned(),
        label: line.label,
        help: line.help,
        options: line.options.iter().map(Into::into).collect(),
        note: notes.join(" · "),
        back: line.back,
        limited,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neyi: sınır düğmesi ve satırın notu. Niçin: sınır çizilebilen ama daha çizilmemiş ayarda düğme
    /// görünmeli, not ise boş bir bölümle bitmemelidir. Nasıl: sınırı boş, dolu ve olmayan üç satır verilir.
    /// What: the limit button and the note of the row. Why: in a setting that can have a limit but has none
    /// yet the button must be seen, and the note must not end with an empty part. How: three rows are given,
    /// with an empty limit, with a limit and without one.
    #[test]
    fn an_empty_limit_still_has_its_button() {
        let line = || SettingLine::new("due", "Due").source("Default value");
        let settings = vec![line().limit(""), line().limit("1 to 5"), line()];
        let title = "Invoice".to_owned();
        let parts = setting_parts(vec![SettingGroup { title, settings }]);
        let seen = parts[0].settings.iter();
        let seen: Vec<_> = seen.map(|row| (row.note.as_str(), row.limited)).collect();
        let expected = [
            ("Default value", true),
            ("Default value · 1 to 5", true),
            ("Default value", false),
        ];
        assert_eq!(seen, expected);
    }
}
