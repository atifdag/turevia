//! Tarih yazımı.

/// Günün, ayın ve yılın sırası.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateOrder {
    /// 25.12.2026
    DayMonthYear,
    /// 12/25/2026
    MonthDayYear,
    /// 2026-12-25
    YearMonthDay,
}

/// Dilin tarih yazımı.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateStyle {
    /// Parçaların sırası.
    pub order: DateOrder,
    /// Parçaları ayıran işaret.
    pub separator: char,
}

/// Takvimde bulunan bir gün.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: i32,
    month: u8,
    day: u8,
}
