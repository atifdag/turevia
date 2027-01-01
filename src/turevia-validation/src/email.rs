//! E-posta adresi kuralı.\
//! The email address rule.

use turevia_locale::Locale;
use turevia_locale::letters::{is_blank, is_invisible, trim};

use crate::{Code, Error, Input, Rule};

/// Adresin en çok karakter sayısı.\
/// The largest number of characters in the address.
const LONGEST: usize = 254;
/// `@` işaretinden önceki adın en çok karakter sayısı.\
/// The largest number of characters in the name before the `@` sign.
const LONGEST_NAME: usize = 64;
/// Alan adında iki nokta arasının en çok karakter sayısı.\
/// The largest number of characters between two dots in the domain name.
const LONGEST_LABEL: usize = 63;

/// E-posta adresinin yazımını denetler ve baştaki, sondaki boşlukları kaldırır.\
/// Checks the format of an email address and trims surrounding spaces.
///
/// Adres en fazla 254 karakter olabilir. `@` öncesinde en fazla 64 karaktere izin verilir.
/// Alan adında en az bir nokta gerekir. Büyük ve küçük harfler korunur. Adresin ileti alıp
/// almadığını öğrenmek için ayrıca doğrulama iletisi gönderin.\
/// The address can contain up to 254 characters, with up to 64 before `@`. The domain must
/// contain a dot. The rule preserves letter case. To check whether the mailbox can receive
/// mail, send a confirmation message.
///
/// ```
/// use turevia_locale::Locale;
/// use turevia_validation::{Code, EmailRule, Rule};
///
/// let en = &Locale::ENGLISH;
/// let address = EmailRule.read(en, " Ada+news@example.com ").unwrap();
/// assert_eq!(address.as_deref(), Some("Ada+news@example.com"));
/// assert_eq!(EmailRule.read(en, "ada@local").unwrap_err().code, Code::InvalidEmail);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct EmailRule;

impl Rule for EmailRule {
    type Value = String;

