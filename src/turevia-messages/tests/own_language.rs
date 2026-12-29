//! Uygulamanın hazır yazıyı değiştirmesi ve dil eklemesi. Seçim bütün programda geçerli olduğu
//! için kendi programında denenir.
//! An app changing a ready text and adding a language. The choice applies to the whole program, so
//! it is tried in a program of its own.

use turevia_locale::{
    DateOrder, DateStyle, Direction, Locale, NumberStyle, Plurals, TimeStyle, Weekday,
};
use turevia_messages::{Messages, Words};
use turevia_validation::{Code, Error};

const GERMAN: Locale = Locale {
    id: "de",
    direction: Direction::LeftToRight,
    numbers: NumberStyle {
        decimal: ',',
        group: '.',
    },
    dates: DateStyle {
        order: DateOrder::DayMonthYear,
        separator: '.',
    },
    times: TimeStyle {
        separator: ':',
        halves: None,
    },
    week_start: Weekday::Monday,
    plurals: Plurals::One,
    alphabet: Locale::ENGLISH.alphabet,
};

/// Uygulama sözleri değiştirip yeni dil ekleyebilmeli, sunmadığı dil seçilmemeli. Türkçenin bir
/// sözü değiştirilir, Almanca eklenir; seçilen dil, sözler ve hata cümlesi okunur.
/// An app must be able to change words and add a language, and one it does not offer must not be
/// chosen. A Turkish word is changed and German is added; the chosen language, the words and an
/// error sentence are read.
#[test]
fn an_app_changes_words_and_adds_a_language() {
    static WORDS: [(&str, Words); 2] = [
        ("tr", Words::TURKISH.with("save = Sakla")),
        ("de", Words::ENGLISH.with("save = Speichern")),
    ];
    static MESSAGES: [(&str, Messages); 1] =
        [("de", Messages::ENGLISH.with("required = Bitte ausfüllen."))];

    assert_eq!(Locale::choose("de-DE"), Locale::ENGLISH);
    Locale::offer(&[Locale::TURKISH, GERMAN]);
    Words::replace(&WORDS);
    Messages::replace(&MESSAGES);

    assert_eq!(Locale::choose("de-DE,en"), GERMAN);
    assert_eq!(
        Locale::choose("ar"),
        Locale::TURKISH,
        "sunulmayan dil seçilmez"
    );
    let turkish = Words::of(&Locale::TURKISH);
    assert_eq!((turkish.save, turkish.cancel), ("Sakla", "Vazgeç"));
    let german = Words::of(&GERMAN);
    assert_eq!((german.save, german.cancel), ("Speichern", "Cancel"));
    let error = Error::new(Code::Required);
    let sentence = Messages::of(&GERMAN).text(&error, &GERMAN);
    assert_eq!(sentence.as_deref(), Some("Bitte ausfüllen."));
}
