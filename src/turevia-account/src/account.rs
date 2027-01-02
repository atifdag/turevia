use std::collections::HashMap;
use std::fmt;
use std::time::Duration;

#[cfg(feature = "password")]
use turevia_audit::AuditedWork;
use turevia_audit::{Trail, Who};
#[cfg(feature = "password")]
use turevia_db::Work;
use turevia_db::{
    Clock, Column, Db, Error, Filter, Fixed, Id, Result, Row, Schema, Select, Stamp, Table,
    Tenants, Write,
};
use turevia_validation::{Code, EmailRule, Kind, Rule};

use crate::link::Followers;
use crate::message::Sender;
#[cfg(feature = "password")]
use crate::password::Passwords;
use crate::session::{self, Times};
use crate::tries::{self, Limit};
#[cfg(feature = "external")]
use crate::{external, fetch::Fetch};
use crate::{link, member, rules, second, service, sign_in};

pub(crate) const ID: Column<Id> = Column::new("id").person();
pub(crate) const EMAIL: Column<String> = Column::text("email", 254).unique().personal();
pub(crate) const NAME: Column<String> = Column::text("name", 120).personal();
pub(crate) const LANGUAGE: Column<String> = Column::text("language", 20);
pub(crate) const PASSWORD: Column<Option<String>> = Column::text("password", 300).secret();
pub(crate) const SYSTEM: Column<bool> = Column::new("is_system").default(Fixed::Flag(false));
pub(crate) const OPEN: Column<bool> = Column::new("is_open").default(Fixed::Flag(true));
pub(crate) const ADDED: Column<Stamp> = Column::new("added");
pub(crate) const ACCOUNTS: Table = Table::new(
    "turevia_accounts",
    &[
        &ID, &EMAIL, &NAME, &LANGUAGE, &PASSWORD, &SYSTEM, &OPEN, &ADDED,
    ],
);

/// Hesap tabloları. Kurum ayrımı olan uygulamada da kurumların veritabanında değil, ana veritabanında durur.
/// Değişiklikler ize yazıldığı için `turevia_audit::schema()` da kurulur.\
/// The tables of the accounts. In an app that separates tenants too they are in the main database, not in
/// those of the tenants. Since the changes are recorded, `turevia_audit::schema()` is made too.
#[must_use]
pub fn schema() -> Schema {
    Schema::new(
        "turevia_accounts",
        &[
            &ACCOUNTS,
            &member::MEMBERS,
            &session::SESSIONS,
            &session::KEYS,
            &sign_in::HALVES,
            &second::SECONDS,
            &rules::RULES,
            &link::LINKS,
            &service::SERVICES,
            &service::IDENTITIES,
            &service::TRIPS,
            &tries::TRIES,
        ],
    )
}

/// Bir kişinin hesabı. Parolasının özeti burada bulunmaz.\
/// The account of a person. The digest of the password is not here.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Account {
    /// Numarası; değişiklik izinde kişi bununla yazılır.\
    /// Its number; the person is written with it in the record of changes.
    pub id: Id,
    /// E-posta adresi, küçük harfle.\
    /// The e-mail address, in lower case.
    pub email: String,
    /// Adı.\
    /// The name.
    pub name: String,
    /// İletilerin yazılacağı dilin kısaltması, örneğin `tr`.\
    /// The short name of the language messages are written in, for example `tr`.
    pub language: String,
    /// Kurulumun yöneticisi mi? Yalnız o, kurum seçmeden [`Place::System`](crate::Place::System) ile girer.\
    /// Is this an administrator of the installation? Only they sign in without a tenant, with
    /// [`Place::System`](crate::Place::System).
    pub is_system: bool,
    /// Hesap açık mı?\
    /// Is the account open?
    pub is_open: bool,
    /// Eklendiği an.\
    /// When it was added.
    pub added: Stamp,
}

/// Kişisel bilgi günlüğe düşmesin diye yalnız numara görünür.\
/// Only the number is shown, so that personal information does not fall into the log.
impl fmt::Debug for Account {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Account")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

/// Eklenecek hesap.\
/// An account to be added.
#[derive(Clone)]
#[must_use]
pub struct NewAccount {
    pub(crate) email: String,
    pub(crate) name: String,
    pub(crate) language: String,
    pub(crate) password: Option<String>,
    pub(crate) is_system: bool,
}

impl fmt::Debug for NewAccount {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NewAccount").finish_non_exhaustive()
    }
}

