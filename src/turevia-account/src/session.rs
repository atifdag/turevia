//! Oturumlar ve anahtarları.\
//! Sessions and their keys.

use std::fmt;
use std::time::Duration;

use turevia_audit::{AuditedWork, Event, Who};
use turevia_config::Secret;
use turevia_db::{Column, Error, Filter, Id, Index, Result, Row, Stamp, Table, Work};
use turevia_validation::Kind;

use crate::account::{ACCOUNTS, signed_out};
use crate::key::{digest, fresh};
use crate::sign_in::{Half, Visit, located};
use crate::{Accounts, tries};

pub(crate) const ID: Column<Id> = Column::new("id");
pub(crate) const ACCOUNT: Column<Id> = Column::new("account").links(&ACCOUNTS).person();
pub(crate) const TENANT: Column<Option<Id>> = Column::new("tenant");
pub(crate) const METHOD: Column<String> = Column::text("method", 40);
pub(crate) const STEPS: Column<i64> = Column::new("steps");
const STAY: Column<bool> = Column::new("stay");
const BOUND: Column<bool> = Column::new("is_bound");
const DEVICE: Column<Option<String>> = Column::text("device", 200).personal();
const ADDRESS: Column<Option<String>> = Column::text("address", 64).personal();
const STARTED: Column<Stamp> = Column::new("started");
const SEEN: Column<Stamp> = Column::new("seen");
pub(crate) const ENDS: Column<Stamp> = Column::new("ends");
const CLOSED: Column<Option<Stamp>> = Column::new("closed");
const REASON: Column<Option<String>> = Column::text("reason", 40);
pub(crate) const SESSIONS: Table = Table::new(
    "turevia_sessions",
    &[
        &ID, &ACCOUNT, &TENANT, &METHOD, &STEPS, &STAY, &BOUND, &DEVICE, &ADDRESS, &STARTED, &SEEN,
        &ENDS, &CLOSED, &REASON,
    ],
)
.indexes(&[Index::on(&["ends"])]);

/// Bir yenileme anahtarı ve onunla verilen giriş anahtarı. Anahtarların yalnız özetleri durur.\
/// A renewal key and the access key given with it. Only the digests of the keys stand here.
const RENEWAL: Column<String> = Column::text("renewal", 64);
const ENTRY: Column<String> = Column::text("entry", 64).unique();
const SESSION: Column<Id> = Column::new("session").links(&SESSIONS);
const ENTRY_ENDS: Column<Stamp> = Column::new("entry_ends");
const RENEWAL_ENDS: Column<Stamp> = Column::new("renewal_ends");
const USED: Column<Option<Stamp>> = Column::new("used");
/// Bunu doğuran yenileme anahtarı.\
/// The renewal key this one came from.
const PARENT: Column<Option<String>> = Column::text("parent", 64);
pub(crate) const KEYS: Table = Table::new(
    "turevia_session_keys",
    &[
        &RENEWAL,
        &ENTRY,
        &SESSION,
        &ENTRY_ENDS,
        &RENEWAL_ENDS,
        &USED,
        &PARENT,
    ],
)
.key(&["renewal"])
.indexes(&[Index::on(&["parent"])]);

/// Oturumun süreleri.\
/// The times of a session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Times {
    /// Giriş anahtarının ömrü; varsayılan 15 dakika.\
    /// The life of the access key; 15 minutes by default.
    pub entry: Duration,
    /// Kullanılmayan oturumun kapanma süresi; varsayılan 12 saat.\
    /// The time after which an unused session closes; 12 hours by default.
    pub idle: Duration,
    /// “Oturum açık kalsın” seçilince kullanılmayan oturumun kapanma süresi; varsayılan 30 gün.\
    /// The time after which an unused session closes if “stay signed in” was chosen; 30 days by default.
    pub stay: Duration,
    /// Kullanılsa da oturumun en uzun süresi; varsayılan 90 gün.\
    /// The longest time of a session even if it is used; 90 days by default.
    pub longest: Duration,
    /// Yanıtı kaybolan yenileme isteğinin yinelenebildiği süre; varsayılan sıfırdır ve anahtarın ikinci
    /// gelişi oturumu kapatır.\
    /// The time in which a renewal whose answer was lost can be repeated; it is zero by default and the
    /// second use of the key closes the session.
    ///
    /// Bağlantısı sık kopan telefonlarda birkaç saniye verilebilir. Yeni anahtar kullanılmadıysa yerine
    /// yenisi verilir; kullanıldıysa oturum yine kapanır.\
    /// A few seconds can be given for phones whose connection often breaks. If the new key was not used
    /// another is given in its place; if it was, the session still closes.
    pub repeat: Duration,
}

