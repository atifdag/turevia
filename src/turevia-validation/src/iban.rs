//! IBAN kuralı.\
//! The IBAN rule.

use turevia_locale::Locale;
use turevia_locale::letters::{is_blank, is_digit, plain_digit};

use crate::{Code, Error, Input, Rule};

/// IBAN kullanan ülkelerin kodu ve IBAN'larının karakter sayısı.\
/// The codes of the countries that use IBANs and the number of characters in theirs.
const LENGTHS: &str = "AD24 AE23 AL28 AT20 AZ28 BA20 BE16 BG22 BH22 BI27 BR29 BY28 CH21 CR22 CY28 \
    CZ24 DE22 DJ27 DK18 DO28 EE20 EG29 ES24 FI18 FK18 FO18 FR27 GB22 GE22 GI23 GL18 GR27 GT28 HN28 \
    HR21 HU28 IE22 IL23 IQ23 IS26 IT27 JO30 KW30 KZ20 LB28 LC32 LI21 LT20 LU20 LV21 LY25 MC27 MD24 \
    ME22 MK19 MN20 MR27 MT31 MU30 NI28 NL18 NO15 OM23 PK24 PL28 PS29 PT25 QA29 RO24 RS22 RU33 SA24 \
    SC31 SD18 SE24 SI19 SK24 SM27 SO23 ST25 SV28 TL23 TN24 TR26 UA29 VA22 VG24 XK20 YE30";

/// Listede olmayan bir ülkenin IBAN'ında bulunabilecek en az ve en çok karakter.\
/// The fewest and the most characters in the IBAN of a country that is not in the list.
const OTHERS: (usize, usize) = (15, 34);

/// IBAN'ın uzunluğunu ve denetim rakamlarını denetler.\
/// Checks the length and the check digits of an IBAN.
///
/// Boşluklar atılır, harfler büyütülür ve numara dörderli kümelerle gösterilir. Karakter sayısı
/// ülkesine göre denetlenir; Türkiye'de 26'dır. Bu işlem hesabın var olduğunu doğrulamaz.\
/// Spaces are removed, letters become capitals and the number is shown in groups of four. The
/// number of characters is checked by country; it is 26 in Türkiye. The rule cannot tell whether
/// the account exists.
///
/// ```
/// use turevia_locale::Locale;
/// use turevia_validation::{Code, IbanRule, Rule};
///
/// let tr = &Locale::TURKISH;
/// let account = IbanRule.read(tr, "tr33 0006 1005 1978 6457 8413 26").unwrap();
/// assert_eq!(account.as_deref(), Some("TR330006100519786457841326"));
/// assert_eq!(IbanRule.tidy(tr, "TR330006100519786457841326"), "TR33 0006 1005 1978 6457 8413 26");
/// let error = IbanRule.read(tr, "TR33 0006 1005 1978 6457 8413 27").unwrap_err();
/// assert_eq!(error.code, Code::InvalidIban);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct IbanRule;

impl Rule for IbanRule {
    type Value = String;

    /// Harf ve rakam dışındakileri atar, dörderli kümelere ayırır. Dolu kutuya bir karakter daha
    /// yazılınca kutu değişmez.\
    /// Removes everything except letters and digits and makes groups of four. When one more
    /// character is typed into a full box, the box does not change.
    fn edit(&self, _: &Locale, before: &Input, after: Input) -> Input {
        let mut kept = clean(&after.text);
        kept.retain(|letter| letter.is_ascii_alphanumeric());
        if kept.len() > longest(&kept)
            && let Some(unchanged) = after.unchanged(before)
        {
            return unchanged;
        }
        after.corrected(before, grouped(&kept), |letter| {
            plain(letter).is_ascii_alphanumeric()
        })
    }

    fn read(&self, _: &Locale, text: &str) -> Result<Option<String>, Error> {
        let text = clean(text);
        if text.is_empty() {
            Ok(None)
        } else if is_iban(&text) {
            Ok(Some(text))
        } else {
            Err(Error::new(Code::InvalidIban))
        }
    }

    fn tidy(&self, locale: &Locale, text: &str) -> String {
        match self.read(locale, text) {
            Ok(value) => grouped(&value.unwrap_or_default()),
            Err(_) => text.to_owned(),
        }
    }
}

/// Boşlukları atar, harfleri büyütür ve rakamları tek biçime getirir.\
/// Removes blanks, makes letters capital and brings digits to a single form.
fn clean(text: &str) -> String {
    let kept = text.chars().filter(|letter| !is_blank(*letter));
    kept.map(plain).collect()
}

/// Türkçe klavyede küçük `i` büyüyünce `İ` olur; IBAN'da ikisi de `I` sayılır.\
/// On a Turkish keyboard the capital of a small `i` keeps its dot, and there is an `i` without a
/// dot; in an IBAN both count as `I`.
fn plain(letter: char) -> char {
    match letter {
        'ı' | 'İ' => 'I',
        _ if is_digit(letter) => plain_digit(letter),
        _ => letter.to_ascii_uppercase(),
    }
}