impl NewAccount {
    /// E-postası ve adı verilen hesap. Parola verilmezse kişi ilk parolasını davetle veya parola yenileme
    /// bağlantısıyla yazar.\
    /// An account with an e-mail and a name. If no password is given the person writes the first one with an
    /// invitation or a password renewal link.
    pub fn new(email: impl Into<String>, name: impl Into<String>) -> Self {
        Self {
            email: email.into(),
            name: name.into(),
            language: "tr".to_owned(),
            password: None,
            is_system: false,
        }
    }

    /// İletilerin dili.\
    /// The language of the messages.
    pub fn language(mut self, language: impl Into<String>) -> Self {
        self.language = language.into();
        self
    }

    /// İlk parolası.\
    /// The first password.
    #[cfg(feature = "password")]
    pub fn password(mut self, password: impl Into<String>) -> Self {
        self.password = Some(password.into());
        self
    }

    /// Kurulumun yöneticisi.\
    /// An administrator of the installation.
    pub const fn system(mut self) -> Self {
        self.is_system = true;
        self
    }
}

/// Hesaplar, üyelikler ve oturumlar. Uygulama açılırken bir kez kurulur; kopyası aynı veritabanını
/// kullanır.\
/// Accounts, memberships and sessions. It is made once while the app starts; a copy uses the same database.
#[derive(Debug, Clone)]
#[must_use]
pub struct Accounts {
    pub(crate) db: Db,
    pub(crate) tenants: Option<Tenants>,
    pub(crate) trail: Trail,
    pub(crate) clock: Clock,
    pub(crate) sender: Option<Sender>,
    pub(crate) after: Followers,
    #[cfg(feature = "external")]
    pub(crate) fetch: Fetch,
    #[cfg(feature = "external")]
    pub(crate) documents: external::Documents,
    #[cfg(feature = "password")]
    pub(crate) passwords: Passwords,
    pub(crate) times: Times,
    pub(crate) by_account: Limit,
    pub(crate) by_address: Limit,
}

impl Accounts {
    /// Kurum ayrımı olmayan uygulamanın hesapları.\
    /// The accounts of an app that does not separate tenants.
    pub fn new(db: &Db) -> Self {
        let minutes = |count: u64| Duration::from_secs(count * 60);
        Self {
            db: db.clone(),
            tenants: None,
            trail: Trail::new(),
            clock: Clock::system(),
            sender: None,
            after: Followers::default(),
            #[cfg(feature = "external")]
            fetch: Fetch::default(),
            #[cfg(feature = "external")]
            documents: external::Documents::default(),
            #[cfg(feature = "password")]
            passwords: Passwords::new(),
            times: Times::default(),
            by_account: Limit {
                free: 5,
                first: minutes(1),
                longest: minutes(15),
                forget: minutes(24 * 60),
            },
            by_address: Limit {
                free: 50,
                first: minutes(1),
                longest: minutes(15),
                forget: minutes(60),
            },
        }
    }

    /// Hesapları kurumlara bağlar; girişte kişinin üyeliği aranır.\
    /// Ties the accounts to tenants; the membership of the person is looked for while signing in.
    pub fn tenants(mut self, tenants: &Tenants) -> Self {
        self.tenants = Some(tenants.clone());
        self
    }

    /// Değişikliklerin ve girişlerin yazıldığı iz.\
    /// The record that changes and sign-ins are written to.
    pub fn trail(mut self, trail: Trail) -> Self {
        self.trail = trail;
        self
    }

    /// Saati değiştirir; sınamada elle ilerletilen saat verilir.\
    /// Changes the clock; in a test a clock moved by hand is given.
    pub fn with_clock(mut self, clock: Clock) -> Self {
        self.trail = self.trail.with_clock(clock.clone());
        self.clock = clock;
        self
    }

    /// Hesapların saatine göre şimdi; anahtarların ve oturumların süresi bu saatle ölçülür.\
    /// Now by the clock of the accounts; the time of the keys and the sessions is measured with this clock.
    #[must_use]
    pub fn now(&self) -> Stamp {
        self.clock.now()
    }

    /// Parolanın kuralı.\
    /// The rule of passwords.
    #[cfg(feature = "password")]
    pub fn passwords(mut self, passwords: Passwords) -> Self {
        self.passwords = passwords;
        self
    }

    /// Oturumun süreleri.\
    /// The times of a session.
    pub const fn times(mut self, times: Times) -> Self {
        self.times = times;
        self
    }

