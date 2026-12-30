//! Gezinme menüsünü, kişinin baş harflerini ve giriş formunu telefonun ekranına açar.
//! Opens the navigation menu, the initials of a person and the sign-in form to the phone's screen.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use turevia_form::{Field, Form};
use turevia_shell::Navigation;
use turevia_validation::TextRule;

use crate::chart::number;
use crate::{Language, PhoneForm};

/// Gezinme menüsünün bir satırı: gidilecek yer veya yerleri toplayan bölüm.
/// A row of the navigation menu: a place to go to or a section that gathers places.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct NavItem {
    /// Değişmeyen tek adı.
    /// Its unique name, which never changes.
    pub id: String,
    /// Görünen adı.
    /// Its name on the screen.
    pub label: String,
    /// Bölümün yerleri; boşsa satırın kendisi bir yerdir.
    /// The places of the section; if it is empty the row itself is a place.
    #[uniffi(default = [])]
    pub items: Vec<NavItem>,
}

impl From<NavItem> for turevia_shell::NavItem {
    fn from(item: NavItem) -> Self {
        let items = item.items.into_iter().map(Self::from);
        Self::section(item.id, item.label, items)
    }
}

/// Menünün görünen bir satırı.
/// A row of the menu that is seen.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct NavLine {
    /// Kısa adı.
    /// The short name.
    pub id: String,
    /// Ekrandaki yazısı.
    /// The text on the screen.
    pub label: String,
    /// Kaçıncı düzeyde; en üstteki birdir.
    /// Its level; the topmost one is one.
    pub level: i32,
    /// Bölüm açıksa `true`, kapalıysa `false`; bölüm değilse yok.
    /// `true` if the section is open, `false` if it is closed; nothing if it is not a section.
    pub open: Option<bool>,
    /// Bulunulan yer mi? Kapalı bölümde kalan yer, bölümün satırında belli olur.
    /// Is it the current place? A place left in a closed section is shown on the row of the section.
    pub here: bool,
}

/// Telefondaki gezinme menüsü: satırları, açık bölümleri ve araması.
/// The navigation menu on the phone: its rows, its open sections and its search.
#[derive(Debug, Default, uniffi::Object)]
pub struct PhoneNavigation {
    inner: Mutex<Menu>,
}

/// Menünün durumu, satırları ve son gösterilen yeri.
/// The state of the menu, its rows and the place shown last.
type Menu = (Navigation, Vec<turevia_shell::NavItem>, Option<String>);

impl PhoneNavigation {
    fn lock(&self) -> MutexGuard<'_, Menu> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[uniffi::export]
impl PhoneNavigation {
    /// Satırı olmayan menü.
    /// A menu without rows.
    #[uniffi::constructor]
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Satırları değiştirir; açık bölümler ve arama yerinde kalır.
    /// Changes the rows; the open sections and the search stay as they are.
    pub fn fill(&self, items: Vec<NavItem>) {
        self.lock().1 = items.into_iter().map(Into::into).collect();
    }

    /// Verilen yerin bölümlerini açar, ötekileri kapatır. Yer değişmediyse, örneğin telefon
    /// döndürülünce, elle açılan bölümler kalır. Başka bir yerden gelindiyse doğru döner.
    /// Opens the sections of the given place and closes the others. If the place has not changed,
    /// for example when the phone is turned, the sections opened by hand stay. Returns true if one
    /// came from another place.
    pub fn show(&self, current: &str) -> bool {
        let (navigation, items, shown) = &mut *self.lock();
        if shown.as_deref() == Some(current) {
            return false;
        }
        navigation.show(items, current);
        shown.replace(current.to_owned()).is_some()
    }

    /// Bölümü açar veya kapatır.
    /// Opens or closes a section.
    pub fn toggle(&self, id: &str) {
        self.lock().0.toggle(id);
    }

    /// Menüde arar. Arama sürerken bulunan yerlerin bölümleri açık görünür.
    /// Searches the menu. While searching, the sections of the found places are seen open.
    pub fn search(&self, query: String) {
        self.lock().0.search(query);
    }

