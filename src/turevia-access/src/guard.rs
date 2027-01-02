//! Kararı veren bölüm.\
//! The part that decides.

use std::collections::BTreeSet;
use std::sync::Arc;

use turevia_audit::{AuditedWork, Trail, Who};
use turevia_db::{Access, Error, Id, Result, Row, Scope, Select, Together};
use turevia_validation::Kind;

use crate::define::Start;
use crate::table::{
    ACCOUNT, EXTENT, ID, IS_OPEN, LEVEL, MODULE, PERMISSION, ROLE, ROLE_ID, UNIT, given, modules,
    placed, role_gives, roles,
};
use crate::{Extent, Give, Grant, MenuRow, Module, Permission, ReadyRole};

/// İşi kimin yapmak istediği.\
/// Who wants to do something.
#[derive(Debug, Clone)]
#[must_use]
pub struct Actor {
    pub(crate) who: Who,
    pub(crate) account: Option<Id>,
    /// Oturumun kurumu; oturumdan gelmeyen kişide `None`.\
    /// The tenant of the session; `None` if the person does not come from a session.
    #[cfg_attr(not(feature = "account"), allow(dead_code))]
    tenant: Option<Option<Id>>,
}

impl Actor {
    /// Oturumdaki kişi. Oturum başka bir kurumun ise hiçbir izni geçmez.\
    /// The person of the session. If the session is of another tenant none of the permissions hold.
    #[cfg(feature = "account")]
    pub fn session(session: &turevia_account::Session) -> Self {
        Self {
            who: session.who(),
            account: Some(session.account),
            tenant: Some(session.tenant),
        }
    }

    /// Hesap numarasıyla bir kişi; kişi adına çalışan arka plan işi ve kendi oturumunu kuran uygulama
    /// için.\
    /// A person by the number of their account; for a background job that works in the name of a person and an
    /// app with sessions of its own.
    pub fn account(account: Id) -> Self {
        Self {
            who: Who::user(account.to_string()),
            account: Some(account),
            tenant: None,
        }
    }

    /// Kararı başka yerde verilmiş iş: kurulum, arka plan işi veya sistem yöneticisi. Açık modüllerin her
    /// iznine sahiptir; kullanıcıdan gelen isteğe verilmez.\
    /// Work whose decision was made elsewhere: installing, a background job or a system administrator. It has
    /// every permission of the open modules; it is not given to a request that comes from a user.
    pub const fn trusted(who: Who) -> Self {
        Self {
            who,
            account: None,
            tenant: None,
        }
    }

    /// İsteğin numarasını ekler; ize de yazılır.\
    /// Adds the number of the request; it is written to the record of changes too.
    pub fn request(mut self, number: impl Into<String>) -> Self {
        self.who = self.who.request(number);
        self
    }
}

/// Bir kişinin bir kurumdaki izinleri, okundukları andaki hâliyle.\
/// The permissions of a person in a tenant, as they were when they were read.
#[derive(Debug, Clone)]
pub struct Rights {
    pub(crate) account: Option<Id>,
    pub(crate) trusted: bool,
    pub(crate) everything: bool,
    pub(crate) level: u32,
    pub(crate) unit: Option<Id>,
    pub(crate) gives: Vec<(&'static str, Extent)>,
    pub(crate) roles: Vec<String>,
    pub(crate) open: Vec<&'static str>,
}

impl Rights {
    /// Kişinin bu izni var mı?\
    /// Does the person have this permission?
    #[must_use]
    pub fn allows(&self, permission: &Permission) -> bool {
        self.extent(permission.name()).is_some()
    }

    /// Kişinin izinlerinin adları.\
    /// The names of the permissions of the person.
    pub fn names(&self) -> impl Iterator<Item = &'static str> {
        self.gives.iter().map(|(name, _)| *name)
    }

    /// Kişinin rollerinin en yüksek düzeyi; rolü yoksa 0.\
    /// The highest level of the roles of the person; 0 if there is none.
    #[must_use]
    pub const fn level(&self) -> u32 {
        self.level
    }

    /// Kişinin birimi.\
    /// The unit of the person.
    #[must_use]
    pub const fn unit(&self) -> Option<Id> {
        self.unit
    }

