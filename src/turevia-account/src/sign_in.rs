//! Girişin adımları.\
//! The steps of signing in.

use std::time::Duration;

use turevia_audit::{Event, Who};
use turevia_config::Secret;
use turevia_db::{Column, Error, Id, Index, Result, Row, Stamp, Table, Tenant};
use turevia_validation::Kind;

use crate::account::{ACCOUNTS, signed_out};
use crate::key::{digest, fresh};
use crate::rules::is_name;
use crate::second::wrong_code;
use crate::{Accounts, Opened, Rules, Session, Way, account, tries};

/// Yarım kalan girişin anahtarının özeti.\
/// The digest of the key of an unfinished sign-in.
const KEY: Column<String> = Column::text("half_key", 64);
const ACCOUNT: Column<Id> = Column::new("account").links(&ACCOUNTS).person();
/// `any`, `system` veya kurumun numarası.\
/// `any`, `system` or the number of the tenant.
const PLACE: Column<String> = Column::text("place", 36);
const METHOD: Column<String> = Column::text("method", 40);
const STEPS: Column<i64> = Column::new("steps");
const STAY: Column<bool> = Column::new("stay");
const BOUND: Column<bool> = Column::new("is_bound");
/// Bu giriş için gönderilen kodun özeti ve ömrü.\
/// The digest of the code sent for this sign-in and its life.
const CODE: Column<Option<String>> = Column::text("code", 64).secret();
const CODE_ENDS: Column<Option<Stamp>> = Column::new("code_ends");
const ENDS: Column<Stamp> = Column::new("ends");
pub(crate) const HALVES: Table = Table::new(
    "turevia_half_sign_ins",
    &[
        &KEY, &ACCOUNT, &PLACE, &METHOD, &STEPS, &STAY, &BOUND, &CODE, &CODE_ENDS, &ENDS,
    ],
)
.key(&["half_key"])
.indexes(&[Index::on(&["ends"])]);

/// Yarım girişin ömrü.\
/// The life of an unfinished sign-in.
const LIFE: Duration = Duration::from_secs(10 * 60);

/// İsteğin geldiği yer. Adresi ve cihazı kişi açık oturumlar listesinde görür; adres deneme sınırında da
/// kullanılır.\
/// Where the request came from. The person sees the address and the device in the list of open sessions; the
/// address is used for the limit on tries too.
#[derive(Debug, Clone, Default)]
#[must_use]
pub struct Visit {
    address: String,
    device: String,
    request: String,
    stay: bool,
}

impl Visit {
    /// İsteğin geldiği adres ve cihazın yazısı. Uygulama bir ara sunucunun arkasındaysa kullanıcının
    /// adresini verin; yoksa bütün kullanıcılar aynı sınırı paylaşır.\
    /// The address the request came from and the text of the device. If the app is behind a proxy give the
    /// address of the user; otherwise all users share the same limit.
    pub fn new(address: impl Into<String>, device: impl Into<String>) -> Self {
        Self {
            address: address.into(),
            device: device.into(),
            ..Self::default()
        }
    }

    /// Kişi “oturum açık kalsın” seçti.\
    /// The person chose “stay signed in”.
    pub const fn stay(mut self, stay: bool) -> Self {
        self.stay = stay;
        self
    }

    #[cfg(feature = "external")]
    pub(crate) const fn stays(&self) -> bool {
        self.stay
    }

    /// İsteğin numarası; değişiklik izine yazılır.\
    /// The number of the request; it is written to the record of changes.
    pub fn request(mut self, number: impl Into<String>) -> Self {
        self.request = number.into();
        self
    }

    /// Ayrıntı sütuna sığacak kadar kısaltılır, boşsa yazılmaz.\
    /// The detail is cut to fit the column and is not written if it is empty.
    pub(crate) fn device(&self) -> Option<String> {
        short(&self.device, 200)
    }

    pub(crate) fn address(&self) -> Option<String> {
        short(&self.address, 64)
    }

    pub(crate) fn who(&self, account: Option<Id>) -> Who {
        let who = account.map_or_else(
            || Who::job("sign_in"),
            |account| Who::user(account.to_string()),
        );
        if self.request.is_empty() {
            who
        } else {
            who.request(self.request.as_str())
        }
    }
}

