//! Uygulamanın kodda bildirdikleri: izinler, modüller, hazır roller ve menü satırları.\
//! What the app declares in the code: permissions, modules, ready roles and menu rows.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// Bir iznin hangi kayıtlarda geçtiği; sonraki öncekini kapsar.\
/// In which records a permission holds; a later one includes the earlier ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Extent {
    /// Kişinin kendi girdiği kayıtlar.\
    /// The records the person added.
    Own,
    /// Kişinin biriminin ve altındaki birimlerin kayıtları.\
    /// The records of the unit of the person and the units below it.
    Unit,
    /// Kurumun bütün kayıtları.\
    /// All records of the tenant.
    All,
}

impl Extent {
    /// Darından genişine hepsi.\
    /// All of them, from the narrow one to the wide one.
    pub const ALL: [Self; 3] = [Self::Own, Self::Unit, Self::All];

    /// Yazıda ve veritabanında duran kısa adı.\
    /// Its short name in a text and in the database.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Own => "own",
            Self::Unit => "unit",
            Self::All => "all",
        }
    }
}

impl fmt::Display for Extent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.id())
    }
}

/// Kapsamın adı okunamadı.\
/// The name of the extent could not be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseExtentError;

impl fmt::Display for ParseExtentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the extent is not known")
    }
}

impl std::error::Error for ParseExtentError {}

impl FromStr for Extent {
    type Err = ParseExtentError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let found = Self::ALL.into_iter().find(|one| one.id() == text);
        found.ok_or(ParseExtentError)
    }
}

/// Bir işlemin izni. Kodda bir kez tanımlanır; adı kalıcıdır, ekranın veya yolun adresi değişse de
/// değişmez.\
/// The permission of an operation. It is defined once in the code; its name is lasting and does not change even
/// if the address of the screen or the route does.
///
/// ```
/// use turevia_access::{Extent, Permission};
///
/// const READ: Permission = Permission::new("customers.read");
/// // Rol bu izni yalnız kişinin kendi kayıtları veya birimi için de verebilir.
/// // A role can also give this permission only for the records or the unit of the person.
/// const CHANGE: Permission =
///     Permission::new("customers.change").within(&[Extent::Own, Extent::Unit]);
/// assert_eq!(CHANGE.name(), "customers.change");
/// # let _ = READ;
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct Permission {
    name: &'static str,
    extents: &'static [Extent],
}

impl Permission {
    /// Kurumun bütün kayıtlarında geçen izin.\
    /// A permission that holds in all records of the tenant.
    pub const fn new(name: &'static str) -> Self {
        Self { name, extents: &[] }
    }

    /// Rolün izni daraltabileceği kapsamlar. Verilmezse izin yalnız işlem düzeyindedir.\
    /// The extents a role can narrow the permission to. If none are given the permission is only at the level
    /// of the operation.
    pub const fn within(mut self, extents: &'static [Extent]) -> Self {
        self.extents = extents;
        self
    }

    /// Kalıcı adı.\
    /// Its lasting name.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.name
    }

    /// Rolün seçebileceği kapsamlar, darından genişine; sonuncusu hep [`Extent::All`] olur.\
    /// The extents a role can choose, from the narrow one to the wide one; the last is always
    /// [`Extent::All`].
    pub fn extents(&self) -> impl Iterator<Item = Extent> + use<> {
        let own = self.extents;
        Extent::ALL
            .into_iter()
            .filter(move |one| *one == Extent::All || own.contains(one))
    }

    /// Hazır rolde iznin bütün kayıtlar için verilmesi.\
    /// Giving the permission for all records in a ready role.
    pub const fn for_all(self) -> Give {
        self.give(Extent::All)
    }

    /// Hazır rolde iznin yalnız kişinin birimi ve altı için verilmesi.\
    /// Giving the permission only for the unit of the person and below in a ready role.
    pub const fn for_unit(self) -> Give {
        self.give(Extent::Unit)
    }

    /// Hazır rolde iznin yalnız kişinin kendi kayıtları için verilmesi.\
    /// Giving the permission only for the records of the person in a ready role.
    pub const fn for_own(self) -> Give {
        self.give(Extent::Own)
    }

    const fn give(self, extent: Extent) -> Give {
        Give {
            permission: self,
            extent,
        }
    }
}

