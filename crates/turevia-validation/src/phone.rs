//! Telefon numarası kuralı.

use crate::letters::{caret_by, is_invisible, one_digit_more, plain_digit, trim};
use crate::{Code, Error, Locale, Rule};

/// Numarayı bölmek için yazılabilen işaretler.
const SEPARATORS: [char; 6] = [' ', '-', '.', '(', ')', '/'];
/// Ülke koduyla birlikte en az ve en çok rakam sayısı.
const SHORTEST: usize = 7;
const LONGEST: usize = 15;

/// Telefon numarası. Ülke kodu yazılmayan numara Türkiye'nindir.
///
/// Türkiye ve Kuzey Amerika dışındaki ülkelerde yalnız rakam sayısı denetlenir.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PhoneRule;

impl Rule for PhoneRule {
    type Value = String;

    /// Harfleri atar, rakamları gruplar. Dolu kutuya bir rakam daha yazılınca kutu değişmez.
    fn typed(&self, _: &Locale, before: &str, after: &str) -> String {
        let mut kept = clean(after);
        kept.retain(is_phone_letter);
        let number = Number::new(&kept);
        if !number.is_too_long() {
            number.as_typed()
        } else if one_digit_more(before, after) {
            before.to_owned()
        } else {
            kept
        }
    }

    fn caret(&self, _: &Locale, typed: &str, at: usize, text: &str) -> usize {
        caret_by(typed, at, text, |letter| {
            letter == '+' || plain_digit(letter).is_ascii_digit()
        })
    }

    fn read(&self, _: &Locale, text: &str) -> Result<Option<String>, Error> {
        Ok(parse(text)?.map(|number| number.stored()))
    }

    fn tidy(&self, _: &Locale, text: &str) -> String {
        match parse(text) {
            Ok(Some(number)) => number.tidy(),
            Ok(None) => String::new(),
            Err(_) => text.to_owned(),
        }
    }
}

fn parse(text: &str) -> Result<Option<Number>, Error> {
    let text = clean(trim(text));
    if text.is_empty() {
        return Ok(None);
    }
    let plus_is_first = !text
        .trim_start_matches(SEPARATORS)
        .chars()
        .skip(1)
        .any(|letter| letter == '+');
    let number = Number::new(&text);
    if text.chars().all(is_phone_letter) && plus_is_first && number.is_complete() {
        Ok(Some(number))
    } else {
        Err(Error::new(Code::InvalidPhone))
    }
}

/// Rakamları, boşlukları ve tireleri tek biçime getirir; görünmeyen karakterleri atar.
fn clean(text: &str) -> String {
    text.chars()
        .filter(|letter| !is_invisible(*letter))
        .map(|letter| match letter {
            '\u{2010}'..='\u{2015}' | '\u{2212}' => '-',
            _ if letter.is_whitespace() => ' ',
            _ => plain_digit(letter),
        })
        .collect()
}

fn is_phone_letter(letter: char) -> bool {
    letter.is_ascii_digit() || letter == '+' || SEPARATORS.contains(&letter)
}

/// Numaranın hangi ülkenin düzeniyle yazıldığı.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Plan {
    Turkey,
    NorthAmerica,
    Other,
}

struct Number {
    plan: Plan,
    /// Kullanıcı ülke kodunu yazdı.
    international: bool,
    /// Ülke kodu yazılmadan başa konan `0`.
    zero: bool,
    /// Türkiye ve Kuzey Amerika'da ülke kodundan sonraki, öteki ülkelerde bütün rakamlar.
    digits: String,
    /// Öteki ülkelerde kullanıcının böldüğü yazı.
    grouped: String,
}

impl Number {
    fn new(text: &str) -> Self {
        let text = text.trim_start_matches(SEPARATORS);
        let mut international = text.starts_with('+');
        let mut rest = text.replace('+', "");
        let mut digits = only_digits(&rest);
        if !international && digits.starts_with("00") {
            international = true;
            rest = rest
                .splitn(3, '0')
                .last()
                .unwrap_or_default()
                .trim_start_matches(SEPARATORS)
                .to_owned();
        } else if digits.starts_with("90") && digits.len() > 10 {
            international = true;
        }
        if international {
            // `+44 (0)20` yazımındaki sıfır yalnız ülke içinden aranırken çevrilir.
            rest = rest.replace("(0)", "").replace("  ", " ");
            digits = only_digits(&rest);
        }

        let (plan, zero, national) = if !international {
            let national = digits.strip_prefix('0');
            (
                Plan::Turkey,
                national.is_some(),
                national.unwrap_or(&digits),
            )
        } else if let Some(national) = digits.strip_prefix("90") {
            (Plan::Turkey, false, national)
        } else if let Some(national) = digits.strip_prefix('1') {
            (Plan::NorthAmerica, false, national)
        } else {
            (Plan::Other, false, digits.as_str())
        };
        Self {
            plan,
            international,
            zero,
            digits: national.to_owned(),
            grouped: rest,
        }
    }

    /// Türkiye'nin alan kodu olmayan yedi rakamlı numarası.
    fn is_short(&self) -> bool {
        self.plan == Plan::Turkey && self.digits.starts_with("444")
    }

    fn is_too_long(&self) -> bool {
        let longest = match self.plan {
            Plan::Other => LONGEST,
            _ if self.is_short() => 7,
            _ => 10,
        };
        self.digits.len() > longest
    }

