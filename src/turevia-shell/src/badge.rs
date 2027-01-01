use turevia_locale::Locale;

/// Öğenin köşesindeki sayının yazılışı; 99'dan büyükse “99+”.\
/// How the number at the corner of an item is written; “99+” if it is greater than 99.
///
/// ```
/// use turevia_locale::Locale;
/// use turevia_shell::badge_text;
///
/// assert_eq!(badge_text(99, &Locale::ENGLISH), "99");
/// assert_eq!(badge_text(100, &Locale::ENGLISH), "99+");
/// ```
#[must_use]
pub fn badge_text(count: u32, locale: &Locale) -> String {
    match count {
        0..=99 => locale.numbers.format(count.into(), 0),
        _ => "99+".to_owned(),
    }
}
