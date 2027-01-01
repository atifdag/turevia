use crate::Color;

/// Grafikte bir serinin açık ve koyu görünümdeki rengi.\
/// The color of a series in a chart in the light and the dark look.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SeriesColor {
    /// Açık görünümün rengi.\
    /// The color of the light look.
    pub light: Color,
    /// Koyu görünümün rengi.\
    /// The color of the dark look.
    pub dark: Color,
}

const fn pair(light: &str, dark: &str) -> SeriesColor {
    SeriesColor {
        light: Color::hex(light),
        dark: Color::hex(dark),
    }
}

/// Grafik serilerinin renkleri, bütün temalarda aynıdır. Sıra değişmez: yan yana gelen iki rengi,
/// renkleri ayırt etmekte zorlananlar da ayırır.\
/// The colors of chart series, the same in all themes. The order does not change: two colors next
/// to each other can also be told apart by people who have trouble telling colors apart.
pub const SERIES: [SeriesColor; 8] = [
    pair("#257DE0", "#338CED"),
    pair("#F47230", "#E76624"),
    pair("#00B894", "#00A888"),
    pair("#F2A600", "#D28E05"),
    pair("#EE7FAC", "#E24D8B"),
    pair("#008A17", "#0AAC23"),
    pair("#6A4CE2", "#9887EF"),
    pair("#EC4647", "#EB6263"),
];