    /// Görünen satırlar, yukarıdan aşağıya.
    /// The rows that are seen, from top to bottom.
    pub fn lines(&self, current: &str) -> Vec<NavLine> {
        let (navigation, items, _) = &*self.lock();
        let rows = navigation.rows(items).into_iter();
        rows.map(|row| NavLine {
            id: row.item.id.clone(),
            label: row.item.label.clone(),
            level: number(row.level + 1),
            open: row.item.is_section().then_some(row.open),
            here: row.item.holds(current) && !row.open,
        })
        .collect()
    }
}

/// Yerler ekranın altındaki çubuğa sığar mı? İki ile beş arası yer sığar, bölüm sığmaz.
/// Do the places fit in the bar at the bottom of the screen? Between two and five places fit, a
/// section does not.
#[must_use]
#[uniffi::export]
pub fn fits_bar(items: &[NavItem]) -> bool {
    (2..=5).contains(&items.len()) && items.iter().all(|item| item.items.is_empty())
}

/// Resmi olmayan kişinin yerine yazılan harfler: adın ilk ve son sözcüğünün baş harfi.
/// The letters written in place of a person without a picture: the first letters of the first and
/// the last word of the name.
#[must_use]
#[uniffi::export]
pub fn initials(name: &str) -> String {
    turevia_shell::initials(name)
}

/// Giriş formu: `email`, `password` ve oturumun açık kalmasını soran `stay`.
/// The sign-in form: `email`, `password` and `stay`, which asks if the session should stay open.
#[must_use]
#[uniffi::export]
pub fn sign_in_form(language: &Language) -> Arc<PhoneForm> {
    let form = Form::new(
        language.locale(),
        [
            Field::email("email").required(),
            Field::password("password", TextRule::new()).required(),
            Field::checkbox("stay"),
        ],
    );
    Arc::new(PhoneForm::new(form))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, items: Vec<NavItem>) -> NavItem {
        let (id, label) = (id.to_owned(), id.to_uppercase());
        NavItem { id, label, items }
    }

    /// Neyi: bulunulan yerin menüde nerede işaretlendiği. Niçin: kapalı bölümde kalan yer
    /// işaretsiz kalsaydı kullanıcı nerede olduğunu göremezdi. Nasıl: yerin bölümü açılır, sonra
    /// kapatılır ve işaretli satıra bakılır.
    /// What: where the current place is marked in the menu. Why: if a place left in a closed section
    /// were not marked, the user could not see where they are. How: the section of the place is
    /// opened, then closed, and the marked row is looked at.
    #[test]
    fn the_current_place_is_marked_even_in_a_closed_section() {
        let menu = PhoneNavigation::new();
        let records = item("records", vec![item("customers", Vec::new())]);
        menu.fill(vec![item("home", Vec::new()), records]);
        menu.show("customers");
        let here = || {
            let lines = menu.lines("customers").into_iter();
            let here: Vec<_> = lines.filter(|line| line.here).collect();
            assert_eq!(here.len(), 1);
            (here[0].id.clone(), here[0].level, here[0].open)
        };
        assert_eq!(here(), ("customers".to_owned(), 2, None));
        menu.toggle("records");
        assert_eq!(here(), ("records".to_owned(), 1, Some(false)));
    }

    /// Neyi: aynı yerin yeniden gösterilmesi. Niçin: telefon döndürülünce ekran yeniden kurulur;
    /// kullanıcının elle açtığı bölüm o sırada kapanmamalıdır. Nasıl: bölüm elle açılır, aynı yer
    /// ve başka bir yer sırayla gösterilir.
    /// What: showing the same place again. Why: the screen is built again when the phone is turned,
    /// and a section the user opened by hand must not close then. How: a section is opened by hand,
    /// then the same place and another place are shown in turn.
    #[test]
    fn showing_the_same_place_keeps_the_sections_opened_by_hand() {
        let menu = PhoneNavigation::new();
        let records = item("records", vec![item("customers", Vec::new())]);
        let plain = |id| item(id, Vec::new());
        menu.fill(vec![plain("home"), records, plain("help")]);
        assert!(!menu.show("home"));
        menu.toggle("records");
        assert!(!menu.show("home"));
        assert_eq!(menu.lines("home").len(), 4);
        assert!(menu.show("help"));
        assert_eq!(menu.lines("help").len(), 3);
    }

    /// Neyi: hangi yerlerin alttaki çubuğa sığdığı. Niçin: altıncı yer çubukta okunmaz, bölümün
    /// içindekiler ise çubukta hiç görünmezdi. Nasıl: beş, altı ve bölümlü yerler sorulur.
    /// What: which places fit in the bar at the bottom. Why: a sixth place could not be read in the
    /// bar, and what is inside a section would not be seen there at all. How: five places, six
    /// places and places with a section are asked for.
    #[test]
    fn only_a_few_plain_places_fit_in_the_bar() {
        let plain = |count: usize| vec![item("place", Vec::new()); count];
        assert!(fits_bar(&plain(5)));
        assert!(!fits_bar(&plain(1)) && !fits_bar(&plain(6)));
        assert!(!fits_bar(&[
            item("home", Vec::new()),
            item("records", plain(2))
        ]));
    }
}
