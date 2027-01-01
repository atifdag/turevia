//! Renk kuralı.\
//! The color rule.

use turevia_locale::Locale;
use turevia_locale::letters::trim;

use crate::{Code, Error, Rule};

/// Saydam olmayan renk. `#1A2B3C` biçiminde saklanır; `#` işareti yazılmayabilir, `#abc` kısa
/// yazımdır.\
/// A color that is not see-through. It is stored in the form `#1A2B3C`; the `#` sign may be left out and `#abc` is
/// the short form.
///
/// ```
/// use turevia_locale::Locale;
/// use turevia_validation::{ColorRule, Rule};
///
/// let locale = Locale::ENGLISH;
/// assert_eq!(ColorRule.read(&locale, "#1a2b3c"), Ok(Some("#1A2B3C".to_owned())));
/// assert_eq!(ColorRule.read(&locale, "abc"), Ok(Some("#AABBCC".to_owned())));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ColorRule;

impl Rule for ColorRule {
    type Value = String;

    fn read(&self, _: &Locale, text: &str) -> Result<Option<String>, Error> {
        let text = trim(text);
        if text.is_empty() {
            return Ok(None);
        }
        let digits = text.strip_prefix('#').unwrap_or(text).to_ascii_uppercase();
        if !digits.chars().all(|letter| letter.is_ascii_hexdigit()) {
            return Err(Error::new(Code::InvalidColor));
        }
        match digits.len() {
            6 => Ok(Some(format!("#{digits}"))),
            3 => {
                let doubled = digits.chars().flat_map(|letter| [letter, letter]);
                Ok(Some(format!("#{}", doubled.collect::<String>())))
            }
            _ => Err(Error::new(Code::InvalidColor)),
        }
    }

    fn tidy(&self, locale: &Locale, text: &str) -> String {
        match self.read(locale, text) {
            Ok(color) => color.unwrap_or_default(),
            Err(_) => trim(text).to_owned(),
        }
    }
}
