//! Yönetim ekranlarının sunucudaki karşılığı: kayıtları verir, formdan gelen değişikliği yapar.\
//! The server side of the management screens: gives the records and makes the change that came from the form.

use turevia_db::{Access, Error, Id, Result};
use turevia_form::Values;
use turevia_validation::Kind;

use crate::define::Permission;
use crate::guard::denied;
use crate::person::Invitation;
use crate::roles::{Tree, not_accepted};
use crate::{
    Actor, Book, BookInvite, BookMember, BookUnit, Extent, Guard, Offer, OwnAccess, Rights, manage,
};

/// Yönetim ekranlarından biri.\
/// One of the management screens.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Part {
    /// Modüller.\
    /// The modules.
    Modules,
    /// Roller ve izinleri.\
    /// The roles and their permissions.
    Roles,
    /// Üyeler ve davetler.\
    /// The members and the invitations.
    Members,
    /// Birimler.\
    /// The units.
    Units,
    /// Menü.\
    /// The menu.
    Menu,
}

impl Part {
    const fn permission(self) -> Permission {
        match self {
            Self::Modules => manage::MODULES,
            Self::Roles => manage::ROLES,
            Self::Members => manage::MEMBERS,
            Self::Units => manage::UNITS,
            Self::Menu => manage::MENU,
        }
    }
}

/// Rollere yazılabilecek en yüksek düzey; yalnız güvenilen iş bu sınıra kadar yazar.\
/// The highest level that can be written to a role; only a trusted job writes up to this limit.
const HIGHEST: u32 = 1_000_000;

