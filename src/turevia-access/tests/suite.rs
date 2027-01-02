//! İzin kararının sınaması; aynı takım üç veritabanında koşulur.\
//! Tests of the permission decision; the same tests run on three databases.

use std::sync::{Arc, Mutex};

use turevia_access::{
    Actor, Book, Extent, Guard, MANAGE, MenuChange, MenuPlace, MenuRow, Module, Part, Permission,
    ReadyRole, Records, Screen, TENANT_UNITS, Told, manage,
};
use turevia_account::{About, Accounts, Message, NewAccount, Next, Place, Visit};
use turevia_audit::{Entry, Trail, Who};
use turevia_db::{
    Access, Across, Column, Db, Id, Result, Schema, TenantDb, TenantTable, Tenanted, Tenants,
};
use turevia_form::{Form, Submit};
use turevia_locale::Locale;
use turevia_testing::TestDatabase;
use turevia_validation::Kind;

const READ: Permission = Permission::new("customers.read").within(&[Extent::Own, Extent::Unit]);
const CHANGE: Permission = Permission::new("customers.change").within(&[Extent::Own, Extent::Unit]);
const EXPORT: Permission = Permission::new("customers.export");
const STOCK: Permission = Permission::new("stock.read");
const UNKNOWN: Permission = Permission::new("unknown.read");

const SALES: Module = Module::new("sales")
    .open()
    .permissions(&[READ, CHANGE, EXPORT])
    .roles(&[
        ReadyRole::new("sales.reader", 10, &[READ.for_all()]),
        ReadyRole::new("sales.clerk", 20, &[READ.for_unit(), CHANGE.for_own()]),
        ReadyRole::new(
            "sales.chief",
            50,
            &[
                READ.for_unit(),
                CHANGE.for_unit(),
                manage::MEMBERS.for_all(),
                manage::ROLES.for_all(),
            ],
        ),
    ])
    .menu(&[MenuRow::section(
        "sales",
        &[
            MenuRow::new("/customers").needs(READ),
            MenuRow::new("/export").needs(EXPORT),
        ],
    )]);
const STORE: Module = Module::new("store")
    .permissions(&[STOCK])
    .roles(&[ReadyRole::new("store.keeper", 20, &[STOCK.for_all()])])
    .menu(&[MenuRow::new("/stock").needs(STOCK), MenuRow::new("/help")]);

const ID: Column<Id> = Column::new("id");
const NAME: Column<String> = Column::text("name", 60);
const OWNER: Column<Id> = Column::new("added_by");
const UNIT: Column<Option<Id>> = Column::new("unit").links_tenant(&TENANT_UNITS);
const CUSTOMERS: TenantTable = TenantTable::new("customers", &[&ID, &NAME, &OWNER, &UNIT]);
const OWNED: Records<Tenanted> = Records::new(CUSTOMERS, &ID)
    .owner(&OWNER)
    .unit(&UNIT)
    .shared();

const PASSWORD: &str = "mavi kedi dokuz tepe";

struct Site {
    guard: Guard,
    accounts: Accounts,
    tenants: Tenants,
    north: TenantDb,
    south: TenantDb,
    /// Gönderilen son davetin anahtarı.\
    /// The key of the last invitation that was sent.
    sent: Arc<Mutex<String>>,
}

fn setup() -> Actor {
    Actor::trusted(Who::job("setup"))
}

fn kind<T>(done: Result<T>) -> Kind {
    done.err().expect("reddedilir").kind()
}

fn keys(roles: &[&str]) -> Vec<String> {
    roles.iter().map(|one| (*one).to_owned()).collect()
}

impl Site {
    async fn person(&self, name: &str) -> Id {
        let new = NewAccount::new(format!("{name}@example.com"), name).password(PASSWORD);
        let added = self.accounts.add(&Who::job("setup"), new).await;
        added.expect("hesap eklenir")
    }

    /// Kuzeyde verilen rollerle bir üye.\
    /// A member in the north with the given roles.
    async fn member(&self, name: &str, roles: &[&str], unit: Option<Id>) -> (Id, Actor) {
        let id = self.person(name).await;
        let (guard, db) = (&self.guard, &self.north);
        guard
            .set_roles(db, &setup(), id, &keys(roles))
            .await
            .expect("rol verilir");
        guard
            .set_unit(db, &setup(), id, unit)
            .await
            .expect("birim verilir");
        (id, Actor::account(id))
    }

