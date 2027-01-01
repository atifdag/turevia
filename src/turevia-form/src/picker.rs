//! Açılan seçim listesi: arama, gezinme ve seçme.\
//! The list that opens for choosing: searching, moving and choosing.

use turevia_locale::search;

use crate::Key;

/// Sayfa tuşunun atladığı satır sayısı.\
/// How many rows a page key jumps.
const PAGE: usize = 8;

/// Listenin açık olup olmadığı, aranan yazı ve klavyenin durduğu satır.\
/// Whether the list is open, the text searched for and the row the keyboard is on.
///
/// ```
/// use turevia_form::{Key, Pick, Picker};
///
/// let cities = ["Ankara", "Iğdır", "İzmir"];
/// let mut picker = Picker::default();
/// picker.search("iğ");
/// assert_eq!(picker.shown(&cities), [1]);
/// assert_eq!(picker.press(&cities, Key::Enter, None), Pick::Chosen(1));
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Picker {
    open: bool,
    query: String,
    row: usize,
}

/// Bir tuşun sonucu.\
/// The result of a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pick {
    /// Tuşun listede işi yok; uygulamaya kalır.\
    /// The key has no use in the list; it is left to the app.
    Ignored,
    /// Liste açıldı, kapandı veya satır değişti.\
    /// The list opened or closed, or the row changed.
    Moved,
    /// Verilen sıradaki seçenek seçildi.\
    /// The option at the given place was chosen.
    Chosen(usize),
}

impl Picker {
    /// Liste açık mı?\
    /// Is the list open?
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Aranan yazı.\
    /// The text searched for.
    #[must_use]
    pub fn query(&self) -> &str {
        &self.query
    }

    /// Listeyi, seçili olan seçeneğin üstünde açar.\
    /// Opens the list on the chosen option.
    pub fn open(&mut self, chosen: Option<usize>) {
        *self = Self {
            open: true,
            query: String::new(),
            row: chosen.unwrap_or(0),
        };
    }

    /// Listeyi kapatır, aramayı siler.\
    /// Closes the list and clears the search.
    pub fn close(&mut self) {
        *self = Self::default();
    }

    /// Aranan yazıyı değiştirir; ilk sonuca gider, kapalıysa listeyi açar.\
    /// Changes the text searched for; goes to the first result and opens the list if it is closed.
    pub fn search(&mut self, query: impl Into<String>) {
        *self = Self {
            open: true,
            query: query.into(),
            row: 0,
        };
    }

    /// Görünen seçeneklerin sırası. Arama boşsa hepsi görünür.\
    /// The places of the options shown. All are shown if the search is empty.
    #[must_use]
    pub fn shown<T: AsRef<str>>(&self, labels: &[T]) -> Vec<usize> {
        let all = !self.query.chars().any(|letter| !letter.is_whitespace());
        let labels = labels.iter().enumerate();
        labels
            .filter(|(_, label)| all || search::find(label.as_ref(), &self.query).is_some())
            .map(|(index, _)| index)
            .collect()
    }

    /// Klavyenin üstünde durduğu seçenek.\
    /// The option the keyboard is on.
    #[must_use]
    pub fn current<T: AsRef<str>>(&self, labels: &[T]) -> Option<usize> {
        let shown = self.shown(labels);
        shown.get(self.row).or(shown.last()).copied()
    }

    /// Fare bir seçeneğin üstüne geldi.\
    /// The mouse came over an option.
    pub fn hover<T: AsRef<str>>(&mut self, labels: &[T], option: usize) {
        if let Some(row) = self.shown(labels).iter().position(|one| *one == option) {
            self.row = row;
        }
    }

    /// Yazılan harfle başlayan sıradaki seçenek. Arama kutusu olmayan listede kullanılır.\
    /// The next option that starts with the typed letter. It is used in a list without a search
    /// box.
    #[must_use]
    pub fn starting_with<T: AsRef<str>>(
        labels: &[T],
        letter: char,
        from: Option<usize>,
    ) -> Option<usize> {
        let after = from.map_or(0, |from| from + 1);
        let order = (after..labels.len()).chain(0..after.min(labels.len()));
        let letter = letter.to_string();
        order.into_iter().find(|index| {
            search::find(labels[*index].as_ref().trim_start(), &letter)
                .is_some_and(|found| found.start == 0)
        })
    }