/// Bir rolün verdiği izin ve kapsamı.\
/// A permission a role gives and its extent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[must_use]
pub struct Give {
    /// İzin.\
    /// The permission.
    pub permission: Permission,
    /// Hangi kayıtlarda geçtiği.\
    /// In which records it holds.
    pub extent: Extent,
}

/// Modülle birlikte gelen rol. Her kurumda atanabilir, ekrandan değiştirilemez.\
/// A role that comes with a module. It can be given in every tenant and cannot be changed from the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use]
pub struct ReadyRole {
    pub(crate) name: &'static str,
    pub(crate) level: u32,
    pub(crate) gives: &'static [Give],
    pub(crate) everything: bool,
}

impl ReadyRole {
    /// Kalıcı adı, düzeyi ve verdiği izinler. Düzeyi yüksek olan kişi, kendinden alçak düzeydeki rolleri
    /// verebilir.\
    /// Its lasting name, its level and the permissions it gives. A person of a higher level can give the roles
    /// of lower levels.
    pub const fn new(name: &'static str, level: u32, gives: &'static [Give]) -> Self {
        Self {
            name,
            level,
            gives,
            everything: false,
        }
    }

    /// Kurumda açık olan modüllerin bütün izinlerini veren rol; modül açılınca onun izinleri de gelir.\
    /// A role that gives all permissions of the modules open in the tenant; when a module is opened its
    /// permissions come too.
    pub const fn everything(name: &'static str, level: u32) -> Self {
        Self {
            name,
            level,
            gives: &[],
            everything: true,
        }
    }
}

/// Hazır bir menü satırı. Görünen adı burada durmaz; ekran onu kişinin dilinde yazar.\
/// A ready menu row. Its name on the screen is not here; the screen writes it in the language of the person.
///
/// ```
/// use turevia_access::{MenuRow, Permission};
///
/// const READ: Permission = Permission::new("customers.read");
/// const MENU: &[MenuRow] = &[MenuRow::section(
///     "sales",
///     &[MenuRow::new("/customers").needs(READ), MenuRow::new("/help")],
/// )];
/// # let _ = MENU;
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use]
pub struct MenuRow {
    pub(crate) name: &'static str,
    pub(crate) needs: Option<Permission>,
    pub(crate) rows: &'static [Self],
}

impl MenuRow {
    /// Gidilecek yer; adı menüdeki kimliğidir, web'de genelde adrestir.\
    /// A place to go to; its name is its identity in the menu, usually the address on the web.
    pub const fn new(name: &'static str) -> Self {
        Self::section(name, &[])
    }

    /// Yerleri toplayan bölüm. İçinde görünen yer kalmazsa bölüm de görünmez.\
    /// A section that gathers places. If no place in it is seen the section is not seen either.
    pub const fn section(name: &'static str, rows: &'static [Self]) -> Self {
        Self {
            name,
            needs: None,
            rows,
        }
    }

    /// Satırı yalnız bu izni olan kişi görür. Menü yalnız görünürlüğü belirler; işlemin kendisi yine izinle
    /// korunur.\
    /// Only a person with this permission sees the row. The menu only decides what is seen; the operation
    /// itself is still protected by the permission.
    pub const fn needs(mut self, permission: Permission) -> Self {
        self.needs = Some(permission);
        self
    }
}

/// Modülün bir kurumda başlangıçtaki durumu.\
/// The state of a module in a tenant at the start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Start {
    Closed,
    Open,
    Always,
}

/// Uygulamanın bir bölümü: izinleri, hazır rolleri ve menü satırları. Bir kurumda açılana kadar kapalıdır;
/// kapalı modülün işlemleri çalışmaz, menüsü görünmez ve rolleri verilemez.\
/// A part of the app: its permissions, ready roles and menu rows. It is closed in a tenant until it is opened;
/// the operations of a closed module do not run, its menu is not seen and its roles cannot be given.
///
/// ```
/// use turevia_access::{MenuRow, Module, Permission, ReadyRole};
///
/// const READ: Permission = Permission::new("customers.read");
/// const CHANGE: Permission = Permission::new("customers.change");
/// const SALES: Module = Module::new("sales")
///     .permissions(&[READ, CHANGE])
///     .roles(&[ReadyRole::new("sales.clerk", 10, &[READ.for_all(), CHANGE.for_all()])])
///     .menu(&[MenuRow::new("/customers").needs(READ)]);
/// # let _ = SALES;
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use]
pub struct Module {
    pub(crate) name: &'static str,
    pub(crate) start: Start,
    pub(crate) permissions: &'static [Permission],
    pub(crate) roles: &'static [ReadyRole],
    pub(crate) menu: &'static [MenuRow],
}

