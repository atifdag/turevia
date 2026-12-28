//! E-posta adresi kuralı.

use turevia_locale::Locale;
use turevia_locale::letters::{is_blank, trim};

use crate::{Code, Error, Input, Rule};

/// Adresin en çok karakter sayısı.
const LONGEST: usize = 254;
/// `@` işaretinden önceki adın en çok karakter sayısı.
const LONGEST_NAME: usize = 64;
/// Alan adında iki nokta arasının en çok karakter sayısı.
const LONGEST_LABEL: usize = 63;

/// E-posta adresi. Yalnız yazımı denetler, adresin var olduğunu bilemez.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EmailRule;

impl Rule for EmailRule {
    type Value = String;

    /// Boşlukları atar. Uzun adresi kesmez; kesilen adres başka birinin adresi olabilir.
    fn edit(&self, _: &Locale, before: &Input, after: Input) -> Input {
        let text = after.text.chars().filter(|letter| !is_blank(*letter));
        after.corrected(before, text.collect(), |letter| !is_blank(letter))
    }

    fn read(&self, _: &Locale, text: &str) -> Result<Option<String>, Error> {
        let text = trim(text);
        if text.is_empty() {
            Ok(None)
        } else if is_email(text) {
            Ok(Some(text.to_owned()))
        } else {
            Err(Error::new(Code::InvalidEmail))
        }
    }

    fn tidy(&self, _: &Locale, text: &str) -> String {
        trim(text).to_owned()
    }
}

fn is_email(text: &str) -> bool {
    text.chars().count() <= LONGEST
        && text
            .split_once('@')
            .is_some_and(|(name, host)| is_name(name) && is_host(host))
}

fn is_name(name: &str) -> bool {
    name.chars().count() <= LONGEST_NAME
        && name.split('.').all(|part| {
            !part.is_empty()
                && part
                    .chars()
                    .all(|letter| is_letter(letter) || "!#$%&'*+-/=?^_`{|}~".contains(letter))
        })
}

fn is_host(host: &str) -> bool {
    let labels: Vec<&str> = host.split('.').collect();
    // Son bölümü yalnız rakam olan ad, sunucu adı değil IP adresidir.
    let named = labels
        .last()
        .is_some_and(|last| !last.chars().all(char::is_numeric));
    labels.len() > 1 && named && labels.into_iter().all(is_label)
}

fn is_label(label: &str) -> bool {
    !label.is_empty()
        && label.chars().count() <= LONGEST_LABEL
        && !label.starts_with('-')
        && !label.ends_with('-')
        && label
            .chars()
            .all(|letter| is_letter(letter) || letter == '-')
}

/// Her alfabenin harfi ve rakamı. `ö` gibi harfler, harf ve ayrı bir işaret olarak da gelebilir.
fn is_letter(letter: char) -> bool {
    letter.is_alphanumeric() || matches!(letter, '\u{300}'..='\u{36f}')
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{IdentityNumberRule, PhoneRule};

    const TR: &Locale = &Locale::TURKISH;

    fn is_read(text: &str) -> bool {
        match EmailRule.read(TR, text) {
            Ok(value) => {
                assert_eq!(value.as_deref(), Some(text));
                true
            }
            Err(error) => {
                assert_eq!(error, Error::new(Code::InvalidEmail));
                false
            }
        }
    }

    #[test]
    fn emails_need_a_name_and_a_dotted_host() {
        for text in [
            "ada@example.com",
            "a.b+c@posta.örnek.com.tr",
            "Ada@Example.com",
        ] {
            assert!(is_read(text), "{text}");
        }
        for text in [
            "ada",
            "@example.com",
            "ada@example",
            "ada@example..com",
            "a@b@c.co",
            "ada.@example.com",
            "ada@-example.com",
            "ada@10.0.0.1",
            "a b@c.co",
        ] {
            assert!(!is_read(text), "{text}");
        }
        assert_eq!(
            EmailRule
                .edit(TR, &Input::default(), Input::at_end(" ada @example.com"))
                .text,
            "ada@example.com"
        );
    }

    #[test]
    fn email_length_is_limited() {
        let label = "b".repeat(63);
        let host = format!("{label}.{label}.{label}");
        assert!(is_read(&format!("{}@example.com", "a".repeat(64))));
        assert!(!is_read(&format!("{}@example.com", "a".repeat(65))));
        assert!(is_read(&format!("{}@{host}", "a".repeat(62))));
        assert!(!is_read(&format!("{}@{host}", "a".repeat(63))));
    }

    #[test]
    fn empty_boxes_have_no_error() {
        for text in ["", " "] {
            assert_eq!(EmailRule.read(TR, text), Ok(None));
            assert_eq!(PhoneRule.read(TR, text), Ok(None));
            assert_eq!(IdentityNumberRule.read(TR, text), Ok(None));
        }
    }
}