/// Uzunluk UTF-16 birimiyle ölçülür; SQL Server sütunu böyle sayar.\
/// The length is measured in UTF-16 units; a SQL Server column counts that way.
fn short(text: &str, most: usize) -> Option<String> {
    let mut left = most;
    let fits = text.trim().chars().take_while(|letter| {
        let own = letter.len_utf16();
        let fits = own <= left;
        left = left.saturating_sub(own);
        fits
    });
    let text: String = fits.collect();
    (!text.is_empty()).then_some(text)
}

/// Nereye girildiği.\
/// Where the person signs in to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// Kişinin üye olduğu kurum; birden çoksa [`Next::Choose`] ile sorulur. Kurum ayrımı olmayan uygulamada
    /// da bu verilir.\
    /// The tenant the person is a member of; if there are more than one they are asked with
    /// [`Next::Choose`]. It is given in an app that does not separate tenants too.
    Any,
    /// Adresinden bilinen kurum.\
    /// A tenant known from its address.
    Tenant(Id),
    /// Kurulumun yönetimi; yalnız kurulumun yöneticileri girer.\
    /// The administration of the installation; only its administrators sign in.
    System,
}

impl Place {
    pub(crate) fn text(self) -> String {
        match self {
            Self::Any => "any".to_owned(),
            Self::System => "system".to_owned(),
            Self::Tenant(tenant) => tenant.to_string(),
        }
    }

    pub(crate) fn read(text: &str) -> Option<Self> {
        Some(match text {
            "any" => Self::Any,
            "system" => Self::System,
            tenant => Self::Tenant(tenant.parse().ok()?),
        })
    }
}

/// Girişin sıradaki adımı.\
/// The next step of signing in.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum Next {
    /// Bütün adımlar bitti, oturum açıldı.\
    /// All steps are done and the session is open.
    Open(Box<Opened>),
    /// Kişi kurumu seçer; seçim [`Accounts::choose`] ile verilir.\
    /// The person chooses the tenant; the choice is given with [`Accounts::choose`].
    Choose {
        /// Yarım girişin anahtarı; 10 dakika geçerlidir.\
        /// The key of the unfinished sign-in; it is valid for 10 minutes.
        key: Secret,
        /// Kişinin üye olduğu kurumlar.\
        /// The tenants the person is a member of.
        tenants: Vec<Tenant>,
    },
    /// İkinci adım. SMS veya e-posta seçilirse kod [`Accounts::send_code`] ile gönderilir; yazılan kod
    /// [`Accounts::second`] ile verilir.\
    /// The second step. If SMS or e-mail is chosen the code is sent with [`Accounts::send_code`]; the code
    /// written is given with [`Accounts::second`].
    Second {
        /// Yarım girişin anahtarı.\
        /// The key of the unfinished sign-in.
        key: Secret,
        /// Kişinin seçebileceği yollar.\
        /// The ways the person can choose from.
        ways: Vec<Way>,
    },
    /// İki adım zorunlu ama kişinin hiçbir yolu yok. Hesap [`Accounts::setting_up`] ile bulunur, yol
    /// [`Accounts::add_authenticator`] veya [`Accounts::add_phone`] ile eklenir ve ilk kod
    /// [`Accounts::second`] ile verilir.\
    /// Two steps are required but the person has no way. The account is found with [`Accounts::setting_up`],
    /// a way is added with [`Accounts::add_authenticator`] or [`Accounts::add_phone`] and the first code is
    /// given with [`Accounts::second`].
    SetUp {
        /// Yarım girişin anahtarı.\
        /// The key of the unfinished sign-in.
        key: Secret,
    },
}

/// Bir giriş yöntemi. Hazır olan paroladır; uygulama kurum dizini gibi kendi yöntemini
/// [`Accounts::enter`] ile ekler.\
/// A way of signing in. The ready one is the password; the app adds its own, such as a company directory, with
/// [`Accounts::enter`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use]
pub struct Method {
    name: &'static str,
    steps: u32,
    of_tenant: bool,
}

