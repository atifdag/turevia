//! Her dilde çalışan arama.\
//! Search that works in every language.

use std::ops::Range;

/// Aramada aynı sayılan harfleri birleştirir. “I” Türkçede “ı”, İngilizcede “i” harfinin
/// büyüğüdür; bir listede iki dilden ad bulunabildiği için dördü de aynı sayılır.\
/// Merges the letters that count as the same in a search. “I” is the capital of “ı” in Turkish and
/// of “i” in English; since one list can hold names from both languages, all four count as the
/// same.
fn fold(letter: char) -> char {
    match letter {
        'I' | 'ı' | 'İ' => 'i',
        _ => letter.to_lowercase().next().unwrap_or(letter),
    }
}

/// Arananın yazıda ilk geçtiği yer, bayt olarak. Boş arama hiçbir şey bulmaz.\
/// The first place where the query occurs in the text, in bytes. An empty search finds nothing.
#[must_use]
pub fn find(text: &str, query: &str) -> Option<Range<usize>> {
    let query: Vec<char> = query.trim().chars().map(fold).collect();
    if query.is_empty() {
        return None;
    }
    let letters: Vec<(usize, char)> = text.char_indices().collect();
    let first = letters.windows(query.len()).position(|part| {
        part.iter()
            .map(|(_, letter)| fold(*letter))
            .eq(query.iter().copied())
    })?;
    let end = letters
        .get(first + query.len())
        .map_or(text.len(), |(at, _)| *at);
    Some(letters[first].0..end)
}

/// Metnin aramada karşılaştırılan yazımı: büyük küçük harf ve dört “i” ayrılmaz. Veritabanında aranan
/// sütunun yanında tutulur; aranan da aynı yazıma çevrilir.\
/// The form of a text that is compared in a search: capitals and the four “i” letters are not told
/// apart. In a database it is kept next to the searched column; what is searched is turned into the
/// same form.
///
/// ```
/// use turevia_locale::search;
///
/// assert!(search::folded("Işık Yılmaz").contains(&search::folded("YILMAZ")));
/// ```
#[must_use]
pub fn folded(text: &str) -> String {
    text.chars().map(fold).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Aramada I, ı, İ ve i ayrılırsa kullanıcı ekranda gördüğü adı bulamaz. Türkçe ve İngilizce
    /// sözcükler başka i harfiyle aranır, bulunan parçaya bakılır.
    /// If a search tells I, ı, İ and i apart, the user cannot find a name seen on screen. Turkish
    /// and English words are searched with another i, and the part found is checked.
    #[test]
    fn the_four_i_letters_are_the_same() {
        for (text, query, found) in [
            ("Işık Yılmaz", "ışık", "Işık"),
            ("Işık Yılmaz", "yilmaz", "Yılmaz"),
            ("İzmir", "izm", "İzm"),
            ("INFO", "info", "INFO"),
            ("محمد علي", "علي", "علي"),
        ] {
            assert_eq!(find(text, query).map(|at| &text[at]), Some(found));
        }
    }

    /// Boş arama her şeyi bulmuş gibi vurgulamamalı. Boş yazı, boşluk ve metinde olmayan sözcük
    /// aranır.
    /// An empty search must not highlight as if everything was found. Empty text, spaces and a word
    /// not in the text are searched.
    #[test]
    fn nothing_is_found_for_an_empty_or_missing_query() {
        for query in ["", "  ", "adana"] {
            assert_eq!(find("Ada", query), None);
        }
    }
}