impl Module {
    /// Kalıcı adıyla modül; kurumda açılana kadar kapalıdır.\
    /// A module with its lasting name; it is closed in a tenant until it is opened.
    pub const fn new(name: &'static str) -> Self {
        Self {
            name,
            start: Start::Closed,
            permissions: &[],
            roles: &[],
            menu: &[],
        }
    }

    /// Kurumda kapatılana kadar açık olan modül.\
    /// A module that is open in a tenant until it is closed.
    pub const fn open(mut self) -> Self {
        self.start = Start::Open;
        self
    }

    /// Her kurumda hep açık olan, kapatılamayan modül. Modül ayrımı istemeyen uygulamanın tek modülü
    /// böyledir.\
    /// A module that is always open in every tenant and cannot be closed. The single module of an app that does
    /// not want to separate modules is like this.
    pub const fn always(mut self) -> Self {
        self.start = Start::Always;
        self
    }

    /// Modülün izinleri.\
    /// The permissions of the module.
    pub const fn permissions(mut self, permissions: &'static [Permission]) -> Self {
        self.permissions = permissions;
        self
    }

    /// Modülün hazır rolleri.\
    /// The ready roles of the module.
    pub const fn roles(mut self, roles: &'static [ReadyRole]) -> Self {
        self.roles = roles;
        self
    }

    /// Modülün menü satırları.\
    /// The menu rows of the module.
    pub const fn menu(mut self, rows: &'static [MenuRow]) -> Self {
        self.menu = rows;
        self
    }

    /// Kalıcı adı.\
    /// Its lasting name.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.name
    }
}

/// Yönetimin kendi izinleri. [`MANAGE`] modülüyle gelirler; uygulama onları kendi modülüne de koyabilir.\
/// The permissions of the management itself. They come with the module [`MANAGE`]; an app can put them into a
/// module of its own too.
pub mod manage {
    use super::Permission;

    /// Rol eklemek, değiştirmek ve silmek.\
    /// Adding, changing and deleting roles.
    pub const ROLES: Permission = Permission::new("manage.roles");
    /// Kişi davet etmek, rollerini ve birimini değiştirmek, üyeliğini bitirmek.\
    /// Inviting people, changing their roles and unit and ending their membership.
    pub const MEMBERS: Permission = Permission::new("manage.members");
    /// Birim eklemek, taşımak ve silmek. Birimi taşımak, kimin hangi kaydı gördüğünü de değiştirir.\
    /// Adding, moving and deleting units. Moving a unit also changes who sees which record.
    pub const UNITS: Permission = Permission::new("manage.units");
    /// Menüyü düzenlemek.\
    /// Editing the menu.
    pub const MENU: Permission = Permission::new("manage.menu");
    /// Modülleri açıp kapatmak. [`MANAGE`](super::MANAGE) modülünde bulunmaz: modülleri varsayılan olarak
    /// yalnız sistem yöneticisi açar. Kurum yöneticisine de açmak isteyen uygulama bu izni kendi modülünün
    /// izinlerine ekler.\
    /// Opening and closing modules. It is not in the module [`MANAGE`](super::MANAGE): by default only the system
    /// administrator opens modules. An app that wants to let the administrator of a tenant do it too adds this
    /// permission to those of its own module.
    pub const MODULES: Permission = Permission::new("manage.modules");
}

/// Hazır yönetim modülü: rol, üye, birim ve menü izinleri ile açık modüllerin bütün izinlerini veren
/// `manage.administrator` rolü (düzeyi 100). Hep açıktır.\
/// The ready management module: the permissions for roles, members, units and the menu, and the role
/// `manage.administrator` (level 100) that gives all permissions of the open modules. It is always open.
pub const MANAGE: Module = Module::new("manage")
    .always()
    .permissions(&[manage::ROLES, manage::MEMBERS, manage::UNITS, manage::MENU])
    .roles(&[ReadyRole::everything("manage.administrator", 100)]);
