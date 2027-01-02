//! E-postayla gönderilen tek kullanımlık anahtarlar: davet ve parola yenileme.\
//! Keys for one use sent by e-mail: invitations and password renewal.

use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use turevia_audit::{AuditedWork, Event, Who};
use turevia_db::{Column, Filter, Id, Index, Result, Row, Stamp, Table, Tenant, Work, Write};

use crate::account::{read_email, signed_out};
use crate::key::{digest, fresh};
use crate::{About, Accounts, By, NewAccount};

const ID: Column<Id> = Column::new("id");
const KEY: Column<String> = Column::text("link_key", 64).unique();
const PURPOSE: Column<String> = Column::text("purpose", 20);
/// Parola yenilemede hesap; davette boştur, çünkü kişinin henüz hesabı olmayabilir.\
/// The account when a password is renewed; it is empty in an invitation, since the person may not have one
/// yet.
const ACCOUNT: Column<Option<Id>> = Column::new("account").person();
const EMAIL: Column<Option<String>> = Column::text("email", 254).personal();
const TENANT: Column<Option<Id>> = Column::new("tenant");
/// Davetin dili; dış hizmetle açılan hesap bu dille başlar.\
/// The language of the invitation; an account made with an external service starts with it.
const LANGUAGE: Column<Option<String>> = Column::text("language", 20);
const MADE: Column<Stamp> = Column::new("made");
const ENDS: Column<Stamp> = Column::new("ends");
pub(crate) const LINKS: Table = Table::new(
    "turevia_account_links",
    &[
        &ID, &KEY, &PURPOSE, &ACCOUNT, &EMAIL, &TENANT, &LANGUAGE, &MADE, &ENDS,
    ],
)
.indexes(&[Index::on(&["tenant"]), Index::on(&["ends"])]);

const INVITE: &str = "invite";
const INVITE_LIFE: Duration = Duration::from_secs(7 * 24 * 60 * 60);
#[cfg(feature = "password")]
const RESET: &str = "reset";
#[cfg(feature = "password")]
const RESET_LIFE: Duration = Duration::from_secs(30 * 60);

/// Bekleyen bir davet.\
/// A waiting invitation.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Invite {
    /// Numarası; daveti geri almak için.\
    /// Its number, for taking it back.
    pub id: Id,
    /// Davet edilen adres.\
    /// The address that was invited.
    pub email: String,
    /// Davet edilen kurum.\
    /// The tenant the person is invited to.
    pub tenant: Option<Id>,
    /// Gönderildiği an.\
    /// When it was sent.
    pub made: Stamp,
    /// Geçerliliğinin bittiği an.\
    /// When it is no longer valid.
    pub ends: Stamp,
}

impl std::fmt::Debug for Invite {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Invite")
            .field("id", &self.id)
            .field("tenant", &self.tenant)
            .finish_non_exhaustive()
    }
}

/// Davet sayfasının göstereceği bilgi.\
/// The information the invitation page shows.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Invited {
    /// Davet.\
    /// The invitation.
    pub invite: Invite,
    /// Kurumun kaydı.\
    /// The record of the tenant.
    pub tenant: Option<Tenant>,
    /// Kişinin hesabı var mı? Varsa ad ve parola sorulmaz.\
    /// Does the person have an account? If so no name and password are asked for.
    pub has_account: bool,
}

/// Kabul edilen bir davet.\
/// An accepted invitation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Accepted {
    /// Kabul eden hesap.\
    /// The account that accepted it.
    pub account: Id,
    /// Davetin numarası.\
    /// The number of the invitation.
    pub invite: Id,
    /// Davet edilen kurum.\
    /// The tenant the person was invited to.
    pub tenant: Option<Id>,
}

type After =
    Arc<dyn Fn(Accepted) -> Pin<Box<dyn Future<Output = Result<()>> + Send>> + Send + Sync>;

