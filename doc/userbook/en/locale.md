# Language, numbers and dates

The `locale` feature gives you number and date formats, writing direction and search for Turkish, English and Arabic.

```rust
use turevia::locale::{Date, Direction, Locale, search};

let locale = Locale::TURKISH;
let day = Date::new(2026, 12, 25).unwrap();

assert_eq!(locale.dates.format(day), "25.12.2026");
assert_eq!(locale.numbers.format(123_450, 2), "1.234,50");
assert_eq!(Direction::of("مرحبا"), Some(Direction::RightToLeft));

let name = "Işık Yılmaz";
assert_eq!(search::find(name, "yilmaz").map(|at| &name[at]), Some("Yılmaz"));
```

- A number is a whole number that includes its decimal digits: with two decimals, `123450` means `1.234,50`. This avoids rounding errors.
- Search ignores upper and lower case, and treats I, ı, İ and i as the same letter. An empty search finds nothing.
- The first letter decides the direction of a text. A text without letters returns `None`.
- You supply today's date; the package does not read the computer's clock.

## Choosing the language

If you do not give a language, the components use that of the environment: the operating system's on the desktop, the browser's on the web. Languages that are not ready fall back to English. If you let people choose a language, pass their choice to the components yourself; the environment's language is then not used.

```rust
use turevia::locale::Locale;

assert_eq!(Locale::choose("tr-TR,tr;q=0.9,en;q=0.8"), Locale::TURKISH);
assert_eq!(Locale::choose("de-DE"), Locale::ENGLISH);
```

`Locale::choose` reads the browser's `Accept-Language` header and the way operating systems write languages.

## Languages

| Language | Short name | Number | Date |
| --- | --- | --- | --- |
| Turkish | `tr` | `1.234,50` | `25.12.2026` |
| English | `en` | `1,234.50` | `12/25/2026` |
| Arabic | `ar` | `1,234.50` | `25/12/2026` |

For another language, write your own `Locale` value: a short name, a direction, the number marks and the date order are enough.
