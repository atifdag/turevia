use turevia_db::{AnyColumn, Column, Id, Index, Schema, Scope, Table, TenantTable};

/// Modülün bir kurumdaki durumu; satır yoksa koddaki başlangıç durumu geçerlidir.\
/// The state of a module in a tenant; if there is no row the state at the start in the code holds.
pub(crate) const MODULE: Column<String> = Column::text("module", 60);
pub(crate) const IS_OPEN: Column<bool> = Column::new("is_open");

/// Kurumun kendi rolleri; hazır roller kodda durur.\
/// The roles of the tenant itself; the ready roles are in the code.
pub(crate) const ID: Column<Id> = Column::new("id");
pub(crate) const NAME: Column<String> = Column::text("name", 120);
pub(crate) const LEVEL: Column<i64> = Column::new("level");

pub(crate) const ROLE_ID: Column<Id> = Column::new("role");
pub(crate) const PERMISSION: Column<String> = Column::text("permission", 100);
pub(crate) const EXTENT: Column<String> = Column::text("extent", 10);

/// Kişiye verilen rol: hazır rolün adı veya kurumun kendi rolünün numarası.\
/// A role given to a person: the name of a ready role or the number of a role of the tenant itself.
pub(crate) const ACCOUNT: Column<Id> = Column::new("account").person();
pub(crate) const ROLE: Column<String> = Column::text("role", 100);

/// Birimler ve hangisinin hangisinin altında olduğu. Her birim kendi altında da sayılır.\
/// The units and which of them is below which. Every unit counts as being below itself too.
pub(crate) const PARENT: Column<Option<Id>> = Column::new("parent");
pub(crate) const ABOVE: Column<Id> = Column::new("above");
pub(crate) const BELOW: Column<Id> = Column::new("below");
pub(crate) const UNIT: Column<Id> = Column::new("unit");

/// Kaydın sahibinin başka birine açtığı izin.\
/// A permission the owner of a record opened to someone else.
pub(crate) const SUBJECT: Column<String> = Column::text("subject", 60);
pub(crate) const RECORD: Column<Id> = Column::new("record");

/// Yöneticinin menüde yaptığı değişiklik.\
/// What the administrator changed in the menu.
pub(crate) const ROW: Column<String> = Column::text("name", 100);
pub(crate) const PLACE: Column<i64> = Column::new("place");
pub(crate) const NEEDS: Column<Option<String>> = Column::text("needs", 100);

/// Davetle birlikte verilecek roller ve birim; davet kabul edilince kişiye geçer.\
/// The roles and the unit that come with an invitation; they pass to the person once it is accepted.
pub(crate) const INVITE: Column<Id> = Column::new("invite");
pub(crate) const ROLES: Column<String> = Column::long_text("roles");
pub(crate) const INVITE_UNIT: Column<Option<Id>> = Column::new("unit");

macro_rules! tables {
    ($($name:ident, $make:ident, $common:literal, $tenant:literal, $columns:expr, $key:expr, $indexes:expr;)*) => {
        $(
            mod $make {
                use super::*;
                const COLUMNS: &[&dyn AnyColumn] = $columns;
                const INDEXES: &[Index] = $indexes;
                pub(super) const COMMON: Table =
                    Table::new($common, COLUMNS).key($key).indexes(INDEXES);
                pub(super) const TENANT: TenantTable =
                    TenantTable::new($tenant, COLUMNS).key($key).indexes(INDEXES);

                // Davet tablosu yalnız hesap paketiyle birlikte kullanılır.
                // The table of the invitations is used only together with the account package.
                #[cfg_attr(not(feature = "account"), allow(dead_code))]
                pub(crate) const fn table<S: Scope>() -> Table<S> {
                    let name = if S::OWNED { TENANT.name() } else { COMMON.name() };
                    Table::new(name, COLUMNS).key($key).indexes(INDEXES)
                }
            }
            #[cfg_attr(not(feature = "account"), allow(unused_imports))]
            pub(crate) use $make::table as $make;
        )*

        /// Kurum ayrımı olmayan uygulamanın ve sistem yöneticilerinin tabloları. İzi tutulduğu için
        /// [`turevia_audit::schema`] tabloları da kurulur.\
        /// The tables of an app that does not separate tenants and of the system administrators. Since their
        /// changes are recorded, the tables of [`turevia_audit::schema`] are made too.
        #[must_use]
        pub fn schema() -> Schema {
            Schema::new("turevia_access", &[$(&$make::COMMON),*])
        }

        /// Kurumların tabloları; [`turevia_audit::tenant_schema`] ile birlikte
        /// [`Tenants::upgrade`](turevia_db::Tenants::upgrade) çağrısında kurulur.\
        /// The tables of the tenants; they are made together with [`turevia_audit::tenant_schema`] in the
        /// [`Tenants::upgrade`](turevia_db::Tenants::upgrade) call.
        #[must_use]
        pub fn tenant_schema() -> Schema {
            Schema::new("turevia_tenant_access", &[$(&$make::TENANT),*])
        }
    };
}