fn grouped(text: &str) -> String {
    let mut result = String::with_capacity(text.len() * 5 / 4);
    for (index, letter) in text.chars().enumerate() {
        if index > 0 && index % 4 == 0 {
            result.push(' ');
        }
        result.push(letter);
    }
    result
}

/// Ülkenin IBAN'ındaki karakter sayısı; ülke listede yoksa `None`.\
/// The number of characters in the country's IBAN; `None` if the country is not in the list.
fn length(text: &str) -> Option<usize> {
    let country = text.get(..2)?;
    let found = LENGTHS
        .split_ascii_whitespace()
        .find_map(|one| one.strip_prefix(country));
    found?.parse().ok()
}

fn longest(text: &str) -> usize {
    length(text).unwrap_or(OTHERS.1)
}

/// İlk dört karakter sona alınır, harfler 10 ile 35 arası sayılara çevrilir. Çıkan sayının 97'ye
/// bölümünden kalan 1 olmalıdır.\
/// The first four characters move to the end and letters become numbers from 10 to 35. The number
/// that results must leave 1 when divided by 97.
fn is_iban(text: &str) -> bool {
    let fits = match length(text) {
        Some(length) => text.len() == length,
        None => (OTHERS.0..=OTHERS.1).contains(&text.len()),
    };
    let signs = text.as_bytes();
    if !fits
        || !signs.iter().all(u8::is_ascii_alphanumeric)
        || !signs[..2].iter().all(u8::is_ascii_uppercase)
        || !signs[2..4].iter().all(u8::is_ascii_digit)
    {
        return false;
    }
    let (start, rest) = text.split_at(4);
    let values = rest
        .chars()
        .chain(start.chars())
        .filter_map(|letter| letter.to_digit(36));
    let left = values.fold(0, |left, value| {
        let shift = if value < 10 { 10 } else { 100 };
        (left * shift + value) % 97
    });
    left == 1
}

#[cfg(test)]
mod tests {
    use super::*;

    const TR: &Locale = &Locale::TURKISH;
    const ACCOUNT: &str = "TR330006100519786457841326";

    /// Yanlış yazılan IBAN'a para gönderilmemeli. Yayımlanmış örnekler, Arapça rakamlı ve Türkçe
    /// harfli yazımlar okunur; bir karakteri değişen, yer değiştiren, eksik ve fazla olanlar
    /// reddedilir.
    /// Money must not be sent to a mistyped IBAN. Published examples and ones with Arabic digits
    /// and Turkish letters are read; ones with a changed, swapped, missing or extra character are
    /// rejected.
    #[test]
    fn ibans_are_checked() {
        for text in [
            ACCOUNT,
            "GB29 NWBK 6016 1331 9268 19",
            "DE89 3704 0044 0532 0130 00",
            "NO93 8601 1117 947",
            "MT84 MALT 0110 0001 2345 MTLC AST0 01S",
            "gı75 nwbk 0000 0000 7099 453",
            "TR٣٣ ٠٠٠٦ ١٠٠٥ ١٩٧٨ ٦٤٥٧ ٨٤١٣ ٢٦",
        ] {
            let value = IbanRule.read(TR, text).unwrap();
            assert_eq!(value, Some(clean(text)), "{text}");
        }
        for text in [
            "TR330006100519786457841327",
            "TR330006100519786457841362",
            "TR33000610051978645784132",
            "TR3300061005197864578413260",
            "TR33-0006-1005-1978-6457-8413-26",
            "3300061005197864578413",
            "TR",
            "ŞR330006100519786457841326",
        ] {
            let error = IbanRule.read(TR, text).unwrap_err();
            assert_eq!(error.code, Code::InvalidIban, "{text}");
        }
        assert_eq!(IbanRule.read(TR, " \u{a0}"), Ok(None));
    }

    /// Kutu yazarken dörderli kümelere ayrılmalı, ülkesinin sayısını aşmamalı. IBAN küçük harfle
    /// tuş tuş yazılır, bir rakam daha basılır, sonra yapıştırılır.
    /// The box must make groups of four while typing and must not go over the length of the
    /// country. The IBAN is typed key by key in small letters, one more digit is pressed, and then
    /// it is pasted.
    #[test]
    fn typing_makes_groups_of_four() {
        let mut seen = Input::default();
        for letter in ACCOUNT.to_lowercase().chars().chain(['5']) {
            let after = Input::at_end(format!("{}{letter}", seen.text));
            seen = IbanRule.edit(TR, &seen, after);
        }
        assert_eq!(seen, Input::at_end("TR33 0006 1005 1978 6457 8413 26"));

        let pasted = Input::at_end("TR33-0006-1005-1978-6457-8413-26");
        assert_eq!(IbanRule.edit(TR, &Input::default(), pasted), seen);

        // Ortadan silinince kümeler yeniden kurulur, imleç yerinde kalır.
        // Deleting in the middle makes the groups again and the caret stays in its place.
        let cut = Input::new("TR33 006 1005 1978 6457 8413 26", 5);
        let now = IbanRule.edit(TR, &seen, cut);
        assert_eq!(now.text, "TR33 0061 0051 9786 4578 4132 6");
        assert_eq!(now.caret, 4);
    }
}
