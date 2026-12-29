//! Bütün dillerin ortak harf işleri: rakam çevirme ve görünmeyen karakterler.

/// Arap (`٠`–`٩`) ve Fars (`۰`–`۹`) rakamını `0`–`9` yapar, öteki harfe dokunmaz.
#[must_use]
pub fn plain_digit(letter: char) -> char {
    let zero = match letter {
        '\u{660}'..='\u{669}' => 0x660,
        '\u{6f0}'..='\u{6f9}' => 0x6f0,
        _ => return letter,
    };
    char::from_digit(u32::from(letter) - zero, 10).unwrap_or(letter)
}

/// Yazıdaki bütün rakamları `0`–`9` yapar.
#[must_use]
pub fn plain_digits(text: &str) -> String {
    text.chars().map(plain_digit).collect()
}

/// Ekranda iz bırakmayan karakter: denetim karakterleri, yön işaretleri, sıfır genişlikliler ve
/// alfabelerin boş dolgu harfleri.
/// Satır sonu ve sekme boşluk sayılır, buraya girmez.
#[must_use]
pub fn is_invisible(letter: char) -> bool {
    (letter.is_control() && !letter.is_whitespace())
        || matches!(
            letter,
            '\u{ad}'
                | '\u{61c}'
                | '\u{115f}'
                | '\u{1160}'
                | '\u{180e}'
                | '\u{200b}'..='\u{200f}'
                | '\u{202a}'..='\u{202e}'
                | '\u{2060}'..='\u{2064}'
                | '\u{2066}'..='\u{206f}'
                | '\u{2800}'
                | '\u{3164}'
                | '\u{feff}'
                | '\u{ffa0}'
        )
}

/// Boşluk veya görünmeyen karakter.
#[must_use]
pub fn is_blank(letter: char) -> bool {
    letter.is_whitespace() || is_invisible(letter)
}

/// Baştaki ve sondaki boşlukları ve görünmeyen karakterleri atar; ortadakiler kalır.
#[must_use]
pub fn trim(text: &str) -> &str {
    text.trim_matches(is_blank)
}

/// Rakam, hangi alfabeyle yazılırsa yazılsın.
#[must_use]
pub fn is_digit(letter: char) -> bool {
    plain_digit(letter).is_ascii_digit()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arabic_and_persian_digits_become_plain() {
        assert_eq!(plain_digits("١٢٣ ۴۵۶ a"), "123 456 a");
    }
}
