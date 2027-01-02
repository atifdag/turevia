//! Dış hizmetle giriş: Microsoft, Google ve OpenID Connect kuralını konuşan öteki hizmetler.\
//! Signing in with an external service: Microsoft, Google and others that speak OpenID Connect.

use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use turevia_audit::{Event, Who};
use turevia_config::Secret;
use turevia_db::{Error, Id, Result, Row, Stamp};
use turevia_validation::{Code, Kind};

use crate::account::signed_out;
use crate::fetch::{Ask, Fetch, escaped};
use crate::key::{digest, fresh};
use crate::oidc::{self, Claims, Document, Expected};
use crate::service::{
    ACCOUNT, ADDED, ADDS, BACK, CLIENT, EMAIL, ENDS, ID, IDENTITIES, INVITE, ISSUER, KEY, NAME,
    OPEN, PLACE, SECRET, SERVICE, SERVICES, STAY, SUBJECT, TENANT, TRIPS, TWO_STEPS,
};
use crate::{Accounts, Method, Next, Place, Session, Visit, session};

const LIFE: Duration = Duration::from_secs(10 * 60);
/// Hizmetin belgesinin yeniden okunma süresi.\
/// The time after which the document of a service is read again.
const FRESH: Duration = Duration::from_secs(24 * 60 * 60);
/// Bilinmeyen anahtar için belgenin en sık okunma aralığı.\
/// The shortest time between two readings of the document for an unknown key.
const SOON: Duration = Duration::from_secs(60);

/// Hizmetlerin okunmuş belgeleri, okundukları anla.\
/// The documents of the services that were read, with the time of reading.
pub(crate) type Documents = Arc<Mutex<HashMap<String, (Stamp, Document)>>>;

/// Tanımlı bir dış giriş hizmeti. Gizli bilgisi burada bulunmaz.\
/// An external sign-in service that is defined. Its secret is not here.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Service {
    /// Numarası.\
    /// Its number.
    pub id: Id,
    /// Hizmetin kurumu; `None` ise sistemindir. Kurumun hizmetiyle yalnız o kuruma girilir.\
    /// The tenant of the service; with `None` it is of the system. With the service of a tenant people sign in
    /// only to that tenant.
    pub tenant: Option<Id>,
    /// Düğmede görünen adı.\
    /// Its name as shown on the button.
    pub name: String,
    /// Hizmetin adresi.\
    /// The address of the service.
    pub issuer: String,
    /// Uygulamanın hizmetteki numarası.\
    /// The number of the app in the service.
    pub client: String,
    /// Hizmetin kendi girişi iki adım sayılır mı?\
    /// Does the sign-in of the service itself count as two steps?
    pub two_steps: bool,
    /// Kullanımda mı?\
    /// Is it in use?
    pub is_open: bool,
}

/// Eklenecek hizmet. Uygulama önce hizmetin kendi sayfasında tanıtılır; numara ve gizli bilgi oradan alınır.\
/// A service to be added. The app is first registered on the page of the service itself; the number and the
/// secret are taken from there.
#[derive(Debug, Clone)]
#[must_use]
pub struct NewService {
    name: String,
    issuer: String,
    client: String,
    secret: Option<Secret>,
    two_steps: bool,
}

impl NewService {
    /// Kuralı konuşan herhangi bir hizmet. `issuer`, `https` ile başlayan adresidir.\
    /// Any service that speaks the rule. `issuer` is its address, which starts with `https`.
    pub fn new(
        name: impl Into<String>,
        issuer: impl Into<String>,
        client: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            issuer: issuer.into(),
            client: client.into(),
            secret: None,
            two_steps: false,
        }
    }

    /// Google hesabı.\
    /// A Google account.
    pub fn google(client: impl Into<String>) -> Self {
        Self::new("Google", "https://accounts.google.com", client)
    }

    /// Microsoft hesabı. `directory`, şirketin Microsoft'taki dizin numarasıdır; her dizini birden kabul eden
    /// `common` kullanılamaz.\
    /// A Microsoft account. `directory` is the number of the directory of the company at Microsoft; `common`,
    /// which takes all directories at once, cannot be used.
    pub fn microsoft(directory: &str, client: impl Into<String>) -> Self {
        let issuer = format!("https://login.microsoftonline.com/{directory}/v2.0");
        Self::new("Microsoft", issuer, client)
    }

    /// Uygulamanın hizmetteki gizli bilgisi. Şifreli durur; veritabanına anahtarlık verilmiş olmalıdır.\
    /// The secret of the app in the service. It stands encrypted; the database must have been given a keyring.
    pub fn secret(mut self, secret: Secret) -> Self {
        self.secret = Some(secret);
        self
    }

    /// Hizmetin girişi iki adım sayılır. Yalnız hizmetin ikinci adımı herkese zorunlu tuttuğu biliniyorsa
    /// açılır.\
    /// The sign-in of the service counts as two steps. It is turned on only if the service is known to require
    /// the second step from everyone.
    pub const fn two_steps(mut self) -> Self {
        self.two_steps = true;
        self
    }
}

