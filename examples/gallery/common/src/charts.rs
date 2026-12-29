//! Grafiklerin uydurma değerleri.
//! The made-up values of the charts.

use turevia_data::{Board, Change, Chart, ChartKind, ColumnKind, Tile};
use turevia_locale::{Currency, Locale};
use turevia_messages::CalendarWords;

use crate::GalleryTexts;

/// Özet kartı: adı, yazılmış değeri, değişimi ve eğilimi.
/// A summary card: its name, written value, change and trend.
pub type Summary = (String, String, Option<Change>, Vec<i64>);

/// Üç özet kartı.
/// Three summary cards.
#[must_use]
pub fn summaries(locale: &Locale) -> [Summary; 3] {
    let texts = GalleryTexts::of(locale);
    let change = |before, now| Change::between(before, now, texts.than_last_month);
    [
        (
            texts.sales.to_owned(),
            Currency::LIRA.format(38_640_050, locale.numbers),
            change(34_500_000, 38_640_050),
            vec![210, 248, 230, 298, 345, 386],
        ),
        (
            texts.orders.to_owned(),
            locale.numbers.format(1_486, 0),
            change(1_548, 1_486),
            vec![1_320, 1_440, 1_380, 1_610, 1_548, 1_486],
        ),
        (
            texts.complaints.to_owned(),
            locale.numbers.format(14, 0),
            change(20, 14).map(Change::lower_is_better),
            vec![31, 28, 30, 24, 20, 14],
        ),
    ]
}

/// Grafiklerin kutularda durduğu pano.
/// The board with the charts in its boxes.
#[must_use]
pub fn overview() -> Board {
    Board::new([
        Tile::new("sales", 0, 0, 7, 7).least(4, 5),
        Tile::new("requests", 7, 0, 5, 7).least(3, 5),
        Tile::new("third", 0, 7, 12, 6).least(4, 5),
        Tile::new("fourth", 0, 13, 6, 7).least(4, 5).hidden(),
    ])
}

/// Panonun kutusundaki grafik ve başlığı.
/// The chart in a box of the board and its title.
#[must_use]
pub fn overview_chart(id: &str, locale: &Locale) -> (&'static str, Chart) {
    let tiles = ["sales", "requests", "third", "fourth"];
    let at = tiles.iter().position(|tile| *tile == id);
    charts(locale)[at.unwrap_or(0)].clone()
}

/// Her türden bir grafik ve başlığı.
/// One chart of every kind and its title.
#[must_use]
pub fn charts(locale: &Locale) -> [(&'static str, Chart); 6] {
    let texts = GalleryTexts::of(locale);
    let months = CalendarWords::of(locale).months();
    let last = || months[6..].iter().copied();
    let number = ColumnKind::Number(0);
    let cities = [
        texts.izmir,
        texts.ankara,
        texts.bursa,
        texts.konya,
        texts.mersin,
    ];
    [
        (
            texts.sales,
            Chart::new(
                ChartKind::Columns,
                ColumnKind::Money(Currency::LIRA),
                last(),
            )
            .with(
                texts.last_year,
                [18_400, 20_100, 21_400, 22_200, 26_900, 31_300].map(|v| v * 1_000),
            )
            .with(
                texts.this_year,
                [21_500, 25_000, 23_200, 29_900, 34_600, 38_640].map(|v| v * 1_000),
            ),
        ),
        (
            texts.requests,
            Chart::new(ChartKind::Ring, number, [""; 0])
                .with(texts.support, [184])
                .with(texts.sales, [96])
                .with(texts.invoice, [58])
                .with(texts.setup, [41])
                .with(texts.other, [23]),
        ),
        (
            texts.visits,
            Chart::new(ChartKind::Areas, number, months)
                .with(
                    texts.website,
                    [31, 34, 38, 36, 41, 47, 52, 49, 58, 63, 71, 78].map(|v| v * 100),
                )
                .with(
                    texts.phone,
                    [12, 11, 15, 18, 17, 21, 24, 28, 27, 33, 35, 41].map(|v| v * 100),
                ),
        ),
        (
            texts.customers,
            Chart::new(ChartKind::Bars, number, cities)
                .with(texts.customers, [312, 205, 148, 96, 41]),
        ),
        (
            texts.temperature,
            Chart::new(ChartKind::Lines, ColumnKind::Number(1), last())
                .unit("°C")
                .with(
                    texts.izmir,
                    [Some(281), Some(278), Some(239), None, Some(142), Some(98)],
                )
                .with(texts.ankara, [235, 236, 187, 129, 63, -14]),
        ),
        (
            texts.income,
            Chart::new(
                ChartKind::Stacked,
                ColumnKind::Money(Currency::LIRA),
                last(),
            )
            .with(
                texts.sales,
                [215, 250, 232, 299, 346, 386].map(|v| v * 100_000),
            )
            .with(texts.support, [60, 64, 71, 70, 82, 88].map(|v| v * 100_000))
            .with(
                texts.returns,
                [-22, -31, -18, -40, -36, -29].map(|v| v * 100_000),
            ),
        ),
    ]
}
