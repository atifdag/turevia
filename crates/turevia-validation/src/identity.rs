//! T.C. kimlik numarası kuralı.

use crate::letters::{caret_by, is_blank, one_digit_more, plain_digit, plain_digits};
use crate::{Code, Error, Locale, Rule};

/// Numaranın rakam sayısı.
const LENGTH: usize = 11;

/// T.C. kimlik numarası. Rakamların birbirini tuttuğunu denetler, kişinin var olduğunu bilemez.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct IdentityNumberRule;

impl Rule for IdentityNumberRule {
    type Value = String;

    /// Rakam dışındakileri atar. Dolu kutuya bir rakam daha yazılınca kutu değişmez.
    fn typed(&self, _: &Locale, before: &str, after: &str) -> String {
        let mut digits = plain_digits(after);
        digits.retain(|letter| letter.is_ascii_digit());
        if digits.len() > LENGTH && one_digit_more(before, after) {
            return before.to_owned();
        }
        digits
    }

    fn caret(&self, _: &Locale, typed: &str, at: usize, text: &str) -> usize {
        caret_by(typed, at, text, |letter| {
            plain_digit(letter).is_ascii_digit()
        })
    }

    fn read(&self, _: &Locale, text: &str) -> Result<Option<String>, Error> {
        let mut digits = plain_digits(text);
        digits.retain(|letter| !is_blank(letter));
        if digits.is_empty() {
            Ok(None)
        } else if is_identity_number(&digits) {
            Ok(Some(digits))
        } else {
            Err(Error::new(Code::InvalidIdentityNumber))
        }
    }

    fn tidy(&self, locale: &Locale, text: &str) -> String {
        match self.read(locale, text) {
            Ok(value) => value.unwrap_or_default(),
            Err(_) => text.to_owned(),
        }
    }
}

/// Onuncu rakam ilk dokuzundan, on birinci rakam ilk onundan hesaplanır.
fn is_identity_number(text: &str) -> bool {
    let digits: Option<Vec<u32>> = text.chars().map(|letter| letter.to_digit(10)).collect();
    let Some(digits) = digits.filter(|digits| digits.len() == LENGTH && digits[0] != 0) else {
        return false;
    };
    let odd: u32 = digits[..9].iter().step_by(2).sum();
    let even: u32 = digits[1..8].iter().step_by(2).sum();
    // Çift sıradakilerin toplamı en çok 36'dır; 40 eklemek kalanı değiştirmez, eksiye düşürmez.
    let tenth = (odd * 7 + 40 - even) % 10;
    let eleventh = digits[..10].iter().sum::<u32>() % 10;
    digits[9] == tenth && digits[10] == eleventh
}

#[cfg(test)]
mod tests {
    use super::*;

    const TR: &Locale = &Locale::TURKISH;

    #[test]
    fn identity_numbers_are_checked() {
        for text in ["12345678950", "10000000146", "١٢٣٤٥٦٧٨٩٥٠"] {
            let value = IdentityNumberRule.read(TR, text).unwrap();
            assert_eq!(value, Some(plain_digits(text)), "{text}");
        }
        for text in [
            "12345678951",
            "12345678940",
            "1234567895",
            "02345678950",
            "123456789500",
            "1234567895a",
        ] {
            assert_eq!(
                IdentityNumberRule.read(TR, text),
                Err(Error::new(Code::InvalidIdentityNumber)),
                "{text}"
            );
        }
    }

    #[test]
    fn only_eleven_digits_can_be_typed() {
        let mut seen = String::new();
        for letter in "123 456x789507".chars() {
            let after = format!("{seen}{letter}");
            seen = IdentityNumberRule.typed(TR, &seen, &after);
        }
        assert_eq!(seen, "12345678950");
    }
}