impl Method {
    /// E-posta ve parola.\
    /// An e-mail and a password.
    pub const PASSWORD: Self = Self {
        name: "password",
        steps: 1,
        of_tenant: false,
    };

    /// Dış giriş hizmeti.\
    /// An external sign-in service.
    pub const EXTERNAL: Self = Self {
        name: "external",
        steps: 1,
        of_tenant: false,
    };

    /// Kalıcı kısa adı olan yöntem; ad küçük harf, rakam ve alt çizgiden oluşur.\
    /// A method with a lasting short name; the name has small letters, digits and underscores.
    ///
    /// # Panics
    ///
    /// Ad uygun değilse durur.\
    /// Stops if the name does not fit.
    pub fn new(name: &'static str) -> Self {
        assert!(is_name(name), "{name} yöntem adı olamaz");
        Self {
            name,
            steps: 1,
            of_tenant: false,
        }
    }

    /// Yöntemi sistem değil, kurum yönetir: kurumun kendi dizini gibi. Açılan oturum o kuruma bağlı kalır;
    /// onunla başka kuruma geçilemez ve hesabın kendisi değiştirilemez. Yoksa bir kurumun yöneticisi, üyesinin
    /// adına öteki kurumlarına girebilirdi.\
    /// The method is run by the tenant, not by the system, such as a directory of its own. The session stays
    /// bound to that tenant; with it the person cannot go to another tenant or change the account itself.
    /// Otherwise the administrator of one tenant could get into the other tenants of a member.
    pub const fn of_tenant(mut self) -> Self {
        self.of_tenant = true;
        self
    }

    /// Yöntemin kendisi iki adım sayılır: cihazdaki anahtar ve parmak izi gibi.\
    /// The method itself counts as two steps, such as a key on the device with a fingerprint.
    pub const fn two_steps(mut self) -> Self {
        self.steps = 2;
        self
    }

    /// Kısa adı; kurallarda ve değişiklik izinde bu yazar.\
    /// Its short name; this is written in the rules and in the record of changes.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        self.name
    }
}

/// Adımları süren giriş.\
/// A sign-in whose steps go on.
#[derive(Debug, Clone)]
pub(crate) struct Half {
    pub account: Id,
    pub place: Place,
    /// Adımlar bitince girilecek kurum.\
    /// The tenant to sign in to when the steps are done.
    pub tenant: Option<Id>,
    pub method: String,
    pub steps: u32,
    pub stay: bool,
    /// Oturum bu kuruma bağlı kalır; bkz. [`Method::of_tenant`].\
    /// The session stays bound to this tenant; see [`Method::of_tenant`].
    pub bound: bool,
}

impl Accounts {
    /// E-posta ve parolayla girişin ilk adımı.\
    /// The first step of signing in with an e-mail and a password.
    ///
    /// Hesap yoksa, kapalıysa, kuruma üye değilse veya parola yanlışsa aynı yanıt aynı sürede döner; hangisi
    /// olduğu yanıttan anlaşılmaz.\
    /// If there is no such account, it is closed, it is not a member of the tenant or the password is wrong
    /// the same answer comes in the same time; which one it was cannot be told from the answer.
    ///
    /// # Errors
    ///
    /// Giriş bilgisi yanlışsa “giriş bilgisi yanlış”, çok denendiyse bekleme süresiyle birlikte “çok istek”,
    /// yöntem kurallarda kapalıysa “izin yok” hatası; veritabanına ulaşılamazsa da hata.\
    /// A “wrong sign-in” error if the details are wrong, a “too many requests” error with the time to wait if
    /// there were too many tries and a “not allowed” error if the method is closed in the rules; also an error
    /// if the database cannot be reached.
    #[cfg(feature = "password")]
    pub async fn password(
        &self,
        email: &str,
        password: &str,
        place: Place,
        visit: &Visit,
    ) -> Result<Next> {
        use crate::account::{EMAIL, ID, PASSWORD};

        let email = crate::account::read_email(email).unwrap_or_default();
        let found = ACCOUNTS.select().filter(EMAIL.is(email.as_str()));
        let check = async {
            let row = self.db.first(&found).await?;
            let kept = row.as_ref().and_then(|row| row.get(&PASSWORD));
            if !self.passwords.is_right(password, kept.as_deref()).await? {
                return Ok(None);
            }
            let id = row.map(|row| row.get(&ID));
            if let Some((id, kept)) = id.zip(kept)
                && !self.passwords.is_current(&kept)
            {
                let digest = self.passwords.digest(password).await?;
                let renew = ACCOUNTS.update(ID.is(id)).set(&PASSWORD, digest);
                self.db.run(&renew).await?;
            }
            Ok(id)
        };
        self.enter(Method::PASSWORD, &email, place, visit, check)
            .await
    }

