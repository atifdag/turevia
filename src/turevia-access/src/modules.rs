//! Kurumda açık olan modüller ve kişinin göreceği menü.\
//! The modules open in the tenant and the menu a person will see.

use std::collections::BTreeMap;

use turevia_db::{Access, Error, Result};
use turevia_validation::Kind;

use crate::define::Start;
use crate::guard::{Plain, Reads, rows};
use crate::roles::not_accepted;
use crate::table::{IS_OPEN, MODULE, NEEDS, PLACE, ROW, menu, modules};
use crate::{Actor, Guard, MenuRow, Rights, manage};

/// Bir modülün kurumdaki durumu.\
/// The state of a module in the tenant.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ModuleState {
    /// Modülün adı.\
    /// The name of the module.
    pub name: &'static str,
    /// Açık mı?\
    /// Is it open?
    pub is_open: bool,
    /// Kapatılamaz mı?\
    /// Can it not be closed?
    pub is_fixed: bool,
}

/// Kişinin menüsündeki bir satır.\
/// A row in the menu of a person.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct MenuPlace {
    /// Satırın koddaki adı; görünen adını ekran yazar.\
    /// The name of the row in the code; the screen writes its visible name.
    pub name: &'static str,
    /// Bölümün içindeki satırlar; boşsa satır bir yerdir.\
    /// The rows in the section; if it is empty the row is a place.
    pub rows: Vec<Self>,
}

