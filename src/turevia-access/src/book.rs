//! Ekran ile sunucunun konuştuğu bilgiler: kişinin izinleri ve yönetim ekranlarının kayıtları.\
//! What the screen and the server speak with: the permissions of the person and the records of the management
//! screens.

use serde::{Deserialize, Serialize};
use turevia_shell::NavItem;
use turevia_validation::{Fault, Kind};

use crate::Extent;

/// Bir modülün kurumdaki durumu.\
/// The state of a module in the tenant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ModuleState {
    /// Modülün adı.\
    /// The name of the module.
    pub name: String,
    /// Açık mı?\
    /// Is it open?
    pub is_open: bool,
    /// Kapatılamaz mı?\
    /// Can it not be closed?
    pub is_fixed: bool,
}

/// Kurumda verilebilen bir rol.\
/// A role that can be given in the tenant.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Role {
    /// Kişiye verirken kullanılan anahtarı: hazır rolün adı veya kurumun kendi rolünün numarası.\
    /// The key used when it is given to a person: the name of a ready role or the number of a role of the tenant
    /// itself.
    pub key: String,
    /// Kurumun kendi rolünün adı; hazır rolde `None`, onun adını ekran kişinin dilinde yazar.\
    /// The name of a role of the tenant itself; `None` for a ready role, whose name the screen writes in the
    /// language of the person.
    pub name: Option<String>,
    /// Düzeyi.\
    /// Its level.
    pub level: u32,
    /// Verdiği izinlerin adı ve kapsamı.\
    /// The names and the extents of the permissions it gives.
    pub gives: Vec<(String, Extent)>,
}

/// Yönetim ekranına bakan kişinin bir role koyabileceği izin.\
/// A permission the person at the management screen can put into a role.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Offer {
    /// İznin modülü.\
    /// The module of the permission.
    pub module: String,
    /// İznin adı.\
    /// The name of the permission.
    pub name: String,
    /// Verebileceği kapsamlar; izin kendisinde yoksa boştur.\
    /// The extents they can give; empty if they do not have the permission themselves.
    pub extents: Vec<Extent>,
}

/// Üyeler ekranındaki bir kişi.\
/// A person on the members screen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BookMember {
    /// Hesabın numarası.\
    /// The number of the account.
    pub account: String,
    /// Kişinin adı.\
    /// The name of the person.
    pub name: String,
    /// E-posta adresi.\
    /// The email address.
    pub email: String,
    /// Rollerinin anahtarları.\
    /// The keys of their roles.
    pub roles: Vec<String>,
    /// Biriminin numarası.\
    /// The number of their unit.
    pub unit: Option<String>,
}

/// Üyeler ekranında bekleyen bir davet.\
/// An invitation that waits on the members screen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BookInvite {
    /// Davetin numarası.\
    /// The number of the invitation.
    pub id: String,
    /// Davet edilen adres.\
    /// The address that was invited.
    pub email: String,
    /// Kabul edilince verilecek roller.\
    /// The roles to be given once it is accepted.
    pub roles: Vec<String>,
    /// Kabul edilince verilecek birim.\
    /// The unit to be given once it is accepted.
    pub unit: Option<String>,
}

/// Birimler ekranındaki bir birim.\
/// A unit on the units screen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct BookUnit {
    /// Birimin numarası.\
    /// The number of the unit.
    pub id: String,
    /// Üst birimin numarası.\
    /// The number of the unit above.
    pub parent: Option<String>,
    /// Birimin adı.\
    /// The name of the unit.
    pub name: String,
}

/// Yöneticinin gördüğü bir menü satırı.\
/// A menu row as the administrator sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MenuLine {
    /// Satırın koddaki adı.\
    /// The name of the row in the code.
    pub name: String,
    /// Satırın içinde durduğu bölüm.\
    /// The section the row is in.
    pub section: Option<String>,
    /// Satır açık mı?\
    /// Is the row open?
    pub is_open: bool,
    /// Yöneticinin koddakinin yerine yazdığı izin.\
    /// The permission the administrator wrote in place of the one in the code.
    pub needs: Option<String>,
}

/// Yönetim ekranlarının kayıtları. Her ekran yalnız kendi bölümünü ister; ötekiler boş kalır.\
/// The records of the management screens. Each screen asks only for its own part; the others stay empty.
///
/// ```
/// use turevia_access::Book;
///
/// let book = Book::read(r#"{"units":[{"id":"1","parent":null,"name":"Sales"}]}"#).unwrap();
/// assert_eq!(book.units[0].name, "Sales");
/// assert_eq!(Book::read(&book.write()).unwrap(), book);
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub struct Book {
    /// Modüller.\
    /// The modules.
    pub modules: Vec<ModuleState>,
    /// Rollere konabilecek izinler; menü ekranında satırlara bağlanabilecekler.\
    /// The permissions that can be put into roles; on the menu screen those a row can be tied to.
    pub offers: Vec<Offer>,
    /// Roller. Üyeler ekranında yalnız kişinin verebilecekleri `givable` listesindedir.\
    /// The roles. On the members screen only those the person can give are in the list `givable`.
    pub roles: Vec<Role>,
    /// Kişinin verebileceği rollerin anahtarları.\
    /// The keys of the roles the person can give.
    pub givable: Vec<String>,
    /// Kişinin yazabileceği en yüksek rol düzeyi.\
    /// The highest role level the person can write.
    pub highest: u32,
    /// Üyeler.\
    /// The members.
    pub members: Vec<BookMember>,
    /// Bekleyen davetler.\
    /// The waiting invitations.
    pub invites: Vec<BookInvite>,
    /// Birimler.\
    /// The units.
    pub units: Vec<BookUnit>,
    /// Menünün satırları.\
    /// The rows of the menu.
    pub menu: Vec<MenuLine>,
}