impl Default for Times {
    fn default() -> Self {
        let minutes = |count: u64| Duration::from_secs(count * 60);
        let days = |count: u64| minutes(count * 24 * 60);
        Self {
            entry: minutes(15),
            idle: minutes(12 * 60),
            stay: days(30),
            longest: days(90),
            repeat: Duration::ZERO,
        }
    }
}

/// Açık bir oturum. Kişinin neye izinli olduğunu söylemez; o karar her seferinde sunucudaki kayıttan
/// verilir.\
/// An open session. It does not tell what the person is allowed to do; that decision is made from the records
/// on the server every time.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Session {
    /// Numarası.\
    /// Its number.
    pub id: Id,
    /// Hesap.\
    /// The account.
    pub account: Id,
    /// Girilen kurum. Kurumu açmak için [`Across::Record`](turevia_db::Across::Record) ile verilir.\
    /// The tenant signed in to. It is given with [`Across::Record`](turevia_db::Across::Record) to open the
    /// tenant.
    pub tenant: Option<Id>,
    /// Giriş yöntemi.\
    /// The way of signing in.
    pub method: String,
    /// Geçilen adım sayısı.\
    /// The number of steps passed.
    pub steps: u32,
    /// Oturum, kurumun kendi yöntemiyle açıldı ve yalnız bu kurumda geçerli.\
    /// The session was opened with the tenant's own method and holds only in this tenant.
    pub is_bound: bool,
    /// Cihazın yazısı.\
    /// The text of the device.
    pub device: String,
    /// Son yenilemenin geldiği adres.\
    /// The address the last renewal came from.
    pub address: String,
    /// Açıldığı an.\
    /// When it was opened.
    pub started: Stamp,
    /// Son yenilendiği an.\
    /// When it was last renewed.
    pub seen: Stamp,
}

impl fmt::Debug for Session {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Session")
            .field("id", &self.id)
            .field("account", &self.account)
            .field("tenant", &self.tenant)
            .finish_non_exhaustive()
    }
}

impl Session {
    /// Değişiklik izine yazılacak kişi.\
    /// The person to be written to the record of changes.
    pub fn who(&self) -> Who {
        Who::user(self.account.to_string())
    }

    /// Hesabın kendisini değiştirebilecek kişi: ikinci adım, telefon ve dış kimlik eklemek veya kaldırmak,
    /// başka kurumdaki oturumu kapatmak bununla sorulur.\
    /// The person who may change the account itself: this is asked before adding or removing a second step, a
    /// phone or an external identity and before closing a session in another tenant.
    ///
    /// # Errors
    ///
    /// Oturum kurumun kendi yöntemiyle ([`Method::of_tenant`](crate::Method::of_tenant)) açıldıysa “izin yok”
    /// hatası. O yöntemi kurumun yöneticisi yönetir; hesap ise kişinindir.\
    /// A “not allowed” error if the session was opened with the tenant's own method
    /// ([`Method::of_tenant`](crate::Method::of_tenant)). That method is run by the administrator of the
    /// tenant, while the account is the person's.
    pub fn owner(&self) -> Result<Id> {
        if self.is_bound {
            let text = "a session of a tenant cannot change the account";
            return Err(Error::new(Kind::NotAllowed, text));
        }
        Ok(self.account)
    }
}

/// Açılan veya yenilenen oturumun anahtarları. Anahtarlar yalnız burada okunur; sunucu onları saklamaz.\
/// The keys of a session that was opened or renewed. The keys are readable only here; the server does not
/// keep them.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Opened {
    /// Oturum.\
    /// The session.
    pub session: Session,
    /// Her istekle gönderilen giriş anahtarı.\
    /// The access key sent with every request.
    pub access: Secret,
    /// Giriş anahtarının bittiği an.\
    /// When the access key ends.
    pub access_ends: Stamp,
    /// Yalnız yenileme isteğinde gönderilen ve bir kez kullanılan anahtar.\
    /// The key sent only with a renewal request and used once.
    pub renewal: Secret,
    /// Yenilenmezse oturumun kapanacağı an.\
    /// When the session closes if it is not renewed.
    pub renewal_ends: Stamp,
    /// Kişi “oturum açık kalsın” dedi mi? Demediyse anahtarlar tarayıcı kapanınca unutulan çerezde durur.\
    /// Did the person choose “stay signed in”? If not the keys are in a cookie that is forgotten when the
    /// browser closes.
    pub stay: bool,
}

