//! Roller ve kişilere verilmeleri.\
//! The roles and giving them to people.

use std::collections::BTreeMap;

use turevia_audit::AuditedWork;
use turevia_db::{Access, Error, Id, Result, Scope, Together};
use turevia_validation::{Code, Kind};

use crate::guard::{Plain, Reads, Weight, denied};
use crate::table::{
    ABOVE, ACCOUNT, BELOW, EXTENT, ID, LEVEL, NAME, PERMISSION, ROLE, ROLE_ID, UNIT, given, placed,
    role_gives, roles, shares, tree, units,
};
use crate::{Actor, Extent, Guard, Rights, Role, manage};

/// Kurumun bir üyesi.\
/// A member of the tenant.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Member {
    /// Hesabı.\
    /// Their account.
    pub account: Id,
    /// Rollerinin anahtarları.\
    /// The keys of their roles.
    pub roles: Vec<String>,
    /// Birimi.\
    /// Their unit.
    pub unit: Option<Id>,
}

impl Guard {
    /// Kurumda verilebilen roller: açık modüllerin hazır rolleri ve kurumun kendi rolleri, düzeyi yüksek olan
    /// önde.\
    /// The roles that can be given in the tenant: the ready roles of the open modules and the roles of the tenant
    /// itself, the higher level first.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn roles<A: Access>(&self, db: &A) -> Result<Vec<Role>> {
        let open = self.open_in(&mut Plain(db)).await?;
        let ready = self.modules.iter().filter(|one| open.contains(&one.name));
        let ready = ready.flat_map(|module| module.roles).map(|role| {
            let gives = if role.everything {
                self.every(&open)
            } else {
                let gives = role.gives.iter();
                gives
                    .map(|one| (one.permission.name(), one.extent))
                    .collect()
            };
            Role {
                key: role.name.to_owned(),
                name: None,
                level: role.level,
                gives: gives
                    .into_iter()
                    .map(|(one, extent)| (one.to_owned(), extent))
                    .collect(),
            }
        });
        let mut all: Vec<Role> = ready.collect();
        let mut gives: BTreeMap<Id, Vec<(String, Extent)>> = BTreeMap::new();
        for row in db
            .read(&role_gives::<A::Scope>().select().up(&PERMISSION))
            .await?
        {
            if let Ok(extent) = row.get(&EXTENT).parse() {
                let own = gives.entry(row.get(&ROLE_ID)).or_default();
                own.push((row.get(&PERMISSION), extent));
            }
        }
        for row in db.read(&roles::<A::Scope>().select().up(&NAME)).await? {
            let id = row.get(&ID);
            all.push(Role {
                key: id.to_string(),
                name: Some(row.get(&NAME)),
                level: u32::try_from(row.get(&LEVEL)).unwrap_or_default(),
                gives: gives.remove(&id).unwrap_or_default(),
            });
        }
        all.sort_by_key(|one| std::cmp::Reverse(one.level));
        Ok(all)
    }

    /// Kurumun kendi rolünü ekler ve numarasını verir. Kişi yalnız kendi düzeyinin altında bir rol ekleyebilir
    /// ve ona yalnız kendinde olan izinleri, kendi kapsamını aşmadan koyabilir.\
    /// Adds a role of the tenant itself and gives its number. A person can add only a role below their own level
    /// and put into it only the permissions they have themselves, without going beyond their own extent.
    ///
    /// # Errors
    ///
    /// Kişi rolleri yönetemiyorsa, düzey veya izin kendisininkini aşıyorsa “izin yok” hatası; ad boşsa, başka
    /// rolde varsa veya izin tanımlı değilse de hata.\
    /// A “not allowed” error if the person cannot manage roles or the level or a permission goes beyond their own;
    /// also an error if the name is empty or of another role or a permission is not defined.
    pub async fn add_role<A: Access>(
        &self,
        db: &A,
        actor: &Actor,
        name: &str,
        level: u32,
        gives: &[(&str, Extent)],
    ) -> Result<Id> {
        let (mut work, rights) = self.manage(db, actor, &manage::ROLES).await?;
        let gives = self.read_gives(gives)?;
        self.below(&rights, level)?;
        Tree::default().may_give(&rights, &gives, None)?;
        let id = Id::new();
        let add = roles::<A::Scope>().insert().set(&ID, id);
        work.run(&add.set(&NAME, named(name)?).set(&LEVEL, i64::from(level)))
            .await?;
        for (permission, extent) in gives {
            work.run(&give(id, permission, extent)).await?;
        }
        work.commit().await?;
        Ok(id)
    }

    /// Kurumun kendi rolünün adını, düzeyini ve izinlerini değiştirir. Hazır roller değiştirilemez. Kişi, rolde
    /// zaten duran ama kendinde olmayan izni kaldırabilir, ekleyemez.\
    /// Changes the name, the level and the permissions of a role of the tenant itself. Ready roles cannot be
    /// changed. A person can take out a permission that is already in the role and that they do not have
    /// themselves, but cannot add one.
    ///
    /// # Errors
    ///
    /// [`add_role`](Self::add_role) gibi; rol yoksa “bulunamadı”, rolün şimdiki düzeyi kişininkinden alçak
    /// değilse “izin yok” hatası.\
    /// Like [`add_role`](Self::add_role); a “not found” error if there is no such role and a “not allowed” error
    /// if the present level of the role is not below that of the person.
    pub async fn change_role<A: Access>(
        &self,
        db: &A,
        actor: &Actor,
        role: Id,
        name: &str,
        level: u32,
        gives: &[(&str, Extent)],
    ) -> Result<()> {
        let (mut work, rights) = self.manage(db, actor, &manage::ROLES).await?;
        let gives = self.read_gives(gives)?;
        self.below(&rights, own_level(&mut work, role).await?)?;
        self.below(&rights, level)?;
        let table = role_gives::<A::Scope>();
        let old = work.read(&table.select().filter(ROLE_ID.is(role))).await?;
        let old: Vec<(String, Option<Extent>)> = old
            .iter()
            .map(|row| (row.get(&PERMISSION), row.get(&EXTENT).parse().ok()))
            .collect();
        let wider = |(name, extent): &&(&'static str, Extent)| {
            let before = old.iter().find(|(one, _)| one == name);
            before.and_then(|(_, extent)| *extent) < Some(*extent)
        };
        let wider: Vec<_> = gives.iter().filter(wider).copied().collect();
        // Birim kapsamı, rolü taşıyan her kişide kendi birimi demektir; hepsi denetlenir.
        // The extent of a unit means the own unit of every person who has the role; all of them are checked.
        if !wider.is_empty() {
            let tree = Tree::read(&mut work).await?;
            tree.may_give(&rights, &wider, None)?;
            for account in holders(&mut work, &role.to_string()).await? {
                let unit = unit_of(&mut work, account).await?;
                tree.may_give(&rights, &wider, unit)?;
            }
        }
        let change = roles::<A::Scope>().update(ID.is(role));
        let change = change
            .set(&NAME, named(name)?)
            .set(&LEVEL, i64::from(level));
        work.run(&change).await?;
        for (one, _) in &old {
            if !gives.iter().any(|(name, _)| name == one) {
                let gone = ROLE_ID.is(role).and(PERMISSION.is(one.as_str()));
                work.run(&table.delete(gone)).await?;
            }
        }
        for (name, extent) in gives {
            match old.iter().find(|(one, _)| one == name) {
                None => work.run(&give(role, name, extent)).await?,
                Some((_, before)) if *before != Some(extent) => {
                    let one = table.update(ROLE_ID.is(role).and(PERMISSION.is(name)));
                    work.run(&one.set(&EXTENT, extent.id())).await?
                }
                Some(_) => continue,
            };
        }
        work.commit().await
    }

    /// Kurumun kendi rolünü siler.\
    /// Deletes a role of the tenant itself.
    ///
    /// # Errors
    ///
    /// Rol bir kişideyse “kullanımda”, yoksa “bulunamadı”, düzeyi kişininkinden alçak değilse “izin yok”
    /// hatası.\
    /// An “in use” error if someone has the role, a “not found” error if there is none and a “not allowed” error
    /// if its level is not below that of the person.
    pub async fn delete_role<A: Access>(&self, db: &A, actor: &Actor, role: Id) -> Result<()> {
        let (mut work, rights) = self.manage(db, actor, &manage::ROLES).await?;
        self.below(&rights, own_level(&mut work, role).await?)?;
        if !holders(&mut work, &role.to_string()).await?.is_empty() {
            return Err(Error::new(Kind::InUse, "someone has the role"));
        }
        work.run(&role_gives::<A::Scope>().delete_all(ROLE_ID.is(role)))
            .await?;
        work.run(&roles::<A::Scope>().delete(ID.is(role))).await?;
        work.commit().await
    }

    /// Kurumun üyeleri; rolü olmayan hesap üye değildir.\
    /// The members of the tenant; an account without a role is not a member.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn members<A: Access>(&self, db: &A) -> Result<Vec<Member>> {
        let placed = db.read(&placed::<A::Scope>().select()).await?;
        let places = placed.iter().map(|row| (row.get(&ACCOUNT), row.get(&UNIT)));
        let places: BTreeMap<Id, Id> = places.collect();
        let mut all: Vec<Member> = Vec::new();
        for row in db
            .read(&given::<A::Scope>().select().up(&ACCOUNT).up(&ROLE))
            .await?
        {
            let (account, role) = (row.get(&ACCOUNT), row.get(&ROLE));
            match all.last_mut().filter(|one| one.account == account) {
                Some(one) => one.roles.push(role),
                None => all.push(Member {
                    account,
                    roles: vec![role],
                    unit: places.get(&account).copied(),
                }),
            }
        }
        Ok(all)
    }

    /// Kişinin kurumdaki rollerini verilenlerle değiştirir; ilk rol kişiyi üye yapar, boş liste üyeliğini
    /// bitirir ve oturumlarını kapatır. Kişi yalnız kendi düzeyinin altındaki rolleri verip alabilir, kendi
    /// düzeyindeki veya üstündeki birinin rollerine dokunamaz ve rolün izinleri kendisininkini aşamaz.\
    /// Replaces the roles of a person in the tenant with the given ones; the first role makes the person a member,
    /// an empty list ends the membership and closes their sessions. A person can give and take only the roles
    /// below their own level, cannot touch the roles of someone of their own level or above, and the permissions
    /// of a role cannot go beyond their own.
    ///
    /// # Errors
    ///
    /// Bu kurallardan biri tutmazsa “izin yok” hatası; rol yoksa veya modülü kapalıysa “geçersiz girdi”,
    /// hesap yoksa “bulunamadı” hatası.\
    /// A “not allowed” error if one of these rules does not hold; an “invalid input” error if there is no such role
    /// or its module is closed and a “not found” error if there is no such account.
    pub async fn set_roles<A: Access>(
        &self,
        db: &A,
        actor: &Actor,
        account: Id,
        wanted: &[String],
    ) -> Result<()> {
        self.write_member(db, actor, account, Some(wanted), None)
            .await
    }

    /// Kişinin rollerini ve birimini birlikte değiştirir; biri kabul edilmezse ikisi de değişmez.\
    /// Changes the roles and the unit of a person together; if one is not accepted neither changes.
    ///
    /// # Errors
    ///
    /// [`set_roles`](Self::set_roles) ve [`set_unit`](Self::set_unit) gibi.\
    /// Like [`set_roles`](Self::set_roles) and [`set_unit`](Self::set_unit).
    pub async fn set_member<A: Access>(
        &self,
        db: &A,
        actor: &Actor,
        account: Id,
        roles: &[String],
        unit: Option<Id>,
    ) -> Result<()> {
        let unit = UnitChange(unit);
        self.write_member(db, actor, account, Some(roles), Some(unit))
            .await
    }

    /// Kişinin rollerini, birimini veya ikisini yazar; verilmeyen olduğu gibi kalır. Bütün denetimler
    /// kişinin yeni birimiyle yapılır.\
    /// Writes the roles of a person, their unit or both; what is not given stays as it is. All checks are made with
    /// the new unit of the person.
    pub(crate) async fn write_member<A: Access>(
        &self,
        db: &A,
        actor: &Actor,
        account: Id,
        wanted: Option<&[String]>,
        place: Option<UnitChange>,
    ) -> Result<()> {
        #[cfg(feature = "account")]
        if let (Some(accounts), Some(_)) = (&self.accounts, wanted) {
            accounts.account(account).await?;
        }
        let (mut work, rights) = self.manage(db, actor, &manage::MEMBERS).await?;
        let open = rights.open.clone();
        let target = self.load_person(&mut work, account, open).await?;
        if wanted.is_none() && !target.is_member() {
            return Err(Error::new(Kind::NotFound, "there is no such member"));
        }
        let wanted = wanted.unwrap_or(&target.roles);
        let unit = match place {
            _ if wanted.is_empty() => None,
            Some(UnitChange(unit)) => unit,
            None => target.unit,
        };
        let gone: Vec<_> = target
            .roles
            .iter()
            .filter(|one| !wanted.contains(one))
            .collect();
        let mut new: Vec<&String> = Vec::new();
        for role in wanted {
            if !target.roles.contains(role) && !new.contains(&role) {
                new.push(role);
            }
        }
        let moved = unit != target.unit;
        if rights.account != Some(account) && (moved || !gone.is_empty() || !new.is_empty()) {
            self.under(&rights, target.level)?;
        }
        let tree = Tree::read(&mut work).await?;
        let table = given::<A::Scope>();
        for role in gone {
            let weight = self
                .weigh(&mut work, std::slice::from_ref(role), &rights.open)
                .await?;
            self.under(&rights, weight.level)?;
            work.run(&table.delete(ACCOUNT.is(account).and(ROLE.is(role.as_str()))))
                .await?;
        }
        for role in &new {
            self.may_take(&mut work, &rights, &tree, role, unit).await?;
            let add = table.insert().set(&ACCOUNT, account);
            work.run(&add.set(&ROLE, (*role).clone())).await?;
        }
        let own = ACCOUNT.is(account);
        if let (true, Some(unit)) = (moved, unit) {
            if !is_unit(&mut work, unit).await? {
                return Err(not_accepted("unit"));
            }
            if !rights.trusted {
                // Kişide kalan rollerin birim kapsamı yeni birimde geçer; değiştiren orayı da görebilmelidir.
                // The unit extent of the roles that stay holds in the new unit; the one who changes it must be able
                // to see that place too.
                let kept: Vec<_> = target
                    .roles
                    .iter()
                    .filter(|one| wanted.contains(one))
                    .cloned()
                    .collect();
                let kept = self.weigh(&mut work, &kept, &rights.open).await?;
                tree.may_give(&rights, &kept.gives, Some(unit))?;
            }
            let places = placed::<A::Scope>();
            let write = match target.unit {
                Some(_) => places.update(own.clone()),
                None => places.insert().set(&ACCOUNT, account),
            };
            work.run(&write.set(&UNIT, unit)).await?;
        } else if moved {
            work.run(&placed::<A::Scope>().delete(own.clone())).await?;
        }
        if wanted.is_empty() {
            work.run(&shares::<A::Scope>().delete_all(own)).await?;
        }
        let is_member = !wanted.is_empty();
        work.commit().await?;
        #[cfg(feature = "account")]
        self.follow(&actor.who, db.owner(), account, is_member)
            .await?;
        #[cfg(not(feature = "account"))]
        let _ = is_member;
        Ok(())
    }

    /// Rol verilebilir mi: rol vardır, modülü açıktır, düzeyi alçaktır ve izinleri verenin izinlerini aşmaz.\
    /// Can the role be given: there is such a role, its module is open, its level is lower and its permissions do
    /// not go beyond those of the giver.
    pub(crate) async fn may_take<R: Reads>(
        &self,
        from: &mut R,
        rights: &Rights,
        tree: &Tree,
        role: &str,
        unit: Option<Id>,
    ) -> Result<()> {
        let exists = match role.parse::<Id>() {
            Ok(id) => {
                let one = roles::<R::Scope>().select().filter(ID.is(id));
                !from.rows(&one).await?.is_empty()
            }
            Err(_) => {
                let found = self.ready(role);
                found.is_some_and(|(module, _)| rights.open.contains(&module.name))
            }
        };
        if !exists {
            return Err(not_accepted("roles"));
        }
        let Weight {
            level,
            everything,
            gives,
        } = self.weigh(from, &[role.to_owned()], &rights.open).await?;
        self.under(rights, level)?;
        if everything && !rights.everything {
            return Err(denied("a role with every permission"));
        }
        tree.may_give(rights, &gives, unit)
    }

    /// Verilen düzey kişininkinden alçak mı?\
    /// Is the given level below that of the person?
    fn below(&self, rights: &Rights, level: u32) -> Result<()> {
        if level == 0 {
            return Err(not_accepted("level"));
        }
        self.under(rights, level)
    }

    #[allow(clippy::unused_self)]
    pub(crate) fn under(&self, rights: &Rights, level: u32) -> Result<()> {
        if rights.trusted || level < rights.level {
            return Ok(());
        }
        Err(denied("a role of this level"))
    }

    /// İzin adlarını tanımlarıyla eşleştirir.\
    /// Matches the names of permissions with their definitions.
    fn read_gives(&self, gives: &[(&str, Extent)]) -> Result<Vec<(&'static str, Extent)>> {
        let mut all: Vec<(&'static str, Extent)> = Vec::new();
        for (name, extent) in gives {
            let found = self.find(name).map(|(_, permission)| permission);
            let found = found.filter(|one| one.extents().any(|own| own == *extent));
            let found = found.ok_or_else(|| not_accepted("permissions"))?;
            if all.iter().any(|(one, _)| *one == found.name()) {
                return Err(not_accepted("permissions"));
            }
            all.push((found.name(), *extent));
        }
        Ok(all)
    }
}

