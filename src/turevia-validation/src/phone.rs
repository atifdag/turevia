//! Telefon numarası kuralı.\
//! The phone number rule.

use turevia_locale::Locale;
use turevia_locale::letters::{is_digit, is_invisible, plain_digit, trim};

use crate::{Code, Error, Input, Rule};

/// Numarayı bölmek için yazılabilen işaretler.\
/// Marks that can be written to split the number.
const SEPARATORS: [char; 6] = [' ', '-', '.', '(', ')', '/'];
/// Ülke koduyla birlikte en az ve en çok rakam sayısı.\
/// The smallest and largest number of digits, including the country code.
const SHORTEST: usize = 7;
const LONGEST: usize = 15;

/// Telefon numarasını ülke koduyla birlikte, boşluksuz olarak saklamaya hazırlar.\
/// Returns a phone number with its country code and no spaces.
///
/// Ülke kodu yoksa Türkiye için `+90` eklenir. Başka bir ülkenin numarasını `+` veya `00`
/// ile başlatın. `+90` ve `+1` dışındaki numaralarda ülkeye özgü kurallar uygulanmaz.
/// Ülke koduyla birlikte 7 ila 15 rakam gerekir. İlk rakam sıfır olamaz.\
/// Numbers without a country code default to Türkiye (`+90`). Start international numbers with
/// `+` or `00`. Outside `+90` and `+1`, the rule checks for 7 to 15 digits including the country
/// code, with a nonzero first digit. It does not check each country’s numbering rules.
///
/// ```
/// use turevia_locale::Locale;
/// use turevia_validation::{Code, PhoneRule, Rule};
///
/// let tr = &Locale::TURKISH;
/// let local = PhoneRule.read(tr, "(0312) 000 00 00").unwrap();
/// assert_eq!(local.as_deref(), Some("+903120000000"));
/// assert_eq!(PhoneRule.read(tr, "0090 312 000 00 00").unwrap(), local);
/// assert_eq!(PhoneRule.tidy(tr, "3120000000"), "+90 312 000 00 00");
/// assert_eq!(PhoneRule.read(tr, "0312").unwrap_err().code, Code::InvalidPhone);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PhoneRule;

impl Rule for PhoneRule {
    type Value = String;

    /// Harfleri atar, rakamları gruplar. Dolu kutuya bir rakam daha yazılınca kutu değişmez.\
    /// Removes letters and groups the digits. When one more digit is typed into a full box, the box
    /// does not change.
    fn edit(&self, _: &Locale, before: &Input, after: Input) -> Input {
        let mut kept = clean(&after.text);
        kept.retain(is_phone_letter);
        let number = Number::new(&kept);
        if !number.is_too_long() {
            kept = number.as_typed();
        } else if let Some(unchanged) = after.unchanged(before) {
            return unchanged;
        }
        after.corrected(before, kept, |letter| letter == '+' || is_digit(letter))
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

/// Rakamları, boşlukları ve tireleri tek biçime getirir; görünmeyen karakterleri atar.\
/// Brings digits, spaces and hyphens to a single form and removes invisible characters.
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

/// Numaranın hangi ülkenin düzeniyle yazıldığı.\
/// The country whose layout the number is written in.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Plan {
    Turkey,
    NorthAmerica,
    Other,
}

struct Number {
    plan: Plan,
    /// Kullanıcı ülke kodunu yazdı.\
    /// The user wrote the country code.
    international: bool,
    /// Ülke kodu yazılmadan başa konan `0`.\
    /// The `0` put at the start when no country code is written.
    zero: bool,
    /// Türkiye ve Kuzey Amerika'da ülke kodundan sonraki, öteki ülkelerde bütün rakamlar.\
    /// In Türkiye and North America the digits after the country code, in other countries all
    /// digits.
    digits: String,
    /// Öteki ülkelerde kullanıcının böldüğü yazı.\
    /// The text as the user split it, in other countries.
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
            // The zero in `+44 (0)20` is dialed only when calling from inside the country.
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
            // Alan kodu sıfırla başlamaz; `+90 0532` yazımındaki sıfır alışkanlıkla eklenir.
            // An area code does not start with zero; the zero in `+90 0532` is added out of habit.
            let national = national.strip_prefix('0').unwrap_or(national);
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

    /// Türkiye'nin alan kodu olmayan yedi rakamlı numarası.\
    /// Türkiye's seven-digit number without an area code.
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
            // An area code does not start with 0 or 1.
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

    /// Ülke kodundan sonraki rakamlar, ülkenin alışılmış gruplarıyla.\
    /// The digits after the country code, in the usual groups of the country.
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

    fn edit(before: &str, after: Input) -> Input {
        PhoneRule.edit(TR, &Input::at_end(before), after)
    }

    fn type_all(text: &str) -> String {
        let mut seen = String::new();
        for letter in text.chars() {
            seen = edit(&seen, Input::at_end(format!("{seen}{letter}"))).text;
        }
        seen
    }

