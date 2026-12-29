//! Düzeltilen yazıda imlecin yeri.
//! The place of the caret in the corrected text.

/// Yazıya yalnız bir karakter mi eklendi?
/// Was only one character added to the text?
pub(crate) fn one_letter_more(before: &str, after: &str) -> bool {
    let same = before.chars().zip(after.chars());
    let start = same.take_while(|(old, new)| old == new).count();
    let mut rest = after.chars().skip(start);
    rest.next().is_some() && rest.eq(before.chars().skip(start))
}

/// Düzeltilen yazıda imlecin yeri: sağında kalan `own` karakterlerinin sayısı değişmez.
/// The place of the caret in the corrected text: the number of `own` characters to its right does
/// not change.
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
