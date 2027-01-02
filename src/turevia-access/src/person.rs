//! Hesap paketiyle bağlantı: üyelik ve rollü davet.\
//! The connection with the account package: membership and invitations with roles.

use turevia_account::{Accepted, Accounts, Invite};
use turevia_audit::Who;
use turevia_db::{Access, Across, Db, Error, Id, Result, Tenants};
use turevia_validation::Kind;

use crate::guard::Reads;
use crate::roles::{Tree, is_unit, not_accepted};
use crate::table::{ACCOUNT, INVITE, INVITE_UNIT, ROLE, ROLES, UNIT, given, invited, placed};
use crate::{Actor, Guard, manage};

/// Davetle birlikte bekleyen roller.\
/// The roles that wait with an invitation.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Invitation {
    /// Davet.\
    /// The invitation.
    pub invite: Invite,
    /// Kabul edilince verilecek rollerin anahtarları.\
    /// The keys of the roles to be given once it is accepted.
    pub roles: Vec<String>,
    /// Kabul edilince verilecek birim.\
    /// The unit to be given once it is accepted.
    pub unit: Option<Id>,
}

impl Guard {
    /// Kurumların üyeliğini hesap paketine bağlar: ilk rol hesabı kuruma üye yapar, son rol gidince üyelik
    /// biter, davet kabul edilince kişi rollerini alır. Dönen hesaplar uygulamanın her yerinde kullanılır.\
    /// Ties the membership of the tenants to the account package: the first role makes the account a member of the
    /// tenant, the membership ends when the last role goes, and the person gets their roles once an invitation is
    /// accepted. The accounts that are returned are used everywhere in the app.
    ///
    /// ```
    /// use turevia_access::{Guard, MANAGE};
    /// use turevia_account::Accounts;
    /// use turevia_db::Tenants;
    ///
    /// # let db = turevia_sqlite::memory();
    /// let tenants = Tenants::shared(&db);
    /// let accounts = Accounts::new(&db).tenants(&tenants);
    /// let (guard, accounts) = Guard::new(&[MANAGE]).with_tenants(accounts, &tenants);
    /// # let _ = (guard, accounts);
    /// ```
    pub fn with_tenants(mut self, accounts: Accounts, tenants: &Tenants) -> (Self, Accounts) {
        let (guard, tenants) = (self.clone(), tenants.clone());
        let accounts = accounts.accepted_by(move |accepted| {
            let (guard, tenants) = (guard.clone(), tenants.clone());
            async move {
                let Some(tenant) = accepted.tenant else {
                    return Ok(());
                };
                let db = tenants.open(Across::Record(tenant)).await?;
                guard.arrived(&db, accepted).await
            }
        });
        self.accounts = Some(accounts.clone());
        (self, accounts)
    }

    /// Kurum ayrımı olmayan uygulamada veya sistem yöneticilerinde davetin rollerini bağlar;
    /// [`with_tenants`](Self::with_tenants) gibi.\
    /// Ties the roles of an invitation in an app that does not separate tenants or for the system administrators;
    /// like [`with_tenants`](Self::with_tenants).
    pub fn with_accounts(mut self, accounts: Accounts, db: &Db) -> (Self, Accounts) {
        let (guard, db) = (self.clone(), db.clone());
        let accounts = accounts.accepted_by(move |accepted| {
            let (guard, db) = (guard.clone(), db.clone());
            async move {
                if accepted.tenant.is_some() {
                    return Ok(());
                }
                guard.arrived(&db, accepted).await
            }
        });
        self.accounts = Some(accounts.clone());
        (self, accounts)
    }

    /// Kişiyi rolleri ve birimiyle davet eder; daveti kabul edince bunları alır. Davet edenin verebileceği
    /// roller [`set_roles`](Self::set_roles) ile aynı kurallara uyar.\
    /// Invites a person with their roles and unit; they get these once they accept. The roles the inviter can give
    /// follow the same rules as in [`set_roles`](Self::set_roles).
    ///
    /// # Errors
    ///
    /// Kurallar tutmazsa “izin yok” hatası; rol verilmediyse, rol veya birim yoksa “geçersiz girdi” hatası.
    /// Adres uygun değilse veya ileti gönderilemezse de hata.\
    /// A “not allowed” error if the rules do not hold; an “invalid input” error if no role is given or there is no
    /// such role or unit. Also an error if the address does not fit or the message cannot be sent.
    pub async fn invite<A: Access>(
        &self,
        db: &A,
        actor: &Actor,
        email: &str,
        language: &str,
        roles: &[String],
        unit: Option<Id>,
    ) -> Result<Id> {
        let accounts = self.own_accounts()?;
        let (mut work, rights) = self.manage(db, actor, &manage::MEMBERS).await?;
        if roles.is_empty() {
            return Err(not_accepted("roles"));
        }
        if let Some(unit) = unit
            && !is_unit(&mut work, unit).await?
        {
            return Err(not_accepted("unit"));
        }
        let tree = Tree::read(&mut work).await?;
        for role in roles {
            self.may_take(&mut work, &rights, &tree, role, unit).await?;
        }
        // Davet ortak veritabanına yazılır; bu iş önce biter ki aynı veritabanındaysa birbirlerini
        // beklemesinler.
        // The invitation is written to the common database; this work ends first so that they do not wait for
        // each other if it is the same database.
        drop(work);
        let invite = accounts
            .invite(&actor.who, email, language, db.owner())
            .await?;
        let mut work = self.trail.begin(db, &actor.who).await?;
        let add = invited::<A::Scope>().insert().set(&INVITE, invite);
        let add = add.set(&ROLES, roles.join("\n")).set(&INVITE_UNIT, unit);
        work.run(&add).await?;
        work.commit().await?;
        Ok(invite)
    }