/// Kabul edilen davetten sonra yapılacak işler.\
/// The work to be done after an accepted invitation.
#[derive(Clone, Default)]
pub(crate) struct Followers(Vec<After>);

impl std::fmt::Debug for Followers {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Followers({})", self.0.len())
    }
}

impl Accounts {
    /// Kişiyi kuruma davet eder ve bağlantıyı e-postayla gönderir. Aynı adrese yapılan önceki davet geçersiz
    /// olur. Davetin numarasını verir; adresin hesabı olup olmadığı davet edene söylenmez.\
    /// Invites a person to the tenant and sends the link by e-mail. An invitation made before to the same
    /// address becomes invalid. It gives the number of the invitation; whether the address has an account is not
    /// told to the one who invites.
    ///
    /// # Errors
    ///
    /// Adres uygun değilse, ileti gönderilemezse veya veritabanına ulaşılamazsa.\
    /// If the address does not fit, the message cannot be sent or the database cannot be reached.
    pub async fn invite(
        &self,
        who: &Who,
        email: &str,
        language: &str,
        tenant: Option<Id>,
    ) -> Result<Id> {
        let email = read_email(email)?;
        let (key, id, now) = (fresh()?, Id::new(), self.clock.now());
        let old = PURPOSE.is(INVITE).and(EMAIL.is(email.as_str()));
        let old = old.and(tenant.map_or_else(|| TENANT.is_empty(), |one| TENANT.is(one)));
        let add = LINKS
            .insert()
            .set(&ID, id)
            .set(&KEY, digest(&[INVITE, key.reveal()]))
            .set(&PURPOSE, INVITE)
            .set(&EMAIL, email.clone())
            .set(&TENANT, tenant)
            .set(&LANGUAGE, language.to_owned())
            .set(&MADE, now)
            .set(&ENDS, now.after(INVITE_LIFE));
        let mut work = self.trail.begin(&self.db, who).await?;
        work.quiet().run(&LINKS.delete_all(old)).await?;
        work.quiet().run(&add).await?;
        work.note(event("invited", id, tenant));
        work.commit().await?;
        let about = About::Invite { key, tenant };
        self.send(By::Email(email), language, about).await?;
        Ok(id)
    }

