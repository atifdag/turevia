# Language, numbers and dates

The `locale` feature gives you number and date formats, writing direction and search for Turkish, English and Arabic.

```rust
use turevia::locale::{Currency, Date, Direction, Locale, Time, search};

// This value holds how the language writes numbers, dates and times.
let locale = Locale::TURKISH;
// If a day that does not exist is given, such as February 30, `None` is returned.
let day = Date::new(2026, 12, 25).unwrap();

assert_eq!(locale.dates.format(day), "25.12.2026");
assert_eq!(locale.times.format(Time::new(14, 30).unwrap()), "14:30");
// The second value is the number of decimals: 123_450 becomes 1.234,50.
assert_eq!(locale.numbers.format(123_450, 2), "1.234,50");
// Money is given in the smallest unit and written with its sign.
assert_eq!(Currency::LIRA.format(123_450, locale.numbers), "₺1.234,50");
// Tells the direction of a text from its first letter.
assert_eq!(Direction::of("مرحبا"), Some(Direction::RightToLeft));

let name = "Işık Yılmaz";
// The search ignores case and Turkish letters; it gives the range of the match.
assert_eq!(search::find(name, "yilmaz").map(|at| &name[at]), Some("Yılmaz"));
```

- A number is a whole number that includes its decimal digits: with two decimals, `123450` means `1.234,50`. This avoids rounding errors.
- Search ignores upper and lower case, and treats I, ı, İ and i as the same letter. An empty search finds nothing.
- The first letter decides the direction of a text. A text without letters returns `None`.
- You supply today's date; the package does not read the computer's clock.

## Arithmetic with money

`Money` carries an amount together with its currency. The calculation is exact to the smallest unit; a result that does not fit is not cut off but returns an error.

```rust
use turevia::locale::{Currency, Factor, Locale, Money, MoneyError, Rounding};

# fn main() -> Result<(), MoneyError> {
// 33.33 lira each; the amount is given in kuruş.
let price = Money::new(3_333, Currency::LIRA);
// Three are bought and 20 percent VAT is added.
let net = price.times(3)?;
let tax = net.times(Factor::percent(20))?;
assert_eq!(net.plus(tax)?.format(Locale::TURKISH.numbers), "₺119,99");

// No kuruş is lost when 100 lira is split in three.
let parts = Money::new(10_000, Currency::LIRA).split(3)?;
assert_eq!(parts.iter().map(|part| part.value).collect::<Vec<_>>(), [3_334, 3_333, 3_333]);

// 250 dollars when 1 dollar is 43.1275 lira.
let rate = Factor::new(431_275, 4);
let lira = Money::new(25_000, Currency::DOLLAR).converted(rate, Currency::LIRA, Rounding::HalfUp)?;
assert_eq!(lira.value, 1_078_188);

// Different currencies are not added; convert first.
let mixed = price.plus(Money::new(100, Currency::DOLLAR));
assert_eq!(mixed, Err(MoneyError::DifferentCurrency));
# Ok(())
# }
```

- For a percentage with a fraction, such as 18.5 percent, write `Factor::new(185, 3)`.
- `times_with` applies several factors together and rounds once. Rounding a quantity and a discount separately leads to a difference of one cent.
- `share` splits an amount by weights, such as spreading a shipping fee over products. The parts always add up to the amount.
- You choose how to round. The default, `HalfUp`, takes the exact half up; there are also `HalfEven`, `Down` and `Up`.
- You define currencies without a smaller unit or with three decimals yourself, with `Currency`.

## Work days and due dates

`WorkDays` holds the weekend and the holidays of an institution; use it for deliveries, due dates and days of leave.

```rust
use turevia::locale::{Date, WorkDays};

// Public holidays with a fixed day are ready; you add the religious ones.
let days = WorkDays::turkish().holiday(Date::new(2027, 3, 9).unwrap());

// An order given on Monday ships in three work days; Tuesday is a holiday.
let order = Date::new(2027, 3, 8).unwrap();
assert_eq!(days.add(order, 3), Date::new(2027, 3, 12));

// An invoice due in 30 days falls on 23 April and moves to the next work day.
let invoice = Date::new(2027, 3, 24).unwrap();
assert_eq!(days.due(invoice, 30), Date::new(2027, 4, 26));

// The first day is not counted, the last one is.
assert_eq!(days.between(order, Date::new(2027, 3, 12).unwrap()), 3);
```

- Set the weekend with `weekend` and a holiday that comes back every year with `yearly`.
- `None` is returned if there is no work day or the calendar ends.

## Choosing the language