/// Yöneticinin gördüğü bir menü satırı.\
/// A menu row as the administrator sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct MenuLine {
    /// Satırın koddaki adı.\
    /// The name of the row in the code.
    pub name: &'static str,
    /// Satırın içinde durduğu bölüm.\
    /// The section the row is in.
    pub section: Option<&'static str>,
    /// Satır açık mı?\
    /// Is the row open?
    pub is_open: bool,
    /// Satırı görmek için gereken izin.\
    /// The permission needed to see the row.
    pub needs: Option<String>,
    /// Gereken izin koddakinden farklı mı?\
    /// Is the needed permission different from the one in the code?
    pub is_changed: bool,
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
    pub const fn closed(mut self) -> Self {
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

/// Yöneticinin yazdıkları: satırın yeri, açık olup olmadığı ve gereken izin.\
/// What the administrator wrote: the place of the row, whether it is open and the needed permission.
type Edits = BTreeMap<String, (i64, bool, Option<String>)>;

impl Guard {
    /// Uygulamanın bütün modülleri ve kurumdaki durumları.\
    /// All modules of the app and their states in the tenant.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn modules<A: Access>(&self, db: &A) -> Result<Vec<ModuleState>> {
        let open = self.open_in(&mut Plain(db)).await?;
        let state = |module: &crate::Module| ModuleState {
            name: module.name,
            is_open: open.contains(&module.name),
            is_fixed: module.start == Start::Always,
        };
        Ok(self.modules.iter().map(state).collect())
    }

    /// Modülleri kurumda açar veya kapatır. Listede olmayan modül olduğu gibi kalır. Kapanan modülün rolleri
    /// kişilerde durur ama geçmez; modül yeniden açılınca geri gelir.\
    /// Opens or closes modules in the tenant. A module that is not in the list stays as it is. The roles of a
    /// closed module stay with the people but do not hold; they come back when the module is opened again.
    ///
    /// ```
    /// use turevia_access::{Actor, Guard};
    /// use turevia_audit::Who;
    /// use turevia_db::{Result, TenantDb};
    ///
    /// // Aboneliği biten kurumun satış modülü kapanır.
    /// // The sales module of a tenant whose subscription ended is closed.
    /// async fn ended(guard: &Guard, tenant: &TenantDb) -> Result<()> {
    ///     let actor = Actor::trusted(Who::job("subscriptions"));
    ///     guard.set_modules(tenant, &actor, &[("sales", false)]).await
    /// }
    /// # let _ = ended;
    /// ```
    ///
    /// # Errors
    ///
    /// Kişi modülleri açamıyorsa “izin yok” hatası; modül yoksa veya kapatılamıyorsa “geçersiz girdi”
    /// hatası.\
    /// A “not allowed” error if the person cannot open modules; an “invalid input” error if there is no such
    /// module or it cannot be closed.
    pub async fn set_modules<A: Access>(
        &self,
        db: &A,
        actor: &Actor,
        wanted: &[(&str, bool)],
    ) -> Result<()> {
        let (mut work, _) = self.manage(db, actor, &manage::MODULES).await?;
        let table = modules::<A::Scope>();
        let old = work.read(&table.select()).await?;
        for (name, open) in wanted {
            let module = self.modules.iter().find(|one| one.name == *name);
            let module = module.ok_or_else(|| not_accepted("modules"))?;
            if module.start == Start::Always {
                if *open {
                    continue;
                }
                return Err(not_accepted("modules"));
            }
            let write = if old.iter().any(|row| row.get(&MODULE) == *name) {
                table.update(MODULE.is(*name))
            } else {
                table.insert().set(&MODULE, *name)
            };
            work.run(&write.set(&IS_OPEN, *open)).await?;
        }
        work.commit().await
    }

    /// Kişinin göreceği menü: modülü açık, izni olan ve yöneticinin kapatmadığı satırlar. Boş kalan bölüm
    /// görünmez.\
    /// The menu the person will see: the rows whose module is open, whose permission they have and that the
    /// administrator did not close. A section left empty is not seen.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn menu<A: Access>(&self, db: &A, rights: &Rights) -> Result<Vec<MenuPlace>> {
        let edits = self.edits(&mut Plain(db)).await?;
        let mut all = Vec::new();
        for (module, row) in self.sorted(&edits) {
            if rights.open.contains(&module) {
                all.extend(seen(row, rights, &edits));
            }
        }
        Ok(all)
    }

    /// Menünün bütün satırları, yöneticinin düzenlemesi için; kapalı modülün satırları da gelir.\
    /// All rows of the menu, for the administrator to edit; the rows of a closed module come too.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn menu_lines<A: Access>(&self, db: &A) -> Result<Vec<MenuLine>> {
        let edits = self.edits(&mut Plain(db)).await?;
        let mut all = Vec::new();
        for (_, row) in self.sorted(&edits) {
            lines(row, None, &edits, &mut all);
        }
        Ok(all)
    }

    /// Menüyü verilen sırayla yazar. Hazır satır silinemez; listede olmayan satır koddaki hâline döner ve
    /// sona gider. Satırlar yalnız kendi bölümlerinin içinde yer değiştirir.\
    /// Writes the menu in the given order. A ready row cannot be deleted; a row that is not in the list goes back
    /// to what it is in the code and moves to the end. Rows change places only within their own section.
    ///
    /// # Errors
    ///
    /// Menü düzenlemeye açılmadıysa ([`edited_menu`](Self::edited_menu)) veya kişi menüyü düzenleyemiyorsa
    /// “izin yok” hatası; satır veya izin tanımlı değilse “geçersiz girdi” hatası.\
    /// A “not allowed” error if the menu is not open to editing ([`edited_menu`](Self::edited_menu)) or the person
    /// cannot edit it; an “invalid input” error if a row or a permission is not defined.
    pub async fn set_menu<A: Access>(
        &self,
        db: &A,
        actor: &Actor,
        wanted: &[MenuChange],
    ) -> Result<()> {
        if !self.edits_menu {
            return Err(Error::new(
                Kind::NotAllowed,
                "the menu is not open to editing",
            ));
        }
        let (mut work, _) = self.manage(db, actor, &manage::MENU).await?;
        let known: Vec<_> = self.modules.iter().flat_map(|one| rows(one.menu)).collect();
        let table = menu::<A::Scope>();
        let old = work.read(&table.select()).await?;
        let mut done: Vec<&str> = Vec::new();
        for (at, change) in wanted.iter().enumerate() {
            let row = known.iter().find(|row| row.name == change.name);
            let row = row.ok_or_else(|| not_accepted("menu"))?;
            let needs = change.needs.as_deref();
            if done.contains(&row.name) || needs.is_some_and(|name| self.find(name).is_none()) {
                return Err(not_accepted("menu"));
            }
            done.push(row.name);
            let needs = needs.filter(|name| row.needs.is_none_or(|own| own.name() != *name));
            let write = if old.iter().any(|one| one.get(&ROW) == row.name) {
                table.update(ROW.is(row.name))
            } else {
                table.insert().set(&ROW, row.name)
            };
            let write = write
                .set(&PLACE, i64::try_from(at).unwrap_or(i64::MAX))
                .set(&IS_OPEN, change.is_open)
                .set(&NEEDS, needs.map(str::to_owned));
            work.run(&write).await?;
        }
        for row in &old {
            let name = row.get(&ROW);
            if !done.contains(&name.as_str()) {
                work.run(&table.delete(ROW.is(name))).await?;
            }
        }
        work.commit().await
    }

    /// En üstteki satırlar, modülleriyle ve yöneticinin sırasıyla.\
    /// The rows at the top, with their modules and in the order of the administrator.
    fn sorted(&self, edits: &Edits) -> Vec<(&'static str, &'static MenuRow)> {
        let all = self.modules.iter();
        let all = all.flat_map(|one| one.menu.iter().map(move |row| (one.name, row)));
        let mut all: Vec<_> = all.collect();
        all.sort_by_key(|(_, row)| place(row, edits));
        all
    }

    async fn edits<R: Reads>(&self, from: &mut R) -> Result<Edits> {
        if !self.edits_menu {
            return Ok(Edits::new());
        }
        let rows = from.rows(&menu::<R::Scope>().select()).await?;
        let edit = |row: &turevia_db::Row| {
            let needs = row.get(&NEEDS).filter(|name| self.find(name).is_some());
            (row.get(&ROW), (row.get(&PLACE), row.get(&IS_OPEN), needs))
        };
        Ok(rows.iter().map(edit).collect())
    }
}