/// Kişinin hesabına eklediği dış kimlik.\
/// An external identity the person has added to the account.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Identity {
    /// Numarası.\
    /// Its number.
    pub id: Id,
    /// Hizmeti.\
    /// Its service.
    pub service: Id,
    /// Hizmetin verdiği e-posta adresi.\
    /// The e-mail address the service gave.
    pub email: Option<String>,
    /// Eklendiği an.\
    /// When it was added.
    pub added: Stamp,
}

impl fmt::Debug for Identity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Identity")
            .field("id", &self.id)
            .field("service", &self.service)
            .finish_non_exhaustive()
    }
}

/// Kişinin dış hizmete gönderilmesi.\
/// Sending the person to an external service.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Trip {
    /// Kişinin gönderileceği adres.\
    /// The address the person is sent to.
    pub address: String,
    /// Tarayıcıda yalnız sunucunun okuyabildiği çerezde, telefonda bellekte tutulan anahtar; dönüşte
    /// [`Accounts::arrive`] işlevine verilir. Başkasının başlattığı giriş bu anahtar olmadan bitirilemez.\
    /// A key kept in a cookie only the server can read in a browser and in memory on a phone; it is given to
    /// [`Accounts::arrive`] on the way back. A sign-in someone else started cannot be finished without it.
    pub key: Secret,
}

/// Dış hizmetten dönüşün sonucu.\
/// The result of coming back from an external service.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum Arrived {
    /// Giriş sürüyor.\
    /// The sign-in goes on.
    SignIn(Next),
    /// Kimlik, kişinin hesabına eklendi.\
    /// The identity was added to the account of the person.
    Added,
}

/// Neden gidildiği.\
/// Why the person goes there.
enum Why {
    SignIn,
    Add(Id),
    Invite(Id),
}

