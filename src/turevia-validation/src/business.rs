//! İş uygulamalarında sık geçen numaraların kuralları: vergi numarası, plaka, posta kodu ve kart
//! numarası.\
//! The rules of numbers often met in business apps: tax number, number plate, postal code and card
//! number.

use turevia_locale::Locale;

use crate::identity::is_identity_number;
use crate::signs::{clean, edit_digits, grouped, plain, read_digits, values};
use crate::{Code, Error, Input, Rule};

/// Türkiye'deki vergi kimlik numarasının uzunluğunu ve son rakamını denetler.\
/// Checks the length and the last digit of a Turkish tax number.
///
/// Şahıs şirketleri vergi numarası yerine T.C. kimlik numarasını kullanır; onları da kabul etmek için
/// [`or_identity_number`](Self::or_identity_number) kullanın. Numaranın verilmiş olduğunu
/// doğrulamaz.\
/// Sole traders use their Turkish identity number instead; to accept those too, use
/// [`or_identity_number`](Self::or_identity_number). The rule cannot tell whether the number was
/// issued.
///
/// ```
/// use turevia_locale::Locale;
/// use turevia_validation::{Code, Rule, TaxNumberRule};
///
/// let (company, tr) = (TaxNumberRule::new(), &Locale::TURKISH);
/// assert_eq!(company.read(tr, "454 053 69 20").unwrap().as_deref(), Some("4540536920"));
/// assert_eq!(company.read(tr, "4540536921").unwrap_err().code, Code::InvalidTaxNumber);
/// assert!(company.read(tr, "12345678950").is_err());
/// assert!(company.or_identity_number().read(tr, "12345678950").is_ok());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TaxNumberRule {
    persons: bool,
}

impl TaxNumberRule {
    /// 10 rakamlı vergi numarası.\
    /// A tax number of 10 digits.
    #[must_use]
    pub const fn new() -> Self {
        Self { persons: false }
    }

    /// 11 rakamlı T.C. kimlik numarasını da kabul eder.\
    /// Accepts a Turkish identity number of 11 digits too.
    #[must_use]
    pub const fn or_identity_number(self) -> Self {
        Self { persons: true }
    }
}

impl Rule for TaxNumberRule {
    type Value = String;

    /// Rakam dışındakileri atar. Dolu kutuya bir rakam daha yazılınca kutu değişmez.\
    /// Removes everything except digits. When one more digit is typed into a full box, the box does
    /// not change.
    fn edit(&self, _: &Locale, before: &Input, after: Input) -> Input {
        let most = if self.persons { 11 } else { 10 };
        edit_digits(before, &after, |_| most, str::to_owned)
    }

    fn read(&self, _: &Locale, text: &str) -> Result<Option<String>, Error> {
        read_digits(text, Code::InvalidTaxNumber, |digits| {
            is_tax_number(digits) || self.persons && is_identity_number(digits)
        })
    }

    fn tidy(&self, locale: &Locale, text: &str) -> String {
        tidied(self.read(locale, text), text, str::to_owned)
    }
}

/// Türkiye'deki araç plakasını denetler: il kodu, bir ile üç harf ve rakamlar.\
/// Checks a Turkish vehicle number plate: the province code, one to three letters and digits.
///
/// Plaka boşluksuz saklanır, `34 ABC 123` biçiminde gösterilir.\
/// The plate is stored without spaces and shown as `34 ABC 123`.
///
/// ```
/// use turevia_locale::Locale;
/// use turevia_validation::{Code, PlateRule, Rule};
///
/// let tr = &Locale::TURKISH;
/// assert_eq!(PlateRule.read(tr, "34 abc 123").unwrap().as_deref(), Some("34ABC123"));
/// assert_eq!(PlateRule.tidy(tr, "06ab1234"), "06 AB 1234");
/// assert_eq!(PlateRule.read(tr, "82 A 1234").unwrap_err().code, Code::InvalidPlate);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PlateRule;

impl Rule for PlateRule {
    type Value = String;

