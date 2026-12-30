//! Hesap tablosunun uydurma fiyat listesi.
//! The made-up price list of the sheet.

use turevia_data::{Cell, Row, Sheet, SheetColumn, SheetKind};
use turevia_locale::{Currency, Date, Locale};
use turevia_validation::{DateRule, MoneyRule, NumberRule, TextRule};

use crate::GalleryTexts;

/// Satılan ürün.
/// A product on sale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Product {
    /// Kısa adı.
    /// Its short name.
    pub id: &'static str,
    /// Adı.
    /// Its name.
    pub name: &'static str,
    /// Kuruş olarak fiyatı.
    /// Its price in hundredths of a lira.
    pub price: i64,
}

/// Üç uydurma ürün.
/// Three made-up products.
#[must_use]
pub fn products(locale: &Locale) -> [Product; 3] {
    let texts = GalleryTexts::of(locale);
    [
        ("tea", texts.tea, 4_250),
        ("tray", texts.tray, 31_900),
        ("kettle", texts.kettle, 124_950),
    ]
    .map(|(id, name, price)| Product { id, name, price })
}

/// Üç ürünün düzenlenen fiyat listesi.
/// The editable price list of three products.
#[must_use]
pub fn price_sheet(locale: &Locale) -> Sheet {
    let texts = GalleryTexts::of(locale);
    let units = [("piece", texts.piece), ("box", texts.box_unit)];
    let unit = |at: usize| Cell::choice(units[at].0, units[at].1);
    let options = units.map(|(id, label)| (id.to_owned(), label.to_owned()));
    let price = MoneyRule::new(Currency::LIRA).min(0);
    let columns = [
        SheetColumn::new("product", SheetKind::Text(TextRule::new().max(60))).required(),
        SheetColumn::new("price", SheetKind::Money(price)).required(),
        SheetColumn::new("stock", SheetKind::Number(NumberRule::new(0).min(0))),
        SheetColumn::new("unit", SheetKind::Choice(options.to_vec())),
        SheetColumn::new("since", SheetKind::Date(DateRule::new())),
        SheetColumn::new("on_sale", SheetKind::Switch),
    ];
    let rest = [(1_200, 0, 5, true), (85, 0, 12, true), (14, 1, 20, false)];
    let all = products(locale).into_iter().zip(rest).enumerate();
    let rows = all.map(|(at, (product, (stock, own, day, on)))| {
        let Product { name, price, .. } = product;
        let since = Date::new(2026, 12, day).map_or(Cell::Empty, Cell::Date);
        let on = if on { Cell::On } else { Cell::Empty };
        let id = format!("product-{at}");
        Row::new(
            id,
            [
                name.into(),
                price.into(),
                stock.into(),
                unit(own),
                since,
                on,
            ],
        )
    });
    Sheet::new(columns, rows).growing()
}

/// Fiyat listesinin sütun başlığı.
/// The column heading of the price list.
#[must_use]
pub fn price_heading(column: &str, locale: &Locale) -> &'static str {
    let texts = GalleryTexts::of(locale);
    match column {
        "price" => texts.price,
        "stock" => texts.stock,
        "unit" => texts.unit,
        "since" => texts.joined,
        "on_sale" => texts.on_sale,
        _ => texts.product,
    }
}

/// Sunucudan geri gelecek kayıtlar: silinenler çıkar, yeniler ad alır.
/// The records that would come back from the server: the removed ones go and the new ones get a
/// name.
#[must_use]
pub fn kept_prices(sheet: &Sheet) -> Vec<Row> {
    let rows = (0..sheet.len()).filter(|row| !sheet.is_removed(*row) && !sheet.is_blank(*row));
    rows.enumerate()
        .map(|(at, row)| {
            let cells = (0..sheet.columns().len()).map(|column| sheet.value((row, column)).clone());
            Row::new(format!("product-{at}"), cells)
        })
        .collect()
}