impl Accounts {
    /// Dış hizmetlerle konuşan işlevi değiştirir: şirketin ara sunucusundan geçmek veya sınamada hizmet yerine
    /// geçmek için. Hazır işlev bilgisayarın güvendiği sertifikalarla bağlanır ve yönlendirme izlemez.\
    /// Changes the function that talks to external services: to go through the proxy of the company or to stand
    /// in for a service in tests. The ready one connects with the certificates the computer trusts and does not
    /// follow redirects.
    pub fn fetches<F>(mut self, fetch: impl Fn(Ask) -> F + Send + Sync + 'static) -> Self
    where
        F: Future<Output = Result<String, Box<dyn std::error::Error + Send + Sync>>>
            + Send
            + 'static,
    {
        self.fetch = Fetch::new(fetch);
        self
    }

    /// Sisteme veya kuruma dış giriş hizmeti ekler. Sunucu bu adrese bağlandığı için hizmeti yalnız yetkili
    /// yönetici ekler.\
    /// Adds an external sign-in service to the system or to a tenant. Since the server connects to this
    /// address, only an administrator with the right to do so adds one.
    ///
    /// # Errors
    ///
    /// Adres `https` ile başlamıyorsa `issuer` alanının hatası; veritabanına ulaşılamazsa da hata.\
    /// An error of the field `issuer` if the address does not start with `https`; also an error if the
    /// database cannot be reached.
    pub async fn add_service(&self, who: &Who, tenant: Option<Id>, new: NewService) -> Result<Id> {
        let issuer = new.issuer.trim();
        if !issuer.starts_with("https://") || issuer.contains(['?', '#', ' ']) {
            let error = turevia_validation::Error::new(Code::NotAccepted);
            return Err(Error::refused("issuer", error));
        }
        let id = Id::new();
        let add = SERVICES
            .insert()
            .set(&ID, id)
            .set(&TENANT, tenant)
            .set(&NAME, new.name)
            .set(&ISSUER, issuer)
            .set(&CLIENT, new.client)
            .set(&SECRET, new.secret.map(|one| one.reveal().to_owned()))
            .set(&TWO_STEPS, new.two_steps)
            .set(&OPEN, true);
        let mut work = self.trail.begin(&self.db, who).await?;
        work.run(&add).await?;
        work.commit().await?;
        Ok(id)
    }

    /// Hizmetin gizli bilgisini değiştirir; hizmetler ona süre koyar.\
    /// Changes the secret of a service; services put a time limit on it.
    ///
    /// # Errors
    ///
    /// Hizmet bu kurumun değilse veya veritabanına ulaşılamazsa.\
    /// If the service is not of this tenant or the database cannot be reached.
    pub async fn set_service_secret(
        &self,
        who: &Who,
        tenant: Option<Id>,
        service: Id,
        secret: &Secret,
    ) -> Result<()> {
        self.own_service(tenant, service).await?;
        let write = SERVICES.update(ID.is(service));
        let write = write.set(&SECRET, Some(secret.reveal().to_owned()));
        let mut work = self.trail.begin(&self.db, who).await?;
        work.run(&write).await?;
        work.commit().await
    }

    /// Hizmeti kapatır veya açar. Kapanınca dış hizmetle açılmış oturumlar da kapanır.\
    /// Closes or opens a service. The sessions opened with external services are closed with it.
    ///
    /// # Errors
    ///
    /// Hizmet bu kurumun değilse veya veritabanına ulaşılamazsa.\
    /// If the service is not of this tenant or the database cannot be reached.
    pub async fn set_service_open(
        &self,
        who: &Who,
        tenant: Option<Id>,
        service: Id,
        open: bool,
    ) -> Result<()> {
        self.own_service(tenant, service).await?;
        let mut work = self.trail.begin(&self.db, who).await?;
        work.run(&SERVICES.update(ID.is(service)).set(&OPEN, open))
            .await?;
        if !open {
            self.close_in(&mut work, of_service(tenant), "service_closed")
                .await?;
        }
        work.commit().await
    }

    /// Hizmeti ve ona bağlı kimlikleri siler. Hesaplar durur; kişiler başka yolla girer.\
    /// Deletes a service and the identities bound to it. The accounts stay; people sign in another way.
    ///
    /// # Errors
    ///
    /// Hizmet bu kurumun değilse veya veritabanına ulaşılamazsa.\
    /// If the service is not of this tenant or the database cannot be reached.
    pub async fn remove_service(&self, who: &Who, tenant: Option<Id>, service: Id) -> Result<()> {
        self.own_service(tenant, service).await?;
        let mut work = self.trail.begin(&self.db, who).await?;
        let trips = TRIPS.delete_all(SERVICE.is(service));
        work.quiet().run(&trips).await?;
        let own = IDENTITIES.delete_all(SERVICE.is(service));
        work.quiet().run(&own).await?;
        work.run(&SERVICES.delete(ID.is(service))).await?;
        self.close_in(&mut work, of_service(tenant), "service_closed")
            .await?;
        work.commit().await
    }

    async fn own_service(&self, tenant: Option<Id>, service: Id) -> Result<()> {
        let found = self.service(service).await?;
        if found.tenant == tenant {
            return Ok(());
        }
        Err(missing())
    }

    async fn service(&self, id: Id) -> Result<Service> {
        let one = plain(SERVICES.select().filter(ID.is(id)));
        let row = self.db.first(&one).await?;
        row.as_ref().map(read).ok_or_else(missing)
    }

    /// Giriş ekranında gösterilecek hizmetler: sistemin ve kurum verildiyse kurumun açık hizmetleri.\
    /// The services to be shown on the sign-in screen: the open ones of the system and, if a tenant is given,
    /// of the tenant.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn services(&self, tenant: Option<Id>) -> Result<Vec<Service>> {
        let mut own = TENANT.is_empty();
        if let Some(tenant) = tenant {
            own = own.or(TENANT.is(tenant));
        }
        let all = plain(SERVICES.select().filter(own.and(OPEN.is(true))));
        let rows = self.db.read(&all.up(&NAME)).await?;
        Ok(rows.iter().map(read).collect())
    }

