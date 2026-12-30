use std::collections::BTreeSet;

use turevia_locale::search::find;

use crate::Command;

/// Gezinme menüsünün bir satırı: gidilecek yer veya yerleri toplayan bölüm.
/// A row of the navigation menu: a place to go to or a section that gathers places.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NavItem {
    /// Değişmeyen tek adı; web'de gidilecek adres.
    /// Its unique name, which never changes; the address to go to on the web.
    pub id: String,
    /// Görünen adı.
    /// Its name on the screen.
    pub label: String,
    /// Bölümün yerleri; boşsa satırın kendisi bir yerdir.
    /// The places of the section; if it is empty the row itself is a place.
    pub items: Vec<Self>,
}

impl NavItem {
    /// Gidilecek yer.
    /// A place to go to.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self::section(id, label, [])
    }

    /// Yerleri toplayan, açılıp kapanan bölüm.
    /// A section that gathers places and opens and closes.
    pub fn section(
        id: impl Into<String>,
        label: impl Into<String>,
        items: impl IntoIterator<Item = Self>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            items: items.into_iter().collect(),
        }
    }

    /// Bölüm mü?
    /// Is it a section?
    #[must_use]
    pub const fn is_section(&self) -> bool {
        !self.items.is_empty()
    }

    /// Verilen yer kendisi mi, içinde mi?
    /// Is the given place itself or inside it?
    #[must_use]
    pub fn holds(&self, id: &str) -> bool {
        self.id == id || self.items.iter().any(|item| item.holds(id))
    }
}

/// Menüdeki yerler, bölümlerinin adıyla; komut araması bunları kendiliğinden bulur.
/// The places in the menu with the names of their sections; the command search finds them by itself.
///
/// ```
/// use turevia_shell::{NavItem, places};
///
/// let items = [NavItem::section("sales", "Satış", [NavItem::new("/orders", "Siparişler")])];
/// assert_eq!(places(&items)[0].group, "Satış");
/// ```
#[must_use]
pub fn places(items: &[NavItem]) -> Vec<Command> {
    fn collect(items: &[NavItem], group: &str, all: &mut Vec<Command>) {
        for item in items {
            if item.is_section() {
                collect(&item.items, &item.label, all);
            } else {
                all.push(Command::new(&item.id, &item.label).group(group));
            }
        }
    }
    let mut all = Vec::new();
    collect(items, "", &mut all);
    all
}

/// Menünün görünen satırı.
/// A visible row of the menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NavRow<'a> {
    /// Satırın kendisi.
    /// The row itself.
    pub item: &'a NavItem,
    /// Derinliği, 0'dan başlar.
    /// Its depth, starting from 0.
    pub level: usize,
    /// Bölümse açık mı?
    /// If it is a section, is it open?
    pub open: bool,
}

/// Gezinme menüsünün açık bölümleri ve araması.
/// The open sections and the search of the navigation menu.
///
/// ```
/// use turevia_shell::{NavItem, Navigation};
///
/// let items = [
///     NavItem::new("/", "Pano"),
///     NavItem::section("sales", "Satış", [NavItem::new("/orders", "Siparişler")]),
/// ];
/// let mut navigation = Navigation::default();
/// assert_eq!(navigation.rows(&items).len(), 2);
/// navigation.search("sipariş");
/// assert_eq!(navigation.rows(&items)[1].item.id, "/orders");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Navigation {
    open: BTreeSet<String>,
    query: String,
}

impl Navigation {
    /// Bulunulan yerin bölümleri açık menü.
    /// A menu whose sections of the current place are open.
    #[must_use]
    pub fn at(items: &[NavItem], current: &str) -> Self {
        let mut navigation = Self::default();
        navigation.show(items, current);
        navigation
    }

    /// Verilen yerin bölümlerini açar, öteki bölümleri kapatır.
    /// Opens the sections of the given place and closes the other sections.
    pub fn show(&mut self, items: &[NavItem], current: &str) {
        self.open.clear();
        self.open_to(items, current);
    }

    fn open_to(&mut self, items: &[NavItem], current: &str) {
        for item in items
            .iter()
            .filter(|item| item.is_section() && item.holds(current))
        {
            self.open.insert(item.id.clone());
            self.open_to(&item.items, current);
        }
    }

    /// Bölümü açar veya kapatır.
    /// Opens or closes a section.
    pub fn toggle(&mut self, id: &str) {
        if !self.open.remove(id) {
            self.open.insert(id.to_owned());
        }
    }

    /// Menüde aranan.
    /// What is searched for in the menu.
    #[must_use]
    pub fn query(&self) -> &str {
        &self.query
    }

    /// Menüde arar. Arama sürerken bulunan yerlerin bölümleri açık görünür.
    /// Searches the menu. While searching, the sections of the found places are seen open.
    pub fn search(&mut self, query: impl Into<String>) {
        self.query = query.into();
    }

