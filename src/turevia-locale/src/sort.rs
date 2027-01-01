//! Metinlerin dilin alfabesine göre sıralanması.\
//! Sorting texts by the alphabet of the language.

use crate::Locale;

/// Metnin sıradaki yeri. Aynı dilden alınan iki yer karşılaştırılır.\
/// The place of a text in the order. Two places taken from the same language are compared.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct SortKey(Vec<(u8, u32)>, String);

/// Alfabede yeri olmayan harfin sıralamada yerine geçen harf.\
/// The letter that stands in the order for one that has no place in the alphabet.
fn plain(letter: char) -> char {
    match letter {
        'à'..='å' | 'ā' | 'ă' | 'ą' => 'a',
        'ç' | 'ć' | 'č' => 'c',
        'ď' | 'đ' => 'd',
        'è'..='ë' | 'ē' | 'ė' | 'ę' | 'ě' => 'e',
        'ğ' | 'ģ' => 'g',
        'ì'..='ï' | 'ī' | 'į' | 'ı' => 'i',
        'ķ' => 'k',
        'ĺ' | 'ļ' | 'ľ' | 'ł' => 'l',
        'ñ' | 'ń' | 'ņ' | 'ň' => 'n',
        'ò'..='ö' | 'ø' | 'ō' | 'ő' => 'o',
        'ŕ' | 'ř' => 'r',
        'ś' | 'ş' | 'š' | 'ș' | 'ß' => 's',
        'ť' | 'ţ' | 'ț' => 't',
        'ù'..='ü' | 'ū' | 'ů' | 'ű' | 'ų' => 'u',
        'ý' | 'ÿ' => 'y',
        'ź' | 'ż' | 'ž' => 'z',
        'آ' | 'أ' | 'إ' | 'ٱ' | 'ى' => 'ا',
        'ة' => 'ه',
        'ؤ' => 'و',
        'ئ' => 'ي',
        _ => letter,
    }
}

impl Locale {
    /// Metnin bu dilin alfabesindeki yeri.\
    /// The place of the text in the alphabet of this language.
    ///
    /// ```
    /// use turevia_locale::Locale;
    ///
    /// let mut names = ["Çınar", "Deniz", "Cem", "Işık", "İnci"];
    /// names.sort_by_cached_key(|name| Locale::TURKISH.sort_key(name));
    /// assert_eq!(names, ["Cem", "Çınar", "Deniz", "Işık", "İnci"]);
    /// ```
    #[must_use]
    pub fn sort_key(&self, text: &str) -> SortKey {
        let own = |letter: char| self.alphabet.chars().position(|one| one == letter);
        // Alfabede “ı” varsa “I” onun, “İ” ise “i”nin büyüğüdür.
        // If the alphabet has the dotless i, the capital without a dot belongs to it and the one with
        // a dot belongs to the usual i.
        let dotless = own('ı').is_some();
        let weigh = |letter: char| {
            let letter = match letter {
                'I' if dotless => 'ı',
                'İ' => 'i',
                _ => letter.to_lowercase().next().unwrap_or(letter),
            };
            let at = own(letter).or_else(|| own(plain(letter)));
            match at {
                Some(at) => (1, u32::try_from(at).unwrap_or(u32::MAX)),
                None if letter.is_alphabetic() => (2, plain(letter).into()),
                None => (0, letter.into()),
            }
        };
        SortKey(text.trim().chars().map(weigh).collect(), text.to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[track_caller]
    fn check(locale: Locale, sorted: &[&str]) {
        let mut names = sorted.to_vec();
        names.reverse();
        names.sort_by_cached_key(|name| locale.sort_key(name));
        assert_eq!(names, sorted);
    }

    /// Liste harf koduna göre dizilirse Ç ve Ş sona düşer ve ad aranan yerde bulunmaz. Üç dilin
    /// karışık adları sıralanır, beklenen sırayla karşılaştırılır.
    /// If a list is sorted by character code, Ç and Ş fall to the end and a name is not where it is
    /// looked for. Mixed names of three languages are sorted and compared with the expected order.
    #[test]
    fn names_follow_the_alphabet_of_the_language() {
        check(
            Locale::TURKISH,
            &[
                "3. kat", "cam", "Çam", "dam", "Ilgaz", "ırmak", "İzmir", "ot", "öz", "şan", "Tuz",
                "علي",
            ],
        );
        check(
            Locale::ENGLISH,
            &["cable", "Çam", "cat", "Inci", "ink", "zoo"],
        );
        check(Locale::ARABIC, &["أحمد", "بدر", "تامر", "محمد", "Ada"]);
    }
}