    /// Kurumun veya sistemin bütün hizmetleri, kapalılar da; yönetici ekranı için.\
    /// All services of the tenant or the system, the closed ones too; for the screen of an administrator.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn all_services(&self, tenant: Option<Id>) -> Result<Vec<Service>> {
        let own = tenant.map_or_else(|| TENANT.is_empty(), |one| TENANT.is(one));
        let all = plain(SERVICES.select().filter(own));
        let rows = self.db.read(&all.up(&NAME)).await?;
        Ok(rows.iter().map(read).collect())
    }

    /// Dış hizmetle girişi başlatır. `back`, hizmetin kişiyi geri göndereceği adrestir ve hizmetin kendi
    /// sayfasında da yazılı olmalıdır.\
    /// Starts signing in with an external service. `back` is the address the service sends the person back to
    /// and must be written on the page of the service too.
    ///
    /// # Errors
    ///
    /// Hizmet yoksa veya kapalıysa “bulunamadı”, hizmete ulaşılamazsa “geçici” hatası; veritabanına
    /// ulaşılamazsa da hata.\
    /// A “not found” error if there is no such service or it is closed and a “temporary” error if the service
    /// cannot be reached; also an error if the database cannot be reached.
    pub async fn depart(
        &self,
        service: Id,
        place: Place,
        back: &str,
        visit: &Visit,
    ) -> Result<Trip> {
        self.trip(service, place, back, visit.stays(), Why::SignIn)
            .await
    }

    /// Giriş yapmış kişinin hesabına dış kimlik eklemeyi başlatır.\
    /// Starts adding an external identity to the account of a signed-in person.
    ///
    /// # Errors
    ///
    /// Oturum bir kurumun kendi yöntemiyle açıldıysa “izin yok” hatası; ötekiler
    /// [`depart`](Self::depart) gibidir.\
    /// A “not allowed” error if the session was opened with a tenant's own method; the others are as in
    /// [`depart`](Self::depart).
    pub async fn depart_to_add(&self, session: &Session, service: Id, back: &str) -> Result<Trip> {
        let why = Why::Add(session.owner()?);
        self.trip(service, Place::Any, back, false, why).await
    }

    /// Daveti dış hizmetle kabul etmeyi başlatır. Davet edilen adresin hesabı yoksa açılır; varsa kişi önce
    /// hesabına girip kimliği eklemelidir, kendiliğinden birleştirilmez.\
    /// Starts accepting an invitation with an external service. If the invited address has no account one is
    /// made; if it has, the person must first sign in and add the identity, they are not merged by themselves.
    ///
    /// # Errors
    ///
    /// Davet geçersizse “giriş gerekli”, adresin hesabı varsa “zaten var” hatası; ötekiler
    /// [`depart`](Self::depart) gibidir.\
    /// A “sign-in required” error if the invitation is not valid and an “already exists” error if the address
    /// has an account; the others are as in [`depart`](Self::depart).
    pub async fn depart_to_accept(
        &self,
        service: Id,
        invite: &str,
        back: &str,
        visit: &Visit,
    ) -> Result<Trip> {
        let invited = self.invited(invite).await?;
        if invited.has_account {
            return Err(taken());
        }
        let place = invited.invite.tenant.map_or(Place::Any, Place::Tenant);
        let why = Why::Invite(invited.invite.id);
        self.trip(service, place, back, visit.stays(), why).await
    }

    async fn trip(
        &self,
        service: Id,
        place: Place,
        back: &str,
        stay: bool,
        why: Why,
    ) -> Result<Trip> {
        let service = self.service(service).await?;
        // Kurumun hizmetiyle yalnız o kuruma girilir; hizmeti yöneten kişi başka kuruma kimse adına
        // giremez.
        // With the service of a tenant people sign in only to that tenant; the one who runs the service cannot
        // get into another tenant in someone's name.
        let place = match (service.tenant, place) {
            (None, place) => place,
            (Some(own), Place::Any) => Place::Tenant(own),
            (Some(own), Place::Tenant(one)) if own == one => place,
            _ => return Err(missing()),
        };
        if !service.is_open {
            return Err(missing());
        }
        let document = self.document(&service.issuer, None).await?;
        let key = fresh()?;
        let (adds, invite) = match why {
            Why::SignIn => (None, None),
            Why::Add(account) => (Some(account), None),
            Why::Invite(invite) => (None, Some(invite)),
        };
        let add = TRIPS
            .insert()
            .set(&KEY, digest(&["trip", key.reveal()]))
            .set(&SERVICE, service.id)
            .set(&PLACE, place.text())
            .set(&STAY, stay)
            .set(&BACK, back)
            .set(&ADDS, adds)
            .set(&INVITE, invite)
            .set(&ENDS, self.clock.now().after(LIFE));
        self.db.run(&add).await?;

        let verifier = part(&key, "verifier");
        let asked = [
            ("response_type", "code"),
            ("scope", "openid email profile"),
            ("client_id", service.client.as_str()),
            ("redirect_uri", back),
            ("state", &part(&key, "state")),
            ("nonce", &part(&key, "nonce")),
            ("code_challenge", &oidc::challenge(&verifier)),
            ("code_challenge_method", "S256"),
        ];
        let mut address = document.enter;
        for (name, value) in asked {
            address.push(if address.contains('?') { '&' } else { '?' });
            address.push_str(name);
            address.push('=');
            address.push_str(&escaped(value));
        }
        Ok(Trip { address, key })
    }

    /// Dış hizmetten dönen kişiyi karşılar. `state` ve `code`, hizmetin dönüş adresine eklediği değerlerdir;
    /// `key` ise [`Trip`] içindeki anahtardır.\
    /// Meets the person coming back from an external service. `state` and `code` are the values the service
    /// added to the address; `key` is the key in the [`Trip`].
    ///
    /// Hizmetin tanıdığı kişi bir hesaba eklenmemişse giriş yapılmaz. Aynı e-postayı taşıyan hesapla
    /// birleştirilmez; yoksa hizmette o adresi yazdıran kişi hesabı ele geçirirdi.\
    /// If the person the service knows was not added to an account there is no sign-in. It is not merged with
    /// an account that has the same e-mail; otherwise someone who got that address written at the service would
    /// take over the account.
    ///
    /// # Errors
    ///
    /// Anahtar geçersizse veya dönüş bu girişin değilse “giriş gerekli”, kimlik yazısı geçersizse veya kişi
    /// tanınmıyorsa “giriş bilgisi yanlış”, kimlik başka hesaba ekliyse “zaten var”, hizmete ulaşılamazsa
    /// “geçici” hatası; veritabanına ulaşılamazsa da hata.\
    /// A “sign-in required” error if the key is not valid or the return is not of this sign-in, a “wrong
    /// sign-in” error if the identity text is not valid or the person is not known, an “already exists” error
    /// if the identity was added to another account and a “temporary” error if the service cannot be reached;
    /// also an error if the database cannot be reached.
    pub async fn arrive(
        &self,
        key: &Secret,
        state: &str,
        code: &str,
        visit: &Visit,
    ) -> Result<Arrived> {
        let trip = KEY.is(digest(&["trip", key.reveal()]));
        let live = trip.clone().and(ENDS.more(self.clock.now()));
        let row = self.db.first(&TRIPS.select().filter(live)).await?;
        let row = row.ok_or_else(signed_out)?;
        if digest(&["same", state]) != digest(&["same", &part(key, "state")]) {
            return Err(signed_out());
        }
        // Anahtar bir kez kullanılır.
        // The key is used once.
        if self.db.run(&TRIPS.delete_all(trip)).await? == 0 {
            return Err(signed_out());
        }
        let service = self.service(row.get(&SERVICE)).await?;
        if !service.is_open {
            return Err(missing());
        }
        let claims = self.claims(&service, &row.get(&BACK), key, code).await?;
        let Some(claims) = claims else {
            tracing::warn!(service = %service.id, "the identity from the service was not accepted");
            let text = "the identity from the service was not accepted";
            return Err(Error::new(Kind::WrongSignIn, text));
        };
        if let Some(account) = row.get(&ADDS) {
            self.add_identity(&service, account, &claims).await?;
            return Ok(Arrived::Added);
        }
        if let Some(invite) = row.get(&INVITE) {
            let name = claims.name.as_deref().unwrap_or_default();
            let name: String = name.chars().take(120).collect();
            let with = |account| {
                let write = self.identity(&service, account, &claims);
                (write, added(&service, account))
            };
            self.accept_found(invite, &name, with).await?;
        }
        let place = Place::read(&row.get(&PLACE)).ok_or_else(signed_out)?;
        let mut method = Method::EXTERNAL;
        if service.two_steps {
            method = method.two_steps();
        }
        if service.tenant.is_some() {
            method = method.of_tenant();
        }
        let known = async {
            let own = SERVICE
                .is(service.id)
                .and(SUBJECT.is(claims.subject.as_str()));
            let own = self.db.first(&IDENTITIES.select().filter(own)).await?;
            Ok(own.map(|row| row.get(&ACCOUNT)))
        };
        let name = format!("{} {}", service.id, claims.subject);
        let visit = visit.clone().stay(row.get(&STAY));
        let next = self.enter(method, &name, place, &visit, known).await?;
        Ok(Arrived::SignIn(next))
    }

    /// Kodu kimlik yazısıyla değiştirir ve yazıyı denetler.\
    /// Exchanges the code for an identity text and checks the text.
    async fn claims(
        &self,
        service: &Service,
        back: &str,
        key: &Secret,
        code: &str,
    ) -> Result<Option<Claims>> {
        let secret = SERVICES.select().filter(ID.is(service.id));
        let secret = self.db.one(&secret).await?.get(&SECRET).map(Secret::new);
        let document = self.document(&service.issuer, None).await?;
        let mut form = vec![
            ("grant_type", Secret::new("authorization_code")),
            ("code", Secret::new(code)),
            ("redirect_uri", Secret::new(back)),
            ("code_verifier", Secret::new(part(key, "verifier"))),
        ];
        let basic = match secret {
            Some(secret) if !document.in_form => Some((service.client.clone(), secret)),
            secret => {
                form.push(("client_id", Secret::new(service.client.as_str())));
                form.extend(secret.map(|secret| ("client_secret", secret)));
                None
            }
        };
        let answer = self.fetch.run(Ask {
            address: document.token.clone(),
            form: Some(form),
            basic,
        });
        let answer = answer.await?;
        let Some(token) = oidc::token(&answer) else {
            return Ok(None);
        };
        let document = self.document(&service.issuer, Some(&token)).await?;
        let expected = Expected {
            issuer: &service.issuer,
            client: &service.client,
            nonce: &part(key, "nonce"),
            now: self.clock.now().0 / 1000,
        };
        Ok(oidc::check(&token, &document.keys, &expected))
    }

    /// Hizmetin belgesi ve anahtarları. Günde bir kez, imzanın anahtarı bilinmiyorsa daha erken okunur.\
    /// The document and the keys of a service. They are read once a day, and earlier if the key of a
    /// signature is not known.
    async fn document(&self, issuer: &str, token: Option<&str>) -> Result<Document> {
        let now = self.clock.now();
        let documents = || {
            self.documents
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
        };
        let kept = documents().get(issuer).cloned();
        if let Some((read, document)) = kept {
            let known = token.is_none_or(|token| oidc::is_known(token, &document.keys));
            let life = if known { FRESH } else { SOON };
            if read.after(life) > now {
                return Ok(document);
            }
        }
        let get = |address: String| {
            self.fetch.run(Ask {
                address,
                form: None,
                basic: None,
            })
        };
        let base = issuer.trim_end_matches('/');
        let body = get(format!("{base}/.well-known/openid-configuration")).await?;
        let mut document = oidc::document(&body, issuer)?;
        document.keys = oidc::keys(&get(document.keys_at.clone()).await?)?;
        documents().insert(issuer.to_owned(), (now, document.clone()));
        Ok(document)
    }

    async fn add_identity(&self, service: &Service, account: Id, claims: &Claims) -> Result<()> {
        let mut work = self
            .trail
            .begin(&self.db, &Who::user(account.to_string()))
            .await?;
        let add = self.identity(service, account, claims);
        match work.quiet().run(&add).await {
            Err(error) if error.kind() == Kind::AlreadyExists => {
                // Bırakılan iş geri alınır.
                // Work that is dropped is undone.
                drop(work);
                let own = SERVICE
                    .is(service.id)
                    .and(SUBJECT.is(claims.subject.as_str()));
                let own = own.and(ACCOUNT.is(account));
                let own = self.db.first(&IDENTITIES.select().filter(own)).await?;
                return own.map(|_| ()).ok_or_else(taken);
            }
            done => done?,
        };
        work.note(added(service, account));
        work.commit().await
    }

    fn identity(&self, service: &Service, account: Id, claims: &Claims) -> turevia_db::Write {
        let email = claims.email.clone().filter(|email| email.len() <= 254);
        IDENTITIES
            .insert()
            .set(&ID, Id::new())
            .set(&SERVICE, service.id)
            .set(&SUBJECT, claims.subject.as_str())
            .set(&ACCOUNT, account)
            .set(&EMAIL, email)
            .set(&ADDED, self.clock.now())
    }

    /// Kişinin hesabına ekli dış kimlikler.\
    /// The external identities added to the account of the person.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn identities(&self, account: Id) -> Result<Vec<Identity>> {
        let own = IDENTITIES.select().filter(ACCOUNT.is(account));
        let rows = self.db.read(&own.up(&ADDED)).await?;
        let one = |row: &Row| Identity {
            id: row.get(&ID),
            service: row.get(&SERVICE),
            email: row.get(&EMAIL),
            added: row.get(&ADDED),
        };
        Ok(rows.iter().map(one).collect())
    }

    /// Dış kimliği hesaptan kaldırır. Kimlik hesabın değilse bir şey yapılmaz.\
    /// Removes an external identity from the account. Nothing is done if it is not of the account.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn remove_identity(&self, who: &Who, account: Id, identity: Id) -> Result<()> {
        let one = ID.is(identity).and(ACCOUNT.is(account));
        let mut work = self.trail.begin(&self.db, who).await?;
        if work.quiet().run(&IDENTITIES.delete_all(one)).await? > 0 {
            let event = Event::new("identity_removed");
            work.note(event.about("turevia_accounts", account.to_string()));
        }
        work.commit().await
    }

    pub(crate) async fn clean_trips(&self, now: Stamp) -> Result<u64> {
        self.db.run(&TRIPS.delete_all(ENDS.at_most(now))).await
    }
}

