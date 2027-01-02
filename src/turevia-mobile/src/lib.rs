//! Kuralları ve yazıları Kotlin'e ve Swift'e açar.
//! Opens the rules and the texts to Kotlin and Swift.
//!
//! Uygulama kendi küçük Rust paketini bunun üzerine kurar; çeviri dosyaları, kendi dilleri ve
//! kuralları o pakettedir.
//! The app builds its own small Rust package on top of this one; its translation files, its own
//! languages and its rules are in that package.

mod agenda;
mod board;
mod chart;
mod entry;
mod fault;
mod flow;
mod form;
mod inbox;
mod navigation;
mod notes;
mod notice;
mod people;
mod report;
mod setting;
mod sheet;
mod stream;
mod table;
mod tree;

use std::collections::HashMap;

use turevia_locale::{Direction, Locale, Texts, Value, Weekday, fill};
use turevia_messages::Words;

pub use agenda::{AgendaDay, AgendaEvent, AgendaMonth, AgendaStrip, AgendaWeek, PhoneAgenda};
pub use board::{BoardCard, BoardColumn, BoardStep, PhoneBoard};
pub use chart::{
    ChartBar, ChartEntry, ChartPoint, ChartRun, ChartSlice, ChartSpot, ChartTick, PhoneChange,
    PhoneChart, PhoneChartKind, change_between, trend_points,
};
pub use entry::{
    CodeWay, CodeWayFacts, DeviceRow, PhoneKeys, PhoneSession, PhoneStep, PhoneTenant, QrSquares,
    code_form, code_way_facts, device_row, invitation_detail, invitation_form, new_password_form,
    password_help, qr_squares, read_fields, read_open_sessions, read_sign_in, renew_after,
    reset_form, sign_in_form, spaced_key, write_fields,
};
pub use fault::{KeptCrash, PhoneFault, drop_crashes, keep_crash, request_key};
pub use flow::{FlowLine, FlowOptions, PhoneFlow};
pub use form::{
    Day, FieldKeyboard, FieldKind, FieldState, FieldValue, ListedFile, Moment, PhoneForm, Pressed,
    Sending, Typed, add_chosen, ready_colors, search_options, shift_chosen,
};
pub use inbox::{
    ChatLine, ChatPage, ChatRun, InboxLine, MailFilter, MailPage, MailState, MailWork, PhoneChats,
    PhoneMails,
};
pub use navigation::{NavItem, NavLine, PhoneNavigation, fits_bar, initials};
pub use notes::{NoteCard, NoteTodo, NoteWork, NotesState, PhoneNotes};
pub use notice::{
    NoticeLook, NoticeOrder, NoticePlace, NoticeSpot, badge_text, notice_seconds,
    notice_soft_share, notice_spot,
};
pub use people::{PhonePerson, PhoneTag, StateMark, cards_beside};
pub use report::PhoneReport;
pub use setting::{SettingPart, SettingRow, setting_parts};
pub use sheet::{PhoneSheet, SheetCell, SheetPressed, SheetRecord, SheetSpot, SheetState};
pub use stream::{StreamChange, StreamDay, StreamRecord, stream_days};
pub use table::{
    ColumnState, PhoneTable, TableFilter, TableOption, TableRecord, TableState, TableValue,
    WholeReport,
};
pub use tree::{PathStep, PhoneTree, TreeLine};

uniffi::setup_scaffolding!();

/// Arayüzün dili.
/// The language of the interface.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct Language {
    /// Kısa adı, örneğin `tr`. Kullanıcının seçimi bununla saklanır.
    /// Its short name, for example `tr`. The user's choice is stored with it.
    pub id: String,
    /// Sağdan sola mı yazılıyor?
    /// Is it written right to left?
    pub right_to_left: bool,
    /// Saat öğleden önce ve sonra diye mi yazılıyor?
    /// Is the time written as before and after noon?
    pub twelve_hours: bool,
    /// Telefonun kendi takvimini ve rakamlarını aynı yazıma getiren ad: `tr-u-fw-mon-nu-latn`.
    /// The name that brings the phone's own calendar and digits to the same writing:
    /// `tr-u-fw-mon-nu-latn`.
    pub phone_id: String,
}

impl Language {
    /// Dilin yazım kuralları. Uygulamanın sunmadığı dilde İngilizce kullanılır.
    /// The writing rules of the language. English is used for a language the app does not offer.
    #[must_use]
    pub fn locale(&self) -> Locale {
        Locale::choose(&self.id)
    }
}

impl From<Locale> for Language {
    fn from(locale: Locale) -> Self {
        Self {
            id: locale.id.to_owned(),
            right_to_left: locale.direction == Direction::RightToLeft,
            twelve_hours: locale.times.halves.is_some(),
            phone_id: format!("{}-u-fw-{}-nu-latn", locale.id, day_id(locale.week_start)),
        }
    }
}

const fn day_id(day: Weekday) -> &'static str {
    match day {
        Weekday::Monday => "mon",
        Weekday::Tuesday => "tue",
        Weekday::Wednesday => "wed",
        Weekday::Thursday => "thu",
        Weekday::Friday => "fri",
        Weekday::Saturday => "sat",
        Weekday::Sunday => "sun",
    }
}