    /// Uygulamanın kendi yöntemiyle girişin ilk adımı. `check` kişiyi tanırsa hesabının numarasını, tanımazsa
    /// `None` verir. Deneme sınırı, üyelik, giriş kuralları, ikinci adım ve değişiklik izi kendiliğinden
    /// uygulanır.\
    /// The first step of signing in with a method of the app's own. `check` gives the number of the account if
    /// it knows the person and `None` if not. The limit on tries, membership, the rules of signing in, the
    /// second step and the record of changes are applied by themselves.
    ///
    /// `name`, kişinin yazdığı addır; denemeler bununla sayılır.\
    /// `name` is the name the person wrote; the tries are counted with it.
    ///
    /// ```
    /// use turevia_account::{Accounts, Method, Next, Place, Visit};
    /// use turevia_db::Result;
    ///
    /// async fn in_directory(_name: &str, _password: &str) -> bool {
    ///     // Burada kurumun dizinine sorulur.
    ///     // The directory of the company is asked here.
    ///     true
    /// }
    ///
    /// async fn enter(accounts: &Accounts, name: &str, password: &str, visit: &Visit) -> Result<Next> {
    ///     let check = async {
    ///         if !in_directory(name, password).await {
    ///             return Ok(None);
    ///         }
    ///         let account = accounts.find(&format!("{name}@example.com")).await?;
    ///         Ok(account.map(|account| account.id))
    ///     };
    ///     let method = Method::new("directory");
    ///     accounts.enter(method, name, Place::Any, visit, check).await
    /// }
    /// ```
    ///
    /// # Errors
    ///
    /// Kişi tanınmazsa “giriş bilgisi yanlış”, çok denendiyse “çok istek”, yöntem kurallarda kapalıysa “izin
    /// yok” hatası; `check` hata verirse veya veritabanına ulaşılamazsa da hata.\
    /// A “wrong sign-in” error if the person is not known, a “too many requests” error if there were too many
    /// tries and a “not allowed” error if the method is closed in the rules; also an error if `check` fails or
    /// the database cannot be reached.
    pub async fn enter(
        &self,
        method: Method,
        name: &str,
        place: Place,
        visit: &Visit,
        check: impl Future<Output = Result<Option<Id>>> + Send,
    ) -> Result<Next> {
        let tenant = match place {
            Place::Tenant(tenant) => Some(tenant),
            Place::Any | Place::System => None,
        };
        if method.of_tenant && tenant.is_none() {
            let text = "a method of a tenant signs in only to that tenant";
            return Err(Error::new(Kind::NotAllowed, text));
        }
        if !self.rules(tenant).await?.allows(method.name) {
            return Err(closed_method());
        }
        if !visit.address.is_empty() {
            let address = tries::counted("address", &visit.address);
            tries::take(&self.db, &self.clock, &address, self.by_address).await?;
        }
        let limit = tries::counted(method.name, &name.trim().to_lowercase());
        tries::take(&self.db, &self.clock, &limit, self.by_account).await?;

        let found = check.await?;
        // Kişi tanınmasa da aynı sorular sorulur; yanıtın süresi hesabın olup olmadığını belli etmez.
        // The same questions are asked even if the person is not known; the time of the answer does not tell
        // whether there is an account.
        let id = found.unwrap_or_else(Id::new);
        let account = self.db.first(&account::shown(id)).await?;
        let account = account.as_ref().map(account::read);
        let tenants = self.tenants_of(id).await?;
        let allowed = account.as_ref().is_some_and(|account| {
            account.is_open
                && match place {
                    Place::System => account.is_system,
                    Place::Any => self.tenants.is_none() || !tenants.is_empty(),
                    Place::Tenant(tenant) => tenants.iter().any(|one| one.id() == tenant),
                }
        });
        if !allowed {
            self.failed(found, method, visit).await?;
            return Err(wrong());
        }
        tries::forget(&self.db, &limit).await?;
        let half = Half {
            account: id,
            place,
            tenant: None,
            method: method.name.to_owned(),
            steps: method.steps,
            stay: visit.stay,
            bound: method.of_tenant,
        };
        self.next(half, visit).await
    }