    /// Kişi bu kurumun üyesi mi? Rolü olmayan hesap üye değildir.\
    /// Is the person a member of this tenant? An account without a role is not a member.
    #[must_use]
    pub const fn is_member(&self) -> bool {
        !self.roles.is_empty()
    }

    pub(crate) fn extent(&self, name: &str) -> Option<Extent> {
        let found = self.gives.iter().find(|(one, _)| *one == name);
        found.map(|(_, extent)| *extent)
    }
}

/// Uygulamanın modülleri ve karar. Uygulamada bir tane kurulur ve dağıtılır; sistem yöneticilerinin
/// izinleri kurumlarınkinden ayrıysa onlar için ikincisi kurulur.\
/// The modules of the app and the decision. One is made in an app and handed around; if the permissions of the
/// system administrators are apart from those of the tenants a second one is made for them.
///
/// Bir işlem üç koşul birlikte tutarsa yapılır: modül kurumda açıktır, kişinin rollerinden biri izni verir
/// ve kayıt kişinin kapsamındadır.\
/// An operation is done if three conditions hold together: the module is open in the tenant, one of the roles of
/// the person gives the permission and the record is within the extent of the person.
#[derive(Debug, Clone)]
#[must_use]
pub struct Guard {
    pub(crate) modules: Arc<[Module]>,
    pub(crate) trail: Trail,
    pub(crate) edits_menu: bool,
    #[cfg(feature = "account")]
    pub(crate) accounts: Option<turevia_account::Accounts>,
}