    async fn customer(&self, name: &str, owner: Id, unit: Option<Id>) -> Id {
        let id = Id::new();
        let add = CUSTOMERS.insert().set(&ID, id).set(&NAME, name);
        let add = add.set(&OWNER, owner).set(&UNIT, unit);
        self.north.run(&add).await.expect("müşteri eklenir");
        id
    }

    /// Kişinin bu izinle gördüğü müşteriler.\
    /// The customers the person sees with this permission.
    async fn seen(&self, actor: &Actor, permission: &Permission) -> Vec<String> {
        let grant = self.guard.allow(&self.north, actor, permission).await;
        let only = CUSTOMERS
            .select()
            .filter(grant.expect("izinli").only(&OWNED));
        let rows = self
            .north
            .read(&only.clone().up(&NAME))
            .await
            .expect("okunur");
        assert_eq!(
            self.north.count(&only).await.expect("sayılır"),
            rows.len() as u64
        );
        rows.iter().map(|row| row.get(&NAME)).collect()
    }
}

/// Neden: kararın üç koşulundan biri unutulursa kapalı modül çalışır veya başka kurumun rolü geçer. Nasıl:
/// rolü olmayan, modülü kapalı, tanımı olmayan ve başka kuruma ait dört istek denenir; rol geri alınınca
/// az önce izin verilen yazım da durur.\
/// Why: if one of the three conditions of the decision is forgotten a closed module runs or a role of another
/// tenant holds. How: four requests are tried, without a role, with the module closed, without a definition and of
/// another tenant; once the role is taken back a write that was allowed just before stops too.
async fn a_decision_needs_all_its_conditions(site: &Site) {
    let Site {
        guard,
        north,
        south,
        ..
    } = site;
    let (ada, actor) = site.member("ada", &["sales.reader"], None).await;
    guard
        .allow(north, &actor, &READ)
        .await
        .expect("rolü izin verir");
    assert_eq!(
        kind(guard.allow(north, &actor, &CHANGE).await),
        Kind::NotAllowed
    );
    assert_eq!(
        kind(guard.allow(south, &actor, &READ).await),
        Kind::NotAllowed
    );
    for who in [&actor, &setup()] {
        assert_eq!(
            kind(guard.allow(north, who, &UNKNOWN).await),
            Kind::Unexpected
        );
        assert_eq!(
            kind(guard.allow(north, who, &STOCK).await),
            Kind::NotAllowed
        );
    }
    // Kapalı modülün rolü verilemez; açılınca verilir, kapanınca verilmiş rol de geçmez.
    // A role of a closed module cannot be given; it can once the module is open, and a role that was given does not
    // hold either once it is closed.
    let both = keys(&["sales.reader", "store.keeper"]);
    let given = guard.set_roles(north, &setup(), ada, &both).await;
    assert_eq!(kind(given), Kind::InvalidInput);
    let open = async |open| guard.set_modules(north, &setup(), &[("store", open)]).await;
    open(true).await.expect("açılır");
    guard
        .set_roles(north, &setup(), ada, &both)
        .await
        .expect("verilir");
    guard
        .allow(north, &actor, &STOCK)
        .await
        .expect("modül açık");
    open(false).await.expect("kapanır");
    assert_eq!(
        kind(guard.allow(north, &actor, &STOCK).await),
        Kind::NotAllowed
    );
    let fixed = guard
        .set_modules(north, &setup(), &[("manage", false)])
        .await;
    assert_eq!(kind(fixed), Kind::InvalidInput);
    let own = guard.set_modules(north, &actor, &[("store", true)]).await;
    assert_eq!(kind(own), Kind::NotAllowed);

    // Ekran açıkken rolü geri alınan kişi, kararı yazımla aynı işte verildiği için yazamaz.
    // A person whose role was taken back while the screen was open cannot write, since the decision is made in the
    // same work as the writing.
    let (bora, writer) = site.member("bora", &["sales.clerk"], None).await;
    guard.allow(north, &writer, &CHANGE).await.expect("izinli");
    guard
        .set_roles(north, &setup(), bora, &keys(&["sales.reader"]))
        .await
        .expect("değişir");
    assert_eq!(
        kind(guard.begin(north, &writer, &CHANGE).await),
        Kind::NotAllowed
    );
}