    /// Tuşa basıldı. Kapalı listeyi aşağı, yukarı ve Enter açar; `chosen` seçili seçenektir.\
    /// A key was pressed. Down, up and Enter open a closed list; `chosen` is the chosen option.
    pub fn press<T: AsRef<str>>(&mut self, labels: &[T], key: Key, chosen: Option<usize>) -> Pick {
        if !self.open {
            if matches!(key, Key::Up | Key::Down | Key::Enter) {
                self.open(chosen);
                return Pick::Moved;
            }
            return Pick::Ignored;
        }
        let shown = self.shown(labels);
        let last = shown.len().saturating_sub(1);
        let row = self.row.min(last);
        self.row = match key {
            Key::Up => row.checked_sub(1).unwrap_or(last),
            Key::Down if row == last => 0,
            Key::Down => row + 1,
            Key::PageUp => row.saturating_sub(PAGE),
            Key::PageDown => (row + PAGE).min(last),
            Key::Home => 0,
            Key::End => last,
            Key::Enter => {
                return shown.get(row).map_or(Pick::Moved, |at| Pick::Chosen(*at));
            }
            Key::Escape => {
                self.close();
                return Pick::Moved;
            }
            Key::Left | Key::Right => return Pick::Ignored,
        };
        Pick::Moved
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CITIES: [&str; 4] = ["Adana", "Iğdır", "İzmir", "Iğneada"];

    /// Neyi: listenin klavyeyle açılması, gezilmesi ve seçilmesi. Niçin: bütün platformlardaki
    /// listeler bu tek davranışı kullanır. Nasıl: tuşlar art arda verilir; sondan başa dönüş de
    /// sınanır.
    /// What: a list opens, moves and chooses by keyboard. Why: the lists of every platform use this
    /// one behavior. How: keys are given one after another, with the turn from the end to the
    /// start.
    #[test]
    fn a_list_opens_moves_and_chooses_by_keyboard() {
        let mut picker = Picker::default();
        assert_eq!(picker.press(&CITIES, Key::Home, None), Pick::Ignored);
        assert_eq!(picker.press(&CITIES, Key::Down, Some(2)), Pick::Moved);
        assert_eq!(picker.current(&CITIES), Some(2));
        picker.press(&CITIES, Key::Down, Some(2));
        picker.press(&CITIES, Key::Down, Some(2));
        assert_eq!(picker.current(&CITIES), Some(0), "sondan başa döner");
        assert_eq!(picker.press(&CITIES, Key::Enter, None), Pick::Chosen(0));
        picker.press(&CITIES, Key::Escape, None);
        assert!(!picker.is_open());
    }

    /// Neyi: aramanın listeyi daraltması ve ilk sonuca gitmesi. Niçin: eski sıra kalırsa Enter
    /// görünmeyen bir şehri seçer. Nasıl: iki sonuçlu, sonuçsuz ve boş aramalar denenir.
    /// What: a search narrows the list and goes to the first result. Why: if the old place stayed,
    /// Enter would choose a city that is not seen. How: searches with two results, with none and
    /// with only a space are tried.
    #[test]
    fn a_search_narrows_the_list_and_goes_to_the_first_result() {
        let mut picker = Picker::default();
        picker.search("iğ");
        assert_eq!(picker.shown(&CITIES), [1, 3]);
        picker.press(&CITIES, Key::End, None);
        assert_eq!(picker.press(&CITIES, Key::Enter, None), Pick::Chosen(3));
        picker.search("x");
        assert_eq!(picker.current(&CITIES), None);
        assert_eq!(picker.press(&CITIES, Key::Enter, None), Pick::Moved);
        picker.search(" ");
        assert_eq!(picker.shown(&CITIES).len(), 4);
    }

    /// Neyi: harfe basınca o harfle başlayanlar arasında dönülmesi. Niçin: hep ilkine gidilirse
    /// ikincisine harfle ulaşılamaz. Nasıl: “I” ve “İ” ile başlayan şehirler küçük “i” ile gezilir,
    /// olmayan harf denenir.
    /// What: a letter goes round the options that start with it. Why: if it always went to the
    /// first one, the second could not be reached by letter. How: the cities that start with either
    /// kind of capital I are walked with a small “i”, and a letter without a city is tried.
    #[test]
    fn a_letter_goes_round_the_options_that_start_with_it() {
        let next = |from| Picker::starting_with(&CITIES, 'i', from);
        assert_eq!(
            [next(None), next(Some(1)), next(Some(3))],
            [Some(1), Some(2), Some(1)]
        );
        assert_eq!(Picker::starting_with(&CITIES, 'z', None), None);
    }
}