    /// Başarısız girişi ize yazar. Kişi tanınmasa da bir satır yazılır; yazdığı ad yazılmaz.\
    /// Records a failed sign-in. A line is written even if the person is not known; the name that was written
    /// is not.
    async fn failed(&self, found: Option<Id>, method: Method, visit: &Visit) -> Result<()> {
        let record = found.map(|id| id.to_string()).unwrap_or_default();
        let event = Event::new("sign_in_failed").about("turevia_accounts", record);
        let event = event.with("method", method.name);
        let event = located(event, found, None, visit);
        self.trail.note(&self.db, &visit.who(None), event).await
    }

    /// Eksik adım varsa onu söyler, yoksa oturumu açar.\
    /// Tells the missing step if there is one, otherwise opens the session.
    async fn next(&self, mut half: Half, visit: &Visit) -> Result<Next> {
        // Kişinin kurduğu ikinci adım, kurumlarının listesinden önce sorulur.
        // The second step the person has set up is asked before the list of their tenants.
        let ways = self.second_steps(half.account).await?;
        if half.steps < 2 && !ways.is_empty() {
            let key = self.keep(&half).await?;
            return Ok(Next::Second { key, ways });
        }
        half.tenant = match half.place {
            Place::System => None,
            Place::Tenant(tenant) => Some(tenant),
            Place::Any => {
                let tenants = self.tenants_of(half.account).await?;
                if tenants.len() > 1 {
                    let key = self.keep(&half).await?;
                    return Ok(Next::Choose { key, tenants });
                }
                if let Some(only) = tenants.first() {
                    half.place = Place::Tenant(only.id());
                }
                tenants.first().map(Tenant::id)
            }
        };
        let rules = self.rules(half.tenant).await?;
        if !rules.allows(&half.method) {
            return Err(closed_method());
        }
        if rules.needs_two() && half.steps < 2 {
            let key = self.keep(&half).await?;
            return Ok(if self.can_mail(&rules) {
                let ways = vec![Way::Email];
                Next::Second { key, ways }
            } else {
                Next::SetUp { key }
            });
        }
        let opened = self.open(&half, visit).await?;
        Ok(Next::Open(Box::new(opened)))
    }

    const fn can_mail(&self, rules: &Rules) -> bool {
        cfg!(feature = "codes") && rules.takes_email_code() && self.sender.is_some()
    }

    /// Yarım girişi saklar ve anahtarını verir.\
    /// Keeps an unfinished sign-in and gives its key.
    async fn keep(&self, half: &Half) -> Result<Secret> {
        let key = fresh()?;
        let add = HALVES
            .insert()
            .set(&KEY, digest(&["half", key.reveal()]))
            .set(&ACCOUNT, half.account)
            .set(&PLACE, half.place.text())
            .set(&METHOD, half.method.as_str())
            .set(&STEPS, i64::from(half.steps))
            .set(&STAY, half.stay)
            .set(&BOUND, half.bound)
            .set(&ENDS, self.clock.now().after(LIFE));
        self.db.run(&add).await?;
        Ok(key)
    }

    /// Yarım giriş; süresi dolduysa veya hesap bu sırada kapandıysa yoktur.\
    /// An unfinished sign-in; there is none if its time is over or the account was closed in the meantime.
    async fn half(&self, key: &str) -> Result<(Row, Half)> {
        let found = KEY.is(digest(&["half", key]));
        let found = found.and(ENDS.more(self.clock.now()));
        let found = self.db.first(&HALVES.select().filter(found)).await?;
        let row = found.ok_or_else(signed_out)?;
        let account = self.account(row.get(&ACCOUNT)).await?;
        if !account.is_open {
            return Err(signed_out());
        }
        let place = Place::read(&row.get(&PLACE)).ok_or_else(signed_out)?;
        let half = Half {
            account: account.id,
            place,
            tenant: None,
            method: row.get(&METHOD),
            steps: u32::try_from(row.get(&STEPS)).unwrap_or(1),
            stay: row.get(&STAY),
            bound: row.get(&BOUND),
        };
        Ok((row, half))
    }

