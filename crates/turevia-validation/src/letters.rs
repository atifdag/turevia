//! Kuralların ortak harf işleri: rakam çevirme ve görünmeyen karakterler.

/// Arap (`٠`–`٩`) ve Fars (`۰`–`۹`) rakamını `0`–`9` yapar, öteki harfe dokunmaz.
pub(crate) fn plain_digit(letter: char) -> char {
    let zero = match letter {
        '\u{660}'..='\u{669}' => 0x660,
        '\u{6f0}'..='\u{6f9}' => 0x6f0,
        _ => return letter,
    };
    char::from_digit(u32::from(letter) - zero, 10).unwrap_or(letter)
}

/// Yazıdaki bütün rakamları `0`–`9` yapar.
pub(crate) fn plain_digits(text: &str) -> String {
    text.chars().map(plain_digit).collect()
}

/// Ekranda iz bırakmayan karakter: denetim karakterleri, yön işaretleri ve sıfır genişlikliler.
/// Satır sonu ve sekme boşluk sayılır, buraya girmez.
pub(crate) fn is_invisible(letter: char) -> bool {
    (letter.is_control() && !letter.is_whitespace())
        || matches!(
            letter,
            '\u{ad}'
                | '\u{61c}'
                | '\u{180e}'
                | '\u{200b}'..='\u{200f}'
                | '\u{202a}'..='\u{202e}'
                | '\u{2060}'..='\u{2064}'
                | '\u{2066}'..='\u{206f}'
                | '\u{3164}'
                | '\u{feff}'
        )
}

/// Boşluk veya görünmeyen karakter.
pub(crate) fn is_blank(letter: char) -> bool {
    letter.is_whitespace() || is_invisible(letter)
}

/// Baştaki ve sondaki boşlukları ve görünmeyen karakterleri atar; ortadakiler kalır.
pub(crate) fn trim(text: &str) -> &str {
    text.trim_matches(is_blank)
}

/// Yazıdaki rakamların sayısı.
pub(crate) fn count_digits(text: &str) -> usize {
    text.chars()
        .filter(|letter| plain_digit(*letter).is_ascii_digit())
        .count()
}

/// Dolan kutuya bir rakam daha yazıldı mı? Yapıştırmada birden çok rakam birden gelir.
pub(crate) fn one_digit_more(before: &str, after: &str) -> bool {
    count_digits(after) == count_digits(before) + 1
}

/// Düzeltilen yazıda imlecin yeri: sağında kalan `own` karakterlerinin sayısı değişmez.
pub(crate) fn caret_by(typed: &str, at: usize, text: &str, own: impl Fn(char) -> bool) -> usize {
    if typed == text {
        return at;
    }
    let letters: Vec<char> = text.chars().collect();
    if at >= typed.chars().count() {
        return letters.len();
    }
    let mut right = typed.chars().skip(at).filter(|letter| own(*letter)).count();
    let mut place = letters.len();
    while place > 0 {
        if own(letters[place - 1]) {
            if right == 0 {
                break;
            }
            right -= 1;
        }
        place -= 1;
    }
    place
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arabic_and_persian_digits_become_plain() {
        assert_eq!(plain_digits("١٢٣ ۴۵۶ a"), "123 456 a");
    }
}