/// Neden: rol verebilen kişi kendinde olmayanı verebilirse bir adımda yönetici olur. Nasıl: şef kendi
/// düzeyindeki rolü, geniş kapsamı, kendinde olmayan izni, kendi biriminin dışını ve kendinden güçlü kişiyi
/// dener; her biri reddedilir, altındakiler geçer.\
/// Why: if a person who can give roles can give what they do not have they become an administrator in one step.
/// How: the chief tries a role of their own level, a wide extent, a permission they do not have, what is outside
/// their own unit and a person stronger than themselves; each is refused and what is below passes.
async fn nobody_gives_more_than_they_have(site: &Site) {
    let Site { guard, north, .. } = site;
    let unit = async |name: &str, parent| {
        let added = guard.add_unit(north, &setup(), name, parent).await;
        added.expect("birim eklenir")
    };
    let sales = unit("Satış", None).await;
    let west = unit("Batı", Some(sales)).await;
    let store = unit("Depo", None).await;
    let (chief_id, chief) = site.member("sef", &["sales.chief"], Some(sales)).await;
    let cem = site.person("cem").await;
    let give = async |who: &Actor, roles: &[String]| guard.set_roles(north, who, cem, roles).await;
    for strong in ["sales.chief", "manage.administrator", "sales.reader"] {
        assert_eq!(
            kind(give(&chief, &keys(&[strong])).await),
            Kind::NotAllowed,
            "{strong}"
        );
    }
    give(&chief, &keys(&["sales.clerk"]))
        .await
        .expect("altındaki rol verilir");
    let place = async |unit| guard.set_unit(north, &chief, cem, unit).await;
    assert_eq!(kind(place(Some(store)).await), Kind::NotAllowed);
    place(Some(west))
        .await
        .expect("kendi biriminin altına konur");

    // Rol ve birim birlikte değişirken biri kabul edilmezse öteki de değişmez.
    // When the role and the unit change together and one is not accepted, the other does not change either.
    let both = async |roles: &[&str], unit| {
        guard
            .set_member(north, &chief, cem, &keys(roles), unit)
            .await
    };
    assert_eq!(
        kind(both(&["sales.clerk"], Some(store)).await),
        Kind::NotAllowed
    );
    assert_eq!(
        kind(both(&["sales.clerk", "sales.chief"], Some(sales)).await),
        Kind::NotAllowed
    );
    let all = guard.members(north).await.expect("okunur");
    let own = all.iter().find(|one| one.account == cem).expect("üye");
    assert_eq!((own.roles.len(), own.unit), (1, Some(west)));
    both(&["sales.clerk"], Some(sales)).await.expect("değişir");

    let add = async |level, gives: &[(&str, Extent)]| {
        let name = format!("Rol {}", Id::new());
        guard.add_role(north, &chief, &name, level, gives).await
    };
    let read = |extent| [("customers.read", extent)];
    assert_eq!(kind(add(50, &read(Extent::Own)).await), Kind::NotAllowed);
    assert_eq!(kind(add(30, &read(Extent::All)).await), Kind::NotAllowed);
    let export = [("customers.export", Extent::All)];
    assert_eq!(kind(add(30, &export).await), Kind::NotAllowed);
    assert_eq!(
        kind(add(30, &[("yok", Extent::All)]).await),
        Kind::InvalidInput
    );
    let role = add(30, &read(Extent::Own)).await.expect("rol eklenir");
    let key = role.to_string();

    // Rol başka birimdeki birine de verilmişse şef onu birim kapsamına genişletemez.
    // If the role is also given to someone in another unit the chief cannot widen it to the extent of a unit.
    let (dila, _) = site.member("dila", &[&key], Some(store)).await;
    let widen = async |who: &Actor| {
        guard
            .change_role(north, who, role, "Okuyan", 30, &read(Extent::Unit))
            .await
    };
    assert_eq!(kind(widen(&chief).await), Kind::NotAllowed);
    widen(&setup()).await.expect("sistem genişletir");
    assert_eq!(
        kind(guard.delete_role(north, &chief, role).await),
        Kind::InUse
    );
    guard
        .set_roles(north, &setup(), dila, &[])
        .await
        .expect("üyelik biter");
    guard
        .delete_role(north, &chief, role)
        .await
        .expect("silinir");

    // Şef, yöneticinin rolünü alamaz ve kendini yükseltemez.
    // The chief can neither take the role of the administrator nor raise themselves.
    let (boss, _) = site.member("mudur", &["manage.administrator"], None).await;
    let take = guard
        .set_roles(north, &chief, boss, &keys(&["sales.reader"]))
        .await;
    assert_eq!(kind(take), Kind::NotAllowed);
    let raise = guard
        .set_roles(north, &chief, chief_id, &keys(&["manage.administrator"]))
        .await;
    assert_eq!(kind(raise), Kind::NotAllowed);
    let out = guard.set_unit(north, &chief, chief_id, Some(store)).await;
    assert_eq!(kind(out), Kind::NotAllowed);
}

