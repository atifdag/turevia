//! Bir dilin yazım alışkanlıkları.\
//! The writing habits of one language.

use std::sync::{PoisonError, RwLock};

use crate::{DateOrder, DateStyle, NumberStyle, Plurals, TimeStyle, Weekday};

static OFFERED: RwLock<&[Locale]> = RwLock::new(&Locale::ALL);

/// Yazının okunduğu yön.\
/// The direction in which text is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Soldan sağa.\
    /// Left to right.
    LeftToRight,
    /// Sağdan sola.\
    /// Right to left.
    RightToLeft,
}

impl Direction {
    /// Sayfanın `dir` değeri.\
    /// The `dir` value of the page.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::LeftToRight => "ltr",
            Self::RightToLeft => "rtl",
        }
    }

    /// Metnin kendi yönü. İlk harfi belirler; harfi olmayan metnin yönü yoktur.\
    /// The text's own direction. Its first letter decides; a text without letters has no direction.
    ///
    /// ```
    /// use turevia_locale::Direction;
    ///
    /// assert_eq!(Direction::of("(1) Merhaba"), Some(Direction::LeftToRight));
    /// assert_eq!(Direction::of("2026: مرحبا Ada"), Some(Direction::RightToLeft));
    /// assert_eq!(Direction::of("10:42"), None);
    /// ```
    #[must_use]
    pub fn of(text: &str) -> Option<Self> {
        let first = text.chars().find(|letter| letter.is_alphabetic())?;
        // İbranice, Arapça ve onların eski yazılışları.
        // Hebrew, Arabic and their older scripts.
        let right_to_left = matches!(
            first,
            '\u{590}'..='\u{8ff}' | '\u{fb1d}'..='\u{fdff}' | '\u{fe70}'..='\u{fefc}'
        );
        Some(if right_to_left {
            Self::RightToLeft
        } else {
            Self::LeftToRight
        })
    }
}

/// Bir dilin yönü, sayı ve tarih yazımı. Uygulama başka bir dil için kendi değerini kurabilir.\
/// The direction of a language and how it writes numbers and dates. The app can build its own value
/// for another language.
///
/// Kullanıcının dilini tarayıcının veya işletim sisteminin verdiği listeden
/// [`choose`](Self::choose) seçer; hiçbiri hazır değilse İngilizceyi verir.\
/// [`choose`](Self::choose) picks the language of the user from the list given by the browser or
/// the operating system; if none of them is ready it gives English.
///
/// ```
/// use turevia_locale::{Direction, Locale};
///
/// assert_eq!(Locale::choose("tr-TR,tr;q=0.9,en;q=0.8").id, "tr");
/// assert_eq!(Locale::choose("xx").id, "en");
/// assert_eq!(Locale::ARABIC.direction, Direction::RightToLeft);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Locale {
    /// Dilin kısa adı, örneğin `tr`.\
    /// The short name of the language, for example `tr`.
    pub id: &'static str,
    /// Okuma yönü.\
    /// Reading direction.
    pub direction: Direction,
    /// Sayı yazımı.\
    /// How numbers are written.
    pub numbers: NumberStyle,
    /// Tarih yazımı.\
    /// How dates are written.
    pub dates: DateStyle,
    /// Saat yazımı.\
    /// How times are written.
    pub times: TimeStyle,
    /// Takvimde haftanın ilk günü.\
    /// The first day of the week in the calendar.
    pub week_start: Weekday,
    /// Sayıya göre değişen biçimler.\
    /// The forms that change with the number.
    pub plurals: Plurals,
    /// Alfabenin küçük harfleri, sözlük sırasıyla. Metinler buna göre sıralanır.\
    /// The lowercase letters of the alphabet in dictionary order. Texts are sorted by it.
    pub alphabet: &'static str,
}

impl Locale {
    /// Hazır diller.\
    /// The ready languages.
    pub const ALL: [Self; 3] = [Self::TURKISH, Self::ENGLISH, Self::ARABIC];