    /// Görünen satırlar, yukarıdan aşağıya.
    /// The visible rows, from top to bottom.
    #[must_use]
    pub fn rows<'a>(&self, items: &'a [NavItem]) -> Vec<NavRow<'a>> {
        let mut rows = Vec::new();
        self.collect(items, 0, self.query.trim(), &mut rows);
        rows
    }

    fn collect<'a>(
        &self,
        items: &'a [NavItem],
        level: usize,
        query: &str,
        rows: &mut Vec<NavRow<'a>>,
    ) {
        for item in items {
            let own = query.is_empty() || find(&item.label, query).is_some();
            let at = rows.len();
            let open = item.is_section() && (!query.is_empty() || self.open.contains(&item.id));
            rows.push(NavRow { item, level, open });
            if open {
                // Adı uyan bölümün bütün yerleri görünür.
                // All places of a section whose name matches are seen.
                let query = if own { "" } else { query };
                self.collect(&item.items, level + 1, query, rows);
            }
            if !own && rows.len() == at + 1 {
                rows.pop();
            }
        }
    }
}

/// Geniş ekranda gezinme menüsünün hâli.
/// The state of the navigation menu on a wide screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NavWidth {
    /// Simgeler ve yazılar.
    /// Icons and texts.
    #[default]
    Wide,
    /// Yalnız simgeler.
    /// Only icons.
    Slim,
    /// Görünmez.
    /// Not seen.
    Hidden,
}

impl NavWidth {
    /// Menü düğmesine basınca geçilen hâl.
    /// The state after pressing the menu button.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Wide => Self::Slim,
            Self::Slim => Self::Hidden,
            Self::Hidden => Self::Wide,
        }
    }

    /// Saklanan kısa adı.
    /// Its short name that is kept.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Wide => "wide",
            Self::Slim => "slim",
            Self::Hidden => "hidden",
        }
    }

    /// Kısa adından bulur.
    /// Finds it from its short name.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        [Self::Wide, Self::Slim, Self::Hidden]
            .into_iter()
            .find(|one| one.id() == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn items() -> Vec<NavItem> {
        let deep = NavItem::section("old", "Arşiv", [NavItem::new("/2025", "2025 Işıkları")]);
        vec![
            NavItem::new("/", "Pano"),
            NavItem::section(
                "sales",
                "Satış",
                [NavItem::new("/orders", "Siparişler"), deep],
            ),
            NavItem::section("work", "Çalışma", [NavItem::new("/tasks", "Görevler")]),
        ]
    }

    fn seen(navigation: &Navigation, items: &[NavItem]) -> Vec<String> {
        let rows = navigation.rows(items);
        rows.iter().map(|row| row.item.id.clone()).collect()
    }

    /// Kullanıcı menüde nerede olduğunu görebilmeli. İki bölüm içindeki bir yer açılır,
    /// bölümlerinin açık geldiğine ve elle kapatılıp açılabildiğine bakılır.
    /// The user must be able to see where they are in the menu. A place inside two sections is
    /// opened; its sections are seen to be open and to close and open by hand.
    #[test]
    fn the_sections_of_the_current_place_are_open() {
        let items = items();
        let mut navigation = Navigation::at(&items, "/2025");
        assert_eq!(
            seen(&navigation, &items),
            ["/", "sales", "/orders", "old", "/2025", "work"]
        );
        navigation.toggle("sales");
        assert_eq!(seen(&navigation, &items), ["/", "sales", "work"]);
        navigation.toggle("work");
        assert_eq!(navigation.rows(&items)[3].level, 1);
    }

    /// Gezdikçe açık kalan bölümler birikirse menü uzar ve aranan yer ekrandan çıkar. Bir bölüm elle
    /// açılır, sonra sırayla başka bölümdeki bir yere ve bölümü olmayan bir yere geçilir.
    /// If the sections left open pile up while moving around, the menu grows and the wanted place
    /// leaves the screen. A section is opened by hand, then a place in another section and a place
    /// without a section are gone to in turn.
    #[test]
    fn going_to_a_place_closes_the_other_sections() {
        let items = items();
        let mut navigation = Navigation::at(&items, "/tasks");
        navigation.toggle("sales");
        assert_eq!(
            seen(&navigation, &items),
            ["/", "sales", "/orders", "old", "work", "/tasks"]
        );
        navigation.show(&items, "/2025");
        assert_eq!(
            seen(&navigation, &items),
            ["/", "sales", "/orders", "old", "/2025", "work"]
        );
        navigation.show(&items, "/");
        assert_eq!(seen(&navigation, &items), ["/", "sales", "work"]);
    }

    /// Bulunan yer bölümü olmadan görünürse nerede olduğu anlaşılmaz. Yer adı, bölüm adı,
    /// bulunmayan sözcük ve boşluk aranır.
    /// If a found place is shown without its section, it is not clear where it is. A place name, a
    /// section name, a missing word and a space are searched.
    #[test]
    fn a_search_shows_places_with_their_sections() {
        let items = items();
        let mut navigation = Navigation::default();
        navigation.search("ışık");
        assert_eq!(seen(&navigation, &items), ["sales", "old", "/2025"]);
        navigation.search("satış");
        assert_eq!(
            navigation.rows(&items).len(),
            3,
            "bölümün altındaki kapalı bölüm açılmaz"
        );
        navigation.search("yok");
        assert!(navigation.rows(&items).is_empty());
        navigation.search(" ");
        assert_eq!(navigation.rows(&items).len(), 3);
    }
}
