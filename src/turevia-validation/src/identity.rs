//! T.C. kimlik numarası kuralı.\
//! The Turkish identity number rule.

use turevia_locale::Locale;
use turevia_locale::letters::{is_blank, is_digit, plain_digits};

use crate::{Code, Error, Input, Rule};

/// Numaranın rakam sayısı.\
/// The number of digits.
const LENGTH: usize = 11;

/// T.C. kimlik numarasındaki 11 rakamın birbiriyle tutarlı olup olmadığını denetler.\
/// Checks the length and check digits of a Turkish identity number.
///
/// İlk rakam sıfır olamaz. Son iki rakam önceki rakamlardan hesaplanır. Okuma sırasında
/// boşluklar kaldırılır. Bu işlem numaranın bir kişiye verildiğini doğrulamaz.\
/// The first of the 11 digits must be nonzero. The rule removes spaces and checks the last
/// two digits against the preceding ones. It cannot tell whether the number was issued to anyone.
///
/// ```
/// use turevia_locale::Locale;
/// use turevia_validation::{Code, IdentityNumberRule, Rule};
///
/// let tr = &Locale::TURKISH;
/// let number = IdentityNumberRule.read(tr, "123 456 789 50").unwrap();
/// assert_eq!(number.as_deref(), Some("12345678950"));
/// let error = IdentityNumberRule.read(tr, "12345678951").unwrap_err();
/// assert_eq!(error.code, Code::InvalidIdentityNumber);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct IdentityNumberRule;

impl Rule for IdentityNumberRule {
    type Value = String;

    /// Rakam dışındakileri atar. Dolu kutuya bir rakam daha yazılınca kutu değişmez.\
    /// Removes everything except digits. When one more digit is typed into a full box, the box does
    /// not change.
    fn edit(&self, _: &Locale, before: &Input, after: Input) -> Input {
        let mut digits = plain_digits(&after.text);
        digits.retain(|letter| letter.is_ascii_digit());
        if digits.len() > LENGTH
            && let Some(unchanged) = after.unchanged(before)
        {
            return unchanged;
        }
        after.corrected(before, digits, is_digit)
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

/// Onuncu rakam ilk dokuzundan, on birinci rakam ilk onundan hesaplanır.\
/// The tenth digit is calculated from the first nine, the eleventh from the first ten.
fn is_identity_number(text: &str) -> bool {
    let digits: Option<Vec<u32>> = text.chars().map(|letter| letter.to_digit(10)).collect();
    let Some(digits) = digits.filter(|digits| digits.len() == LENGTH && digits[0] != 0) else {
        return false;
    };
    let odd: u32 = digits[..9].iter().step_by(2).sum();
    let even: u32 = digits[1..8].iter().step_by(2).sum();
    // Çift sıradakilerin toplamı en çok 36'dır; 40 eklemek kalanı değiştirmez, eksiye düşürmez.
    // The sum of the even places is at most 36; adding 40 does not change the remainder and keeps
    // it from going below zero.
    let tenth = (odd * 7 + 40 - even) % 10;
    let eleventh = digits[..10].iter().sum::<u32>() % 10;
    digits[9] == tenth && digits[10] == eleventh
}

#[cfg(test)]
mod tests {
    use super::*;

    const TR: &Locale = &Locale::TURKISH;

    /// Yanlış yazılan kimlik numarası kaydedilmemeli. Denetim basamakları doğru ve yanlış
    /// numaralar, eksik ve fazla haneler, Arapça rakamlar okunur.
    /// A mistyped identity number must not be saved. Numbers with right and wrong check digits,
    /// with too few and too many digits and with Arabic digits are read.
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

    /// Kutuya numaradan fazlası veya harf girmemeli. Boşluk, harf ve fazla rakam içeren yazı tuş
    /// tuş basılır, kalan yazıya bakılır.
    /// No letter and nothing more than the number may enter the box. A text with a space, a letter
    /// and an extra digit is pressed key by key and what is left is checked.
    #[test]
    fn only_eleven_digits_can_be_typed() {
        let mut seen = Input::default();
        for letter in "123 456x789507".chars() {
            let after = Input::at_end(format!("{}{letter}", seen.text));
            seen = IdentityNumberRule.edit(TR, &seen, after);
        }
        assert_eq!(seen.text, "12345678950");
    }
}