    /// Aynı numara nasıl yazılırsa yazılsın tek biçimde saklanmalı; yoksa aynı kişi iki kez
    /// kaydedilir. Yerel, ülke kodlu ve yabancı numaralar tuş tuş yazılır; görünen, düzeltilen ve
    /// saklanan hâline bakılır.
    /// The same number must be stored in one form however it is typed; otherwise the same person is
    /// saved twice. Local, country-coded and foreign numbers are typed key by key; the seen, tidied
    /// and stored forms are checked.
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

    /// Rehberden kopyalanan numara görünmeyen yön işaretleri ve özel tireler taşır; kullanıcı neden
    /// reddedildiğini anlayamaz. Böyle üç yazı yapıştırılır ve okunur.
    /// A number copied from contacts has invisible direction marks and special hyphens; the user
    /// could not tell why it was refused. Three such texts are pasted and read.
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
            edit("", Input::at_end("+44 (0)20 79460000")).text,
            "+44 20 79460000"
        );
    }

    /// Aranamayan numara kaydedilmemeli ve kullanıcının yazdığı değiştirilmemeli. Kısa, uzun,
    /// harfli ve yanlış kodlu numaralarda hata beklenir, yazının aynı kaldığına bakılır.
    /// A number that cannot be called must not be saved, and what the user typed must not be
    /// changed. An error is expected for short, long, lettered and wrongly coded numbers, and the
    /// text is seen to stay the same.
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

    /// +90'dan sonra yazılan sıfır numarayı aranamaz yapar. Sıfırlı, ayraçlı ve bitişik üç yazım
    /// tuş tuş basılır, hepsinden aynı numara beklenir.
    /// A zero typed after +90 makes the number impossible to call. Three styles, with a zero, in
    /// brackets and unspaced, are typed and the same number is expected from all.
    #[test]
    fn the_zero_after_the_turkish_country_code_is_dropped() {
        for keys in [
            "+90 0532 123 45 67",
            "+90 (0)532 123 45 67",
            "+9005321234567",
        ] {
            assert_eq!(type_all(keys), "+90 532 123 45 67", "{keys}");
        }
    }

    /// Dolu kutuya basılan fazla rakam sondaki rakamı düşürmemeli. Tam numaranın ortasına rakam
    /// basılır; yazı ve imleç yerinde kalmalıdır.
    /// An extra digit pressed into a full box must not push out the last one. A digit is pressed in
    /// the middle of a full number; the text and the caret must stay.
    #[test]
    fn a_full_phone_box_keeps_its_digits() {
        let full = edit("0312 345 67 89", Input::new("03192 345 67 89", 4));
        assert_eq!((full.text.as_str(), full.caret), ("0312 345 67 89", 3));
    }

    /// Numara yeniden gruplanınca imleç atlarsa sonraki rakam yanlış yere yazılır. Ortaya rakam
    /// yazılır, boşluk geri ve silme tuşuyla silinir, imlecin yerine bakılır.
    /// If the caret jumps when the number is regrouped, the next digit goes to the wrong place. A
    /// digit is typed in the middle, a space is removed with both delete keys and the caret is
    /// checked.
    #[test]
    fn the_caret_stays_next_to_the_changed_digit() {
        let typed = edit("0312 000", Input::new("0312 5000", 6));
        assert_eq!((typed.text.as_str(), typed.caret), ("0312 500 0", 6));
        // Geri tuşu boşluğu sildi: imleç boşluğun soluna geçer.
        // The backspace key deleted the space: the caret moves to the left of the space.
        let back = PhoneRule.edit(TR, &Input::new("0312 500", 5), Input::new("0312500", 4));
        assert_eq!((back.text.as_str(), back.caret), ("0312 500", 4));
        // Silme tuşu boşluğu sildi: imleç boşluğun sağına geçer.
        // The delete key deleted the space: the caret moves to the right of the space.
        let delete = PhoneRule.edit(TR, &Input::new("0312 500", 4), Input::new("0312500", 4));
        assert_eq!((delete.text.as_str(), delete.caret), ("0312 500", 5));
    }

    /// Yapıştırılan uzun numara kesilirse başkasının numarası kaydedilir. Fazla haneli numara boş
    /// ve dolu kutuya yapıştırılır, hata vermesi beklenir.
    /// If a long pasted number is cut, the number of someone else is saved. A number with extra
    /// digits is pasted into an empty and a full box and an error is expected.
    #[test]
    fn a_pasted_long_phone_is_neither_cut_nor_ignored() {
        for before in ["", "0312 345 67 89"] {
            let seen = edit(before, Input::at_end("0532 123 45 678")).text;
            assert_eq!(read(&seen), Err(Error::new(Code::InvalidPhone)), "{before}");
        }
    }
}
