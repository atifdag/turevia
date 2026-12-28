//! Bir dilin yazım alışkanlıkları.

use crate::{DateOrder, DateStyle, NumberStyle};

/// Yazının okunduğu yön.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Soldan sağa.
    LeftToRight,
    /// Sağdan sola.
    RightToLeft,
}

impl Direction {
    /// Sayfanın `dir` değeri.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::LeftToRight => "ltr",
            Self::RightToLeft => "rtl",
        }
    }

    /// Metnin kendi yönü. İlk harfi belirler; harfi olmayan metnin yönü yoktur.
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

/// Bir dilin yönü, sayı ve tarih yazımı. Uygulama başka bir dil için kendi değerini kurabilir.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Locale {
    /// Dilin kısa adı, örneğin `tr`.
    pub id: &'static str,
    /// Okuma yönü.
    pub direction: Direction,
    /// Sayı yazımı.
    pub numbers: NumberStyle,
    /// Tarih yazımı.
    pub dates: DateStyle,
}

impl Locale {
    /// Hazır diller.
    pub const ALL: [Self; 3] = [Self::TURKISH, Self::ENGLISH, Self::ARABIC];

    /// Kısa adı verilen hazır dil.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|locale| locale.id.eq_ignore_ascii_case(id))
    }

    /// Kullanıcının dil listesindeki ilk hazır dil; hiçbiri hazır değilse İngilizce.
    ///
    /// Tarayıcının `Accept-Language` başlığını ve işletim sistemlerinin yazımını okur.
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
            .unwrap_or(Self::ENGLISH)
    }

    /// Türkçe: `1.234,50` ve `25.12.2026`.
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
    };

    /// İngilizce: `1,234.50` ve `12/25/2026`.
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
    };

    /// Arapça: `1,234.50` ve `25/12/2026`.
    pub const ARABIC: Self = Self {
        id: "ar",
        direction: Direction::RightToLeft,
        numbers: Self::ENGLISH.numbers,
        dates: DateStyle {
            order: DateOrder::DayMonthYear,
            separator: '/',
        },
    };
}