    /// Harf ve rakam dışındakileri atar, harfleri büyütür ve bölümlerin arasına boşluk koyar.\
    /// Removes everything except letters and digits, makes letters capital and puts spaces between
    /// the parts.
    fn edit(&self, _: &Locale, before: &Input, after: Input) -> Input {
        // İl kodu, harfler ve rakamlar hangi sayıda olursa olsun en çok sekiz karakterdir.
        // However many letters there are, the plate has at most eight characters.
        const MOST: usize = 8;
        let mut kept = clean(&after.text);
        kept.retain(|letter| letter.is_ascii_alphanumeric());
        if kept.len() > MOST
            && let Some(unchanged) = after.unchanged(before)
        {
            return unchanged;
        }
        after.corrected(before, parted(&kept), |letter| {
            plain(letter).is_ascii_alphanumeric()
        })
    }

    fn read(&self, _: &Locale, text: &str) -> Result<Option<String>, Error> {
        let text = clean(text);
        if text.is_empty() {
            Ok(None)
        } else if is_plate(&text) {
            Ok(Some(text))
        } else {
            Err(Error::new(Code::InvalidPlate))
        }
    }

    fn tidy(&self, locale: &Locale, text: &str) -> String {
        tidied(self.read(locale, text), text, parted)
    }
}

/// Türkiye'deki posta kodunu denetler: il koduyla başlayan beş rakam.\
/// Checks a Turkish postal code: five digits that start with the province code.
///
/// ```
/// use turevia_locale::Locale;
/// use turevia_validation::{Code, PostalCodeRule, Rule};
///
/// let tr = &Locale::TURKISH;
/// assert_eq!(PostalCodeRule.read(tr, "06420").unwrap().as_deref(), Some("06420"));
/// assert_eq!(PostalCodeRule.read(tr, "99999").unwrap_err().code, Code::InvalidPostalCode);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PostalCodeRule;

impl Rule for PostalCodeRule {
    type Value = String;

    /// Rakam dışındakileri atar. Dolu kutuya bir rakam daha yazılınca kutu değişmez.\
    /// Removes everything except digits. When one more digit is typed into a full box, the box does
    /// not change.
    fn edit(&self, _: &Locale, before: &Input, after: Input) -> Input {
        edit_digits(before, &after, |_| 5, str::to_owned)
    }

    fn read(&self, _: &Locale, text: &str) -> Result<Option<String>, Error> {
        read_digits(text, Code::InvalidPostalCode, |digits| {
            digits.len() == 5 && is_province(digits)
        })
    }

    fn tidy(&self, locale: &Locale, text: &str) -> String {
        tidied(self.read(locale, text), text, str::to_owned)
    }
}

/// Banka veya kredi kartı numarasının uzunluğunu ve son rakamını denetler.\
/// Checks the length and the last digit of a bank or credit card number.
///
/// Kural, yazım yanlışını ödeme hizmetine gitmeden yakalar. Kartın geçerli olduğunu doğrulamaz.
/// Kart numarasını saklamayın ve günlüğe yazmayın; ödeme hizmetinin verdiği karşılığı saklayın.\
/// The rule catches a typing mistake before it goes to the payment service. It cannot tell whether
/// the card is valid. Do not store the card number or write it to a log; store the token the
/// payment service gives you.
///
/// ```
/// use turevia_locale::Locale;
/// use turevia_validation::{CardNumberRule, Code, Rule};
///
/// let tr = &Locale::TURKISH;
/// assert_eq!(CardNumberRule.tidy(tr, "4111111111111111"), "4111 1111 1111 1111");
/// let error = CardNumberRule.read(tr, "4111 1111 1111 1112").unwrap_err();
/// assert_eq!(error.code, Code::InvalidCardNumber);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CardNumberRule;

impl Rule for CardNumberRule {
    type Value = String;