/// Satırın yeri; yöneticinin hiç görmediği yeni satır sona gider.\
/// The place of a row; a new row the administrator has never seen goes to the end.
fn place(row: &MenuRow, edits: &Edits) -> i64 {
    edits.get(row.name).map_or(i64::MAX, |(place, ..)| *place)
}

fn inner(row: &'static MenuRow, edits: &Edits) -> Vec<&'static MenuRow> {
    let mut all: Vec<_> = row.rows.iter().collect();
    all.sort_by_key(|row| place(row, edits));
    all
}

fn seen(row: &'static MenuRow, rights: &Rights, edits: &Edits) -> Option<MenuPlace> {
    let edit = edits.get(row.name);
    let needs = edit.and_then(|(_, _, needs)| needs.as_deref());
    let needs = needs.or_else(|| row.needs.map(|one| one.name()));
    let is_open = edit.is_none_or(|(_, open, _)| *open);
    if !is_open || needs.is_some_and(|name| rights.extent(name).is_none()) {
        return None;
    }
    let rows: Vec<_> = inner(row, edits)
        .into_iter()
        .filter_map(|row| seen(row, rights, edits))
        .collect();
    if rows.is_empty() && !row.rows.is_empty() {
        return None;
    }
    let name = row.name;
    Some(MenuPlace { name, rows })
}

fn lines(
    row: &'static MenuRow,
    section: Option<&'static str>,
    edits: &Edits,
    all: &mut Vec<MenuLine>,
) {
    let edit = edits.get(row.name);
    let own = row.needs.map(|one| one.name());
    let needs = edit.and_then(|(_, _, needs)| needs.as_deref());
    all.push(MenuLine {
        name: row.name,
        section,
        is_open: edit.is_none_or(|(_, open, _)| *open),
        needs: needs.or(own).map(str::to_owned),
        is_changed: needs.is_some(),
    });
    for one in inner(row, edits) {
        lines(one, Some(row.name), edits, all);
    }
}
