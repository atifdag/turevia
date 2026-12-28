//! Örnek uygulamanın bütün platformlarda ortak bölümü: kullanıcının seçimleri ve üç dilde yazılar.

use turevia_locale::Locale;
use turevia_theme::{Look, Theme};

/// Seçilebilen diller ve kendi dillerindeki adları.
pub const LANGUAGES: [(Locale, &str); 3] = [
    (Locale::TURKISH, "Türkçe"),
    (Locale::ENGLISH, "English"),
    (Locale::ARABIC, "العربية"),
];

/// Kullanıcının dili, teması ve görünümü.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Choices {
    /// Dil.
    pub locale: Locale,
    /// Tema.
    pub theme: Theme,
    /// Açık, koyu veya sistemin seçimi.
    pub look: Look,
}

impl Choices {
    /// `lang=ar&theme=spring&look=dark` yazısından okur; tanınmayan değer yok sayılır.
    /// Dil yazılmamışsa ortamın dili olan `locale` kullanılır.
    #[must_use]
    pub fn read(text: &str, locale: Locale) -> Self {
        let mut choices = Self {
            locale,
            theme: Theme::TUREVIA,
            look: Look::System,
        };
        for (key, value) in text.split('&').filter_map(|part| part.split_once('=')) {
            match key {
                "lang" => {
                    if let Some((locale, _)) = LANGUAGES.iter().find(|(one, _)| one.id == value) {
                        choices.locale = *locale;
                    }
                }
                "theme" => {
                    if let Some(theme) = Theme::ALL.into_iter().find(|one| one.id == value) {
                        choices.theme = theme;
                    }
                }
                "look" => choices.look = Look::from_id(value).unwrap_or(choices.look),
                _ => {}
            }
        }
        choices
    }

    /// `read` ile okunan yazı.
    #[must_use]
    pub fn write(&self) -> String {
        let (lang, theme, look) = (self.locale.id, self.theme.id, self.look.id());
        format!("lang={lang}&theme={theme}&look={look}")
    }

    /// Seçili dilin yazıları.
    #[must_use]
    pub fn texts(&self) -> &'static Texts {
        match self.locale.id {
            "tr" => &TURKISH,
            "ar" => &ARABIC,
            _ => &ENGLISH,
        }
    }
}

/// Örnek uygulamanın bir dildeki yazıları.
#[allow(missing_docs)]
pub struct Texts {
    pub title: &'static str,
    pub language: &'static str,
    pub theme: &'static str,
    /// `Theme::ALL` sırasıyla.
    pub themes: [&'static str; 5],
    pub look: &'static str,
    /// `Look::ALL` sırasıyla.
    pub looks: [&'static str; 3],
    pub buttons: &'static str,
    pub save: &'static str,
    pub cancel: &'static str,
    pub details: &'static str,
    pub details_tip: &'static str,
    pub delete: &'static str,
    pub disabled: &'static str,
    pub pressed: &'static str,
    pub wait: &'static str,
    pub icons: &'static str,
    pub people: &'static str,
    pub about: &'static str,
}

/// Uydurma kişiler: adı ve tutarı, iki kesir basamağıyla.
pub const PEOPLE: [(&str, i64); 4] = [
    ("Işık Yağmur", 123_450),
    ("Ada Brook", 98_700),
    ("محمد علي", 4_500),
    ("Çağrı Öz", 1_000_000),
];

const TURKISH: Texts = Texts {
    title: "Turevia örnekleri",
    language: "Dil",
    theme: "Tema",
    themes: ["Turevia", "Bahar", "Yaz", "Güz", "Kış"],
    look: "Görünüm",
    looks: ["Sistem", "Açık", "Koyu"],
    buttons: "Düğmeler",
    save: "Kaydet",
    cancel: "Vazgeç",
    details: "Ayrıntılar",
    details_tip: "Son değişiklikleri gösterir",
    delete: "Sil",
    disabled: "Pasif",
    pressed: "Basılma sayısı",
    wait: "Bekletme",
    icons: "Simgeler",
    people: "Kişiler",
    about: "Bütün kayıtlar uydurmadır; hiçbir yere bilgi gönderilmez.",
};

const ENGLISH: Texts = Texts {
    title: "Turevia gallery",
    language: "Language",
    theme: "Theme",
    themes: ["Turevia", "Spring", "Summer", "Autumn", "Winter"],
    look: "Look",
    looks: ["System", "Light", "Dark"],
    buttons: "Buttons",
    save: "Save",
    cancel: "Cancel",
    details: "Details",
    details_tip: "Shows the latest changes",
    delete: "Delete",
    disabled: "Disabled",
    pressed: "Times pressed",
    wait: "Keep waiting",
    icons: "Icons",
    people: "People",
    about: "All records are made up; nothing is sent anywhere.",
};

const ARABIC: Texts = Texts {
    title: "أمثلة Turevia",
    language: "اللغة",
    theme: "السمة",
    themes: ["Turevia", "الربيع", "الصيف", "الخريف", "الشتاء"],
    look: "المظهر",
    looks: ["النظام", "فاتح", "داكن"],
    buttons: "الأزرار",
    save: "حفظ",
    cancel: "إلغاء",
    details: "التفاصيل",
    details_tip: "يعرض آخر التغييرات",
    delete: "حذف",
    disabled: "معطّل",
    pressed: "عدد الضغطات",
    wait: "وضع الانتظار",
    icons: "الأيقونات",
    people: "الأشخاص",
    about: "كل السجلات مختلقة، ولا تُرسل أي معلومات.",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choices_are_read_back_and_unknown_ones_are_ignored() {
        let read = |text: &str| Choices::read(text, Locale::ENGLISH);
        let choices = read("lang=ar&theme=autumn&look=dark");
        assert_eq!(choices.texts().save, "حفظ");
        assert_eq!(read(&choices.write()), choices);
        assert_eq!(read("lang=xx&theme=\"><b>&look"), read(""));
        assert_eq!(read("").texts().save, "Save");
    }
}