tables! {
    MODULES, modules, "turevia_modules", "turevia_tenant_modules",
        &[&MODULE, &IS_OPEN], &["module"], &[];
    OWN_ROLES, roles, "turevia_roles", "turevia_tenant_roles",
        &[&ID, &NAME, &LEVEL], &["id"], &[Index::unique(&["name"])];
    ROLE_GIVES, role_gives, "turevia_role_permissions", "turevia_tenant_role_permissions",
        &[&ROLE_ID, &PERMISSION, &EXTENT], &["role", "permission"], &[];
    GIVEN, given, "turevia_given_roles", "turevia_tenant_given_roles",
        &[&ACCOUNT, &ROLE], &["account", "role"], &[Index::on(&["role"])];
    ALL_UNITS, units, "turevia_units", "turevia_tenant_units",
        &[&ID, &PARENT, &NAME], &["id"], &[Index::on(&["parent"])];
    TREE, tree, "turevia_unit_tree", "turevia_tenant_unit_tree",
        &[&ABOVE, &BELOW], &["above", "below"], &[Index::on(&["below"])];
    PLACED, placed, "turevia_unit_members", "turevia_tenant_unit_members",
        &[&ACCOUNT, &UNIT], &["account"], &[Index::on(&["unit"])];
    SHARES, shares, "turevia_shares", "turevia_tenant_shares",
        &[&SUBJECT, &RECORD, &ACCOUNT, &PERMISSION],
        &["subject", "record", "account", "permission"], &[Index::on(&["account"])];
    MENU, menu, "turevia_menu", "turevia_tenant_menu",
        &[&ROW, &PLACE, &IS_OPEN, &NEEDS], &["name"], &[];
    INVITED, invited, "turevia_invited_roles", "turevia_tenant_invited_roles",
        &[&INVITE, &ROLES, &INVITE_UNIT], &["invite"], &[];
}

/// Kurumun birimleri. Kaydın birimini tutan sütun bu tabloyu gösterirse kaydı olan birim silinemez.\
/// The units of a tenant. If the column that holds the unit of a record points to this table, a unit that has
/// records cannot be deleted.
///
/// ```
/// use turevia_db::{Column, Id, Schema, TenantTable};
///
/// const ID: Column<Id> = Column::new("id");
/// const UNIT: Column<Option<Id>> = Column::new("unit").links_tenant(&turevia_access::TENANT_UNITS);
/// const CUSTOMERS: TenantTable = TenantTable::new("customers", &[&ID, &UNIT]);
///
/// let schema = Schema::after("shop", &[&turevia_access::tenant_schema()], &[&CUSTOMERS]);
/// # let _ = schema;
/// ```
pub const TENANT_UNITS: TenantTable = units::TENANT;

/// Kurum ayrımı olmayan uygulamanın birimleri; [`TENANT_UNITS`] gibi.\
/// The units of an app that does not separate tenants; like [`TENANT_UNITS`].
pub const UNITS: Table = units::COMMON;