impl Accounts {
    /// Giriş anahtarının oturumu; her isteğin başında çağrılır. Kapatılan oturumun anahtarı hemen
    /// geçersizdir.\
    /// The session of an access key; it is called at the start of every request. The key of a closed session
    /// is not valid right away.
    ///
    /// # Errors
    ///
    /// Anahtar yoksa, süresi dolduysa veya oturum kapandıysa “giriş gerekli” hatası; veritabanına
    /// ulaşılamazsa da hata.\
    /// A “sign-in required” error if there is no such key, its time is over or the session was closed; also
    /// an error if the database cannot be reached.
    pub async fn session(&self, access: &str) -> Result<Session> {
        let now = self.clock.now();
        let key = ENTRY.is(digest(&["entry", access]));
        let key = KEYS.select().filter(key.and(ENTRY_ENDS.more(now)));
        let key = self.db.first(&key).await?.ok_or_else(signed_out)?;
        let open = SESSIONS.select().filter(open(key.get(&SESSION), now));
        let row = self.db.first(&open).await?.ok_or_else(signed_out)?;
        Ok(read(&row))
    }

    /// Yenileme anahtarıyla yeni anahtarlar verir. Anahtar bir kez kullanılır; ikinci kez gelirse çalınmış
    /// sayılır ve oturum kapatılır.\
    /// Gives new keys with a renewal key. The key is used once; if it comes a second time it counts as
    /// stolen and the session is closed.
    ///
    /// # Errors
    ///
    /// Anahtar geçersizse veya oturum kapandıysa “giriş gerekli” hatası; veritabanına ulaşılamazsa da
    /// hata.\
    /// A “sign-in required” error if the key is not valid or the session was closed; also an error if the
    /// database cannot be reached.
    pub async fn renew(&self, renewal: &str, visit: &Visit) -> Result<Opened> {
        let now = self.clock.now();
        let own = digest(&["renewal", renewal]);
        let found = KEYS.select().filter(RENEWAL.is(own.as_str()));
        let key = self.db.first(&found).await?.ok_or_else(signed_out)?;
        let id = key.get(&SESSION);
        let found = SESSIONS.select().filter(open(id, now));
        let row = self.db.first(&found).await?.ok_or_else(signed_out)?;
        let session = read(&row);

        let mut work = self.db.begin().await?;
        let take = RENEWAL.is(own.as_str()).and(USED.is_empty());
        let take = KEYS.update_all(take).set(&USED, now);
        if work.run(&take).await? == 0 && !self.repeated(&mut work, &own, &key, now).await? {
            work.undo().await?;
            self.stolen(&session, visit).await?;
            return Err(signed_out());
        }
        if key.get(&RENEWAL_ENDS) <= now {
            return Err(signed_out());
        }
        // Oturum bu sırada kapatıldıysa yeni anahtar verilmez.
        // No new key is given if the session was closed in the meantime.
        let seen = SESSIONS.update_all(open(id, now)).set(&SEEN, now);
        let seen = seen
            .set(&DEVICE, visit.device())
            .set(&ADDRESS, visit.address());
        if work.run(&seen).await? == 0 {
            return Err(signed_out());
        }
        let ends = row.get(&ENDS);
        let opened = self.keys(&mut work, session, row.get(&STAY), ends, Some(own));
        let opened = opened.await?;
        work.commit().await?;
        Ok(opened)
    }

    /// Yinelenen istek, yanıtı kaybolan ilk istek olabilir mi? Öyleyse kullanılmamış yeni anahtar geçersiz
    /// kılınır.\
    /// Can the repeated request be the first one whose answer was lost? If so the unused new key is made
    /// invalid.
    async fn repeated(&self, work: &mut Work, own: &str, key: &Row, now: Stamp) -> Result<bool> {
        let used = key.get(&USED).unwrap_or(now);
        if self.times.repeat.is_zero() || used.after(self.times.repeat) < now {
            return Ok(false);
        }
        let child = PARENT.is(own).and(USED.is_empty());
        let child = KEYS.update_all(child).set(&USED, now).set(&ENTRY_ENDS, now);
        Ok(work.run(&child).await? == 1)
    }

