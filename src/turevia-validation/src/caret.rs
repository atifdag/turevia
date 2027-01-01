//! Düzeltilen yazıda imlecin yeri.\
//! The place of the caret in the corrected text.

use turevia_locale::{DateOrder, DateStyle};

/// Yazıya yalnız bir karakter mi eklendi?\
/// Was only one character added to the text?
pub(crate) fn one_letter_more(before: &str, after: &str) -> bool {
    let same = before.chars().zip(after.chars());
    let start = same.take_while(|(old, new)| old == new).count();
    let mut rest = after.chars().skip(start);
    rest.next().is_some() && rest.eq(before.chars().skip(start))
}

/// Yazılan tek karakter; seçili bölümün yerine de geçmiş olabilir. Birden çok karakter geldiyse
/// veya yalnız silindiyse `None`.\
/// The single character that was typed; it may have replaced a selected part. `None` if several
/// characters came or something was only deleted.
pub(crate) fn typed(before: &str, after: &str) -> Option<char> {
    let same = before.chars().zip(after.chars());
    let start = same.take_while(|(old, new)| old == new).count();
    let left = |text: &str| text.chars().count() - start;
    let ends = before.chars().rev().zip(after.chars().rev());
    let end = ends
        .take(left(before).min(left(after)))
        .take_while(|(old, new)| old == new)
        .count();
    let letter = after.chars().nth(start);
    letter.filter(|_| left(after) - end == 1)
}

/// Yazının sonuna rakam yazılınca, dolan parçanın ayırıcısını koyar. `groups` parçaların en çok
/// rakam sayısı ve ardından gelen işarettir. Silerken, ortaya yazarken ve yapıştırırken bir şey
/// yapmaz; kullanıcının ayırıcısını yinelemez.\
/// Adds the separator of a part that fills up when a digit is typed at the end. `groups` are the
/// largest number of digits in each part and the mark that follows. It does nothing on deleting,
/// typing in the middle or pasting, and does not repeat the user's own separator.
pub(crate) fn separate(
    before: &str,
    mut text: String,
    groups: &[(usize, char)],
    is_mark: impl Fn(char) -> bool,
) -> String {
    let Some(typed) = text.strip_prefix(before) else {
        return text;
    };
    let mut typed = typed.chars();
    let (Some(letter), None) = (typed.next(), typed.next()) else {
        return text;
    };
    if is_mark(letter) && before.ends_with(&is_mark) {
        return before.to_owned();
    }
    let parts: Vec<&str> = text.split(&is_mark).collect();
    let (last, group) = (parts[parts.len() - 1].len(), groups.get(parts.len() - 1));
    if let Some((size, mark)) = group
        && letter.is_ascii_digit()
    {
        if last == *size {
            text.push(*mark);
        } else if last == size + 1 {
            text.insert(text.len() - 1, *mark);
        }
    }
    text
}

/// Tarihin parçaları; sonuncunun ardından saat gelirse boşluk konur.\
/// The parts of a date; a space follows the last one if a time comes after it.
pub(crate) fn date_groups(style: DateStyle) -> [(usize, char); 3] {
    let mark = style.separator;
    match style.order {
        DateOrder::YearMonthDay => [(4, mark), (2, mark), (2, ' ')],
        DateOrder::DayMonthYear | DateOrder::MonthDayYear => [(2, mark), (2, mark), (4, ' ')],
    }
}

/// Düzeltilen yazıda imlecin yeri: sağında kalan `own` karakterlerinin sayısı değişmez.\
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