    /// Deneme sınırları: bir hesap için ve bir adresten.\
    /// The limits on tries: for one account and from one address.
    pub const fn limits(mut self, account: Limit, address: Limit) -> Self {
        self.by_account = account;
        self.by_address = address;
        self
    }

    /// Hesap ekler.\
    /// Adds an account.
    ///
    /// # Errors
    ///
    /// E-posta veya parola uygun değilse, e-posta başka hesaptaysa veya veritabanına ulaşılamazsa.\
    /// If the e-mail or the password does not fit, the e-mail is in another account or the database cannot
    /// be reached.
    pub async fn add(&self, who: &Who, new: NewAccount) -> Result<Id> {
        let (id, add) = self.adding(new).await?;
        let mut work = self.trail.begin(&self.db, who).await?;
        work.run(&add).await?;
        work.commit().await?;
        Ok(id)
    }

    /// Yeni hesabı denetler ve yazılacak kaydını hazırlar.\
    /// Checks a new account and prepares the record to be written.
    pub(crate) async fn adding(&self, new: NewAccount) -> Result<(Id, Write)> {
        let account = Account {
            id: Id::new(),
            email: read_email(&new.email)?,
            name: new.name.trim().to_owned(),
            language: new.language,
            is_system: new.is_system,
            is_open: true,
            added: self.clock.now(),
        };
        let password = self.first_digest(&account, new.password.as_deref()).await?;
        let add = ACCOUNTS
            .insert()
            .set(&ID, account.id)
            .set(&EMAIL, account.email)
            .set(&NAME, account.name)
            .set(&LANGUAGE, account.language)
            .set(&PASSWORD, password)
            .set(&SYSTEM, account.is_system)
            .set(&OPEN, true)
            .set(&ADDED, account.added);
        Ok((account.id, add))
    }

    #[cfg(feature = "password")]
    async fn first_digest(
        &self,
        account: &Account,
        password: Option<&str>,
    ) -> Result<Option<String>> {
        match password {
            Some(password) => self.passwords.ready(password, account).await.map(Some),
            None => Ok(None),
        }
    }

    #[cfg(not(feature = "password"))]
    #[allow(clippy::unused_async)]
    async fn first_digest(&self, _: &Account, _: Option<&str>) -> Result<Option<String>> {
        Ok(None)
    }

    /// Hiç parolası olmayan hesabın ilk parolası; varsa değişmez.\
    /// The first password of an account that has none; if it has one it does not change.
    pub(crate) async fn first_password(
        &self,
        account: &Account,
        password: Option<&str>,
    ) -> Result<Option<Write>> {
        let row = ACCOUNTS.select().filter(ID.is(account.id));
        if password.is_none() || self.db.one(&row).await?.get(&PASSWORD).is_some() {
            return Ok(None);
        }
        let digest = self.first_digest(account, password).await?;
        Ok(Some(
            ACCOUNTS.update(ID.is(account.id)).set(&PASSWORD, digest),
        ))
    }

    /// Hesabın kaydı.\
    /// The record of an account.
    ///
    /// # Errors
    ///
    /// Hesap yoksa veya veritabanına ulaşılamazsa.\
    /// If there is no such account or the database cannot be reached.
    pub async fn account(&self, id: Id) -> Result<Account> {
        let row = self.db.one(&shown(id)).await?;
        Ok(read(&row))
    }

