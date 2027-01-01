/// Resmi olmayan kişinin yerine yazılan harfler: adın ilk ve son sözcüğünün baş harfi.\
/// The letters written in place of a person without a picture: the first letters of the first and
/// the last word of the name.
///
/// ```
/// use turevia_shell::initials;
///
/// assert_eq!(initials("Ada Maria Brook"), "AB");
/// assert_eq!(initials("ada"), "A");
/// ```
#[must_use]
pub fn initials(name: &str) -> String {
    let mut words = name.split_whitespace();
    let first = words.next().and_then(|word| word.chars().next());
    let last = words.next_back().and_then(|word| word.chars().next());
    let letters = first.into_iter().chain(last);
    letters.flat_map(char::to_uppercase).collect()
}