    fn is_complete(&self) -> bool {
        match self.plan {
            Plan::Other => {
                (SHORTEST..=LONGEST).contains(&self.digits.len()) && !self.digits.starts_with('0')
            }
            _ if self.is_short() => self.digits.len() == 7,
            // Alan kodu 0 veya 1 ile başlamaz.
            _ => self.digits.len() == 10 && !self.digits.starts_with(['0', '1']),
        }
    }

    fn stored(&self) -> String {
        format!("+{}{}", self.country(), self.digits)
    }

    fn tidy(&self) -> String {
        if self.plan == Plan::Other {
            let parts = self.grouped.split(SEPARATORS);
            let parts: Vec<&str> = parts.filter(|part| !part.is_empty()).collect();
            return format!("+{}", parts.join(" "));
        }
        format!("+{} {}", self.country(), self.national())
    }

    fn as_typed(&self) -> String {
        if self.plan == Plan::Other {
            format!("+{}", self.grouped)
        } else if !self.international {
            format!("{}{}", if self.zero { "0" } else { "" }, self.national())
        } else if self.digits.is_empty() {
            format!("+{}", self.country())
        } else {
            self.tidy()
        }
    }

    fn country(&self) -> &'static str {
        match self.plan {
            Plan::Turkey => "90",
            Plan::NorthAmerica => "1",
            Plan::Other => "",
        }
    }

    /// Ülke kodundan sonraki rakamlar, ülkenin alışılmış gruplarıyla.
    fn national(&self) -> String {
        let groups: &[usize] = match self.plan {
            Plan::NorthAmerica => &[3, 3, 4],
            _ if self.is_short() => &[3, 1, 3],
            _ => &[3, 3, 2, 2],
        };
        let mut rest = self.digits.as_str();
        let mut parts = Vec::new();
        for size in groups {
            let (part, tail) = rest.split_at((*size).min(rest.len()));
            parts.push(part);
            rest = tail;
            if rest.is_empty() {
                break;
            }
        }
        parts.join(" ")
    }
}

fn only_digits(text: &str) -> String {
    text.chars().filter(char::is_ascii_digit).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TR: &Locale = &Locale::TURKISH;

    fn read(text: &str) -> Result<Option<String>, Error> {
        PhoneRule.read(TR, text)
    }

    fn type_all(text: &str) -> String {
        let mut seen = String::new();
        for letter in text.chars() {
            let after = format!("{seen}{letter}");
            seen = PhoneRule.typed(TR, &seen, &after);
        }
        seen
    }

    #[test]
    fn phones_are_grouped_tidied_and_stored() {
        for (keys, seen, tidy, kept) in [
            (
                "03120000000",
                "0312 000 00 00",
                "+90 312 000 00 00",
                "+903120000000",
            ),
            (
                "3120000000",
                "312 000 00 00",
                "+90 312 000 00 00",
                "+903120000000",
            ),
            (
                "903120000000",
                "+90 312 000 00 00",
                "+90 312 000 00 00",
                "+903120000000",
            ),
            (
                "00903120000000",
                "+90 312 000 00 00",
                "+90 312 000 00 00",
                "+903120000000",
            ),
            ("4441000", "444 1 000", "+90 444 1 000", "+904441000"),
            (
                "+12025550100",
                "+1 202 555 0100",
                "+1 202 555 0100",
                "+12025550100",
            ),
            (
                "+44 20 79460000",
                "+44 20 79460000",
                "+44 20 79460000",
                "+442079460000",
            ),
            (
                "+44 (0)20 79460000",
                "+44 20 79460000",
                "+44 20 79460000",
                "+442079460000",
            ),
        ] {
            assert_eq!(type_all(keys), seen, "{keys}");
            assert_eq!(PhoneRule.tidy(TR, seen), tidy, "{keys}");
            assert_eq!(read(seen), Ok(Some(kept.to_owned())), "{keys}");
        }
    }

    #[test]
    fn a_phone_copied_from_contacts_is_read() {
        assert_eq!(
            read("\u{202a}+90\u{a0}312 000 00 00\u{202c}"),
            Ok(Some("+903120000000".into()))
        );
        assert_eq!(
            read("(0312) 000\u{2011}00\u{2013}00"),
            Ok(Some("+903120000000".into()))
        );
        assert_eq!(
            PhoneRule.typed(TR, "", "+44 (0)20 79460000"),
            "+44 20 79460000"
        );
    }

    #[test]
    fn wrong_phones_are_refused_and_left_alone() {
        for text in [
            "112",
            "0312 000",
            "+90 312",
            "0312 000 00 00 00",
            "abc 0312 000 00 00",
            "0312+000 00 00",
            "+",
            "0112 000 00 00",
            "+0 312 000 00 00",
            "+49 30",
        ] {
            assert_eq!(read(text), Err(Error::new(Code::InvalidPhone)), "{text}");
            assert_eq!(PhoneRule.tidy(TR, text), text);
        }
    }

    #[test]
    fn a_full_phone_box_keeps_its_digits() {
        assert_eq!(
            PhoneRule.typed(TR, "0312 345 67 89", "03192 345 67 89"),
            "0312 345 67 89"
        );
        assert_eq!(PhoneRule.caret(TR, "0312 5000", 6, "0312 500 0"), 6);
    }

    #[test]
    fn a_pasted_long_phone_is_not_cut() {
        let seen = PhoneRule.typed(TR, "", "0312 000 00 00 000");
        assert_eq!(read(&seen), Err(Error::new(Code::InvalidPhone)));
    }
}
