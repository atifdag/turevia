use turevia_locale::search::find;

use crate::{MenuKey, Shortcut};

/// Komut paletinde bulunan iş.\
/// An action found in the command palette.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Command {
    /// Değişmeyen tek adı.\
    /// Its unique name, which never changes.
    pub id: String,
    /// Görünen adı.\
    /// Its name on the screen.
    pub label: String,
    /// Adının yanında duran bölümü, örneğin “Satış”.\
    /// Its section next to its name, for example “Sales”.
    pub group: String,
    /// Kısayolu.\
    /// Its shortcut.
    pub shortcut: Option<Shortcut>,
}

impl Command {
    /// Bölümü ve kısayolu olmayan iş.\
    /// An action with no section and no shortcut.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            group: String::new(),
            shortcut: None,
        }
    }

    /// Bölümü.\
    /// Its section.
    #[must_use]
    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = group.into();
        self
    }

    /// Kısayolu.\
    /// Its shortcut.
    #[must_use]
    pub const fn shortcut(mut self, shortcut: Shortcut) -> Self {
        self.shortcut = Some(shortcut);
        self
    }
}

/// Son kullanılanlardan hatırlanan iş sayısı.\
/// The number of recent actions that are remembered.
const MOST_RECENT: usize = 5;

/// Komut paletinin araması, üzerinde durulan işi ve son kullanılanlar.\
/// The search, the current action and the recent ones of the command palette.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Palette {
    query: String,
    at: usize,
    recent: Vec<String>,
}

impl Palette {
    /// Aranan.\
    /// What is searched for.
    #[must_use]
    pub fn query(&self) -> &str {
        &self.query
    }

    /// Arar; üzerinde durulan, ilk iş olur.\
    /// Searches; the first action becomes the current one.
    pub fn search(&mut self, query: impl Into<String>) {
        self.query = query.into();
        self.at = 0;
    }

    /// Bulunan işler. Aranan her kelime adda veya bölümde geçer; adı arananla başlayan önce gelir.
    /// Arama boşken son kullanılanlar üsttedir.\
    /// The found actions. Every searched word is in the name or in the section; a name that starts
    /// with what is searched for comes first. When the search is empty the recent ones are on top.
    #[must_use]
    pub fn found<'a>(&self, commands: &'a [Command]) -> Vec<&'a Command> {
        let query = self.query.trim();
        let holds = |command: &&Command| {
            let mut words = query.split_whitespace();
            words.all(|word| {
                find(&command.label, word)
                    .or_else(|| find(&command.group, word))
                    .is_some()
            })
        };
        let mut found: Vec<_> = commands.iter().filter(holds).collect();
        if query.is_empty() {
            let place = |command: &&Command| {
                let recent = self.recent.iter().position(|id| *id == command.id);
                recent.unwrap_or(usize::MAX)
            };
            found.sort_by_key(place);
        } else {
            let place = |command: &&Command| {
                find(&command.label, query).map_or(usize::MAX, |found| found.start)
            };
            found.sort_by_key(place);
        }
        found
    }

    /// Üzerinde durulan satır.\
    /// The current row.
    #[must_use]
    pub const fn at(&self) -> usize {
        self.at
    }

    /// Fareyle üzerine gelinen satıra geçer.\
    /// Goes to the row the pointer is over.
    pub const fn point(&mut self, at: usize) {
        self.at = at;
    }

    /// Tuşla `count` satır arasında gezer.\
    /// Walks among `count` rows with a key.
    pub const fn press(&mut self, key: MenuKey, count: usize) {
        if count == 0 {
            return;
        }
        self.at = match key {
            MenuKey::Up => (self.at + count - 1) % count,
            MenuKey::Down => (self.at + 1) % count,
            MenuKey::First => 0,
            MenuKey::Last => count - 1,
            MenuKey::Letter(_) => self.at,
        };
    }

    /// İşi son kullanılanlara yazar ve aramayı temizler.\
    /// Writes the action to the recent ones and clears the search.
    pub fn choose(&mut self, id: &str) {
        self.recent.retain(|one| one != id);
        self.recent.insert(0, id.to_owned());
        self.recent.truncate(MOST_RECENT);
        self.search("");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Aranan komut listenin başında olmalı; yoksa Enter yanlış işi yapar. Büyük harfle, bölüm
    /// adıyla ve boş arama yapılır; son kullanılanın başa geçtiğine ve okların döndüğüne bakılır.
    /// The command looked for must be at the top; otherwise Enter does the wrong thing. Searches
    /// are made in capitals, by section and empty; the last used is seen to come first and the
    /// arrows to wrap.
    #[test]
    fn what_starts_with_the_search_comes_first() {
        let commands = [
            Command::new("new", "Yeni sipariş").group("Satış"),
            Command::new("orders", "Siparişler").group("Satış"),
            Command::new("tasks", "Görevler").group("Çalışma"),
        ];
        let mut palette = Palette::default();
        let ids = |palette: &Palette| {
            let found = palette.found(&commands);
            found
                .iter()
                .map(|command| command.id.clone())
                .collect::<Vec<_>>()
        };
        palette.search("SİPARİŞ");
        assert_eq!(ids(&palette), ["orders", "new"]);
        palette.search("satış yeni");
        assert_eq!(ids(&palette), ["new"]);
        palette.choose("tasks");
        assert_eq!(ids(&palette), ["tasks", "new", "orders"]);
        palette.press(MenuKey::Up, 3);
        assert_eq!(palette.at(), 2);
        palette.press(MenuKey::Down, 3);
        assert_eq!(palette.at(), 0);
    }
}
