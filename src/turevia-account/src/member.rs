//! Kurum üyeliği.\
//! Membership of tenants.

use turevia_audit::{AuditedWork, Who};
use turevia_db::{Column, Id, Index, Result, Stamp, Table, Tenant, Work};

use crate::account::{ACCOUNTS, Account, ID, read};
use crate::{Accounts, session};

pub(crate) const MEMBER: Column<Id> = Column::new("account").links(&ACCOUNTS).person();
pub(crate) const TENANT: Column<Id> = Column::new("tenant");
const JOINED: Column<Stamp> = Column::new("joined");
pub(crate) const MEMBERS: Table = Table::new("turevia_members", &[&MEMBER, &TENANT, &JOINED])
    .key(&["account", "tenant"])
    .indexes(&[Index::on(&["tenant"])]);

impl Accounts {
    /// Hesabı kurumun üyesi yapar; zaten üyeyse bir şey değişmez.\
    /// Makes the account a member of the tenant; nothing changes if it already is.
    ///
    /// # Errors
    ///
    /// Hesap yoksa veya veritabanına ulaşılamazsa.\
    /// If there is no such account or the database cannot be reached.
    pub async fn join(&self, who: &Who, account: Id, tenant: Id) -> Result<()> {
        let mut work = self.trail.begin(&self.db, who).await?;
        self.join_in(&mut work, account, tenant).await?;
        work.commit().await
    }

    pub(crate) async fn join_in(
        &self,
        work: &mut AuditedWork<Work>,
        account: Id,
        tenant: Id,
    ) -> Result<()> {
        let one = MEMBER.is(account).and(TENANT.is(tenant));
        if !work.read(&MEMBERS.select().filter(one)).await?.is_empty() {
            return Ok(());
        }
        let add = MEMBERS.insert().set(&MEMBER, account).set(&TENANT, tenant);
        work.run(&add.set(&JOINED, self.clock.now())).await?;
        Ok(())
    }

    /// Üyeliği bitirir ve kişinin o kurumdaki oturumlarını kapatır. Hesabı ve öteki kurumlardaki oturumları
    /// durur.\
    /// Ends the membership and closes the sessions of the person in that tenant. The account and the sessions
    /// in other tenants stay.
    ///
    /// # Errors
    ///
    /// Üye değilse veya veritabanına ulaşılamazsa.\
    /// If the account is not a member or the database cannot be reached.
    pub async fn leave(&self, who: &Who, account: Id, tenant: Id) -> Result<()> {
        let one = MEMBER.is(account).and(TENANT.is(tenant));
        let sessions = session::ACCOUNT.is(account);
        let sessions = sessions.and(session::TENANT.is(tenant));
        let mut work = self.trail.begin(&self.db, who).await?;
        work.run(&MEMBERS.delete(one)).await?;
        self.close_in(&mut work, sessions, "membership_ended")
            .await?;
        work.commit().await
    }

    /// Kurumun üyeleri, ada göre değil katılma sırasıyla.\
    /// The members of the tenant, in the order they joined and not by name.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn members(&self, tenant: Id) -> Result<Vec<Account>> {
        let all = MEMBERS.select().filter(TENANT.is(tenant)).up(&JOINED);
        let all = self.db.read(&all).await?;
        let all: Vec<Id> = all.iter().map(|row| row.get(&MEMBER)).collect();
        let mut found = Vec::new();
        // Bir komuta sığacak kadar parça parça okunur.
        // They are read in parts that fit into one command.
        for part in all.chunks(500) {
            let part = ACCOUNTS.select().filter(ID.is_one_of(part.iter().copied()));
            let mut part: Vec<Account> = self.db.read(&part).await?.iter().map(read).collect();
            part.sort_by_key(|one| all.iter().position(|id| *id == one.id));
            found.extend(part);
        }
        Ok(found)
    }

    /// Kişinin üye olduğu açık kurumlar, ada göre sıralı.\
    /// The open tenants the person is a member of, sorted by name.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn tenants_of(&self, account: Id) -> Result<Vec<Tenant>> {
        let Some(tenants) = &self.tenants else {
            return Ok(Vec::new());
        };
        let own = MEMBERS.select().filter(MEMBER.is(account));
        let own = self.db.read(&own).await?;
        let own: Vec<Id> = own.iter().map(|row| row.get(&TENANT)).collect();
        let mut all = tenants.some(&own).await?;
        all.retain(Tenant::is_open);
        all.sort_by_key(|one| one.name().to_lowercase());
        Ok(all)
    }
}