    async fn stolen(&self, session: &Session, visit: &Visit) -> Result<()> {
        tracing::warn!(session = %session.id, "a renewal key was used twice");
        let mut work = self
            .trail
            .begin(&self.db, &visit.who(Some(session.account)))
            .await?;
        self.close_in(&mut work, ID.is(session.id), "key_used_twice")
            .await?;
        work.commit().await
    }

    /// Oturumun yeni anahtarlarını yazar.\
    /// Writes the new keys of a session.
    async fn keys(
        &self,
        work: &mut Work,
        session: Session,
        stay: bool,
        ends: Stamp,
        parent: Option<String>,
    ) -> Result<Opened> {
        let now = self.clock.now();
        let (access, renewal) = (fresh()?, fresh()?);
        let idle = if stay {
            self.times.stay
        } else {
            self.times.idle
        };
        let access_ends = now.after(self.times.entry).min(ends);
        let renewal_ends = now.after(idle).min(ends);
        let add = KEYS
            .insert()
            .set(&RENEWAL, digest(&["renewal", renewal.reveal()]))
            .set(&ENTRY, digest(&["entry", access.reveal()]))
            .set(&SESSION, session.id)
            .set(&ENTRY_ENDS, access_ends)
            .set(&RENEWAL_ENDS, renewal_ends)
            .set(&PARENT, parent);
        work.run(&add).await?;
        Ok(Opened {
            session,
            access,
            access_ends,
            renewal,
            renewal_ends,
            stay,
        })
    }

    /// Bütün adımları biten girişin oturumunu açar ve ize yazar.\
    /// Opens the session of a sign-in whose steps are all done and records it.
    pub(crate) async fn open(&self, half: &Half, visit: &Visit) -> Result<Opened> {
        let now = self.clock.now();
        let session = Session {
            id: Id::new(),
            account: half.account,
            tenant: half.tenant,
            method: half.method.clone(),
            steps: half.steps,
            is_bound: half.bound,
            device: visit.device().unwrap_or_default(),
            address: visit.address().unwrap_or_default(),
            started: now,
            seen: now,
        };
        let ends = now.after(self.times.longest);
        let add = SESSIONS
            .insert()
            .set(&ID, session.id)
            .set(&ACCOUNT, session.account)
            .set(&TENANT, session.tenant)
            .set(&METHOD, session.method.as_str())
            .set(&STEPS, i64::from(session.steps))
            .set(&STAY, half.stay)
            .set(&BOUND, half.bound)
            .set(&DEVICE, visit.device())
            .set(&ADDRESS, visit.address())
            .set(&STARTED, now)
            .set(&SEEN, now)
            .set(&ENDS, ends);
        let who = visit.who(Some(half.account));
        let mut work = self.trail.begin(&self.db, &who).await?;
        work.quiet().run(&add).await?;
        let opened = self
            .keys(work.quiet(), session, half.stay, ends, None)
            .await?;
        let event = Event::new("signed_in").about("turevia_accounts", half.account.to_string());
        let event = event.with("method", half.method.as_str());
        work.note(located(event, Some(half.account), half.tenant, visit));
        work.commit().await?;
        Ok(opened)
    }