/// Neden: kapsam listeyi süzüp sayıyı veya tek kaydı unutursa kişi görmemesi gereken kaydın varlığını
/// öğrenir. Nasıl: iki birimde üç müşteri eklenir; her kişinin listesi, sayısı ve tek kayıttaki işi denenir,
/// ardından bir kayıt paylaşılır ve birim taşınır.\
/// Why: if the extent filters the list but forgets the count or a single record, a person learns of a record they
/// should not see. How: three customers are added in two units; the list, the count and the work on a single record
/// are tried for each person, then a record is shared and a unit is moved.
async fn records_outside_the_extent_are_not_seen(site: &Site) {
    let Site { guard, north, .. } = site;
    let unit = async |name: &str, parent| {
        let added = guard.add_unit(north, &setup(), name, parent).await;
        added.expect("birim eklenir")
    };
    let centre = unit("Merkez", None).await;
    let coast = unit("Kıyı", Some(centre)).await;
    let other = unit("Yayla", None).await;
    let (eda, clerk) = site.member("eda", &["sales.clerk"], Some(coast)).await;
    let (fuat, chief) = site.member("fuat", &["sales.chief"], Some(centre)).await;
    let (gul, far) = site.member("gul", &["sales.clerk"], Some(other)).await;
    let (_, reader) = site.member("hale", &["sales.reader"], None).await;
    let own = site.customer("Eda'nın", eda, Some(coast)).await;
    site.customer("Fuat'ın", fuat, Some(centre)).await;
    let hidden = site.customer("Gül'ün", gul, Some(other)).await;

    assert_eq!(site.seen(&clerk, &READ).await, ["Eda'nın"]);
    assert_eq!(site.seen(&chief, &READ).await, ["Eda'nın", "Fuat'ın"]);
    assert_eq!(site.seen(&far, &READ).await, ["Gül'ün"]);
    assert_eq!(site.seen(&reader, &READ).await.len(), 3);

    let rename = async |actor: &Actor, id| -> Result<()> {
        let (mut work, grant) = guard.begin(north, actor, &CHANGE).await?;
        let one = ID.is(id).and(grant.only(&OWNED));
        work.run(&CUSTOMERS.update(one).set(&NAME, "Eda'nın"))
            .await?;
        work.commit().await
    };
    rename(&chief, own).await.expect("birimin kaydı değişir");
    // Kapsam dışındaki kayıt, hiç olmayan kayıtla aynı yanıtı alır.
    // A record outside the extent gets the same answer as one that does not exist.
    assert_eq!(kind(rename(&chief, hidden).await), Kind::NotFound);
    assert_eq!(kind(rename(&chief, Id::new()).await), Kind::NotFound);

    // Kaydı yalnız giren kişi açar; okumaya açılan kayıt değiştirilemez.
    // Only the person who added the record opens it; a record opened for reading cannot be changed.
    let share = async |actor: &Actor, with, permissions: &[Permission]| {
        guard
            .share(north, actor, &OWNED, own, with, permissions)
            .await
    };
    assert_eq!(kind(share(&chief, gul, &[READ]).await), Kind::NotFound);
    assert_eq!(
        kind(share(&clerk, Id::new(), &[READ]).await),
        Kind::NotFound
    );
    assert_eq!(kind(share(&clerk, gul, &[EXPORT]).await), Kind::NotAllowed);
    share(&clerk, gul, &[READ]).await.expect("paylaşılır");
    assert_eq!(site.seen(&far, &READ).await, ["Eda'nın", "Gül'ün"]);
    assert_eq!(kind(rename(&far, own).await), Kind::NotFound);
    share(&clerk, gul, &[CHANGE]).await.expect("değişir");
    rename(&far, own).await.expect("paylaşılan kayıt değişir");
    assert_eq!(site.seen(&far, &READ).await, ["Gül'ün"]);
    let shares = guard
        .shares(north, &clerk, &OWNED, own)
        .await
        .expect("okunur");
    assert_eq!((shares.len(), shares[0].account), (1, gul));
    share(&clerk, gul, &[]).await.expect("biter");
    assert_eq!(kind(rename(&far, own).await), Kind::NotFound);

    // Taşınan birimin kayıtları yeni üst birimle birlikte görünür.
    // The records of a unit that was moved are seen with its new unit above.
    let under = guard
        .change_unit(north, &setup(), centre, "Merkez", Some(coast))
        .await;
    assert_eq!(kind(under), Kind::InvalidInput);
    guard
        .change_unit(north, &setup(), coast, "Kıyı", Some(other))
        .await
        .expect("taşınır");
    assert_eq!(site.seen(&chief, &READ).await, ["Fuat'ın"]);
    assert_eq!(site.seen(&far, &READ).await, ["Eda'nın", "Gül'ün"]);
    assert_eq!(
        kind(guard.delete_unit(north, &setup(), coast).await),
        Kind::InUse
    );
    let same = guard.add_unit(north, &setup(), "Merkez", None).await;
    assert_eq!(kind(same), Kind::AlreadyExists);
}