    /// Rakam dışındakileri atar ve karttaki gibi kümelere ayırır. Dolu kutuya bir rakam daha
    /// yazılınca kutu değişmez.\
    /// Removes everything except digits and makes groups as on the card. When one more digit is
    /// typed into a full box, the box does not change.
    fn edit(&self, _: &Locale, before: &Input, after: Input) -> Input {
        let most = |digits: &str| if is_fifteen(digits) { 15 } else { 19 };
        edit_digits(before, &after, most, card_groups)
    }

    fn read(&self, _: &Locale, text: &str) -> Result<Option<String>, Error> {
        read_digits(text, Code::InvalidCardNumber, is_card_number)
    }

    fn tidy(&self, locale: &Locale, text: &str) -> String {
        tidied(self.read(locale, text), text, card_groups)
    }
}

/// Okunan değerin gösterilen hali; okunamayan yazı olduğu gibi kalır.\
/// The value read as it is shown; a text that could not be read stays as it is.
fn tidied(
    read: Result<Option<String>, Error>,
    text: &str,
    shown: impl Fn(&str) -> String,
) -> String {
    match read {
        Ok(value) => shown(&value.unwrap_or_default()),
        Err(_) => text.to_owned(),
    }
}

/// Son rakam, ilk dokuzundan hesaplanır.\
/// The last digit is calculated from the first nine.
fn is_tax_number(digits: &str) -> bool {
    let digits = values(digits);
    let [first @ .., last] = digits.as_slice() else {
        return false;
    };
    let sum: u32 = (1..=9_u32)
        .rev()
        .zip(first)
        .map(|(place, digit)| match (digit + place) % 10 {
            9 => 9,
            moved => (moved << place) % 9,
        })
        .sum();
    first.len() == 9 && (10 - sum % 10) % 10 == *last
}

/// İlk iki rakam 01 ile 81 arasında bir il kodu mu?\
/// Are the first two digits a province code between 01 and 81?
fn is_province(text: &str) -> bool {
    let code = text.get(..2).filter(|code| *code != "00");
    code.is_some_and(|code| code <= "81" && code.bytes().all(|one| one.is_ascii_digit()))
}

fn is_plate(text: &str) -> bool {
    if !is_province(text) {
        return false;
    }
    let rest = &text[2..];
    let digits = rest.trim_start_matches(|letter: char| !letter.is_ascii_digit());
    let letters = &rest[..rest.len() - digits.len()];
    // Q, W ve X ile Türkçeye özgü harfler plakada kullanılmaz.
    // Q, W, X and the letters found only in Turkish are not used on plates.
    let known = |one: u8| one.is_ascii_uppercase() && !b"QWX".contains(&one);
    let counts = match letters.len() {
        1 => 4..=5,
        2 => 3..=4,
        3 => 2..=3,
        _ => return false,
    };
    letters.bytes().all(known)
        && digits.bytes().all(|one| one.is_ascii_digit())
        && counts.contains(&digits.len())
}

/// Harfle rakamın yan yana geldiği yere boşluk koyar.\
/// Puts a space where a letter and a digit meet.
fn parted(text: &str) -> String {
    let mut result = String::with_capacity(text.len() + 2);
    let mut before = None;
    for letter in text.chars() {
        let digit = letter.is_ascii_digit();
        if before.is_some_and(|before| before != digit) {
            result.push(' ');
        }
        result.push(letter);
        before = Some(digit);
    }
    result
}

/// 34 ve 37 ile başlayan kartlar 15 rakamlıdır.\
/// Cards that start with 34 and 37 have 15 digits.
fn is_fifteen(digits: &str) -> bool {
    digits.starts_with("34") || digits.starts_with("37")
}

fn card_groups(digits: &str) -> String {
    let sizes: &[usize] = if is_fifteen(digits) { &[4, 6, 5] } else { &[4] };
    grouped(digits, sizes)
}