/// Gidişin anahtarından çıkan yazı. Veritabanında hiçbiri durmaz.\
/// A text that comes from the key of a trip. None of them stands in the database.
fn part(key: &Secret, name: &str) -> String {
    digest(&["trip", name, key.reveal()])
}

/// Dış hizmetle açılmış oturumlar.\
/// The sessions opened with external services.
fn of_service(tenant: Option<Id>) -> turevia_db::Filter {
    let all = session::METHOD.is(Method::EXTERNAL.name());
    match tenant {
        Some(tenant) => all.and(session::TENANT.is(tenant)),
        None => all,
    }
}

fn added(service: &Service, account: Id) -> Event {
    let event = Event::new("identity_added").about("turevia_accounts", account.to_string());
    event.with("service", service.id.to_string())
}

fn missing() -> Error {
    Error::new(Kind::NotFound, "no such sign-in service")
}

pub(crate) fn taken() -> Error {
    Error::new(Kind::AlreadyExists, "there is an account already")
}

/// Gizli bilgi dışındaki sütunlar.\
/// The columns except the secret.
fn plain(select: turevia_db::Select) -> turevia_db::Select {
    select.only(&[&ID, &TENANT, &NAME, &ISSUER, &CLIENT, &TWO_STEPS, &OPEN])
}

fn read(row: &Row) -> Service {
    Service {
        id: row.get(&ID),
        tenant: row.get(&TENANT),
        name: row.get(&NAME),
        issuer: row.get(&ISSUER),
        client: row.get(&CLIENT),
        two_steps: row.get(&TWO_STEPS),
        is_open: row.get(&OPEN),
    }
}
