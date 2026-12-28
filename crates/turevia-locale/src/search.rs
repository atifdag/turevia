//! Her dilde çalışan arama.

use std::ops::Range;

/// Aramada aynı sayılan harfleri birleştirir. “I” Türkçede “ı”, İngilizcede “i” harfinin
/// büyüğüdür; bir listede iki dilden ad bulunabildiği için dördü de aynı sayılır.
fn fold(letter: char) -> char {
    match letter {
        'I' | 'ı' | 'İ' => 'i',
        _ => letter.to_lowercase().next().unwrap_or(letter),
    }
}

/// Arananın yazıda ilk geçtiği yer, bayt olarak. Boş arama hiçbir şey bulmaz.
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

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn nothing_is_found_for_an_empty_or_missing_query() {
        for query in ["", "  ", "adana"] {
            assert_eq!(find("Ada", query), None);
        }
    }
}
