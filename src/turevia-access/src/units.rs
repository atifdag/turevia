//! Kurumun birimleri ve kişilerin birimi.\
//! The units of the tenant and the units of people.

use std::collections::{BTreeMap, BTreeSet};

use turevia_audit::AuditedWork;
use turevia_db::{Access, Error, Id, Result, Together};
use turevia_validation::Kind;

use crate::guard::Reads;
use crate::roles::{Tree, is_unit, named, not_accepted};
use crate::table::{ABOVE, ACCOUNT, BELOW, ID, NAME, PARENT, UNIT, placed, tree, units};
use crate::{Actor, Guard, manage};

/// Kurumun bir birimi.\
/// A unit of the tenant.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Unit {
    /// Numarası.\
    /// Its number.
    pub id: Id,
    /// Üst birimi; en üstteyse `None`.\
    /// The unit above it; `None` if it is at the top.
    pub parent: Option<Id>,
    /// Adı.\
    /// Its name.
    pub name: String,
}

impl Guard {
    /// Kurumun birimleri, ada göre.\
    /// The units of the tenant, by name.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn units<A: Access>(&self, db: &A) -> Result<Vec<Unit>> {
        let rows = db.read(&units::<A::Scope>().select().up(&NAME)).await?;
        Ok(rows.iter().map(read).collect())
    }

    /// Birim ekler ve numarasını verir. Üst birim verilmezse en üste eklenir.\
    /// Adds a unit and gives its number. Without a unit above it is added at the top.
    ///
    /// # Errors
    ///
    /// Kişi birimleri yönetemiyorsa “izin yok” hatası; üst birim yoksa veya aynı yerde aynı adda birim varsa
    /// da hata.\
    /// A “not allowed” error if the person cannot manage units; also an error if there is no such unit above or
    /// there is a unit with the same name in the same place.
    pub async fn add_unit<A: Access>(
        &self,
        db: &A,
        actor: &Actor,
        name: &str,
        parent: Option<Id>,
    ) -> Result<Id> {
        let (mut work, _) = self.manage(db, actor, &manage::UNITS).await?;
        let (id, name) = (Id::new(), named(name)?);
        placeable(&mut work, id, &name, parent).await?;
        let add = units::<A::Scope>().insert().set(&ID, id);
        work.run(&add.set(&PARENT, parent).set(&NAME, name)).await?;
        grow(&mut work).await?;
        work.commit().await?;
        Ok(id)
    }

    /// Birimin adını ve yerini değiştirir. Altındaki birimler onunla birlikte taşınır; kimin hangi kaydı
    /// gördüğü de buna göre değişir.\
    /// Changes the name and the place of a unit. The units below move with it; who sees which record changes
    /// accordingly.
    ///
    /// # Errors
    ///
    /// [`add_unit`](Self::add_unit) gibi; birim kendi altına taşınmak istenirse de hata.\
    /// Like [`add_unit`](Self::add_unit); also an error if the unit would be moved below itself.
    pub async fn change_unit<A: Access>(
        &self,
        db: &A,
        actor: &Actor,
        unit: Id,
        name: &str,
        parent: Option<Id>,
    ) -> Result<()> {
        let (mut work, _) = self.manage(db, actor, &manage::UNITS).await?;
        let name = named(name)?;
        if !is_unit(&mut work, unit).await? {
            return Err(Error::new(Kind::NotFound, "there is no such unit"));
        }
        if let Some(parent) = parent {
            let below = ABOVE.is(unit).and(BELOW.is(parent));
            let below = tree::<A::Scope>().select().filter(below);
            if !work.read(&below).await?.is_empty() {
                return Err(not_accepted("parent"));
            }
        }
        placeable(&mut work, unit, &name, parent).await?;
        let change = units::<A::Scope>().update(ID.is(unit));
        work.run(&change.set(&PARENT, parent).set(&NAME, name))
            .await?;
        grow(&mut work).await?;
        work.commit().await
    }

    /// Birimi siler.\
    /// Deletes a unit.
    ///
    /// # Errors
    ///
    /// Altında birim, içinde kişi veya ona bağlı kayıt varsa “kullanımda” hatası. Kaydın bağını veritabanı,
    /// sütun [`TENANT_UNITS`](crate::TENANT_UNITS) tablosunu gösteriyorsa bilir.\
    /// An “in use” error if there is a unit below it, a person in it or a record tied to it. The database knows
    /// of the tie of a record if its column points to the table [`TENANT_UNITS`](crate::TENANT_UNITS).
    pub async fn delete_unit<A: Access>(&self, db: &A, actor: &Actor, unit: Id) -> Result<()> {
        let (mut work, _) = self.manage(db, actor, &manage::UNITS).await?;
        let below = units::<A::Scope>().select().filter(PARENT.is(unit));
        let inside = placed::<A::Scope>().select().filter(UNIT.is(unit));
        if !work.read(&below).await?.is_empty() || !work.read(&inside).await?.is_empty() {
            return Err(Error::new(Kind::InUse, "the unit is not empty"));
        }
        work.run(&units::<A::Scope>().delete(ID.is(unit))).await?;
        grow(&mut work).await?;
        work.commit().await
    }

    /// Kişinin birimini değiştirir; `None` birimden çıkarır. Yeni birim, kişinin birim kapsamındaki izinlerini
    /// değiştirenin kapsamı dışına taşıramaz.\
    /// Changes the unit of a person; `None` takes them out of it. The new unit cannot carry the permissions the
    /// person has in the extent of a unit outside the extent of the one who changes it.
    ///
    /// # Errors
    ///
    /// Kişi üyeleri yönetemiyorsa veya kural tutmuyorsa “izin yok”; hesap üye değilse “bulunamadı” hatası.
    /// Birim yoksa “geçersiz girdi” hatası.\
    /// A “not allowed” error if the person cannot manage members or the rule does not hold; a “not found” error if
    /// the account is not a member. An “invalid input” error if there is no such unit.
    pub async fn set_unit<A: Access>(
        &self,
        db: &A,
        actor: &Actor,
        account: Id,
        unit: Option<Id>,
    ) -> Result<()> {
        let (mut work, rights) = self.manage(db, actor, &manage::MEMBERS).await?;
        let target = self
            .load_person(&mut work, account, rights.open.clone())
            .await?;
        if !target.is_member() {
            return Err(Error::new(Kind::NotFound, "there is no such member"));
        }
        if target.unit == unit {
            return Ok(());
        }
        if rights.account != Some(account) {
            self.under(&rights, target.level)?;
        }
        let table = placed::<A::Scope>();
        let own = ACCOUNT.is(account);
        match unit {
            Some(unit) => {
                if !is_unit(&mut work, unit).await? {
                    return Err(not_accepted("unit"));
                }
                if !rights.trusted {
                    let tree = Tree::read(&mut work).await?;
                    tree.may_give(&rights, &target.gives, Some(unit))?;
                }
                let write = match target.unit {
                    Some(_) => table.update(own),
                    None => table.insert().set(&ACCOUNT, account),
                };
                work.run(&write.set(&UNIT, unit)).await?;
            }
            None => {
                work.run(&table.delete(own)).await?;
            }
        }
        work.commit().await
    }
}