impl Guard {
    /// Kişinin izinleri ve menüsü; ekran açılırken sorulur.\
    /// The permissions and the menu of the person; asked for while the screen opens.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn own_access<A: Access>(&self, db: &A, actor: &Actor) -> Result<OwnAccess> {
        let rights = self.rights(db, actor).await?;
        Ok(OwnAccess {
            allowed: rights.names().map(str::to_owned).collect(),
            menu: self.menu(db, &rights).await?,
        })
    }

    /// Bir yönetim ekranının kayıtları. Kişi o bölümü yönetemiyorsa kayıtları da göremez.\
    /// The records of a management screen. A person who cannot manage that part cannot see its records either.
    ///
    /// # Errors
    ///
    /// Kişi bu bölümü yönetemiyorsa “izin yok” hatası; veritabanına ulaşılamazsa da hata.\
    /// A “not allowed” error if the person cannot manage this part; also an error if the database cannot be reached.
    pub async fn book<A: Access>(&self, db: &A, actor: &Actor, part: Part) -> Result<Book> {
        let rights = self.rights(db, actor).await?;
        let needed = part.permission();
        if !rights.trusted && !rights.allows(&needed) {
            return Err(denied(needed.name()));
        }
        let mut book = Book::default();
        match part {
            Part::Modules => book.modules = self.modules(db).await?,
            Part::Roles => {
                book.roles = self.roles(db).await?;
                book.offers = self.offers(&rights);
                book.highest = highest(&rights);
            }
            Part::Members => {
                book.roles = self.roles(db).await?;
                book.givable = self.givable(db, &rights, &book.roles).await?;
                book.units = self.book_units(db).await?;
                self.fill_people(db, &mut book).await?;
            }
            Part::Units => book.units = self.book_units(db).await?,
            Part::Menu => {
                book.menu = self.menu_lines(db).await?;
                book.offers = self.offers(&rights);
            }
        }
        Ok(book)
    }

    /// Kişinin bir role koyabileceği izinler, modül sırasıyla. Veremeyeceği izin de kapsamsız olarak listede
    /// durur; rolde varsa ekran onu kaybetmez.\
    /// The permissions the person can put into a role, in the order of the modules. One they cannot give is in the
    /// list too, without an extent; if it is in the role the screen does not lose it.
    fn offers(&self, rights: &Rights) -> Vec<Offer> {
        let mut all = Vec::new();
        for module in self.modules.iter() {
            for permission in module.permissions {
                let widest = rights.extent(permission.name());
                let extents = permission.extents().filter(|one| Some(*one) <= widest);
                all.push(Offer {
                    module: module.name.to_owned(),
                    name: permission.name().to_owned(),
                    extents: extents.collect(),
                });
            }
        }
        all
    }

    /// Kişinin verebileceği roller. Birim sınırı, rolü alacak kişiye göre değiştiği için kaydederken
    /// denetlenir.\
    /// The roles the person can give. The limit of the unit depends on the person who takes the role, so it is
    /// checked while saving.
    async fn givable<A: Access>(
        &self,
        db: &A,
        rights: &Rights,
        roles: &[crate::Role],
    ) -> Result<Vec<String>> {
        let (mut from, tree) = (crate::guard::Plain(db), Tree::default());
        let mut all = Vec::new();
        for role in roles {
            let taken = self
                .may_take(&mut from, rights, &tree, &role.key, None)
                .await;
            match taken {
                Ok(()) => all.push(role.key.clone()),
                Err(error) if matches!(error.kind(), Kind::NotAllowed | Kind::InvalidInput) => {}
                Err(error) => return Err(error),
            }
        }
        Ok(all)
    }

    async fn book_units<A: Access>(&self, db: &A) -> Result<Vec<BookUnit>> {
        let all = self.units(db).await?.into_iter().map(|unit| BookUnit {
            id: unit.id.to_string(),
            parent: unit.parent.map(|id| id.to_string()),
            name: unit.name,
        });
        Ok(all.collect())
    }

    async fn fill_people<A: Access>(&self, db: &A, book: &mut Book) -> Result<()> {
        let members = self.members(db).await?;
        let accounts = self.own_accounts()?;
        let known = accounts.some(members.iter().map(|one| one.account)).await?;
        let person = |member: crate::Member| {
            let account = known.iter().find(|one| one.id == member.account);
            BookMember {
                account: member.account.to_string(),
                name: account.map(|one| one.name.clone()).unwrap_or_default(),
                email: account.map(|one| one.email.clone()).unwrap_or_default(),
                roles: member.roles,
                unit: member.unit.map(|id| id.to_string()),
            }
        };
        book.members = members.into_iter().map(person).collect();
        book.members
            .sort_by(|a, b| (&a.name, &a.email).cmp(&(&b.name, &b.email)));
        let invite = |one: Invitation| BookInvite {
            id: one.invite.id.to_string(),
            email: one.invite.email,
            roles: one.roles,
            unit: one.unit.map(|id| id.to_string()),
        };
        book.invites = self
            .invitations(db)
            .await?
            .into_iter()
            .map(invite)
            .collect();
        Ok(())
    }

    /// Yönetim ekranından gelen değişikliği yapar. `values`, ekranın formu sunucuda yeniden kurulup
    /// denetlendikten sonra okunan değerlerdir; `id` değişen rolün, üyenin veya birimin numarasıdır ve yeni
    /// kayıtta verilmez.\
    /// Makes the change that came from a management screen. `values` are the values read after the form of the screen
    /// is built again and checked on the server; `id` is the number of the role, member or unit that changes and is
    /// not given for a new record.
    ///
    /// # Errors
    ///
    /// Kişi bu bölümü yönetemiyorsa veya değişiklik kendi yetkisini aşıyorsa “izin yok” hatası; kayıt yoksa
    /// “bulunamadı”, değer uygun değilse “geçersiz girdi” hatası.\
    /// A “not allowed” error if the person cannot manage this part or the change goes beyond their own permissions; a
    /// “not found” error if there is no such record and an “invalid input” error if a value does not fit.
    pub async fn save<A: Access>(
        &self,
        db: &A,
        actor: &Actor,
        part: Part,
        book: &Book,
        id: Option<&str>,
        values: &Values,
    ) -> Result<()> {
        let id = id.map(number).transpose()?;
        let text = |name: &str| values.text(name).unwrap_or_default();
        let choice = |name: &str| {
            let chosen = values.choice(name).map(str::parse::<Id>).transpose();
            chosen.map_err(|_| not_accepted(name))
        };
        match part {
            Part::Modules => {
                let wanted = book.modules_in(values);
                let wanted: Vec<_> = wanted
                    .iter()
                    .map(|(name, on)| (name.as_str(), *on))
                    .collect();
                self.set_modules(db, actor, &wanted).await
            }
            Part::Roles => {
                let level = values
                    .number("level")
                    .and_then(|one| u32::try_from(one).ok());
                let level = level.unwrap_or_default();
                let gives = book.gives_in(values);
                let gives: Vec<(&str, Extent)> = gives
                    .iter()
                    .map(|(name, extent)| (name.as_str(), *extent))
                    .collect();
                match id {
                    Some(role) => {
                        self.change_role(db, actor, role, text("name"), level, &gives)
                            .await
                    }
                    None => {
                        let added = self.add_role(db, actor, text("name"), level, &gives);
                        added.await.map(|_| ())
                    }
                }
            }
            Part::Members => {
                let roles = values.choices("roles").unwrap_or_default();
                let unit = choice("unit")?;
                if let Some(account) = id {
                    return self.set_member(db, actor, account, roles, unit).await;
                }
                let language = values.choice("language").unwrap_or_default();
                let invite = self.invite(db, actor, text("email"), language, roles, unit);
                invite.await.map(|_| ())
            }
            Part::Units => match id {
                Some(unit) => {
                    self.change_unit(db, actor, unit, text("name"), choice("parent")?)
                        .await
                }
                None => {
                    let added = self.add_unit(db, actor, text("name"), choice("parent")?);
                    added.await.map(|_| ())
                }
            },
            Part::Menu => self.set_menu(db, actor, &book.menu_in(values)).await,
        }
    }

    /// Rolü veya birimi siler, üyeliği bitirir. Modül ve menü satırı silinmez.\
    /// Deletes a role or a unit, or ends a membership. A module and a menu row are not deleted.
    ///
    /// # Errors
    ///
    /// [`save`](Self::save) gibi; rol bir kişideyse veya birim boş değilse “kullanımda” hatası.\
    /// Like [`save`](Self::save); an “in use” error if someone has the role or the unit is not empty.
    pub async fn remove<A: Access>(
        &self,
        db: &A,
        actor: &Actor,
        part: Part,
        id: &str,
    ) -> Result<()> {
        let id = number(id)?;
        match part {
            Part::Roles => self.delete_role(db, actor, id).await,
            Part::Members => self.set_roles(db, actor, id, &[]).await,
            Part::Units => self.delete_unit(db, actor, id).await,
            Part::Modules | Part::Menu => Err(Error::new(
                Kind::NotFound,
                "this part has no records to delete",
            )),
        }
    }
}

fn highest(rights: &Rights) -> u32 {
    if rights.trusted {
        return HIGHEST;
    }
    rights.level.saturating_sub(1)
}

fn number(id: &str) -> Result<Id> {
    let none = |_| Error::new(Kind::NotFound, "there is no such record");
    id.parse().map_err(none)
}
