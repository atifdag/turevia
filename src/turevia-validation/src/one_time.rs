//! Tek kullanımlık kod kuralı.\
//! The one-time code rule.

use turevia_locale::Locale;
use turevia_locale::letters::{is_blank, is_digit, plain_digits};

use crate::{Code, Error, Input, Limit, Rule};

/// Girişte ve onayda istenen, yalnız rakamdan oluşan kod. SMS'le, e-postayla veya telefondaki
/// doğrulama uygulamasından gelir.\
/// The code of digits asked for when signing in or confirming. It comes by SMS, by email or from
/// the authenticator app on the phone.
///
/// Kod kolay okunsun diye ekranda ortadan bölünür: `081 804`. Saklanan değerde boşluk yoktur.\
/// The code is split in the middle on the screen so that it is easy to read: `081 804`. The value
/// stored has no space.
///
/// Kural yalnız kodun yazımını denetler. Kodun doğru olup olmadığına sunucu karar verir.\
/// The rule checks only how the code is written. The server decides whether it is the right code.
///
/// ```
/// use turevia_locale::Locale;
/// use turevia_validation::{Code, OneTimeCodeRule, Rule};
///
/// let code = OneTimeCodeRule::new();
/// let tr = &Locale::TURKISH;
/// assert_eq!(code.read(tr, "081 804").unwrap().as_deref(), Some("081804"));
/// assert_eq!(code.tidy(tr, "081804"), "081 804");
/// assert_eq!(code.read(tr, "8180").unwrap_err().code, Code::InvalidOneTimeCode);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OneTimeCodeRule {
    digits: u8,
}

impl Default for OneTimeCodeRule {
    fn default() -> Self {
        Self::new()
    }
}

impl OneTimeCodeRule {
    /// Altı haneli kod.\
    /// A code of six digits.
    #[must_use]
    pub const fn new() -> Self {
        Self { digits: 6 }
    }

    /// Hane sayısını değiştirir.\
    /// Changes the number of digits.
    ///
    /// # Panics
    ///
    /// Hane sayısı sıfır olamaz.\
    /// Panics if the number of digits is zero.
    #[must_use]
    pub const fn digits(self, digits: u8) -> Self {
        assert!(digits > 0, "kod en az bir hanelidir");
        Self { digits }
    }

    fn length(self) -> usize {
        self.digits.into()
    }

    /// Altı ve daha çok haneli kod ortadan bölünür.\
    /// A code of six or more digits is split in the middle.
    fn grouped(self, mut digits: String) -> String {
        let half = self.length().div_ceil(2);
        if self.length() >= 6 && digits.len() > half {
            digits.insert(half, ' ');
        }
        digits
    }
}

impl Rule for OneTimeCodeRule {
    type Value = String;

    /// Rakam dışındakileri atar, kodu ortadan böler. Dolu kutuya bir rakam daha yazılınca kutu değişmez.\
    /// Removes everything except digits and splits the code in the middle. When one more digit is
    /// typed into a full box, the box does not change.
    fn edit(&self, _: &Locale, before: &Input, after: Input) -> Input {
        let mut digits = plain_digits(&after.text);
        digits.retain(|letter| letter.is_ascii_digit());
        if digits.len() > self.length()
            && let Some(unchanged) = after.unchanged(before)
        {
            return unchanged;
        }
        after.corrected(before, self.grouped(digits), is_digit)
    }

    fn read(&self, _: &Locale, text: &str) -> Result<Option<String>, Error> {
        let mut digits = plain_digits(text);
        digits.retain(|letter| !is_blank(letter));
        if digits.is_empty() {
            return Ok(None);
        }
        if digits.len() == self.length() && digits.bytes().all(|one| one.is_ascii_digit()) {
            return Ok(Some(digits));
        }
        let limit = Limit::Length(self.length());
        Err(Error::with_limit(Code::InvalidOneTimeCode, limit))
    }

    fn tidy(&self, locale: &Locale, text: &str) -> String {
        match self.read(locale, text) {
            Ok(value) => self.grouped(value.unwrap_or_default()),
            Err(_) => text.to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Sıfırla başlayan kod sıfırını yitirmemeli, eksik kod gönderilmemeli. Boşluklu, Arapça
    /// rakamlı, eksik, fazla ve harfli kodlar okunur.
    /// A code that starts with zero must keep it and an incomplete code must not be sent. Codes
    /// with a space, Arabic digits, too few and too many digits and a letter are read.
    #[test]
    fn codes_keep_their_zeros_and_length() {
        let (rule, tr) = (OneTimeCodeRule::new(), &Locale::TURKISH);
        for text in ["081804", "081 804", "٠٨١٨٠٤"] {
            assert_eq!(rule.read(tr, text), Ok(Some("081804".to_owned())), "{text}");
        }
        for text in ["81804", "0818041", "08180a"] {
            let error = rule.read(tr, text).unwrap_err();
            assert_eq!(error.code, Code::InvalidOneTimeCode, "{text}");
            assert_eq!(error.limit, Some(Limit::Length(6)));
        }
        assert_eq!(rule.read(tr, ""), Ok(None));
        assert_eq!(rule.digits(4).read(tr, "0420"), Ok(Some("0420".to_owned())));

        let full = Input::at_end("081 804");
        let more = rule.edit(tr, &full, Input::at_end("081 8047"));
        assert_eq!(more, full);
        let pasted = rule.edit(tr, &Input::default(), Input::at_end("081-804"));
        assert_eq!(pasted, full);
    }
}