    /// E-postası verilen hesap.\
    /// The account with the given e-mail.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn find(&self, email: &str) -> Result<Option<Account>> {
        let Ok(email) = read_email(email) else {
            return Ok(None);
        };
        let row = self.db.first(&columns(EMAIL.is(email))).await?;
        Ok(row.as_ref().map(read))
    }

    /// Numaraları verilen hesaplar; silinmiş olan listede bulunmaz.\
    /// The accounts with the given numbers; an erased one is not in the list.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn some(&self, ids: impl IntoIterator<Item = Id>) -> Result<Vec<Account>> {
        let rows = self.db.read(&columns(ID.is_one_of(ids))).await?;
        Ok(rows.iter().map(read).collect())
    }

    /// Numaraları verilen hesapların adları; iz listesi gibi ekranlarda numara yerine yazılır. Silinmiş kişi ve
    /// hesap numarası olmayan yazı atlanır.\
    /// The names of the accounts with the given numbers; they are written instead of the numbers on screens such
    /// as the record of changes. An erased person and a text that is not an account number are left out.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn names<'a>(
        &self,
        ids: impl IntoIterator<Item = &'a str>,
    ) -> Result<HashMap<String, String>> {
        let ids = ids.into_iter().filter_map(|id| id.parse::<Id>().ok());
        let found = ACCOUNTS.select().filter(ID.is_one_of(ids));
        let rows = self.db.read(&found.only(&[&ID, &NAME])).await?;
        let names = rows.iter().map(|row| (row.get(&ID), row.get(&NAME)));
        let names = names.filter(|(_, name)| !name.is_empty());
        Ok(names.map(|(id, name)| (id.to_string(), name)).collect())
    }

    /// Adını ve iletilerinin dilini değiştirir.\
    /// Changes the name and the language of the messages.
    ///
    /// # Errors
    ///
    /// Hesap yoksa, ad uzunsa veya veritabanına ulaşılamazsa.\
    /// If there is no such account, the name is too long or the database cannot be reached.
    pub async fn change(&self, who: &Who, id: Id, name: &str, language: &str) -> Result<()> {
        let change = ACCOUNTS.update(ID.is(id)).set(&NAME, name.trim());
        let mut work = self.trail.begin(&self.db, who).await?;
        work.run(&change.set(&LANGUAGE, language)).await?;
        work.commit().await
    }

    /// Hesabı kapatır veya açar. Kapanınca bütün oturumları da kapanır.\
    /// Closes or opens an account. All its sessions are closed with it.
    ///
    /// # Errors
    ///
    /// Hesap yoksa veya veritabanına ulaşılamazsa.\
    /// If there is no such account or the database cannot be reached.
    pub async fn set_open(&self, who: &Who, id: Id, open: bool) -> Result<()> {
        let mut work = self.trail.begin(&self.db, who).await?;
        work.run(&ACCOUNTS.update(ID.is(id)).set(&OPEN, open))
            .await?;
        if !open {
            self.close_in(&mut work, session::ACCOUNT.is(id), "account_closed")
                .await?;
        }
        work.commit().await
    }

    /// Hesabı bütünüyle bitirir: hesap kapanır, parolası, üyelikleri, ikinci adımları ve bekleyen girişleri
    /// silinir. Kaydın kendisi durur, çünkü değişiklik izi onun numarasını gösterir. Adını, adresini ve
    /// oturumlarının cihaz bilgisini `turevia-privacy` paketindeki `People` bu tabloların tanımıyla siler.\
    /// Ends the account as a whole: it is closed and its password, memberships, second steps and waiting
    /// sign-ins are deleted. The record itself stays, since the record of changes points to its number. Its
    /// name, its address and the device information of its sessions are erased by `People` of the
    /// `turevia-privacy` package with the definition of these tables.
    ///
    /// # Errors
    ///
    /// Hesap yoksa veya veritabanına ulaşılamazsa.\
    /// If there is no such account or the database cannot be reached.
    pub async fn end(&self, who: &Who, account: Id) -> Result<()> {
        let mut work = self.trail.begin(&self.db, who).await?;
        let close = ACCOUNTS.update(ID.is(account));
        work.run(&close.set(&OPEN, false).set(&PASSWORD, None))
            .await?;
        self.close_in(&mut work, session::ACCOUNT.is(account), "account_ended")
            .await?;
        for table in [
            member::MEMBERS,
            second::SECONDS,
            sign_in::HALVES,
            link::LINKS,
        ] {
            let own = table.delete_all(table.of_person(account));
            work.quiet().run(&own).await?;
        }
        work.commit().await
    }

    /// Girmiş kişinin parolasını yeniden denetler; ikinci adımı kaldırmak gibi önemli bir işten önce
    /// kullanılır.\
    /// Checks the password of a signed-in person again; it is used before an important action such as removing the
    /// second step.
    ///
    /// # Errors
    ///
    /// Parola yanlışsa `old_password` alanının hatası, çok denendiyse “çok istek” hatası; veritabanına
    /// ulaşılamazsa da hata.\
    /// An error of the field `old_password` if the password is wrong and a “too many requests” error if there
    /// were too many tries; also an error if the database cannot be reached.
    #[cfg(feature = "password")]
    pub async fn check_password(&self, session: &crate::Session, password: &str) -> Result<()> {
        let id = session.account;
        let key = tries::counted("own_password", &id.to_string());
        tries::take(&self.db, &self.clock, &key, self.by_account).await?;
        let row = self.db.one(&ACCOUNTS.select().filter(ID.is(id))).await?;
        let kept = row.get(&PASSWORD);
        if !self.passwords.is_right(password, kept.as_deref()).await? {
            let error = turevia_validation::Error::new(Code::NotAccepted);
            return Err(Error::refused("old_password", error));
        }
        tries::forget(&self.db, &key).await
    }

    /// Kişinin kendi parolasını değiştirir. Şimdiki oturum açık kalır, ötekiler kapanır.\
    /// Changes the person's own password. The current session stays open and the others are closed.
    ///
    /// # Errors
    ///
    /// Eski parola yanlışsa `old_password`, yenisi uygun değilse `password` alanının hatası; çok denendiyse
    /// veya veritabanına ulaşılamazsa da hata.\
    /// An error of the field `old_password` if the old password is wrong and of `password` if the new one does
    /// not fit; also an error if there were too many tries or the database cannot be reached.
    #[cfg(feature = "password")]
    pub async fn change_password(
        &self,
        session: &crate::Session,
        old: &str,
        new: &str,
    ) -> Result<()> {
        self.check_password(session, old).await?;
        let account = self.account(session.account).await?;
        let digest = self.passwords.ready(new, &account).await?;
        let others = session::ACCOUNT.is(account.id);
        let others = others.and(session::ID.is_not(session.id));
        let mut work = self.trail.begin(&self.db, &session.who()).await?;
        self.write_password(&mut work, account.id, digest, others)
            .await?;
        work.commit().await?;
        self.tell_password(&account).await;
        Ok(())
    }

    /// Yeni parolanın özetini yazar ve verilen oturumları kapatır.\
    /// Writes the digest of the new password and closes the given sessions.
    #[cfg(feature = "password")]
    pub(crate) async fn write_password(
        &self,
        work: &mut AuditedWork<Work>,
        account: Id,
        digest: String,
        close: Filter,
    ) -> Result<()> {
        let write = ACCOUNTS.update(ID.is(account)).set(&PASSWORD, digest);
        work.run(&write).await?;
        self.close_in(work, close, "password_changed").await
    }

    /// Parolanın değiştiğini kişiye bildirir. İleti gitmese de parola değişmiştir; hata yalnız günlüğe
    /// yazılır.\
    /// Tells the person that the password changed. The password has changed even if the message does not go;
    /// the error is only written to the log.
    #[cfg(feature = "password")]
    pub(crate) async fn tell_password(&self, account: &Account) {
        if self.sender.is_none() {
            return;
        }
        let by = crate::By::Email(account.email.clone());
        let sent = self.send(by, &account.language, crate::About::PasswordChanged);
        if let Err(error) = sent.await {
            let cause: &(dyn std::error::Error + 'static) = &error;
            tracing::warn!(cause, "the password change was not told");
        }
    }
}

