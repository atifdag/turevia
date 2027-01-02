//! Rakamdan veya harf ile rakamdan oluşan numaraların ortak yanı.\
//! What numbers made of digits, or of letters and digits, have in common.

use turevia_locale::letters::{is_blank, is_digit, plain_digit, plain_digits};

use crate::{Code, Error, Input};

/// Rakam dışındakileri atar ve rakamları `shown` ile yazar. Dolu kutuya bir rakam daha yazılınca
/// kutu değişmez.\
/// Removes everything except digits and writes them with `shown`. When one more digit is typed into
/// a full box, the box does not change.
pub(crate) fn edit_digits(
    before: &Input,
    after: &Input,
    most: impl Fn(&str) -> usize,
    shown: impl Fn(&str) -> String,
) -> Input {
    let mut digits = plain_digits(&after.text);
    digits.retain(|letter| letter.is_ascii_digit());
    if digits.len() > most(&digits)
        && let Some(unchanged) = after.unchanged(before)
    {
        return unchanged;
    }
    after.corrected(before, shown(&digits), is_digit)
}

/// Boşlukları atar; kalan `is_right` ile doğruysa onu, değilse hatayı verir.\
/// Removes blanks; gives what is left if `is_right` finds it right, otherwise the error.
pub(crate) fn read_digits(
    text: &str,
    code: Code,
    is_right: impl Fn(&str) -> bool,
) -> Result<Option<String>, Error> {
    let mut digits = plain_digits(text);
    digits.retain(|letter| !is_blank(letter));
    if digits.is_empty() {
        Ok(None)
    } else if digits.bytes().all(|one| one.is_ascii_digit()) && is_right(&digits) {
        Ok(Some(digits))
    } else {
        Err(Error::new(code))
    }
}

/// Rakamların sayı değerleri.\
/// The digits as numbers.
pub(crate) fn values(digits: &str) -> Vec<u32> {
    digits
        .chars()
        .filter_map(|letter| letter.to_digit(10))
        .collect()
}

/// Boşlukları atar, harfleri büyütür ve rakamları tek biçime getirir.\
/// Removes blanks, makes letters capital and brings digits to a single form.
pub(crate) fn clean(text: &str) -> String {
    let kept = text.chars().filter(|letter| !is_blank(*letter));
    kept.map(plain).collect()
}

/// Türkçe klavyede küçük `i` büyüyünce `İ` olur; numaralarda ikisi de `I` sayılır.\
/// On a Turkish keyboard the capital of a small `i` keeps its dot, and there is an `i` without a
/// dot; in these numbers both count as `I`.
pub(crate) fn plain(letter: char) -> char {
    match letter {
        'ı' | 'İ' => 'I',
        _ if is_digit(letter) => plain_digit(letter),
        _ => letter.to_ascii_uppercase(),
    }
}

/// Yazıyı verilen boydaki kümelere ayırır; kalan karakterler son boyla bölünür.\
/// Splits the text into groups of the given sizes; the rest is split by the last size.
pub(crate) fn grouped(text: &str, sizes: &[usize]) -> String {
    let mut result = String::with_capacity(text.len() * 5 / 4);
    let (mut group, mut filled) = (0, 0);
    for letter in text.chars() {
        if filled == sizes[group] {
            result.push(' ');
            filled = 0;
            group = (group + 1).min(sizes.len() - 1);
        }
        result.push(letter);
        filled += 1;
    }
    result
}