    /// Uygulamanın sunduğu dilleri bildirir; ortamın dili yalnız bunların arasından seçilir.
    /// Program açılırken bir kez çağrılır. Çağrılmazsa hazır diller sunulur.\
    /// Declares the languages the app offers; the language of the environment is chosen only from
    /// these. It is called once, when the program starts. If it is not called, the ready languages
    /// are offered.
    ///
    /// # Panics
    ///
    /// Liste boşsa durur.\
    /// Stops if the list is empty.
    pub fn offer(locales: &'static [Self]) {
        assert!(!locales.is_empty(), "en az bir dil sunulmalıdır");
        *OFFERED.write().unwrap_or_else(PoisonError::into_inner) = locales;
    }

    /// Uygulamanın sunduğu diller.\
    /// The languages the app offers.
    #[must_use]
    pub fn offered() -> &'static [Self] {
        *OFFERED.read().unwrap_or_else(PoisonError::into_inner)
    }

    /// Kısa adı verilen, sunulan dil.\
    /// The offered language with the given short name.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        let mut offered = Self::offered().iter();
        offered.find(|one| one.id.eq_ignore_ascii_case(id)).copied()
    }

    /// Kullanıcının dil listesinden sunulan ilk dil. Hiçbiri sunulmuyorsa İngilizce, o da
    /// sunulmuyorsa sunulan ilk dil.\
    /// The first offered language from the user's language list. If none is offered, English; if
    /// that is not offered either, the first language offered.
    ///
    /// Tarayıcının `Accept-Language` başlığını ve işletim sistemlerinin yazımını okur.\
    /// Reads the browser's `Accept-Language` header and the form the operating systems use.
    ///
    /// ```
    /// use turevia_locale::Locale;
    ///
    /// assert_eq!(Locale::choose("tr-TR,tr;q=0.9,en;q=0.8"), Locale::TURKISH);
    /// assert_eq!(Locale::choose("de-DE,ar;q=0.5"), Locale::ARABIC);
    /// assert_eq!(Locale::choose("ar_EG.UTF-8"), Locale::ARABIC);
    /// assert_eq!(Locale::choose("de-DE"), Locale::ENGLISH);
    /// assert_eq!(Locale::choose(""), Locale::ENGLISH);
    /// ```
    #[must_use]
    pub fn choose(languages: &str) -> Self {
        languages
            .split([',', ':'])
            .filter_map(|one| one.trim().split(['-', '_', '.', ';', '@']).next())
            .find_map(Self::from_id)
            .or_else(|| Self::from_id(Self::ENGLISH.id))
            .unwrap_or_else(|| Self::offered()[0])
    }

    /// Türkçe: `1.234,50` ve `25.12.2026`.\
    /// Turkish: `1.234,50` and `25.12.2026`.
    pub const TURKISH: Self = Self {
        id: "tr",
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
        alphabet: "abcçdefgğhıijklmnoöpqrsştuüvwxyz",
    };

    /// İngilizce: `1,234.50` ve `12/25/2026`.\
    /// English: `1,234.50` and `12/25/2026`.
    pub const ENGLISH: Self = Self {
        id: "en",
        direction: Direction::LeftToRight,
        numbers: NumberStyle {
            decimal: '.',
            group: ',',
        },
        dates: DateStyle {
            order: DateOrder::MonthDayYear,
            separator: '/',
        },
        times: TimeStyle {
            separator: ':',
            halves: Some(("AM", "PM")),
        },
        week_start: Weekday::Sunday,
        plurals: Plurals::One,
        alphabet: "abcdefghijklmnopqrstuvwxyz",
    };

    /// Arapça: `1,234.50` ve `25/12/2026`.\
    /// Arabic: `1,234.50` and `25/12/2026`.
    pub const ARABIC: Self = Self {
        id: "ar",
        direction: Direction::RightToLeft,
        numbers: Self::ENGLISH.numbers,
        dates: DateStyle {
            order: DateOrder::DayMonthYear,
            separator: '/',
        },
        times: TimeStyle {
            separator: ':',
            halves: Some(("ص", "م")),
        },
        week_start: Weekday::Saturday,
        plurals: Plurals::Arabic,
        alphabet: "ءابتثجحخدذرزسشصضطظعغفقكلمنهوي",
    };
}