If you do not give a language, the components use that of the environment: the operating system's on the desktop, the browser's on the web. Languages that are not ready fall back to English. If you let people choose a language, pass their choice to the components yourself; the environment's language is then not used.

```rust
use turevia::locale::Locale;

// Reads the language order of the browser and picks the first one that fits.
assert_eq!(Locale::choose("tr-TR,tr;q=0.9,en;q=0.8"), Locale::TURKISH);
// English is used because German is not ready.
assert_eq!(Locale::choose("de-DE"), Locale::ENGLISH);
```

`Locale::choose` reads the browser's `Accept-Language` header and the way operating systems write languages.

## Texts and translations

Common words such as “Save”, “Cancel” and “Today” are ready in three languages in `Words`. For your own texts, add one file per language and declare the text set once, in the shared package of your application. A text you forget in one language stops the build.

```text
# texts/en.ftl
basket = Basket
price = Price
tax_included = Tax included
items = { $count ->
    [0] Your basket is empty
    [one] { $count } item
   *[other] { $count } items
}
```

```rust,ignore
// src/lib.rs
// Reads the translation files and turns every text into a field.
turevia::locale::texts! {
    // Each name is one line in the translation file. A missing translation stops the build.
    pub struct ShopTexts { basket, price, tax_included, items }
    // The short name and the file of each language.
    "en" = "texts/en.ftl",
    "tr" = "texts/tr.ftl",
    "ar" = "texts/ar.ftl",
}
```

The desktop, web and phone parts use the same set; the examples in this book take it from the `shop` package of the application:

```rust
use shop::ShopTexts;
use turevia::locale::{Locale, fill};
use turevia::messages::Words;

let locale = Locale::ENGLISH;
// A ready word that comes with Turevia.
assert_eq!(Words::of(&locale).save, "Save");

// Your own texts in the chosen language.
let texts = ShopTexts::of(&locale);
assert_eq!(texts.basket, "Basket");
// Puts the number in place of `count`; the language picks the singular or the plural form.
assert_eq!(fill(texts.items, &locale, &[("count", 3.into())]), "3 items");
```

`fill` puts the value in place of `{ $count }` and picks the form that fits the number. The files are in Fluent format, which translation tools can open. Only `{ $name }` and choosing by number are supported.

- A text lives in one file. Do not write the same word into a second set; the translations drift apart over time.
- Do not write a word that is ready in `Words` into your own file again. To say a ready word differently, change it as shown below.

## Changing ready texts and adding a language

Write only the words you change; the rest come from the language you start from. `Locale::offer` states the languages your application offers, and only these are considered when the language is chosen automatically. Call both once when the program starts. Error messages change the same way with `Messages::replace`.

```rust
use turevia::locale::{Locale, NumberStyle, Plurals};
use turevia::messages::Words;

// A new language: only the differences are written and the rest is taken from Turkish.
const GERMAN: Locale = Locale {
    id: "de",
    // The decimal sign is a comma and the thousands sign a dot.
    numbers: NumberStyle { decimal: ',', group: '.' },
    // The singular is used only for one.
    plurals: Plurals::One,
    alphabet: Locale::ENGLISH.alphabet,
    ..Locale::TURKISH
};

// The ready words that are changed and added. A word not written in the file stays as it is.
static WORDS: [(&str, Words); 2] = [
    ("tr", Words::TURKISH.with(
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/texts/words.tr.ftl")),
    )),
    ("de", Words::ENGLISH.with(
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/texts/words.de.ftl")),
    )),
];

fn main() {
    // The languages the app offers. It is called once when the program starts.
    Locale::offer(&[Locale::TURKISH, Locale::ENGLISH, GERMAN]);
    // Puts your words in place of the ready ones.
    Words::replace(&WORDS);

    assert_eq!(Locale::choose("de-DE"), GERMAN);
    assert_eq!(Words::of(&GERMAN).save, "Speichern");
    assert_eq!(Words::of(&Locale::TURKISH).save, "Sakla");
}
```

## Languages

| Language | Short name | Number | Date | Time |
| --- | --- | --- | --- | --- |
| Turkish | `tr` | `1.234,50` | `25.12.2026` | `14:30` |
| English | `en` | `1,234.50` | `12/25/2026` | `2:30 PM` |
| Arabic | `ar` | `1,234.50` | `25/12/2026` | `2:30 م` |

For another language, write your own `Locale` value: a short name, a direction, the number marks, the date order, the time form, the first day of the week and the number forms are enough. `CalendarWords` holds the names of months and days; add yours with `CalendarWords::replace`.