/// Parolanın özeti dışındaki sütunlar.\
/// The columns other than the digest of the password.
fn columns(filter: Filter) -> Select {
    let columns: [&dyn turevia_db::AnyColumn; 7] =
        [&ID, &EMAIL, &NAME, &LANGUAGE, &SYSTEM, &OPEN, &ADDED];
    ACCOUNTS.select().filter(filter).only(&columns)
}

pub(crate) fn shown(id: Id) -> Select {
    columns(ID.is(id))
}

pub(crate) fn read(row: &Row) -> Account {
    Account {
        id: row.get(&ID),
        email: row.get(&EMAIL),
        name: row.get(&NAME),
        language: row.get(&LANGUAGE),
        is_system: row.get(&SYSTEM),
        is_open: row.get(&OPEN),
        added: row.get(&ADDED),
    }
}

/// Aynı adres iki biçimde yazılıp iki hesap açılmasın diye küçük harfe çevrilir.\
/// It is turned into lower case, so that one address written in two ways does not make two accounts.
pub(crate) fn read_email(email: &str) -> Result<String> {
    let read = EmailRule.read(&turevia_locale::Locale::ENGLISH, email);
    let missing = || turevia_validation::Error::new(Code::Required);
    let read = read.and_then(|read| read.ok_or_else(missing));
    read.map(|read| read.to_lowercase())
        .map_err(|error| Error::refused("email", error))
}

/// Girilmemiş veya kapanmış oturumun hatası.\
/// The error for a session that is not open.
pub(crate) fn signed_out() -> Error {
    Error::new(Kind::SignInRequired, "there is no open session")
}