/// Neden: üyelik ile roller ayrılırsa kişi kuruma girer ama hiçbir şey göremez ya da rolü gittiği hâlde
/// oturumu sürer. Nasıl: kişi rolle davet edilir, kabul edip girer; rolü alınınca oturumu kapanır ve başka
/// kurumun oturumu burada geçmez.\
/// Why: if membership and roles drift apart a person enters the tenant but sees nothing, or their session goes on
/// though their role is gone. How: a person is invited with a role, accepts and signs in; once the role is taken
/// their session closes, and a session of another tenant does not hold here.
async fn membership_is_the_roles(site: &Site) {
    let Site {
        guard,
        accounts,
        north,
        south,
        tenants,
        sent,
    } = site;
    let (_, chief) = site.member("isil", &["sales.chief"], None).await;
    let invite = async |roles: &[&str]| {
        let email = "jale@example.com";
        guard
            .invite(north, &chief, email, "tr", &keys(roles), None)
            .await
    };
    assert_eq!(
        kind(invite(&["manage.administrator"]).await),
        Kind::NotAllowed
    );
    assert_eq!(kind(invite(&[]).await), Kind::InvalidInput);
    invite(&["sales.clerk"]).await.expect("davet edilir");
    let waiting = guard.invitations(north).await.expect("okunur");
    assert_eq!(waiting[0].roles, ["sales.clerk"]);
    let key = sent.lock().expect("kilit").clone();
    let jale = accounts
        .accept_with_password(&key, "Jale", "tr", PASSWORD)
        .await;
    let jale = jale.expect("kabul edilir");
    let all = guard.members(north).await.expect("okunur");
    let own = all.iter().find(|one| one.account == jale).expect("üye");
    assert_eq!(own.roles, ["sales.clerk"]);
    assert!(guard.invitations(north).await.expect("okunur").is_empty());

    let visit = Visit::new("203.0.113.7", "Firefox, Linux");
    let place = Place::Tenant(north.tenant().id());
    let next = accounts
        .password("jale@example.com", PASSWORD, place, &visit)
        .await;
    let Next::Open(opened) = next.expect("girer") else {
        panic!("oturum açılmalı");
    };
    let actor = Actor::session(&opened.session);
    guard.allow(north, &actor, &READ).await.expect("rolü geçer");
    // Kişinin güneyde de rolü var; kuzeyin oturumu yine de orada geçmez.
    // The person has a role in the south too; still the session of the north does not hold there.
    guard
        .set_roles(south, &setup(), jale, &keys(&["sales.reader"]))
        .await
        .expect("verilir");
    assert_eq!(
        kind(guard.allow(south, &actor, &READ).await),
        Kind::NotAllowed
    );
    guard
        .allow(south, &Actor::account(jale), &READ)
        .await
        .expect("rolü geçer");

    guard
        .set_roles(north, &chief, jale, &[])
        .await
        .expect("üyelik biter");
    assert_eq!(
        kind(accounts.session(opened.access.reveal()).await),
        Kind::SignInRequired
    );
    let left = accounts.tenants_of(jale).await.expect("okunur");
    assert_eq!(left.len(), 1);
    let again = tenants
        .open(Across::Record(left[0].id()))
        .await
        .expect("açılır");
    assert_eq!(again.owner(), south.owner());
    let gone = guard
        .set_roles(north, &chief, Id::new(), &keys(&["sales.clerk"]))
        .await;
    assert_eq!(kind(gone), Kind::NotFound);
    let entries = north.read(&Trail::new().entries()).await.expect("okunur");
    let given =
        |one: &Entry| one.subject == "turevia_tenant_given_roles" && one.action == "deleted";
    assert!(entries.iter().map(Entry::from).any(|one| given(&one)));
}

