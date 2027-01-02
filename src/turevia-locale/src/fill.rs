//! İçinde yer tutucu bulunan yazıyı doldurma.\
//! Filling a text that has placeholders in it.

use crate::{Direction, Locale};

/// Yazıya konacak değer.\
/// The value to put into the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    /// Tam sayı; dilin yazımıyla görünür ve yazının sayıya göre biçimini seçer.\
    /// Whole number; it is written the way the language does and selects the plural form of the
    /// text.
    Number(i64),
    /// Hazır yazı.\
    /// Ready text.
    Text(String),
}

impl From<i64> for Value {
    fn from(number: i64) -> Self {
        Self::Number(number)
    }
}

impl From<&str> for Value {
    fn from(text: &str) -> Self {
        Self::Text(text.to_owned())
    }
}

impl From<String> for Value {
    fn from(text: String) -> Self {
        text.as_str().into()
    }
}

/// Dilde sayıya göre değişen biçimler.\
/// The forms that change with the number in a language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Plurals {
    /// Biçim değişmez: Japonca, Çince.\
    /// The form does not change: Japanese, Chinese.
    Same,
    /// 1 ve ötekiler: Türkçe, İngilizce, Almanca.\
    /// 1 and the others: Turkish, English, German.
    One,
    /// 0 ile 1 ve ötekiler: Fransızca.\
    /// 0 with 1, and the others: French.
    ZeroOne,
    /// Rusça ve Ukraynaca.\
    /// Russian and Ukrainian.
    EastSlavic,
    /// Lehçe.\
    /// Polish.
    Polish,
    /// Arapçanın altı biçimi.\
    /// The six forms of Arabic.
    Arabic,
}

impl Plurals {
    /// Sayının biçimi: `zero`, `one`, `two`, `few`, `many` veya `other`.\
    /// The form of the number: `zero`, `one`, `two`, `few`, `many` or `other`.
    #[must_use]
    pub const fn form(self, number: i64) -> &'static str {
        let number = number.unsigned_abs();
        let (ten, hundred) = (number % 10, number % 100);
        let few = matches!(ten, 2..=4) && !matches!(hundred, 12..=14);
        match (self, number) {
            (Self::One | Self::Polish | Self::Arabic, 1) | (Self::ZeroOne, 0 | 1) => "one",
            (Self::EastSlavic, _) if ten == 1 && hundred != 11 => "one",
            (Self::EastSlavic | Self::Polish, _) if few => "few",
            (Self::EastSlavic | Self::Polish, _) => "many",
            (Self::Arabic, 0) => "zero",
            (Self::Arabic, 2) => "two",
            (Self::Arabic, _) if matches!(hundred, 3..=10) => "few",
            (Self::Arabic, _) if hundred >= 11 => "many",
            _ => "other",
        }
    }
}

/// `{ $ad }` yerlerini değerlerle doldurur, sayıya göre biçimi seçer.\
/// Fills the `{ $name }` places with the values and selects the form by the number.
///
/// ```
/// use turevia_locale::{Locale, fill};
///
/// let text = "{ $count ->
///     [0] No records
///     [one] { $count } record
///    *[other] { $count } records
/// }";
/// let count = |count: i64| fill(text, &Locale::ENGLISH, &[("count", count.into())]);
/// assert_eq!(count(0), "No records");
/// assert_eq!(count(1), "1 record");
/// assert_eq!(count(1_200), "1,200 records");
/// ```
#[must_use]
pub fn fill(text: &str, locale: &Locale, values: &[(&str, Value)]) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some((before, inside, after)) = braces(rest) {
        out.push_str(before);
        let (name, forms) = inside.split_once("->").unwrap_or((inside, ""));
        let name = name.trim().trim_start_matches('$');
        let value = values.iter().find(|(one, _)| *one == name);
        match value {
            _ if !forms.is_empty() => {
                let form = choose(forms, locale, value.map(|(_, value)| value));
                out.push_str(&fill(form, locale, values));
            }
            Some((_, Value::Number(number))) => {
                out.push_str(&isolate(locale.numbers.format(*number, 0), locale));
            }
            Some((_, Value::Text(text))) => out.push_str(&isolate(text.clone(), locale)),
            // Unutulan değer ekranda belli olur.
            // A forgotten value shows up on the screen.
            None => {
                out.push('$');
                out.push_str(name);
            }
        }
        rest = after;
    }
    out.push_str(rest);
    out
}