/// Sondan başlayarak her ikinci rakam iki katına çıkar; toplam ona bölünmelidir.\
/// Every second digit from the end is doubled; the sum must be divisible by ten.
fn is_card_number(digits: &str) -> bool {
    let fits = if is_fifteen(digits) {
        digits.len() == 15
    } else {
        (12..=19).contains(&digits.len())
    };
    let values = values(digits);
    let sum: u32 = values
        .iter()
        .rev()
        .enumerate()
        .map(|(index, digit)| match digit * (1 + index as u32 % 2) {
            double if double > 9 => double - 9,
            single => single,
        })
        .sum();
    fits && sum > 0 && sum % 10 == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    const TR: &Locale = &Locale::TURKISH;

    fn typed(rule: &impl Rule, text: &str) -> String {
        let mut seen = Input::default();
        for letter in text.chars() {
            let after = Input::at_end(format!("{}{letter}", seen.text));
            seen = rule.edit(TR, &seen, after);
        }
        seen.text
    }

    fn all<R: Rule<Value = String>>(rule: &R, code: Code, right: &[&str], wrong: &[&str]) {
        for text in right {
            assert_eq!(rule.read(TR, text), Ok(Some(clean(text))), "{text}");
        }
        for text in wrong {
            assert_eq!(rule.read(TR, text), Err(Error::new(code)), "{text}");
        }
        assert_eq!(rule.read(TR, " \u{a0}"), Ok(None));
    }

    /// Yanlış yazılan numara faturaya, kargoya veya ödemeye gitmemeli. Her numaranın doğru
    /// örnekleri ile bir rakamı değişen, eksik, fazla ve aralık dışı olanları okunur.
    /// A mistyped number must not go to an invoice, a shipment or a payment. Right examples of each
    /// number are read, and ones with a changed digit, too short, too long and out of range.
    #[test]
    fn business_numbers_are_checked() {
        all(
            &TaxNumberRule::new(),
            Code::InvalidTaxNumber,
            &["4540536920", "1234567890", "٤٥٤٠٥٣٦٩٢٠"],
            &[
                "4540536921",
                "4450536920",
                "454053692",
                "45405369200",
                "454053692a",
            ],
        );
        all(
            &PlateRule,
            Code::InvalidPlate,
            &[
                "34 A 1234",
                "34 A 12345",
                "06 AB 123",
                "06 AB 1234",
                "81 ABC 12",
                "01 ıii 999",
            ],
            &[
                "00 A 1234",
                "82 A 1234",
                "34 A 123",
                "34 AB 12",
                "34 ABC 1234",
                "34 1234",
                "34 ABCD 12",
                "34 QA 123",
                "34 ÇA 123",
                "34 A 12B4",
                "3",
                "A",
            ],
        );
        all(
            &PostalCodeRule,
            Code::InvalidPostalCode,
            &["06420", "34 000", "81999"],
            &["00100", "82000", "0642", "064200"],
        );
        all(
            &CardNumberRule,
            Code::InvalidCardNumber,
            &[
                "4111 1111 1111 1111",
                "5555555555554444",
                "3782 822463 10005",
                "6304000000000000",
            ],
            &[
                "4111 1111 1111 1112",
                "4111 1111 1111 111",
                "0000 0000 0000 0000",
                "37828224631000",
            ],
        );
    }

    /// Numara yazarken alışılmış biçimini almalı, kutu taşmamalı. Her numara ayraçsız, küçük harfli
    /// ve bir karakter fazla yazılır.
    /// A number must take its usual form while being typed and the box must not overflow. Each
    /// number is typed without marks, in small letters and with one character too many.
    #[test]
    fn numbers_take_their_form_while_typed() {
        let company = TaxNumberRule::new();
        assert_eq!(typed(&company, "45405369207"), "4540536920");
        assert_eq!(
            typed(&company.or_identity_number(), "123456789507"),
            "12345678950"
        );
        assert_eq!(typed(&PlateRule, "34abc1239"), "34 ABC 123");
        assert_eq!(typed(&PostalCodeRule, "064201"), "06420");
        assert_eq!(
            typed(&CardNumberRule, "3782822463100059"),
            "3782 822463 10005"
        );
        assert_eq!(typed(&CardNumberRule, "41111111"), "4111 1111");
    }
}