fn names(menu: &[MenuPlace]) -> Vec<&str> {
    let all = menu.iter();
    all.flat_map(|one| std::iter::once(one.name.as_str()).chain(names(&one.rows)))
        .collect()
}

/// Neden: menüde görünen satır kişinin açamadığı yere götürürse menü yanıltır; yöneticinin düzeni de yeni
/// satır eklenince bozulmamalıdır. Nasıl: aynı menü farklı izinlerle okunur, yönetici sırayı, açıklığı ve izni
/// değiştirir.\
/// Why: if a row seen in the menu leads to a place the person cannot open, the menu misleads; and the order of the
/// administrator must not break when a new row is added. How: the same menu is read with different permissions and
/// the administrator changes the order, the openness and the permission.
async fn the_menu_follows_the_permissions(site: &Site) {
    let Site { guard, south, .. } = site;
    let kemal = site.person("kemal").await;
    let (setup, actor) = (setup(), Actor::account(kemal));
    guard
        .set_roles(south, &setup, kemal, &keys(&["sales.reader"]))
        .await
        .expect("verilir");
    let menu = async |who: &Actor| {
        let rights = guard.rights(south, who).await.expect("okunur");
        guard.menu(south, &rights).await.expect("okunur")
    };
    assert_eq!(names(&menu(&actor).await), ["sales", "/customers"]);
    guard
        .set_modules(south, &setup, &[("store", true)])
        .await
        .expect("açılır");
    assert_eq!(names(&menu(&actor).await), ["sales", "/customers", "/help"]);
    assert_eq!(
        menu(&setup)
            .await
            .iter()
            .map(|one| 1 + one.rows.len())
            .sum::<usize>(),
        5
    );

    let wanted = [
        MenuChange::new("/help"),
        MenuChange::new("/stock").needs("customers.read"),
        MenuChange::new("/export"),
        MenuChange::new("sales"),
        MenuChange::new("/customers").closed(),
    ];
    assert_eq!(
        kind(guard.set_menu(south, &actor, &wanted).await),
        Kind::NotAllowed
    );
    guard
        .set_menu(south, &setup, &wanted)
        .await
        .expect("yazılır");
    assert_eq!(names(&menu(&actor).await), ["/help", "/stock"]);
    let lines = guard.menu_lines(south).await.expect("okunur");
    let lines: Vec<_> = lines
        .iter()
        .map(|one| (one.name.as_str(), one.is_open, one.needs.is_some()))
        .collect();
    let changed = [
        ("/help", true, false),
        ("/stock", true, true),
        ("sales", true, false),
        ("/export", true, false),
        ("/customers", false, false),
    ];
    assert_eq!(lines, changed);
    // Menüde görünmek izin vermez.
    // Being seen in the menu does not give a permission.
    assert_eq!(
        kind(guard.allow(south, &actor, &STOCK).await),
        Kind::NotAllowed
    );
    let wrong = [MenuChange::new("/help").needs("yok")];
    assert_eq!(
        kind(guard.set_menu(south, &setup, &wrong).await),
        Kind::InvalidInput
    );
}