    async fn half_rules(&self, half: &Half) -> Result<Rules> {
        let tenant = match half.place {
            Place::Tenant(tenant) => Some(tenant),
            Place::Any | Place::System => None,
        };
        self.rules(tenant).await
    }

    /// Yarım girişin anahtarını geçersiz kılar; aynı anda gelen iki istekten yalnız biri sürer.\
    /// Makes the key of an unfinished sign-in invalid; of two requests at the same time only one goes on.
    async fn used(&self, row: &Row) -> Result<()> {
        let one = HALVES.delete_all(KEY.is(row.get(&KEY)));
        if self.db.run(&one).await? == 0 {
            return Err(signed_out());
        }
        Ok(())
    }

    /// Kişinin seçtiği kurumla girişi sürdürür.\
    /// Goes on signing in with the tenant the person chose.
    ///
    /// # Errors
    ///
    /// Anahtar geçersizse veya süresi dolduysa “giriş gerekli”, kişi kuruma üye değilse “bulunamadı” hatası;
    /// veritabanına ulaşılamazsa da hata.\
    /// A “sign-in required” error if the key is not valid or its time is over and a “not found” error if the
    /// person is not a member of the tenant; also an error if the database cannot be reached.
    pub async fn choose(&self, key: &str, tenant: Id, visit: &Visit) -> Result<Next> {
        let (row, mut half) = self.half(key).await?;
        let tenants = self.tenants_of(half.account).await?;
        if half.place != Place::Any || !tenants.iter().any(|one| one.id() == tenant) {
            return Err(Error::new(Kind::NotFound, "not a member of this tenant"));
        }
        self.used(&row).await?;
        half.place = Place::Tenant(tenant);
        self.next(half, visit).await
    }

    /// Bu girişte kod gönderilebilecek yol mu, nereye gider?\
    /// Is this a way a code can be sent to in this sign-in, and where does it go?
    #[cfg(feature = "codes")]
    async fn receiver(&self, half: &Half, way: Way) -> Result<Option<crate::By>> {
        let ways = self.second_steps(half.account).await?;
        match way {
            Way::Sms if ways.contains(&Way::Sms) => {
                let phone = self.phone(half.account).await?;
                Ok(phone.map(crate::By::Sms))
            }
            Way::Email if ways.is_empty() && self.may_mail(half).await? => {
                let email = self.account(half.account).await?.email;
                Ok(Some(crate::By::Email(email)))
            }
            _ => Ok(None),
        }
    }

    #[cfg(feature = "codes")]
    async fn may_mail(&self, half: &Half) -> Result<bool> {
        Ok(self.can_mail(&self.half_rules(half).await?))
    }

    /// İkinci adımın kodunu SMS veya e-postayla gönderir. Yeni kod öncekini geçersiz kılar.\
    /// Sends the code of the second step by SMS or e-mail. A new code makes the one before invalid.
    ///
    /// # Errors
    ///
    /// Anahtar geçersizse “giriş gerekli”, yol kişiye sunulmadıysa “izin yok”, çok kod istendiyse “çok istek”
    /// hatası; ileti gönderilemezse veya veritabanına ulaşılamazsa da hata.\
    /// A “sign-in required” error if the key is not valid, a “not allowed” error if the way was not offered
    /// to the person and a “too many requests” error if too many codes were asked for; also an error if the
    /// message cannot be sent or the database cannot be reached.
    #[cfg(feature = "codes")]
    pub async fn send_code(&self, key: &str, way: Way) -> Result<()> {
        let (row, half) = self.half(key).await?;
        let to = self.receiver(&half, way).await?;
        let to = to.ok_or_else(|| Error::new(Kind::NotAllowed, "this way was not offered"))?;
        self.take_sending(half.account).await?;
        let code = crate::key::code()?;
        let key = row.get(&KEY);
        let write = HALVES
            .update(KEY.is(key.as_str()))
            .set(&CODE, sent(&key, way, code.reveal()))
            .set(&CODE_ENDS, self.clock.now().after(crate::second::CODE_LIFE));
        self.db.run(&write).await?;
        let language = self.account(half.account).await?.language;
        self.send(to, &language, crate::About::Code(code)).await
    }

