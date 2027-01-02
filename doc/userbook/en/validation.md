# Validation

Reads what someone typed into a form field, turns it into the value you store, and tells you why when it is wrong. It draws nothing, so the same code runs on servers, desktops, phones and in browsers.

## Install

```toml
[dependencies]
turevia = { version = "0.1", features = ["messages"] }
```

If you only need the rules, write `validation` instead of `messages`. Neither brings in third-party packages.

## Read a value

For text fields, `read` returns `Ok(Some(value))` for valid input, `Ok(None)` for an empty field and `Err(error)` for invalid input. Use `CountRule::check` for the number of selections and `FileRule::check` for a file’s name and size.

```rust
use turevia::locale::Locale;
use turevia::validation::{Code, PhoneRule, Rule};

let locale = Locale::TURKISH;
// Reads what the user typed and brings it to the one form to be stored.
assert_eq!(PhoneRule.read(&locale, "0312 000 00 00"), Ok(Some("+903120000000".to_owned())));

// An incomplete number gives an error.
let error = PhoneRule.read(&locale, "0312").unwrap_err();
assert_eq!(error.code, Code::InvalidPhone);
// The fixed short name of the error; it is for the server or the log.
assert_eq!(error.code.id(), "invalid_phone");
```

Numbers are stored as integers: with two decimals, `1,234.50` becomes `123450`. Limits are given the same way. Your app supplies today's date.

```rust
use turevia::locale::{Date, Locale};
use turevia::validation::{Code, DateRule, Limit, NumberRule, Rule};

// A number with two decimals between 0 and 10,000. The limits are written in the smallest unit too.
let price = NumberRule::new(2).min(0).max(1_000_000);
// The same number is read in the way each language writes it.
assert_eq!(price.read(&Locale::TURKISH, "1.234,50"), Ok(Some(123_450)));
assert_eq!(price.read(&Locale::ENGLISH, "1,234.50"), Ok(Some(123_450)));

let today = Date::new(2026, 12, 25).unwrap();
// A date after today is not accepted.
let birthday = DateRule::new().last(today);
let error = birthday.read(&Locale::TURKISH, "26.12.2026").unwrap_err();
assert_eq!(error.code, Code::TooLate);
// The error carries the limit that was passed too; it is shown in the sentence.
assert_eq!(error.limit, Some(Limit::Date(today)));
```

## Required fields

```rust
use turevia::locale::Locale;
use turevia::validation::{Code, EmailRule, Error, Rule, require};

fn email(text: &str) -> Result<String, Error> {
    // The rules accept an empty text; `require` turns it into an error.
    require(EmailRule.read(&Locale::TURKISH, text)?)
}

assert_eq!(email("ada@example.com"), Ok("ada@example.com".to_owned()));
// A required field left empty.
assert_eq!(email("").unwrap_err().code, Code::Required);
```

## Correct while typing

When the user enters the field, `focus` removes a number's thousands marks. After each change, `edit` takes the previous and new state of the box and gives the text and cursor position it should have. When the user leaves the field, `tidy` writes a valid value in its usual form and leaves unreadable text alone. While a date or time is typed, its separators appear by themselves; in a number or money box a letter pressed on the keyboard is not written. If you do not know the cursor position, use `Input::at_end`.

```rust
use turevia::locale::Locale;
use turevia::validation::{Input, NumberRule, PhoneRule, Rule};

let locale = Locale::TURKISH;
// The earlier text with the caret's place, then what the user has just typed.
let input = PhoneRule.edit(&locale, &Input::new("0312", 4), Input::new("03125", 5));
// The space is put in by itself and the caret moves with it.
assert_eq!(input.text, "0312 5");
assert_eq!(input.caret, 6);
// When the user leaves the field the number is written in its tidy form.
assert_eq!(PhoneRule.tidy(&locale, "0312 500 00 00"), "+90 312 500 00 00");

let price = NumberRule::new(2);
// On entering the field the thousands signs go away, so editing is easier.
assert_eq!(price.focus(&locale, "1.234,50"), "1234,50");
// They come back on leaving the field.
assert_eq!(price.tidy(&locale, "1234,5"), "1.234,50");
```