    /// Bekleyen davetler ve rolleri, yenisi önde.\
    /// The waiting invitations and their roles, the newest first.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn invitations<A: Access>(&self, db: &A) -> Result<Vec<Invitation>> {
        let waiting = self.own_accounts()?.invites(db.owner()).await?;
        let rows = db.read(&invited::<A::Scope>().select()).await?;
        let with = |invite: Invite| {
            let row = rows.iter().find(|row| row.get(&INVITE) == invite.id);
            Invitation {
                roles: row.map(|row| split(&row.get(&ROLES))).unwrap_or_default(),
                unit: row.and_then(|row| row.get(&INVITE_UNIT)),
                invite,
            }
        };
        Ok(waiting.into_iter().map(with).collect())
    }

    /// Daveti geri alır.\
    /// Takes an invitation back.
    ///
    /// # Errors
    ///
    /// Kişi üyeleri yönetemiyorsa “izin yok” hatası; veritabanına ulaşılamazsa da hata.\
    /// A “not allowed” error if the person cannot manage members; also an error if the database cannot be
    /// reached.
    pub async fn withdraw<A: Access>(&self, db: &A, actor: &Actor, invite: Id) -> Result<()> {
        let accounts = self.own_accounts()?;
        let (mut work, _) = self.manage(db, actor, &manage::MEMBERS).await?;
        work.run(&invited::<A::Scope>().delete_all(INVITE.is(invite)))
            .await?;
        work.commit().await?;
        accounts.withdraw(&actor.who, db.owner(), invite).await
    }

    pub(crate) fn own_accounts(&self) -> Result<&Accounts> {
        let text = "the accounts were not tied to the guard";
        let accounts = self.accounts.as_ref();
        accounts.ok_or_else(|| Error::new(Kind::Unexpected, text))
    }

    /// Daveti kabul eden kişiye bekleyen rollerini verir.\
    /// Gives the waiting roles to the person who accepted an invitation.
    async fn arrived<A: Access>(&self, db: &A, accepted: Accepted) -> Result<()> {
        let Accepted {
            account, invite, ..
        } = accepted;
        let who = Who::user(account.to_string());
        let mut work = self.trail.begin(db, &who).await?;
        let waiting = invited::<A::Scope>();
        let found = work
            .read(&waiting.select().filter(INVITE.is(invite)))
            .await?;
        let Some(row) = found.first() else {
            return Ok(());
        };
        let held = given::<A::Scope>();
        let old = work
            .rows(&held.select().filter(ACCOUNT.is(account)))
            .await?;
        for role in split(&row.get(&ROLES)) {
            if !old.iter().any(|one| one.get(&ROLE) == role) {
                work.run(&held.insert().set(&ACCOUNT, account).set(&ROLE, role))
                    .await?;
            }
        }
        // Eskiden üye olan kişinin birimi durur; davet onu sessizce başka yere taşımaz.
        // The unit of a person who was a member before stays; an invitation does not quietly move them.
        if let (Some(unit), true) = (row.get(&INVITE_UNIT), old.is_empty())
            && is_unit(&mut work, unit).await?
        {
            let place = placed::<A::Scope>().insert().set(&ACCOUNT, account);
            work.run(&place.set(&UNIT, unit)).await?;
        }
        work.run(&waiting.delete(INVITE.is(invite))).await?;
        work.commit().await
    }

    /// Kurum üyeliğini rollere uydurur.\
    /// Brings the membership of the tenant in line with the roles.
    pub(crate) async fn follow(
        &self,
        who: &Who,
        tenant: Option<Id>,
        account: Id,
        member: bool,
    ) -> Result<()> {
        let (Some(accounts), Some(tenant)) = (&self.accounts, tenant) else {
            return Ok(());
        };
        if member {
            return accounts.join(who, account, tenant).await;
        }
        match accounts.leave(who, account, tenant).await {
            Err(error) if error.kind() != Kind::NotFound => Err(error),
            _ => Ok(()),
        }
    }
}

fn split(text: &str) -> Vec<String> {
    text.lines().map(str::to_owned).collect()
}
