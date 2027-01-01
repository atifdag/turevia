/// Menüde basılan tuş.\
/// The key pressed in a menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuKey {
    /// Önceki satır; ilkinden sonuncuya geçer.\
    /// The previous row; it goes from the first to the last.
    Up,
    /// Sonraki satır; sonuncudan ilkine geçer.\
    /// The next row; it goes from the last to the first.
    Down,
    /// İlk satır.\
    /// The first row.
    First,
    /// Son satır.\
    /// The last row.
    Last,
    /// Harf: onunla başlayan sonraki satıra geçer.\
    /// A letter: goes to the next row that starts with it.
    Letter(char),
}

/// Menünün satırları arasında gezinme; basılamayan satır atlanır.\
/// Walking between the rows of a menu; a row that cannot be pressed is skipped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Menu {
    at: usize,
}

impl Menu {
    /// Basılabilen ilk satırdan başlar. `rows` satırın yazısını ve basılabildiğini verir.\
    /// Starts from the first row that can be pressed. `rows` gives the text of a row and whether
    /// it can be pressed.
    #[must_use]
    pub fn new(rows: &[(&str, bool)]) -> Self {
        let mut menu = Self::default();
        menu.press(MenuKey::First, rows);
        menu
    }

    /// Üzerinde durulan satır.\
    /// The current row.
    #[must_use]
    pub const fn at(self) -> usize {
        self.at
    }

    /// Fareyle üzerine gelinen satıra geçer.\
    /// Goes to the row the pointer is over.
    pub const fn point(&mut self, at: usize) {
        self.at = at;
    }

    /// Tuşu uygular.\
    /// Applies a key.
    pub fn press(&mut self, key: MenuKey, rows: &[(&str, bool)]) {
        let count = rows.len();
        let starts = |text: &str, letter: char| {
            let first = text.trim_start().chars().next();
            first.is_some_and(|first| first.to_lowercase().eq(letter.to_lowercase()))
        };
        let mut places: Vec<usize> = match key {
            MenuKey::First => (0..count).collect(),
            MenuKey::Last => (0..count).rev().collect(),
            MenuKey::Down | MenuKey::Letter(_) => {
                (1..=count).map(|step| (self.at + step) % count).collect()
            }
            MenuKey::Up => (1..=count)
                .map(|step| (self.at + count - step) % count)
                .collect(),
        };
        places.retain(|at| rows[*at].1);
        if let MenuKey::Letter(letter) = key {
            places.retain(|at| starts(rows[*at].0, letter));
        }
        if let Some(at) = places.first() {
            self.at = *at;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Klavyeyle menüde gezen, basılamayan satırda takılmamalı. İlk satırı kapalı menüde oklara,
    /// harflere ve sona gitme tuşuna basılır; boş menü de çökmemelidir.
    /// A keyboard user must not get stuck on a row that cannot be pressed. In a menu whose first
    /// row is off, arrows, letters and the end key are pressed; an empty menu must not crash
    /// either.
    #[test]
    fn disabled_rows_are_skipped() {
        let rows = [
            ("Kes", false),
            ("Kopyala", true),
            ("Yapıştır", true),
            ("Kaldır", true),
        ];
        let mut menu = Menu::new(&rows);
        let mut press = |key| {
            menu.press(key, &rows);
            menu.at()
        };
        assert_eq!(press(MenuKey::Up), 3);
        assert_eq!(press(MenuKey::Down), 1);
        assert_eq!(press(MenuKey::Letter('k')), 3);
        assert_eq!(press(MenuKey::Letter('K')), 1);
        assert_eq!(press(MenuKey::Letter('z')), 1);
        assert_eq!(press(MenuKey::Last), 3);
        Menu::new(&[]).press(MenuKey::Down, &[]);
    }
}