/// Neden: ekran ile sunucu formu ayrı ayrı kurarsa ekranda yazılan başka kaydedilir; yönetemediği bölümün
/// kayıtlarını gören kişi de kurumun üyelerini öğrenir. Nasıl: yönetici her bölümü sunucudan alır, yazıya çevirip
/// okur, formu doldurup kaydeder; okuyan rolündeki kişi hiçbir bölümü açamaz.\
/// Why: if the screen and the server build the form separately, something else than what was written on the screen is
/// saved; and a person who sees the records of a part they cannot manage learns the members of the tenant. How: the
/// administrator takes each part from the server, turns it into text and reads it, fills in the form and saves; a
/// person with the role of a reader can open no part.
async fn the_screens_save_what_they_show(site: &Site) {
    let Site { guard, south, .. } = site;
    let person = async |name: &str, role: &str| {
        let id = site.person(name).await;
        guard
            .set_roles(south, &setup(), id, &keys(&[role]))
            .await
            .expect("verilir");
        (id.to_string(), Actor::account(id))
    };
    let (_, boss) = person("leyla", "manage.administrator").await;
    let (mert, reader) = person("mert", "sales.reader").await;
    let book = async |part| {
        let sent = guard
            .book(south, &boss, part)
            .await
            .expect("okunur")
            .write();
        Book::read(&sent).expect("yazı okunur")
    };
    for part in [
        Part::Modules,
        Part::Roles,
        Part::Members,
        Part::Units,
        Part::Menu,
    ] {
        assert_eq!(
            kind(guard.book(south, &reader, part).await),
            Kind::NotAllowed
        );
    }
    assert_eq!(
        kind(guard.book(south, &boss, Part::Modules).await),
        Kind::NotAllowed
    );
    let save = async |part, book: &Book, id: Option<&str>, mut form: Form| {
        let Submit::Ready(values) = form.submit() else {
            panic!("form doğru olmalı");
        };
        guard.save(south, &boss, part, book, id, &values).await
    };
    let tell = |_: Told<'_>| None;

    let roles = book(Part::Roles).await;
    assert_eq!(roles.highest, 99);
    let mut form = roles.role_screen(None, &Locale::TURKISH, tell).form;
    form.write("name", "Satış uzmanı");
    form.write("level", "30");
    form.choose("permission:customers.read", Some("unit"));
    save(Part::Roles, &roles, None, form)
        .await
        .expect("rol eklenir");
    let roles = book(Part::Roles).await;
    let role = roles
        .roles
        .iter()
        .find(|one| one.name.is_some())
        .expect("rol")
        .clone();
    let gives = [("customers.read".to_owned(), Extent::Unit)];
    assert_eq!((role.level, role.gives.as_slice()), (30, &gives[..]));

    let units = book(Part::Units).await;
    let mut form = units.unit_screen(None, &Locale::TURKISH).form;
    form.write("name", "Liman");
    save(Part::Units, &units, None, form)
        .await
        .expect("birim eklenir");

    let members = book(Part::Members).await;
    // Yönetici kendi düzeyindeki rolü veremez; ekran onu seçenek olarak göstermez.
    // The administrator cannot give a role of their own level; the screen does not show it as an option.
    assert!(!members.givable.contains(&"manage.administrator".to_owned()));
    let unit = members
        .units
        .iter()
        .find(|one| one.name == "Liman")
        .expect("birim");
    let own = members
        .members
        .iter()
        .find(|one| one.account == mert)
        .expect("üye");
    assert_eq!(own.email, "mert@example.com");
    let mut form = members
        .member_screen(Some(own), &Locale::TURKISH, tell)
        .form;
    form.choose_all("roles", [role.key.clone()]);
    form.choose("unit", Some(&unit.id));
    save(Part::Members, &members, Some(&mert), form)
        .await
        .expect("üye değişir");
    let mut form = members.member_screen(None, &Locale::TURKISH, tell).form;
    form.write("email", "nil@example.com");
    form.choose_all("roles", [role.key.clone()]);
    save(Part::Members, &members, None, form)
        .await
        .expect("davet edilir");
    let members = book(Part::Members).await;
    let own = members
        .members
        .iter()
        .find(|one| one.account == mert)
        .expect("üye");
    assert_eq!(
        (&own.roles, &own.unit),
        (&vec![role.key.clone()], &Some(unit.id.clone()))
    );
    assert_eq!(members.invites[0].email, "nil@example.com");
    let used = guard.remove(south, &boss, Part::Roles, &role.key).await;
    assert_eq!(kind(used), Kind::InUse);
    guard
        .remove(south, &boss, Part::Members, &mert)
        .await
        .expect("üyelik biter");

    let mut menu = book(Part::Menu).await;
    let mut screen = menu.menu_screen(&Locale::TURKISH, tell);
    let last = menu
        .menu
        .iter()
        .rfind(|one| one.section.is_none())
        .expect("satır");
    let last = last.name.clone();
    let can_rise = |screen: &Screen| {
        let mut rows = screen.groups[0].settings.iter();
        rows.any(|one| one.name == last && one.moves.is_some_and(|(up, _)| up))
    };
    while can_rise(&screen) {
        menu.move_row(&mut screen, &last, true, tell);
    }
    save(Part::Menu, &menu, None, screen.form)
        .await
        .expect("menü yazılır");
    assert_eq!(book(Part::Menu).await.menu[0].name, last);
    let own = guard.own_access(south, &boss).await.expect("okunur");
    assert!(own.has("manage.roles") && !own.has("manage.modules"));
}