    /// Oturumu kapatır; anahtarları hemen geçersiz olur.\
    /// Closes the session; its keys are not valid right away.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn sign_out(&self, session: &Session) -> Result<()> {
        let who = session.who();
        self.close(&who, ID.is(session.id), "signed_out").await
    }

    /// Kişinin açık oturumları, en son kullanılan önde.\
    /// The open sessions of the person, the last used first.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn sessions(&self, account: Id) -> Result<Vec<Session>> {
        let now = self.clock.now();
        let own = ACCOUNT.is(account).and(CLOSED.is_empty());
        let own = SESSIONS.select().filter(own.and(ENDS.more(now)));
        let all = self.db.read(&own.down(&SEEN)).await?;
        // Yenilenmediği için süresi dolan oturum da kapanmış sayılır.
        // A session whose time is over because it was not renewed counts as closed too.
        let live = all.iter().filter(|row| {
            let idle = if row.get(&STAY) {
                self.times.stay
            } else {
                self.times.idle
            };
            row.get(&SEEN).after(idle) > now
        });
        Ok(live.map(read).collect())
    }

    /// Hesabın bir oturumunu kapatır. Kişi kendi oturumunu, yönetici başkasınınkini kapatır.\
    /// Closes one session of the account. A person closes their own and an administrator someone else's.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa. Hesabın böyle bir oturumu yoksa bir şey yapılmaz.\
    /// If the database cannot be reached. Nothing is done if the account has no such session.
    pub async fn close_session(&self, who: &Who, account: Id, session: Id) -> Result<()> {
        let one = ACCOUNT.is(account).and(ID.is(session));
        self.close(who, one, "closed").await
    }

    /// Hesabın bütün oturumlarını kapatır; `except` açık kalır.\
    /// Closes all sessions of the account; `except` stays open.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn close_sessions(&self, who: &Who, account: Id, except: Option<Id>) -> Result<()> {
        let mut all = ACCOUNT.is(account);
        if let Some(except) = except {
            all = all.and(ID.is_not(except));
        }
        self.close(who, all, "closed").await
    }

    async fn close(&self, who: &Who, which: Filter, reason: &'static str) -> Result<()> {
        let mut work = self.trail.begin(&self.db, who).await?;
        self.close_in(&mut work, which, reason).await?;
        work.commit().await
    }

    /// Uyan açık oturumları aynı işin içinde kapatır ve her hesap için ize bir olay yazar.\
    /// Closes the matching open sessions in the same work and records one event for each account.
    pub(crate) async fn close_in(
        &self,
        work: &mut AuditedWork<Work>,
        which: Filter,
        reason: &'static str,
    ) -> Result<()> {
        let which = which.and(CLOSED.is_empty());
        let found = SESSIONS.select().filter(which).only(&[&ID, &ACCOUNT]);
        let found = work.read(&found).await?;
        let mut accounts: Vec<(Id, u32)> = Vec::new();
        for row in &found {
            let close = ID.is(row.get(&ID)).and(CLOSED.is_empty());
            let close = SESSIONS.update_all(close).set(&REASON, reason.to_owned());
            let close = close.set(&CLOSED, self.clock.now());
            if work.quiet().run(&close).await? == 0 {
                continue;
            }
            let account = row.get(&ACCOUNT);
            match accounts.iter_mut().find(|(one, _)| *one == account) {
                Some((_, count)) => *count += 1,
                None => accounts.push((account, 1)),
            }
        }
        for (account, count) in accounts {
            let event = Event::new("sessions_closed");
            let event = event.about("turevia_accounts", account.to_string());
            work.note(
                event
                    .with("reason", reason)
                    .with("count", count.to_string()),
            );
        }
        Ok(())
    }

    /// Bitmiş oturumların, yarım girişlerin ve eski denemelerin kayıtlarını siler. Günde bir kez çalışan
    /// bir işten çağırın; çağrılmazsa giriş yine doğru çalışır, yalnız tablolar büyür.\
    /// Deletes the records of ended sessions, unfinished sign-ins and old tries. Call it from a job that runs
    /// once a day; signing in still works right if it is not called, only the tables grow.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn clean(&self) -> Result<u64> {
        let now = self.clock.now();
        let old = ENDS.at_most(now).or(CLOSED.at_most(now));
        let old = SESSIONS.select().filter(old).only(&[&ID]);
        let mut count = 0;
        for row in self.db.read(&old).await? {
            let id = row.get(&ID);
            let mut work = self.db.begin().await?;
            count += work.run(&KEYS.delete_all(SESSION.is(id))).await?;
            count += work.run(&SESSIONS.delete_all(ID.is(id))).await?;
            work.commit().await?;
        }
        count += self.clean_halves(now).await? + self.clean_links(now).await?;
        #[cfg(feature = "external")]
        {
            count += self.clean_trips(now).await?;
        }
        let forget = self.by_account.forget.max(self.by_address.forget);
        Ok(count + tries::clean(&self.db, now.before(forget)).await?)
    }
}

fn open(id: Id, now: Stamp) -> Filter {
    ID.is(id).and(CLOSED.is_empty()).and(ENDS.more(now))
}

fn read(row: &Row) -> Session {
    Session {
        id: row.get(&ID),
        account: row.get(&ACCOUNT),
        tenant: row.get(&TENANT),
        method: row.get(&METHOD),
        steps: u32::try_from(row.get(&STEPS)).unwrap_or(1),
        is_bound: row.get(&BOUND),
        device: row.get(&DEVICE).unwrap_or_default(),
        address: row.get(&ADDRESS).unwrap_or_default(),
        started: row.get(&STARTED),
        seen: row.get(&SEEN),
    }
}
