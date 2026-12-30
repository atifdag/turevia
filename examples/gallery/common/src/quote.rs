//! Satış teklifinin satırları ve toplamı.
//! The lines and the totals of the sales quote.

use turevia_form::{Field, Form, Value};
use turevia_locale::{Currency, Locale};
use turevia_validation::{MoneyRule, NumberRule};

use crate::{GalleryTexts, products};

/// Yüzde olarak vergi.
/// The tax as a percentage.
const TAX: i64 = 20;

/// Teklifin bir satırı: ürün, miktar ve birim fiyat.
/// A line of the quote: the product, the quantity and the unit price.
#[must_use]
pub fn quote_line(locale: Locale, product: Option<&str>, count: i64) -> Form {
    let mut form = Form::new(
        locale,
        [
            Field::choice("product").required(),
            Field::number("count", NumberRule::new(0).min(1).max(100_000)).required(),
            Field::money("price", MoneyRule::new(Currency::LIRA).min(0)).required(),
        ],
    );
    form.set("count", count);
    if let Some(product) = product {
        form.set("product", Value::Choice(product.to_owned()));
        if let Some(price) = product_price(product, &locale) {
            form.set("price", price);
        }
    }
    form
}

/// Ürünün listedeki fiyatı.
/// The price of the product in the list.
#[must_use]
pub fn product_price(product: &str, locale: &Locale) -> Option<i64> {
    let mut all = products(locale).into_iter();
    all.find(|own| own.id == product).map(|own| own.price)
}

/// Satırın tutarı; miktar veya fiyat okunamıyorsa yoktur.
/// The amount of the line; there is none if the quantity or the price cannot be read.
#[must_use]
pub fn line_amount(line: &Form) -> Option<i64> {
    let number = |name| match line.value(name) {
        Some(Value::Number(number)) => Some(number),
        _ => None,
    };
    number("count")?.checked_mul(number("price")?)
}

/// Ara toplam, vergi ve genel toplam. Tutarı belli olmayan satır toplama girmez; yarım kuruş yukarı
/// yuvarlanır.
/// The subtotal, the tax and the grand total. A line whose amount is not known is left out; half
/// a hundredth is rounded up.
#[must_use]
pub fn quote_totals(
    amounts: impl Iterator<Item = Option<i64>>,
    locale: &Locale,
) -> Vec<(String, String)> {
    let texts = GalleryTexts::of(locale);
    let sum: i64 = amounts.flatten().sum();
    let tax = (sum * TAX + 50) / 100;
    [
        (texts.subtotal, sum),
        (texts.tax, tax),
        (texts.grand_total, sum + tax),
    ]
    .map(|(label, amount)| {
        let amount = Currency::LIRA.format(amount, locale.numbers);
        (label.to_owned(), amount)
    })
    .to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neyi: teklifin toplamı. Niçin: yanlış toplam müşteriye yanlış fiyat verir; boş satır da
    /// toplamı bozmamalıdır. Nasıl: elle hesaplanan iki satır ve boş bir satır toplanır.
    /// What: the total of the quote. Why: a wrong total gives the customer a wrong price, and an
    /// empty line must not spoil it. How: two lines worked out by hand and an empty one are added.
    #[test]
    fn the_totals_leave_out_an_unfinished_line() {
        let locale = Locale::TURKISH;
        let line = |product, count| quote_line(locale, product, count);
        let lines = [line(Some("tea"), 3), line(Some("tray"), 1), line(None, 5)];
        let amounts: Vec<_> = lines.iter().map(line_amount).collect();
        assert_eq!(amounts, [Some(12_750), Some(31_900), None]);
        let totals = quote_totals(amounts.into_iter(), &locale);
        let shown: Vec<_> = totals.iter().map(|(_, amount)| amount.as_str()).collect();
        let money = |amount| Currency::LIRA.format(amount, locale.numbers);
        assert_eq!(shown, [money(44_650), money(8_930), money(53_580)]);
    }
}