/// İlk `{ }` çiftinin öncesi, içi ve sonrası.\
/// The text before, inside and after the first `{ }` pair.
fn braces(text: &str) -> Option<(&str, &str, &str)> {
    let start = text.find('{')?;
    let mut depth = 0;
    for (at, letter) in text[start..].char_indices() {
        match letter {
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => {}
        }
        if depth == 0 {
            let end = start + at;
            return Some((&text[..start], &text[start + 1..end], &text[end + 1..]));
        }
    }
    None
}

/// Değere uyan biçim: önce tam sayının kendisi, sonra dildeki biçimi, yoksa `*` ile işaretli olan.\
/// The form that suits the value: first the exact number, then its form in the language, otherwise
/// the one marked with `*`.
fn choose<'t>(forms: &'t str, locale: &Locale, value: Option<&Value>) -> &'t str {
    let (exact, form) = match value {
        Some(Value::Number(number)) => (number.to_string(), locale.plurals.form(*number)),
        Some(Value::Text(text)) => (text.clone(), ""),
        None => (String::new(), ""),
    };
    let (mut by_form, mut usual) = (None, "");
    for (key, text, is_usual) in variants(forms) {
        if key == exact {
            return text;
        }
        if key == form {
            by_form = Some(text);
        }
        if is_usual {
            usual = text;
        }
    }
    by_form.unwrap_or(usual)
}

/// Satır başındaki `[anahtar] yazı` biçimleri; sonuncu değer `*` işaretidir.\
/// The `[key] text` forms at the start of the lines; the last value is the `*` sign.
fn variants(forms: &str) -> Vec<(&str, &str, bool)> {
    let (mut starts, mut depth, mut fresh) = (Vec::new(), 0, true);
    for (at, letter) in forms.char_indices() {
        match letter {
            '[' if depth == 0 && fresh => starts.push(at),
            '{' => depth += 1,
            '}' => depth -= 1,
            _ => {}
        }
        fresh = letter == '\n' || fresh && (letter.is_whitespace() || letter == '*');
    }
    let ends = starts.iter().skip(1).copied().chain([forms.len()]);
    let pairs = starts.iter().copied().zip(ends);
    pairs
        .filter_map(|(start, end)| {
            let (key, text) = forms[start + 1..end].split_once(']')?;
            // Sonraki biçimin yıldızı bu yazının sonunda kalır.
            // The star of the next form is left at the end of this text.
            let text = if end < forms.len() {
                text.trim_end().trim_end_matches('*')
            } else {
                text
            };
            let usual = forms[..start].trim_end().ends_with('*');
            Some((key.trim(), text.trim(), usual))
        })
        .collect()
}

/// Yönü dilinkinden farklı değeri ayırır; yoksa rakamların ve işaretlerin sırası bozuk görünür.\
/// Isolates a value whose direction differs from the language's; otherwise digits and signs would
/// appear in the wrong order.
fn isolate(value: String, locale: &Locale) -> String {
    let right_to_left = Direction::of(&value) == Some(Direction::RightToLeft);
    match (locale.direction, right_to_left) {
        (Direction::RightToLeft, false) if !value.is_empty() => {
            format!("\u{2066}{value}\u{2069}")
        }
        (Direction::LeftToRight, true) => format!("\u{2067}{value}\u{2069}"),
        _ => value,
    }
}