impl Book {
    /// Sunucunun göndereceği yazı.\
    /// The text the server sends.
    #[must_use]
    pub fn write(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// Sunucudan gelen yazıyı okur.\
    /// Reads the text that came from the server.
    ///
    /// # Errors
    ///
    /// Yazı bu biçimde değilse “beklenmeyen” hata.\
    /// An “unexpected” fault if the text does not have this form.
    pub fn read(text: &str) -> Result<Self, Fault> {
        serde_json::from_str(text).map_err(|_| Fault::new(Kind::Unexpected))
    }
}

/// Kişinin menüsündeki bir satır.\
/// A row in the menu of a person.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MenuPlace {
    /// Satırın koddaki adı; görünen adını ekran yazar.\
    /// The name of the row in the code; the screen writes its visible name.
    pub name: String,
    /// Bölümün içindeki satırlar; boşsa satır bir yerdir.\
    /// The rows in the section; if it is empty the row is a place.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rows: Vec<Self>,
}

/// Kişinin açık izinleri ve menüsü; ekran, göstermeyeceği düğmeyi ve satırı bundan bilir. Kararı yine sunucu
/// verir: ekranda gizlenen düğmenin işi sunucuda da reddedilir.\
/// The permissions and the menu of the person; the screen knows from it which button and row not to show. The
/// decision is still made by the server: the work of a button hidden on the screen is refused there too.
///
/// ```
/// use turevia_access::OwnAccess;
///
/// let own = OwnAccess::read(r#"{"allowed":["customers.read"],"menu":[{"name":"/customers"}]}"#).unwrap();
/// assert!(own.has("customers.read"));
/// assert!(!own.has("customers.delete"));
/// let items = own.items(|name| match name {
///     "/customers" => "Customers".to_owned(),
///     other => other.to_owned(),
/// });
/// assert_eq!(items[0].label, "Customers");
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OwnAccess {
    /// Açık izinlerin adları.\
    /// The names of the permissions.
    pub allowed: Vec<String>,
    /// Menü.\
    /// The menu.
    pub menu: Vec<MenuPlace>,
}

impl OwnAccess {
    /// Kişide bu izin var mı?\
    /// Does the person have this permission?
    #[must_use]
    pub fn has(&self, permission: &str) -> bool {
        self.allowed.iter().any(|one| one == permission)
    }

    /// Menüyü gezinme panelinin satırlarına çevirir; `name` satırın görünen adını verir.\
    /// Turns the menu into the rows of the navigation pane; `name` gives the visible name of a row.
    #[must_use]
    pub fn items(&self, name: impl Fn(&str) -> String) -> Vec<NavItem> {
        fn items(rows: &[MenuPlace], name: &dyn Fn(&str) -> String) -> Vec<NavItem> {
            let item = |row: &MenuPlace| {
                NavItem::section(row.name.as_str(), name(&row.name), items(&row.rows, name))
            };
            rows.iter().map(item).collect()
        }
        items(&self.menu, &name)
    }

    /// Sunucunun göndereceği yazı.\
    /// The text the server sends.
    #[must_use]
    pub fn write(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// Sunucudan gelen yazıyı okur.\
    /// Reads the text that came from the server.
    ///
    /// # Errors
    ///
    /// Yazı bu biçimde değilse “beklenmeyen” hata.\
    /// An “unexpected” fault if the text does not have this form.
    pub fn read(text: &str) -> Result<Self, Fault> {
        serde_json::from_str(text).map_err(|_| Fault::new(Kind::Unexpected))
    }
}

/// Menü satırında yapılacak değişiklik.\
/// A change to be made in a menu row.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub struct MenuChange {
    pub(crate) name: String,
    pub(crate) is_open: bool,
    pub(crate) needs: Option<String>,
}

impl MenuChange {
    /// Satır açık durur ve koddaki izni ister.\
    /// The row stays open and needs the permission in the code.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            is_open: true,
            needs: None,
        }
    }

    /// Satırı herkesten gizler.\
    /// Hides the row from everyone.
    pub fn closed(mut self) -> Self {
        self.is_open = false;
        self
    }

    /// Satırı görmek için koddakinin yerine bu izin gerekir.\
    /// This permission is needed to see the row in place of the one in the code.
    pub fn needs(mut self, permission: impl Into<String>) -> Self {
        self.needs = Some(permission.into());
        self
    }
}