    /// Kurumun bekleyen davetleri, yenisi önde.\
    /// The waiting invitations of the tenant, the newest first.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn invites(&self, tenant: Option<Id>) -> Result<Vec<Invite>> {
        let own = tenant.map_or_else(|| TENANT.is_empty(), |one| TENANT.is(one));
        let own = own.and(live(INVITE, self.clock.now()));
        let own = LINKS.select().filter(own).down(&MADE);
        Ok(self.db.read(&own).await?.iter().map(read).collect())
    }

    /// Daveti geri alır. Davet o kurumun değilse veya kalmadıysa bir şey yapılmaz.\
    /// Takes an invitation back. Nothing is done if it is not of that tenant or is gone.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn withdraw(&self, who: &Who, tenant: Option<Id>, invite: Id) -> Result<()> {
        let own = tenant.map_or_else(|| TENANT.is_empty(), |one| TENANT.is(one));
        let one = ID.is(invite).and(PURPOSE.is(INVITE)).and(own);
        let mut work = self.trail.begin(&self.db, who).await?;
        if work.quiet().run(&LINKS.delete_all(one)).await? > 0 {
            work.note(event("invite_withdrawn", invite, tenant));
        }
        work.commit().await
    }

    /// Davetin sayfası için bilgisi. Daveti kullanmaz.\
    /// The information of an invitation for its page. It does not use the invitation.
    ///
    /// # Errors
    ///
    /// Davet geçersizse “giriş gerekli” hatası; veritabanına ulaşılamazsa da hata.\
    /// A “sign-in required” error if the invitation is not valid; also an error if the database cannot be
    /// reached.
    pub async fn invited(&self, key: &str) -> Result<Invited> {
        let invite = read(&self.link(INVITE, key).await?);
        let tenant = match (&self.tenants, invite.tenant) {
            (Some(tenants), Some(tenant)) => tenants.some(&[tenant]).await?.pop(),
            _ => None,
        };
        let has_account = self.find(&invite.email).await?.is_some();
        Ok(Invited {
            invite,
            tenant,
            has_account,
        })
    }

    async fn link(&self, purpose: &str, key: &str) -> Result<Row> {
        let one = KEY.is(digest(&[purpose, key]));
        let one = one.and(live(purpose, self.clock.now()));
        let row = self.db.first(&LINKS.select().filter(one)).await?;
        row.ok_or_else(signed_out)
    }

    /// Daveti kabul eder ve hesabın numarasını verir. Kişinin hesabı varsa yalnız kuruma üye olur ve ad
    /// kullanılmaz; yoksa parolasız bir hesap açılır. Oturum açmaz; kişi sonra girer.\
    /// Accepts an invitation and gives the number of the account. If the person has an account they only become
    /// a member of the tenant and the name is not used; otherwise an account without a password is made. It
    /// does not open a session; the person signs in afterwards.
    ///
    /// # Errors
    ///
    /// Davet geçersizse veya kullanıldıysa “giriş gerekli” hatası; veritabanına ulaşılamazsa da hata.\
    /// A “sign-in required” error if the invitation is not valid or was used; also an error if the database
    /// cannot be reached.
    pub async fn accept(&self, key: &str, name: &str, language: &str) -> Result<Id> {
        self.accepted(key, name, language, None).await
    }

    /// [`accept`](Self::accept) gibi; yeni hesabın parolasını da yazar. Hesap varsa ve parolası hiç
    /// yazılmadıysa o da yazılır, yazıldıysa değişmez.\
    /// Like [`accept`](Self::accept), and writes the password of the new account too. If there is an account
    /// whose password was never written it is written; if it was, it does not change.
    ///
    /// # Errors
    ///
    /// Parola uygun değilse de hata verir; davet o zaman kullanılmış sayılmaz.\
    /// It gives an error if the password does not fit too; the invitation then does not count as used.
    #[cfg(feature = "password")]
    pub async fn accept_with_password(
        &self,
        key: &str,
        name: &str,
        language: &str,
        password: &str,
    ) -> Result<Id> {
        self.accepted(key, name, language, Some(password)).await
    }

    async fn accepted(
        &self,
        key: &str,
        name: &str,
        language: &str,
        password: Option<&str>,
    ) -> Result<Id> {
        let link = self.link(INVITE, key).await?;
        self.accept_link(&link, name, language, password, |_| None)
            .await
    }

    /// Daveti dış kimlikle kabul eder. Hesap ve kimliği tek işte yazılır; adresin hesabı bu sırada açıldıysa
    /// birleştirilmez.\
    /// Accepts an invitation with an external identity. The account and its identity are written in one piece
    /// of work; if the address got an account in the meantime they are not merged.
    #[cfg(feature = "external")]
    pub(crate) async fn accept_found(
        &self,
        invite: Id,
        name: &str,
        with: impl FnOnce(Id) -> (Write, Event),
    ) -> Result<()> {
        let link = ID.is(invite).and(live(INVITE, self.clock.now()));
        let link = self.db.first(&LINKS.select().filter(link)).await?;
        let link = link.ok_or_else(signed_out)?;
        let email = link.get(&EMAIL).unwrap_or_default();
        if self.find(&email).await?.is_some() {
            return Err(crate::external::taken());
        }
        let name = match name.trim() {
            "" => email.split('@').next().unwrap_or_default(),
            name => name,
        };
        let language = link.get(&LANGUAGE).unwrap_or_default();
        let with = |account| Some(with(account));
        self.accept_link(&link, name, &language, None, with).await?;
        Ok(())
    }

    async fn accept_link(
        &self,
        link: &Row,
        name: &str,
        language: &str,
        password: Option<&str>,
        with: impl FnOnce(Id) -> Option<(Write, Event)>,
    ) -> Result<Id> {
        let invite = read(link);
        let found = self.find(&invite.email).await?;
        let mut new = NewAccount::new(invite.email.as_str(), name).language(language);
        new.password = password.map(str::to_owned);
        let (id, writes) = match found {
            Some(account) => {
                let first = self.first_password(&account, password).await?;
                (account.id, first)
            }
            None => {
                let (id, add) = self.adding(new).await?;
                (id, Some(add))
            }
        };
        let who = Who::user(id.to_string());
        let mut work = self.trail.begin(&self.db, &who).await?;
        self.used_link(&mut work, link).await?;
        if let Some(write) = writes {
            work.run(&write).await?;
        }
        if let Some(tenant) = invite.tenant {
            self.join_in(&mut work, id, tenant).await?;
        }
        if let Some((write, event)) = with(id) {
            work.quiet().run(&write).await?;
            work.note(event);
        }
        work.note(event("invite_accepted", invite.id, invite.tenant));
        work.commit().await?;
        self.tell_accepted(id, &invite).await;
        Ok(id)
    }

    /// Kabul edilen davetten sonra yapılacak işi ekler; daveti kabul eden kişiye rollerini vermek gibi. Davet
    /// kabul edilmiş sayılır; iş yapılamazsa hatası günlüğe yazılır ve kişi yine girer. Birden çok iş
    /// eklenebilir.\
    /// Adds work to be done after an invitation is accepted, such as giving the person their roles. The
    /// invitation counts as accepted; if the work cannot be done its error is written to the log and the
    /// person can still sign in. Several can be added.
    pub fn accepted_by<F>(mut self, done: impl Fn(Accepted) -> F + Send + Sync + 'static) -> Self
    where
        F: Future<Output = Result<()>> + Send + 'static,
    {
        let next: After = Arc::new(move |accepted| Box::pin(done(accepted)));
        self.after.0.push(next);
        self
    }

    async fn tell_accepted(&self, account: Id, invite: &Invite) {
        for next in &self.after.0 {
            let accepted = Accepted {
                account,
                invite: invite.id,
                tenant: invite.tenant,
            };
            if let Err(cause) = next(accepted).await {
                let cause: &dyn std::error::Error = &cause;
                tracing::error!(cause, "the work after an accepted invitation failed");
            }
        }
    }

    /// Anahtarı geçersiz kılar; aynı anda gelen iki istekten yalnız biri sürer.\
    /// Makes the key invalid; of two requests at the same time only one goes on.
    async fn used_link(&self, work: &mut AuditedWork<Work>, link: &Row) -> Result<()> {
        let one = LINKS.delete_all(ID.is(link.get(&ID)));
        if work.quiet().run(&one).await? == 0 {
            return Err(signed_out());
        }
        Ok(())
    }

    /// Parolasını unutan kişiye yenileme bağlantısı gönderir. Yanıt, adresin hesabı olsa da olmasa da
    /// aynıdır; iş arkada yapılır, süresi de belli etmez.\
    /// Sends a renewal link to someone who forgot the password. The answer is the same whether the address has
    /// an account or not; the work is done behind, so the time does not tell it either.
    ///
    /// # Errors
    ///
    /// Çok istendiyse “çok istek” hatası; veritabanına ulaşılamazsa da hata.\
    /// A “too many requests” error if it was asked for too often; also an error if the database cannot be
    /// reached.
    #[cfg(feature = "password")]
    pub async fn forgot(&self, email: &str, visit: &crate::Visit) -> Result<()> {
        use crate::tries;

        let email = read_email(email)?;
        if let Some(address) = visit.address() {
            let address = tries::counted("address", &address);
            tries::take(&self.db, &self.clock, &address, self.by_address).await?;
        }
        let key = tries::counted("forgot", &email);
        tries::take(&self.db, &self.clock, &key, crate::second::SENDING).await?;
        let (own, who) = (self.clone(), visit.who(None));
        tokio::spawn(async move {
            if let Err(error) = own.send_reset(&email, &who).await {
                let cause: &(dyn std::error::Error + 'static) = &error;
                tracing::error!(cause, "the password renewal was not sent");
            }
        });
        Ok(())
    }

    #[cfg(feature = "password")]
    async fn send_reset(&self, email: &str, who: &Who) -> Result<()> {
        let account = self.find(email).await?;
        let Some(account) = account.filter(|account| account.is_open) else {
            return Ok(());
        };
        let (key, now) = (fresh()?, self.clock.now());
        let old = PURPOSE.is(RESET).and(ACCOUNT.is(account.id));
        let add = LINKS
            .insert()
            .set(&ID, Id::new())
            .set(&KEY, digest(&[RESET, key.reveal()]))
            .set(&PURPOSE, RESET)
            .set(&ACCOUNT, account.id)
            .set(&MADE, now)
            .set(&ENDS, now.after(RESET_LIFE));
        let mut work = self.trail.begin(&self.db, who).await?;
        work.quiet().run(&LINKS.delete_all(old)).await?;
        work.quiet().run(&add).await?;
        let event = Event::new("password_reset_asked");
        work.note(event.about("turevia_accounts", account.id.to_string()));
        work.commit().await?;
        let by = By::Email(account.email);
        self.send(by, &account.language, About::Reset(key)).await
    }

    /// Bağlantıdaki anahtarla yeni parolayı yazar. Kişinin bütün oturumları kapanır ve yeni oturum açılmaz;
    /// kişi yeni parolasıyla girer, ikinci adımı varsa o da sorulur.\
    /// Writes the new password with the key in the link. All sessions of the person are closed and no new one is
    /// opened; the person signs in with the new password and the second step is asked for too if there is one.
    ///
    /// # Errors
    ///
    /// Anahtar geçersizse “giriş gerekli”, parola uygun değilse `password` alanının hatası; veritabanına
    /// ulaşılamazsa da hata.\
    /// A “sign-in required” error if the key is not valid and an error of the field `password` if the password
    /// does not fit; also an error if the database cannot be reached.
    #[cfg(feature = "password")]
    pub async fn reset(&self, key: &str, password: &str) -> Result<()> {
        let link = self.link(RESET, key).await?;
        let id = link.get(&ACCOUNT).ok_or_else(signed_out)?;
        let account = self.account(id).await?;
        if !account.is_open {
            return Err(signed_out());
        }
        let digest = self.passwords.ready(password, &account).await?;
        let mut work = self
            .trail
            .begin(&self.db, &Who::user(id.to_string()))
            .await?;
        self.used_link(&mut work, &link).await?;
        let all = crate::session::ACCOUNT.is(id);
        self.write_password(&mut work, id, digest, all).await?;
        work.commit().await?;
        self.tell_password(&account).await;
        Ok(())
    }

    pub(crate) async fn clean_links(&self, now: Stamp) -> Result<u64> {
        self.db.run(&LINKS.delete_all(ENDS.at_most(now))).await
    }
}

fn live(purpose: &str, now: Stamp) -> Filter {
    PURPOSE.is(purpose).and(ENDS.more(now))
}

fn event(action: &str, invite: Id, tenant: Option<Id>) -> Event {
    let event = Event::new(action).about("turevia_account_links", invite.to_string());
    match tenant {
        Some(tenant) => event.with("tenant", tenant.to_string()),
        None => event,
    }
}

fn read(row: &Row) -> Invite {
    Invite {
        id: row.get(&ID),
        email: row.get(&EMAIL).unwrap_or_default(),
        tenant: row.get(&TENANT),
        made: row.get(&MADE),
        ends: row.get(&ENDS),
    }
}