    /// İkinci adımda yazılan kodu denetler ve girişi sürdürür. İki adım zorunluyken yeni eklenen yolun ilk
    /// kodu da buraya verilir.\
    /// Checks the code written in the second step and goes on signing in. The first code of a way that was just
    /// added because two steps are required is given here too.
    ///
    /// # Errors
    ///
    /// Anahtar geçersizse “giriş gerekli”, kod yanlışsa `code` alanının hatası, çok denendiyse “çok istek”
    /// hatası; veritabanına ulaşılamazsa da hata.\
    /// A “sign-in required” error if the key is not valid, an error of the field `code` if the code is wrong
    /// and a “too many requests” error if there were too many tries; also an error if the database cannot be
    /// reached.
    pub async fn second(&self, key: &str, way: Way, code: &str, visit: &Visit) -> Result<Next> {
        let (row, mut half) = self.half(key).await?;
        let ways = self.second_steps(half.account).await?;
        let is_new = ways.is_empty() && way != Way::Email;
        if is_new {
            let who = visit.who(Some(half.account));
            self.first_code(&who, half.account, way, code).await?;
        } else {
            let limit = self.take_code(half.account).await?;
            if !self.is_second(&row, &half, way, code).await? {
                self.failed_code(&half, way, visit).await?;
                return Err(wrong_code());
            }
            tries::forget(&self.db, &limit).await?;
        }
        self.used(&row).await?;
        half.steps = 2;
        self.next(half, visit).await
    }

