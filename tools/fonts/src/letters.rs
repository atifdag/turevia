//! Yazı tiplerine alınan karakterler ve mutlaka bulunması gerekenler.
//! The characters taken into the fonts and the ones that must be there.

pub const LATIN_RULES: &[&str] = &["ccmp", "kern", "locl", "mark", "mkmk"];
pub const ARABIC_RULES: &[&str] = &[
    "ccmp", "kern", "locl", "mark", "mkmk", "calt", "fina", "init", "isol", "medi", "rlig",
];

pub const DIGITS: [&str; 3] = ["0123456789", "٠١٢٣٤٥٦٧٨٩", "۰۱۲۳۴۵۶۷۸۹"];

const NEEDED: [(&str, &str); 5] = [
    (
        "Türkçe",
        "abcçdefgğhıijklmnoöprsştuüvyzABCÇDEFGĞHIİJKLMNOÖPRSŞTUÜVYZâîûÂÎÛqwxQWX₺",
    ),
    (
        "Avrupa dilleri",
        "àáãäåæèéêëìíïñòóôõøœùúýÿßčćđšžąęłńśźżőűěřťůșțāēīūÀÁÄÅÆÈÉÊÑÒÓÔÕØŒÙÚŠŽ",
    ),
    (
        "İşaretler",
        " !\"#%&'()*+,-./:;=?@[\\]_{|}~<>$€£©®°±×÷·•…–—‘’“”„‹›«»§−²³¹½",
    ),
    (
        "Arapça",
        "ءآأؤإئابةتثجحخدذرزسشصضطظعغفقكلمنهوىيـ،؛؟٪٫٬\u{64b}\u{64c}\u{64d}\u{64e}\u{64f}\u{650}\u{651}\u{652}",
    ),
    ("Farsça", "پچژگکی"),
];

pub fn latin() -> Box<dyn Iterator<Item = u32>> {
    let signs = (0x2010..0x2060).chain(0x20A0..0x20C1).chain(0x2100..0x2300);
    Box::new((0x20..0x370).chain(0x1E00..0x1F00).chain(signs))
}

pub fn arabic() -> Box<dyn Iterator<Item = u32>> {
    Box::new((0x600..0x700).chain(0x750..0x780).chain([0xFDFC]))
}

/// Yazı tipinde bulunmayan gerekli karakterler, grup grup.
/// The needed characters the font does not have, group by group.
pub fn missing(has: impl Fn(char) -> bool) -> Vec<String> {
    let digits = DIGITS.map(|digits| ("Rakamlar", digits));
    let groups = NEEDED.into_iter().chain(digits);
    groups
        .filter_map(|(group, letters)| {
            let missing: Vec<String> = letters
                .chars()
                .filter(|&letter| !has(letter))
                .map(|letter| format!("{letter} (U+{:04X})", u32::from(letter)))
                .collect();
            (!missing.is_empty()).then(|| format!("{group}: {} yok", missing.join(" ")))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neyi: yazı tipinde bulunmayan harfin adıyla söylenmesi. Niçin: eksik harf ekranda başka yazı
    /// tipiyle çıkar ve gözden kaçar. Nasıl: bir Türkçe harfi, sonra bir rakamı olmayan yazı tipi
    /// denenir.
    /// What: a letter missing from the font is named. Why: a missing letter is drawn with another
    /// font on the screen and goes unnoticed. How: a font without one Turkish letter and then one
    /// without a digit are tried.
    #[test]
    fn a_missing_letter_is_named_with_its_group() {
        assert!(missing(|_| true).is_empty());
        assert_eq!(missing(|letter| letter != 'ğ'), ["Türkçe: ğ (U+011F) yok"]);
        assert_eq!(
            missing(|letter| letter != '۴'),
            ["Rakamlar: ۴ (U+06F4) yok"]
        );
    }
}