    /// Boşluk tuşunu yok sayar, baştaki ve sondaki boşlukları atar. Yapıştırılan yazının
    /// ortasındaki boşluk ve uzun adres olduğu gibi kalır; birleştirilen veya kesilen adres başka
    /// birinin adresi olabilir.\
    /// Ignores the space key and removes spaces at the start and end. A space in the middle of
    /// pasted text and a long address stay as they are; a joined or cut address could be someone
    /// else's.
    fn edit(&self, _: &Locale, before: &Input, after: Input) -> Input {
        let blanks = |text: &str| text.chars().filter(|letter| is_blank(*letter)).count();
        if blanks(&after.text) > blanks(&before.text)
            && let Some(unchanged) = after.unchanged(before)
        {
            return unchanged;
        }
        let mut text = trim(&after.text).to_owned();
        text.retain(|letter| !is_invisible(letter));
        after.corrected(before, text, |letter| !is_blank(letter))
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
    // A name whose last section is only digits is an IP address, not a host name.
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
/// Hint ve Güneydoğu Asya alfabelerinde sözcüğün parçası olan bazı işaretler harf sayılmaz.\
/// The letters and digits of every alphabet. Letters such as `ö` can also arrive as a letter and a
/// separate mark. In the alphabets of India and Southeast Asia some marks that are part of a word
/// do not count as letters.
fn is_letter(letter: char) -> bool {
    letter.is_alphanumeric()
        || matches!(letter, '\u{300}'..='\u{36f}')
        // Ünlüyü düşüren ve harfin sesini değiştiren işaretler: Devanagari, Bengal, Gurmuki,
        // Gucerat, Oriya, Tamil, Telugu, Kannada, Malayalam, Sinhala.
        // Marks that drop the vowel or change the sound of a letter: Devanagari, Bengali, Gurmukhi,
        // Gujarati, Oriya, Tamil, Telugu, Kannada, Malayalam, Sinhala.
        || matches!(
            letter,
            '\u{93c}' | '\u{94d}' | '\u{9bc}' | '\u{9cd}' | '\u{a3c}' | '\u{a4d}' | '\u{abc}'
                | '\u{acd}' | '\u{b3c}' | '\u{b4d}' | '\u{bcd}' | '\u{c3c}' | '\u{c4d}'
                | '\u{cbc}' | '\u{ccd}' | '\u{d4d}' | '\u{dca}'
        )
        // Ton ve kısaltma işaretleri: Tay, Lao, Birman, Kmer.
        // Tone and abbreviation marks: Thai, Lao, Burmese, Khmer.
        || matches!(
            letter,
            '\u{e47}'..='\u{e4e}' | '\u{ec8}'..='\u{ecd}' | '\u{1037}' | '\u{1039}'
                | '\u{103a}' | '\u{17c9}'..='\u{17d3}'
        )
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

    /// Geçerli adres geri çevrilmemeli, ulaşılamayan adres kaydedilmemeli. Farklı alfabelerdeki
    /// alan adları kabul edilir; eksik, çift noktalı ve sayısal adresler reddedilir.
    /// A valid address must not be refused and an unreachable one must not be saved. Hosts in
    /// different scripts are accepted; incomplete, double-dotted and numeric addresses are refused.
    #[test]
    fn emails_need_a_name_and_a_dotted_host() {
        for text in [
            "ada@example.com",
            "a.b+c@posta.örnek.com.tr",
            "Ada@Example.com",
            "ada@उदाहरण.परीक्षा",
            "ada@हिन्दी.com",
            "ada@தமிழ்.com",
            "ada@ที่นี่.com",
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
            "ada@उदाहरण।परीक्षा",
        ] {
            assert!(!is_read(text), "{text}");
        }
    }

    /// Ortadaki boşluğu atmak iki sözcüğü birleştirir, başka birinin adresini yazardı.
    /// Removing the space in the middle would join two words and write someone else's address.
    #[test]
    fn a_pasted_space_never_joins_two_words() {
        let edit = |before: &str, after: Input| EmailRule.edit(TR, &Input::at_end(before), after);
        for (pasted, kept) in [
            (" ada@example.com\n", "ada@example.com"),
            ("ada\u{200b}@example.com", "ada@example.com"),
            ("ada lovelace@example.com", "ada lovelace@example.com"),
        ] {
            assert_eq!(edit("", Input::at_end(pasted)).text, kept);
        }
        assert!(!is_read("ada lovelace@example.com"));
        // Boşluk tuşu hiçbir yerde yazmaz ve imleci kaydırmaz.
        // The space key types nothing anywhere and does not move the caret.
        for (typed, caret) in [("ada @x.co", 4), ("ada@x.co ", 9)] {
            let seen = edit("ada@x.co", Input::new(typed, caret));
            assert_eq!((seen.text.as_str(), seen.caret), ("ada@x.co", caret - 1));
        }
    }

    /// Posta sunucularının kabul etmeyeceği uzunluktaki adres baştan söylenmeli. Adın ve bütün
    /// adresin sınırdaki ve sınırı bir geçen uzunlukları denenir.
    /// An address too long for mail servers must be reported at once. The name and the whole
    /// address are tried at the limit and one past it.
    #[test]
    fn email_length_is_limited() {
        let label = "b".repeat(63);
        let host = format!("{label}.{label}.{label}");
        assert!(is_read(&format!("{}@example.com", "a".repeat(64))));
        assert!(!is_read(&format!("{}@example.com", "a".repeat(65))));
        assert!(is_read(&format!("{}@{host}", "a".repeat(62))));
        assert!(!is_read(&format!("{}@{host}", "a".repeat(63))));
    }

    /// Zorunlu olmayan kutu boşken hata vermemeli; zorunluluğu form denetler. Boş yazı ve tek
    /// boşluk üç kuralla okunur.
    /// A box that is not required must give no error while empty; the form checks what is required.
    /// Empty text and a single space are read with three rules.
    #[test]
    fn empty_boxes_have_no_error() {
        for text in ["", " "] {
            assert_eq!(EmailRule.read(TR, text), Ok(None));
            assert_eq!(PhoneRule.read(TR, text), Ok(None));
            assert_eq!(IdentityNumberRule.read(TR, text), Ok(None));
        }
    }
}