/// Yazıya konacak değer.
/// The value to put into the text.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum TextValue {
    /// Tam sayı; dilin yazımıyla görünür ve yazının sayıya göre biçimini seçer.
    /// Whole number; it is written the way the language does and selects the plural form of the
    /// text.
    Number {
        /// Sayı.
        /// Number.
        number: i64,
    },
    /// Hazır yazı.
    /// Ready text.
    Text {
        /// Yazı.
        /// Text.
        text: String,
    },
}

/// Uygulamanın sunduğu diller.
/// The languages the app offers.
#[must_use]
#[uniffi::export]
pub fn languages() -> Vec<Language> {
    let offered = Locale::offered().iter();
    offered.copied().map(Language::from).collect()
}

/// Kullanıcının dil listesinden (`tr-TR,en-US`) sunulan ilk dil; hiçbiri yoksa İngilizce.
/// The first offered language from the user's language list (`tr-TR,en-US`); English if there is
/// none.
#[must_use]
#[uniffi::export]
pub fn choose_language(languages: &str) -> Language {
    Locale::choose(languages).into()
}

/// Hazır ortak sözler, anahtarlarıyla.
/// Ready common words, by key.
#[must_use]
#[uniffi::export]
pub fn ready_words(language: &Language) -> HashMap<String, String> {
    texts::<Words>(language)
}

/// `{ $ad }` yerlerini değerlerle doldurur, sayıya göre biçimi seçer.
/// Fills the `{ $name }` places with the values and selects the form by the number.
#[must_use]
#[uniffi::export]
pub fn fill_text(text: &str, language: &Language, values: HashMap<String, TextValue>) -> String {
    let values: Vec<(&str, Value)> = values
        .iter()
        .map(|(name, value)| {
            let value = match value {
                TextValue::Number { number } => Value::Number(*number),
                TextValue::Text { text } => Value::Text(text.clone()),
            };
            (name.as_str(), value)
        })
        .collect();
    fill(text, &language.locale(), &values)
}

/// Tam sayı olarak saklanan değerin yazımı: iki basamakta `123450`, Türkçede `1.234,50` olur.
/// The written form of a value stored as a whole number: with two decimals `123450` becomes
/// `1.234,50` in Turkish.
#[must_use]
#[uniffi::export]
pub fn format_number(value: i64, decimals: u8, language: &Language) -> String {
    language.locale().numbers.format(value, decimals)
}

/// Çeviri dosyasının bir dildeki yazıları, anahtarlarıyla. Uygulama kendi yazılarını bununla açar.
/// The texts of a translation file in one language, by key. The app opens its own texts with this.
#[must_use]
pub fn texts<T: Texts>(language: &Language) -> HashMap<String, String> {
    let named = T::of(&language.locale()).named();
    named
        .into_iter()
        .map(|(key, text)| (key.to_owned(), text.to_owned()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neyi: telefonun dilinden yönün, sözlerin ve sayı yazımının seçilmesi. Niçin: Kotlin ve Swift
    /// bunların hepsini tek yerden alır; biri yanlışsa bütün ekran bozulur. Nasıl: Arapça, Türkçe
    /// ve hazır olmayan Almanca telefon dili verilir.
    /// What: the direction, the words and the number marks are chosen from the language of the
    /// phone. Why: Kotlin and Swift take all of them from one place, and one mistake breaks the
    /// whole screen. How: an Arabic, a Turkish and a German phone are given; German is not ready.
    #[test]
    fn a_language_carries_its_direction_words_and_number_marks() {
        let arabic = choose_language("ar-EG,en-US");
        assert!(arabic.right_to_left);
        assert_eq!(arabic.phone_id, "ar-u-fw-sat-nu-latn");
        assert_eq!(ready_words(&arabic)["save"], "حفظ");
        let turkish = choose_language("tr-TR");
        assert_eq!(format_number(123_450, 2, &turkish), "1.234,50");
        assert_eq!(choose_language("de-DE").id, "en");
        assert_eq!(languages().len(), 3);
    }

    /// Neyi: sayının çeviri cümlesine çoğul biçimiyle ulaşması. Niçin: köprü sayıyı yazıya
    /// çevirirse “1 items” gibi yanlış cümle kurulur. Nasıl: aynı cümle bir ve bin iki yüz için
    /// doldurulur.
    /// What: a number reaches the translated sentence with its plural form. Why: if the bridge
    /// turned the number into text, a wrong sentence such as “1 items” would be built. How: the
    /// same sentence is filled for one and for twelve hundred.
    #[test]
    fn a_number_reaches_the_text_with_its_form() {
        let text = "{ $count ->\n [one] one item\n *[other] { $count } items\n}";
        let count = |number| HashMap::from([("count".to_owned(), TextValue::Number { number })]);
        let english = choose_language("en");
        assert_eq!(fill_text(text, &english, count(1)), "one item");
        assert_eq!(fill_text(text, &english, count(1_200)), "1,200 items");
    }
}
