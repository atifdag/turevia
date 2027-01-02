//! Kılavuzdaki sunucu sayfasının ortak tablosu ve formu. Sayfadaki ilk örnekle aynıdır.
//! The shared table and form of the server page in the guide. They are the same as the first example
//! on the page.

use turevia_data::{Column, Table};
use turevia_form::{Field, Form};
use turevia_locale::{Currency, Locale};
use turevia_validation::{Code, MoneyRule, TextRule};

/// Yalnız sunucunun bilebildiği hata.
/// An error only the server can know.
pub const NAME_TAKEN: Code = Code::Custom("name_taken");

/// Ekrandaki tablo.
/// The table on the screen.
#[must_use]
pub fn customer_table() -> Table {
    Table::new([
        Column::text("name"),
        Column::money("limit", Currency::LIRA).filtered(),
    ])
}

/// Form ve kuralları.
/// The form and its rules.
#[must_use]
pub fn customer_form(locale: Locale) -> Form {
    Form::new(
        locale,
        [
            Field::text_with("name", TextRule::new().min(3).max(60)).required(),
            Field::money("limit", MoneyRule::new(Currency::LIRA).min(0)),
        ],
    )
}