/// Kişinin geçeceği birim; `None` birimden çıkarır.\
/// The unit the person goes to; `None` takes them out of it.
pub(crate) struct UnitChange(pub Option<Id>);

/// Hangi birimin hangisinin altında olduğu; kapsam karşılaştırması için.\
/// Which unit is below which; for comparing extents.
#[derive(Debug, Default)]
pub(crate) struct Tree(Vec<(Id, Id)>);

impl Tree {
    pub(crate) async fn read<R: Reads>(from: &mut R) -> Result<Self> {
        let rows = from.rows(&tree::<R::Scope>().select()).await?;
        Ok(Self(
            rows.iter()
                .map(|row| (row.get(&ABOVE), row.get(&BELOW)))
                .collect(),
        ))
    }

    /// İzinler verenin izinlerini aşmıyor mu? `unit`, izinleri alacak kişinin birimidir.\
    /// Do the permissions not go beyond those of the giver? `unit` is the unit of the person who will have them.
    pub(crate) fn may_give(
        &self,
        rights: &Rights,
        gives: &[(&'static str, Extent)],
        unit: Option<Id>,
    ) -> Result<()> {
        if rights.trusted {
            return match gives.iter().find(|(name, _)| rights.extent(name).is_none()) {
                // Kapalı modülün izni verilmez.
                // A permission of a closed module is not given.
                Some(_) => Err(not_accepted("permissions")),
                None => Ok(()),
            };
        }
        let fits = |(name, extent): &(&'static str, Extent)| match (rights.extent(name), extent) {
            (None, _) => false,
            (Some(Extent::All), _) | (_, Extent::Own) => true,
            (Some(Extent::Unit), Extent::Unit) => unit.is_none_or(|unit| {
                let own = rights.unit;
                own.is_some_and(|own| self.0.contains(&(own, unit)))
            }),
            _ => false,
        };
        match gives.iter().find(|one| !fits(one)) {
            Some((name, _)) => Err(denied(name)),
            None => Ok(()),
        }
    }
}

fn give<S: Scope>(role: Id, permission: &str, extent: Extent) -> turevia_db::Write<S> {
    let add = role_gives::<S>().insert().set(&ROLE_ID, role);
    add.set(&PERMISSION, permission).set(&EXTENT, extent.id())
}

/// Kurumun kendi rolünün düzeyi.\
/// The level of a role of the tenant itself.
async fn own_level<W: Together>(work: &mut AuditedWork<W>, role: Id) -> Result<u32> {
    let one = roles::<W::Scope>().select().filter(ID.is(role));
    let found = work.read(&one).await?;
    let found = found.first().map(|row| row.get(&LEVEL));
    let found = found.ok_or_else(|| Error::new(Kind::NotFound, "there is no such role"))?;
    Ok(u32::try_from(found).unwrap_or_default())
}

/// Rolü taşıyan hesaplar.\
/// The accounts that have the role.
async fn holders<W: Together>(work: &mut AuditedWork<W>, role: &str) -> Result<Vec<Id>> {
    let all = given::<W::Scope>().select().filter(ROLE.is(role));
    Ok(work
        .read(&all)
        .await?
        .iter()
        .map(|row| row.get(&ACCOUNT))
        .collect())
}

async fn unit_of<W: Together>(work: &mut AuditedWork<W>, account: Id) -> Result<Option<Id>> {
    let one = placed::<W::Scope>().select().filter(ACCOUNT.is(account));
    Ok(work.read(&one).await?.first().map(|row| row.get(&UNIT)))
}

pub(crate) fn named(name: &str) -> Result<String> {
    let name = name.trim();
    if name.is_empty() {
        let missing = turevia_validation::Error::new(Code::Required);
        return Err(Error::refused("name", missing));
    }
    Ok(name.to_owned())
}

pub(crate) fn not_accepted(field: &str) -> Error {
    Error::refused(field, turevia_validation::Error::new(Code::NotAccepted))
}

/// Kurumda bu birim var mı?\
/// Is there such a unit in the tenant?
pub(crate) async fn is_unit<R: Reads>(from: &mut R, unit: Id) -> Result<bool> {
    let one = units::<R::Scope>().select().filter(ID.is(unit));
    Ok(!from.rows(&one).await?.is_empty())
}