impl Guard {
    /// Uygulamanın bütün modülleriyle kurar.\
    /// Makes it with all modules of the app.
    ///
    /// # Panics
    ///
    /// Bir ad iki kez tanımlandıysa veya bir rol ya da menü satırı tanımı olmayan bir izni gösteriyorsa
    /// durur; ikisi de kodun hatasıdır.\
    /// Stops if a name is defined twice or if a role or a menu row points to a permission that is not defined;
    /// both are errors of the code.
    pub fn new(modules: &[Module]) -> Self {
        let mut names = BTreeSet::new();
        let mut once = |kind: &str, name: &'static str| {
            assert!(
                names.insert(format!("{kind} {name}")),
                "{name} iki kez tanımlı"
            );
        };
        for module in modules {
            once("module", module.name);
            for permission in module.permissions {
                once("permission", permission.name());
            }
            for role in module.roles {
                once("role", role.name);
                assert!(
                    role.name.parse::<Id>().is_err(),
                    "{} rol adı olamaz",
                    role.name
                );
            }
            for row in rows(module.menu) {
                once("row", row.name);
            }
        }
        let guard = Self {
            modules: modules.into(),
            trail: Trail::new(),
            edits_menu: false,
            #[cfg(feature = "account")]
            accounts: None,
        };
        for module in modules {
            let gives = module.roles.iter().flat_map(|role| role.gives);
            for give in gives {
                let Give { permission, extent } = give;
                let found = guard.find(permission.name());
                let found = found.unwrap_or_else(|| panic!("{} tanımsız", permission.name()));
                let fits = found.1.extents().any(|one| one == *extent);
                assert!(fits, "{} bu kapsamda verilemez", permission.name());
            }
            for needs in rows(module.menu).into_iter().filter_map(|row| row.needs) {
                assert!(
                    guard.find(needs.name()).is_some(),
                    "{} tanımsız",
                    needs.name()
                );
            }
        }
        guard
    }

    /// Değişikliklerin yazılacağı iz.\
    /// The record the changes are written to.
    pub fn trail(mut self, trail: Trail) -> Self {
        self.trail = trail;
        self
    }

    /// Menüyü yöneticinin düzenlemesine açar. Açılmazsa menü yalnız koddaki gibi durur.\
    /// Opens the menu to the editing of the administrator. If it is not opened the menu stays as it is in the
    /// code.
    pub const fn edited_menu(mut self) -> Self {
        self.edits_menu = true;
        self
    }

    /// Adı verilen izin ve modülü.\
    /// The permission with the given name and its module.
    pub(crate) fn find(&self, name: &str) -> Option<(&Module, Permission)> {
        self.modules.iter().find_map(|module| {
            let found = module.permissions.iter().find(|one| one.name() == name);
            found.map(|one| (module, *one))
        })
    }

    pub(crate) fn ready(&self, name: &str) -> Option<(&Module, ReadyRole)> {
        self.modules.iter().find_map(|module| {
            let found = module.roles.iter().find(|one| one.name == name);
            found.map(|one| (module, *one))
        })
    }

    /// İşlemin yapılabileceğine karar verir ve kaydın kapsamını verir; okumadan önce çağrılır. Yazmadan önce
    /// [`begin`](Self::begin) kullanılır.\
    /// Decides whether an operation can be done and gives the extent of the records; it is called before
    /// reading. [`begin`](Self::begin) is used before writing.
    ///
    /// # Errors
    ///
    /// Modül kapalıysa veya kişinin izni yoksa “izin yok” hatası. İzin hiçbir modülde tanımlı değilse
    /// “beklenmeyen” hata; işlem o zaman da yapılmaz. Veritabanına ulaşılamazsa da hata.\
    /// A “not allowed” error if the module is closed or the person does not have the permission. An
    /// “unexpected” error if the permission is not defined in any module; the operation is not done then either.
    /// Also an error if the database cannot be reached.
    pub async fn allow<A: Access>(
        &self,
        db: &A,
        actor: &Actor,
        permission: &Permission,
    ) -> Result<Grant> {
        let rights = self.rights(db, actor).await?;
        self.decide(&rights, permission)
    }

    /// Kişinin kurumdaki bütün izinleri. Ekrandaki düğme ve satırları göstermek içindir; işlemin kararı
    /// [`allow`](Self::allow) veya [`begin`](Self::begin) ile verilir.\
    /// All permissions of the person in the tenant. It is for showing the buttons and rows on the screen; the
    /// decision of an operation is made with [`allow`](Self::allow) or [`begin`](Self::begin).
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn rights<A: Access>(&self, db: &A, actor: &Actor) -> Result<Rights> {
        self.load(&mut Plain(db), actor, db.owner()).await
    }

    /// İzi tutulan işi başlatır ve kararı o işin içinde verir. Rolleri değiştiren işler aynı kurumda sıraya
    /// girdiği için, yazımdan hemen önce geri alınan rol yazımı durdurur.\
    /// Starts work whose changes are recorded and makes the decision within that work. Since work that changes
    /// roles takes its turn in the same tenant, a role taken back just before the writing stops it.
    ///
    /// ```
    /// use turevia_access::{Actor, Guard, Permission};
    /// use turevia_db::{Column, Id, Result, TenantDb, TenantTable};
    ///
    /// const CHANGE: Permission = Permission::new("customers.change");
    /// const ID: Column<Id> = Column::new("id");
    /// const NAME: Column<String> = Column::text("name", 120);
    /// const CUSTOMERS: TenantTable = TenantTable::new("customers", &[&ID, &NAME]);
    ///
    /// async fn rename(guard: &Guard, db: &TenantDb, actor: &Actor, id: Id) -> Result<()> {
    ///     let (mut work, _) = guard.begin(db, actor, &CHANGE).await?;
    ///     work.run(&CUSTOMERS.update(ID.is(id)).set(&NAME, "Ada")).await?;
    ///     work.commit().await
    /// }
    /// # let _ = rename;
    /// ```
    ///
    /// # Errors
    ///
    /// [`allow`](Self::allow) gibi.\
    /// Like [`allow`](Self::allow).
    pub async fn begin<A: Access>(
        &self,
        db: &A,
        actor: &Actor,
        permission: &Permission,
    ) -> Result<(AuditedWork<A::Work>, Grant)> {
        let mut work = self.trail.begin(db, &actor.who).await?;
        let rights = self.load(&mut work, actor, db.owner()).await?;
        let grant = self.decide(&rights, permission)?;
        Ok((work, grant))
    }

    /// Yönetim işini başlatır. Yönetim iznini tanımlamayan uygulamada işi yalnız
    /// [`Actor::trusted`] yapabilir.\
    /// Starts work of the management. In an app that does not define the permission of the management only
    /// [`Actor::trusted`] can do the work.
    pub(crate) async fn manage<A: Access>(
        &self,
        db: &A,
        actor: &Actor,
        permission: &Permission,
    ) -> Result<(AuditedWork<A::Work>, Rights)> {
        let mut work = self.trail.begin(db, &actor.who).await?;
        let rights = self.load(&mut work, actor, db.owner()).await?;
        if !rights.trusted && !rights.allows(permission) {
            return Err(denied(permission.name()));
        }
        Ok((work, rights))
    }

    pub(crate) fn decide(&self, rights: &Rights, permission: &Permission) -> Result<Grant> {
        let name = permission.name();
        if self.find(name).is_none() {
            let text = format!("the permission {name} is not in any module");
            return Err(Error::new(Kind::Unexpected, text));
        }
        let extent = rights.extent(name).ok_or_else(|| denied(name))?;
        Ok(Grant {
            permission: name,
            extent,
            account: rights.account,
            unit: rights.unit,
        })
    }

    pub(crate) async fn load<R: Reads>(
        &self,
        from: &mut R,
        actor: &Actor,
        owner: Option<Id>,
    ) -> Result<Rights> {
        let open = self.open_in(from).await?;
        let Some(account) = actor.account else {
            let gives = self.every(&open);
            return Ok(Rights {
                account: None,
                trusted: true,
                everything: true,
                level: u32::MAX,
                unit: None,
                gives,
                roles: Vec::new(),
                open,
            });
        };
        // Başka kurumda açılan oturum burada hiç rolü yokmuş gibi görülür.
        // A session opened in another tenant is seen here as if it had no role at all.
        if actor.tenant.is_some_and(|tenant| tenant != owner) {
            let level = 0;
            return Ok(Rights {
                account: Some(account),
                trusted: false,
                everything: false,
                level,
                unit: None,
                gives: Vec::new(),
                roles: Vec::new(),
                open,
            });
        }
        self.load_person(from, account, open).await
    }

    /// Bir kişinin rollerinden çıkan izinleri.\
    /// The permissions that come from the roles of a person.
    pub(crate) async fn load_person<R: Reads>(
        &self,
        from: &mut R,
        account: Id,
        open: Vec<&'static str>,
    ) -> Result<Rights> {
        let held = given::<R::Scope>().select().filter(ACCOUNT.is(account));
        let held: Vec<String> = from
            .rows(&held)
            .await?
            .iter()
            .map(|row| row.get(&ROLE))
            .collect();
        let mut rights = Rights {
            account: Some(account),
            trusted: false,
            everything: false,
            level: 0,
            unit: None,
            gives: Vec::new(),
            roles: held,
            open,
        };
        if rights.roles.is_empty() {
            return Ok(rights);
        }
        let place = placed::<R::Scope>().select().filter(ACCOUNT.is(account));
        rights.unit = from.rows(&place).await?.first().map(|row| row.get(&UNIT));
        let parts = self.weigh(from, &rights.roles, &rights.open).await?;
        rights.level = parts.level;
        rights.everything = parts.everything;
        rights.gives = parts.gives;
        Ok(rights)
    }

    /// Verilen rollerin birlikte ettiği: en yüksek düzey ve her iznin en geniş kapsamı. Kapalı modülün
    /// rolleri ve izinleri sayılmaz.\
    /// What the given roles amount to together: the highest level and the widest extent of each permission. The
    /// roles and permissions of a closed module do not count.
    pub(crate) async fn weigh<R: Reads>(
        &self,
        from: &mut R,
        held: &[String],
        open: &[&'static str],
    ) -> Result<Weight> {
        let mut weight = Weight::default();
        let mut own = Vec::new();
        for name in held {
            if let Ok(id) = name.parse::<Id>() {
                own.push(id);
                continue;
            }
            let Some((module, role)) = self.ready(name) else {
                continue;
            };
            if !open.contains(&module.name) {
                continue;
            }
            weight.level = weight.level.max(role.level);
            if role.everything {
                weight.everything = true;
                weight.gives = self.every(open);
            }
            for give in role.gives {
                self.add(&mut weight.gives, give.permission.name(), give.extent, open);
            }
        }
        if !own.is_empty() {
            let levels = roles::<R::Scope>().select();
            let levels = levels.filter(ID.is_one_of(own.iter().copied()));
            for row in from.rows(&levels).await? {
                let level = u32::try_from(row.get(&LEVEL)).unwrap_or_default();
                weight.level = weight.level.max(level);
            }
            let gives = role_gives::<R::Scope>().select();
            let gives = gives.filter(ROLE_ID.is_one_of(own));
            for row in from.rows(&gives).await? {
                if let Ok(extent) = row.get(&EXTENT).parse() {
                    self.add(&mut weight.gives, &row.get(&PERMISSION), extent, open);
                }
            }
        }
        Ok(weight)
    }

    /// Açık modüllerin bütün izinleri, en geniş kapsamla.\
    /// All permissions of the open modules with the widest extent.
    pub(crate) fn every(&self, open: &[&'static str]) -> Vec<(&'static str, Extent)> {
        let all = self.modules.iter();
        let all = all.filter(|module| open.contains(&module.name));
        let all = all.flat_map(|module| module.permissions);
        all.map(|one| (one.name(), Extent::All)).collect()
    }

    /// İzni listeye ekler; listede varsa geniş olanı kalır. Tanımı kalmamış veya modülü kapalı izin
    /// eklenmez.\
    /// Adds a permission to the list; if it is there the wider one stays. A permission that is no longer defined
    /// or whose module is closed is not added.
    fn add(
        &self,
        all: &mut Vec<(&'static str, Extent)>,
        name: &str,
        extent: Extent,
        open: &[&'static str],
    ) {
        let Some((module, permission)) = self.find(name) else {
            return;
        };
        // Kod sonradan bir kapsamı kaldırdıysa eski kayıt onu açık tutamaz.
        // If the code took an extent away later an old record cannot keep it open.
        if !open.contains(&module.name) || !permission.extents().any(|one| one == extent) {
            return;
        }
        match all.iter_mut().find(|(one, _)| *one == name) {
            Some((_, old)) => *old = extent.max(*old),
            None => all.push((permission.name(), extent)),
        }
    }

    pub(crate) async fn open_in<R: Reads>(&self, from: &mut R) -> Result<Vec<&'static str>> {
        let rows = if self.modules.iter().all(|one| one.start == Start::Always) {
            Vec::new()
        } else {
            from.rows(&modules::<R::Scope>().select()).await?
        };
        let state = |module: &Module| {
            let row = rows.iter().find(|row| row.get(&MODULE) == module.name);
            match (module.start, row) {
                (Start::Always, _) => true,
                (_, Some(row)) => row.get(&IS_OPEN),
                (start, None) => start == Start::Open,
            }
        };
        let all = self.modules.iter().filter(|module| state(module));
        Ok(all.map(|module| module.name).collect())
    }
}

/// Rollerin birlikte ettiği.\
/// What roles amount to together.
#[derive(Debug, Default)]
pub(crate) struct Weight {
    pub level: u32,
    pub everything: bool,
    pub gives: Vec<(&'static str, Extent)>,
}

/// Menüdeki bütün satırlar, bölümlerin içindekiler de.\
/// All rows of the menu, including those within the sections.
pub(crate) fn rows(all: &'static [MenuRow]) -> Vec<&'static MenuRow> {
    let mut found = Vec::new();
    for row in all {
        found.push(row);
        found.extend(rows(row.rows));
    }
    found
}

pub(crate) fn denied(name: &str) -> Error {
    Error::new(Kind::NotAllowed, format!("{name} is not allowed"))
}

/// Hem bağlantıdan hem işin içinden okumak için; karar ikisinde de aynı kodla verilir.\
/// For reading both from a connection and within a work; the decision is made with the same code in both.
pub(crate) trait Reads: Send {
    type Scope: Scope;

    fn rows(
        &mut self,
        select: &Select<Self::Scope>,
    ) -> impl Future<Output = Result<Vec<Row>>> + Send;
}

pub(crate) struct Plain<'a, A>(pub &'a A);

impl<A: Access> Reads for Plain<'_, A> {
    type Scope = A::Scope;

    async fn rows(&mut self, select: &Select<A::Scope>) -> Result<Vec<Row>> {
        self.0.read(select).await
    }
}

impl<W: Together> Reads for AuditedWork<W> {
    type Scope = W::Scope;

    async fn rows(&mut self, select: &Select<W::Scope>) -> Result<Vec<Row>> {
        self.read(select).await
    }
}