fn empty() -> Schema {
    Schema::new("empty", &[])
}

async fn suite(test: TestDatabase) {
    let db: Db = test.clone();
    turevia_audit::schema()
        .upgrade(&db)
        .await
        .expect("iz tabloları");
    turevia_account::schema()
        .upgrade(&db)
        .await
        .expect("hesap tabloları");
    let tenants = Tenants::shared(&db);
    let access = turevia_access::tenant_schema();
    let customers = Schema::after("customers", &[&access], &[&CUSTOMERS]);
    for schema in [turevia_audit::tenant_schema(), access, customers] {
        for one in tenants.upgrade(&schema).await.expect("kurum tabloları") {
            one.done.expect("kurulur");
        }
    }
    let open = async |address: &str| {
        let tenant = tenants.add(address, address).await.expect("kurum eklenir");
        tenants
            .open(Across::Record(tenant.id()))
            .await
            .expect("açılır")
    };
    let (north, south) = (open("kuzey").await, open("guney").await);
    let sent = Arc::new(Mutex::new(String::new()));
    let out = Arc::clone(&sent);
    let accounts = Accounts::new(&db)
        .tenants(&tenants)
        .sends(move |message: Message| {
            if let About::Invite { key, .. } = &message.about {
                key.reveal().clone_into(&mut out.lock().expect("kilit"));
            }
            async { Ok(()) }
        });
    let guard = Guard::new(&[SALES, STORE, MANAGE]).edited_menu();
    let (guard, accounts) = guard.with_tenants(accounts, &tenants);
    let site = Site {
        guard,
        accounts,
        tenants,
        north,
        south,
        sent,
    };
    a_decision_needs_all_its_conditions(&site).await;
    nobody_gives_more_than_they_have(&site).await;
    records_outside_the_extent_are_not_seen(&site).await;
    membership_is_the_roles(&site).await;
    the_menu_follows_the_permissions(&site).await;
    the_screens_save_what_they_show(&site).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn sqlite() {
    suite(TestDatabase::memory(&empty()).await).await;
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "TUREVIA_TEST_POSTGRES ister"]
async fn postgres() {
    server("TUREVIA_TEST_POSTGRES").await;
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "TUREVIA_TEST_SQLSERVER ister"]
async fn sqlserver() {
    server("TUREVIA_TEST_SQLSERVER").await;
}

async fn server(name: &str) {
    let address = std::env::var(name).expect("sunucunun adresi verilmeli");
    suite(TestDatabase::server(&address, &empty()).await).await;
}

/// Web sunucusu işleri iş parçacıkları arasında taşır; bu derlenmezse orada kullanılamaz.\
/// A web server moves its work between threads; if this does not compile it cannot be used there.
#[allow(dead_code, clippy::manual_async_fn)]
fn is_send(guard: Guard, db: TenantDb) -> impl Future<Output = Result<()>> + Send {
    async move {
        let actor = setup();
        guard.set_roles(&db, &actor, Id::new(), &[]).await?;
        guard.invite(&db, &actor, "", "", &[], None).await?;
        let (work, _) = guard.begin(&db, &actor, &READ).await?;
        work.commit().await
    }
}