    #[cfg_attr(
        not(all(feature = "authenticator", feature = "codes")),
        allow(unused_variables, clippy::unused_async)
    )]
    async fn first_code(&self, who: &Who, account: Id, way: Way, code: &str) -> Result<()> {
        match way {
            #[cfg(feature = "authenticator")]
            Way::Authenticator => self.confirm_authenticator(who, account, code).await,
            #[cfg(feature = "codes")]
            Way::Sms => self.confirm_phone(who, account, code).await,
            _ => Err(wrong_code()),
        }
    }

    #[cfg_attr(
        not(all(feature = "authenticator", feature = "codes")),
        allow(unused_variables, clippy::unused_async)
    )]
    async fn is_second(&self, row: &Row, half: &Half, way: Way, code: &str) -> Result<bool> {
        match way {
            #[cfg(feature = "authenticator")]
            Way::Authenticator => self.is_app_code(half.account, code).await,
            #[cfg(feature = "codes")]
            Way::Sms | Way::Email => {
                let live = row
                    .get(&CODE_ENDS)
                    .is_some_and(|ends| ends > self.clock.now());
                let own = sent(&row.get(&KEY), way, &crate::second::digits(code));
                let same = row
                    .get(&CODE)
                    .is_some_and(|kept| crate::key::same(&kept, &own));
                // Yol bu sırada kaldırılmış olabilir.
                // The way may have been removed in the meantime.
                Ok(live && same && self.receiver(half, way).await?.is_some())
            }
            #[cfg(not(all(feature = "authenticator", feature = "codes")))]
            _ => Ok(false),
        }
    }

    async fn failed_code(&self, half: &Half, way: Way, visit: &Visit) -> Result<()> {
        let record = half.account.to_string();
        let event = Event::new("sign_in_failed").about("turevia_accounts", record);
        let event = event.with("method", way.id());
        let event = located(event, Some(half.account), None, visit);
        self.trail.note(&self.db, &visit.who(None), event).await
    }

    /// İki adım zorunlu olduğu için ikinci adımını kurması gereken kişinin hesabı. Kişi kodunu başka yoldan
    /// alabiliyorsa hata verir; yoksa parolayı bilen biri kendi telefonunu ekleyebilirdi.\
    /// The account of a person who has to set up the second step because two steps are required. It gives an
    /// error for a person who can get the code another way; otherwise someone who knows the password could add their own
    /// phone.
    ///
    /// # Errors
    ///
    /// Anahtar geçersizse “giriş gerekli”, kişinin yolu varsa “izin yok” hatası; veritabanına ulaşılamazsa da
    /// hata.\
    /// A “sign-in required” error if the key is not valid and a “not allowed” error if the person has a way;
    /// also an error if the database cannot be reached.
    pub async fn setting_up(&self, key: &str) -> Result<Id> {
        let (_, half) = self.half(key).await?;
        let rules = self.half_rules(&half).await?;
        let ready = !self.second_steps(half.account).await?.is_empty();
        if ready || !rules.needs_two() || self.can_mail(&rules) {
            let text = "there is another way for the second step";
            return Err(Error::new(Kind::NotAllowed, text));
        }
        Ok(half.account)
    }

    /// Açık oturumdan, kişinin üye olduğu başka bir kuruma geçer ve orada yeni oturum açar.\
    /// Goes from an open session to another tenant the person is a member of and opens a new session there.
    ///
    /// # Errors
    ///
    /// Kişi kuruma üye değilse “bulunamadı”, kurumun kuralları daha sıkıysa “izin yok” hatası; kişi o zaman
    /// yeniden girer. Oturum kurumun kendi yöntemiyle açıldıysa da “izin yok” hatası; veritabanına ulaşılamazsa
    /// da hata.\
    /// A “not found” error if the person is not a member of the tenant and a “not allowed” error if the rules
    /// of the tenant are tighter; the person then signs in again. Also a “not allowed” error
    /// if the session was opened with a tenant's own method, and an error if the database cannot be reached.
    pub async fn switch(&self, session: &Session, tenant: Id, visit: &Visit) -> Result<Opened> {
        let account = session.owner()?;
        let tenants = self.tenants_of(account).await?;
        if !tenants.iter().any(|one| one.id() == tenant) {
            return Err(Error::new(Kind::NotFound, "not a member of this tenant"));
        }
        let rules = self.rules(Some(tenant)).await?;
        if !rules.allows(&session.method) || (rules.needs_two() && session.steps < 2) {
            return Err(closed_method());
        }
        let half = Half {
            account: session.account,
            place: Place::Tenant(tenant),
            tenant: Some(tenant),
            method: session.method.clone(),
            steps: session.steps,
            stay: visit.stay,
            bound: false,
        };
        self.open(&half, visit).await
    }

    pub(crate) async fn clean_halves(&self, now: Stamp) -> Result<u64> {
        self.db.run(&HALVES.delete_all(ENDS.at_most(now))).await
    }
}

/// Olaya kurumu ve kişisel bilgi olarak cihazla adresi ekler. Kişi bilinmiyorsa adres yazılmaz; kime ait
/// olduğu bilinmeyen kişisel bilgi sonradan silinemez.\
/// Adds the tenant to the event, and the device and the address as personal information. The address is not
/// written if the person is not known; personal information of an unknown person cannot be erased later.
pub(crate) fn located(
    mut event: Event,
    account: Option<Id>,
    tenant: Option<Id>,
    visit: &Visit,
) -> Event {
    if let Some(tenant) = tenant {
        event = event.with("tenant", tenant.to_string());
    }
    let Some(account) = account else {
        return event;
    };
    event = event.person(account);
    for (name, text) in [("device", visit.device()), ("address", visit.address())] {
        if let Some(text) = text {
            event = event.with_personal(name, text);
        }
    }
    event
}

/// Gönderilen kodun özeti; yarım girişe ve yola bağlıdır.\
/// The digest of a code that was sent; it is bound to the unfinished sign-in and the way.
#[cfg(feature = "codes")]
fn sent(key: &str, way: Way, code: &str) -> String {
    digest(&["code", key, way.id(), code])
}

fn closed_method() -> Error {
    Error::new(
        Kind::NotAllowed,
        "the rules do not let this way of signing in",
    )
}

fn wrong() -> Error {
    Error::new(Kind::WrongSignIn, "the sign-in details are wrong")
}