When the user switches language, `rewrite` converts numbers and dates to the new language's format.

```rust
use turevia::locale::Locale;
use turevia::validation::{NumberRule, Rule};

let price = NumberRule::new(2);
// When the language of the interface changes, the text in the field is turned into the new writing.
assert_eq!(price.rewrite("1.234,50", &Locale::TURKISH, &Locale::ENGLISH), "1,234.50");
```

## Error messages

`turevia::messages` has a ready sentence for every error in Turkish, English and Arabic. Errors never carry what the user typed.

```rust
use turevia::messages::Messages;
use turevia::locale::Locale;
use turevia::validation::{PhoneRule, Rule};

// The same error is told in its own sentence in every language.
for locale in [Locale::TURKISH, Locale::ENGLISH, Locale::ARABIC] {
    let error = PhoneRule.read(&locale, "0312").unwrap_err();
    // The sentence comes ready and has the example number in it.
    let message = Messages::of(&locale).text(&error, &locale).unwrap();
    assert!(message.contains("+90 312 000 00 00"));
}
```

`Messages::of(&locale)` gives the sentences of the language, or the English ones if there are none in that language.

## Your own sentences, language and codes

You can replace any sentence, describe how another language writes numbers and dates, and add your own error codes. You write the sentences for your own codes.

```rust
use turevia::messages::Messages;
use turevia::locale::{DateOrder, DateStyle, Direction, Locale, NumberStyle, Plurals};
use turevia::locale::{TimeStyle, Weekday};
use turevia::validation::{Code, Error};

// Your own language, with how it writes numbers, dates and times.
const GERMAN: Locale = Locale {
    id: "de",
    // The direction of the writing.
    direction: Direction::LeftToRight,
    // The decimal sign is a comma and the thousands sign a dot.
    numbers: NumberStyle { decimal: ',', group: '.' },
    // Dates are written in the order day, month, year.
    dates: DateStyle { order: DateOrder::DayMonthYear, separator: '.' },
    // The 24 hour form; morning and afternoon are not marked.
    times: TimeStyle { separator: ':', halves: None },
    // The first day of the week.
    week_start: Weekday::Monday,
    plurals: Plurals::One,
    alphabet: Locale::ENGLISH.alphabet,
};
// The sentences you do not write stay in English.
const MESSAGES: Messages = Messages {
    required: "Bitte ausfüllen.",
    ..Messages::ENGLISH
};

assert_eq!(MESSAGES.text(&Error::new(Code::Required), &GERMAN).unwrap(), "Bitte ausfüllen.");

// Your own error code; for example the server did not accept this name.
let taken = Error::new(Code::Custom("name_taken"));
assert_eq!(taken.code.id(), "name_taken");
// Your own code has no ready sentence; your app writes it.
assert_eq!(MESSAGES.text(&taken, &GERMAN), None);
```

## Rules

| Rule | Accepts | Gives |
| --- | --- | --- |
| `TextRule` | Text between the minimum and maximum number of characters | Text without leading and trailing spaces |
| `EmailRule` | An address of up to 254 characters with a dot in its domain | The address as typed |
| `PhoneRule` | A number with its country code; without one it is treated as Turkish | `+903120000000` |
| `IdentityNumberRule` | An 11-digit Turkish ID number whose last two digits match the rest | 11 digits |
| `IbanRule` | An IBAN whose length fits its country and whose check digits match | The IBAN in capitals without spaces |
| `TaxNumberRule` | A 10-digit Turkish tax number; a Turkish ID number too if you want | 10 or 11 digits |
| `PlateRule` | A Turkish vehicle number plate | `34ABC123` |
| `PostalCodeRule` | A 5-digit Turkish postal code that starts with a province code | 5 digits |
| `CardNumberRule` | A card number whose last digit matches; do not store the value | The digits without spaces |
| `OneTimeCodeRule` | A code that comes by SMS, by email or from an authenticator app; six digits unless you change it | The digits without spaces |
| `NumberRule` | A number written with the language's marks | An integer that includes the decimals |
| `MoneyRule` | An amount written with or without its currency sign | An integer in the smallest unit, such as cents |
| `DateRule` | A day that exists, with a four-digit year | Year, month and day |
| `TimeRule` | 24-hour form; a 12-hour language also reads `2:30 PM` | Hour and minute |
| `DateTimeRule` | A date and a time with a space between them | Both together |
| `ColorRule` | `#1A2B3C`, `1a2b3c` or `#abc` | `#1A2B3C` |

