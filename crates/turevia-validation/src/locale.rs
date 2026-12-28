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