fn read(row: &turevia_db::Row) -> Unit {
    Unit {
        id: row.get(&ID),
        parent: row.get(&PARENT),
        name: row.get(&NAME),
    }
}

/// Üst birim var mı ve orada bu adda başka birim yok mu?\
/// Is there such a unit above, and is there no other unit with this name there?
async fn placeable<R: Reads>(from: &mut R, unit: Id, name: &str, parent: Option<Id>) -> Result<()> {
    if let Some(parent) = parent
        && !is_unit(from, parent).await?
    {
        return Err(not_accepted("parent"));
    }
    let same = parent.map_or_else(|| PARENT.is_empty(), |one| PARENT.is(one));
    let same = same.and(NAME.is(name)).and(ID.is_not(unit));
    let same = units::<R::Scope>().select().filter(same);
    if from.rows(&same).await?.is_empty() {
        return Ok(());
    }
    let text = "there is a unit with this name in the same place";
    Err(Error::new(Kind::AlreadyExists, text).column("name"))
}

/// Hangi birimin hangisinin altında olduğunu birimlerden yeniden kurar. İzi birimlerin kendisinde tutulduğu
/// için burada tutulmaz.\
/// Builds again which unit is below which from the units. It is not recorded here, since the units themselves
/// are.
async fn grow<W: Together>(work: &mut AuditedWork<W>) -> Result<()> {
    let all = work.read(&units::<W::Scope>().select()).await?;
    let parents = all.iter().map(|row| (row.get(&ID), row.get(&PARENT)));
    let parents: BTreeMap<Id, Option<Id>> = parents.collect();
    let mut wanted = BTreeSet::new();
    for unit in parents.keys() {
        let mut at = Some(*unit);
        while let Some(above) = at {
            // Halka oluşmaz; yine de bozuk bir kayıt bu döngüyü bitirmeden bırakmasın.
            // No ring comes about; still a broken record must not leave this loop without an end.
            if !wanted.insert((above, *unit)) {
                break;
            }
            at = parents.get(&above).copied().flatten();
        }
    }
    let table = tree::<W::Scope>();
    let old = work.read(&table.select()).await?;
    let old: BTreeSet<(Id, Id)> = old
        .iter()
        .map(|row| (row.get(&ABOVE), row.get(&BELOW)))
        .collect();
    for (above, below) in old.difference(&wanted) {
        let gone = ABOVE.is(*above).and(BELOW.is(*below));
        work.quiet().run(&table.delete(gone)).await?;
    }
    let add = |(above, below): &(Id, Id)| table.insert().set(&ABOVE, *above).set(&BELOW, *below);
    let new: Vec<_> = wanted.difference(&old).map(add).collect();
    if !new.is_empty() {
        work.quiet().insert_all(&new).await?;
    }
    Ok(())
}