`CountRule` checks how many were chosen and `FileRule` checks the size and extension of a file, both with `check`.

Arabic and Persian digits are read in numbers, dates, phone numbers, ID numbers, IBANs and one-time codes.

## Authenticator app codes

The authenticator app on the user's phone produces a six-digit code every 30 seconds. `AuthenticatorKey` works out the same code on the server and checks what the user typed. A code you send by SMS or email is one you make and compare yourself.

```rust
use turevia::locale::Locale;
use turevia::validation::{AuthenticatorKey, OneTimeCodeRule, Rule};

// Make 20 random bytes from a secure source for every user; this is only an example.
let key = AuthenticatorKey::new(b"12345678901234567890").unwrap();
// Show this link as a QR code; the user scans it with the app on the phone.
let link = key.link("Örnek Mağaza", "ada@example.com");
assert!(link.starts_with("otpauth://totp/"));

// The code the user typed; the space in it is removed.
let typed = OneTimeCodeRule::new().read(&Locale::TURKISH, "287 082").unwrap().unwrap();
// The time of the server: seconds since 1970.
let now = 59;
let used = key.check(&typed, now, None);
assert_eq!(used, Some(1));
// Store the number that comes back; the same code is not accepted twice.
assert_eq!(key.check(&typed, now, used), None);
```

- Store the key encrypted and do not write it to a log.
- Limit the number of wrong tries yourself; the package does not count them.
- The clock of a phone may be a little off, so the code before and the one after are accepted too.

## Error codes

| Code | Reason |
| --- | --- |
| `required` | A required field is empty |
| `too_short`, `too_long` | The text is too short or too long |
| `invalid_email`, `invalid_phone`, `invalid_identity_number` | The address or number is not written correctly |
| `invalid_iban` | The IBAN is incomplete or mistyped |
| `invalid_tax_number`, `invalid_plate`, `invalid_postal_code`, `invalid_card_number` | The tax number, plate, postal code or card number is mistyped |
| `invalid_one_time_code` | The one-time code has too few or too many digits |
| `wrong_one_time_code` | The one-time code is wrong or has expired; the server says so |
| `invalid_number` | The number does not follow this language's format |
| `too_small`, `too_large` | The number is outside its limits |
| `invalid_date` | The day does not exist or is not written correctly |
| `invalid_time`, `invalid_date_time` | The time, or the date with time, could not be read |
| `too_early`, `too_late` | The date or time is outside its limits |
| `invalid_color` | The color could not be read |
| `too_few`, `too_many` | Too few or too many options or files were chosen |
| `file_too_large`, `wrong_file_type` | The file is too large or of the wrong type |
| `not_accepted` | The server did not accept it, and this version does not know the reason |

New versions may add codes. Keep a `_` arm when you `match` on them.

## Limits

- Only the format is checked. The rules cannot know whether an address, number or person exists.
- Your server must check the values it receives as well.
- Outside Turkey and North America, only the length of a phone number is checked. Short numbers such as 112 are refused.
- A number written with another language's marks is refused, not converted. In Turkish, `1.234` is one thousand two hundred and thirty-four.
