//! Hesap ve oturumun Axum yolları.\
//! The Axum routes of accounts and sessions.

use std::fmt;
use std::net::SocketAddr;
use std::sync::Arc;

use axum::Router;
use axum::extract::{ConnectInfo, FromRef, FromRequest, FromRequestParts, Request, State};
use axum::http::header::{AUTHORIZATION, COOKIE, HOST, ORIGIN, SET_COOKIE, USER_AGENT};
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderValue, Method};
use axum::response::Response;
use axum::routing::{get, post};
#[cfg(any(feature = "password", feature = "external"))]
use turevia_account::Place;
use turevia_account::{Accounts, Next, Opened, Session, Visit};
use turevia_api::{Fields, SessionInfo, SessionKeys, SignInStep, write_sessions, write_step};
use turevia_db::Id;
use turevia_validation::{Fault, Kind};

use crate::{Fail, json};

/// Anahtarları yanıtın içinde isteyen uygulamanın gönderdiği başlık: telefon ve masaüstü uygulaması.
/// Tarayıcı göndermez; anahtarlar çerezde gider.\
/// The header sent by an app that wants the keys in the response: a phone or desktop app. A browser does not
/// send it; the keys go in cookies.
pub const KEYS_IN_BODY: &str = "x-turevia-keys";

type Address = Arc<dyn Fn(&Parts) -> String + Send + Sync>;

/// Hesapların web sunucusundaki kapısı: çerezler, giriş yolları ve her istekte oturumun bulunması.\
/// The door of the accounts on a web server: the cookies, the sign-in routes and finding the session of every
/// request.
///
/// ```
/// use axum::extract::FromRef;
/// use axum::{Router, routing::get};
/// use turevia_account::Accounts;
/// use turevia_axum::{Gate, Signed};
///
/// #[derive(Clone)]
/// struct App {
///     gate: Gate,
/// }
///
/// impl FromRef<App> for Gate {
///     fn from_ref(app: &App) -> Self {
///         app.gate.clone()
///     }
/// }
///
/// // Oturumu olmayan istek bu yola hiç girmez; yanıtı “giriş gerekli” hatasıdır.
/// // A request without a session never enters this route; its response is the “sign-in required” fault.
/// async fn hello(Signed(session): Signed) -> String {
///     format!("{}", session.account)
/// }
///
/// fn app(accounts: Accounts) -> Router {
///     let gate = Gate::new(accounts);
///     Router::new()
///         .route("/hello", get(hello))
///         .merge(gate.routes())
///         .with_state(App { gate })
/// }
/// ```
#[derive(Clone)]
#[must_use]
pub struct Gate {
    pub(crate) accounts: Accounts,
    pub(crate) path: &'static str,
    plain: bool,
    address: Address,
    #[cfg(feature = "authenticator")]
    pub(crate) product: String,
    #[cfg(feature = "external")]
    pub(crate) outside: crate::outside::Outside,
}

impl fmt::Debug for Gate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Gate")
            .field("path", &self.path)
            .finish_non_exhaustive()
    }
}

impl Gate {
    /// Yolları `/account` altında durur. Gelen adres, Axum'un `ConnectInfo` bilgisinden okunur; sunucu
    /// `into_make_service_with_connect_info::<SocketAddr>()` ile açılır.\
    /// The routes are under `/account`. The address a request comes from is read from the `ConnectInfo` of
    /// Axum; the server is opened with `into_make_service_with_connect_info::<SocketAddr>()`.
    pub fn new(accounts: Accounts) -> Self {
        Self {
            accounts,
            path: "/account",
            plain: false,
            address: Arc::new(|parts| {
                let found = parts.extensions.get::<ConnectInfo<SocketAddr>>();
                found.map(|at| at.0.ip().to_string()).unwrap_or_default()
            }),
            #[cfg(feature = "authenticator")]
            product: "Turevia".to_owned(),
            #[cfg(feature = "external")]
            outside: crate::outside::Outside::default(),
        }
    }

    /// Yolların başını değiştirir; `/` ile başlar ve `/` ile bitmez.\
    /// Changes the start of the routes; it starts with `/` and does not end with it.
    pub const fn at(mut self, path: &'static str) -> Self {
        self.path = path;
        self
    }

    /// Çerezleri şifresiz bağlantıda da gönderir. Yalnız geliştirirken, kendi bilgisayarınızda açın.\
    /// Sends the cookies over a connection without encryption too. Turn it on only while developing, on your
    /// own computer.
    pub const fn plain(mut self) -> Self {
        self.plain = true;
        self
    }

    /// Gelen adresi okuyan işlevi değiştirir. Uygulamanın önünde bir ara sunucu varsa gerçek adres onun
    /// yazdığı başlıktan okunur. Başlığa yalnız ara sunucu yazabiliyorsa güvenin; yoksa deneme sınırı başka
    /// adres yazılarak aşılır.\
    /// Changes the function that reads the address a request comes from. If there is a proxy in front of the
    /// app the real address is read from the header it writes. Trust that header only if nobody but the proxy
    /// can write it; otherwise the limit on tries is passed by writing another address.
    pub fn address(mut self, read: impl Fn(&Parts) -> String + Send + Sync + 'static) -> Self {
        self.address = Arc::new(read);
        self
    }

    /// Dış giriş hizmetinin dönüş adresi ve sonra açılacak sayfa. `back`, sunucunun herkese açık adresiyle
    /// birlikte `/account/external/back` yoludur ve hizmetin kendi sayfasına da yazılır.\
    /// The address an external service comes back to and the page opened afterwards. `back` is the public
    /// address of the server with the route `/account/external/back` and is written on the page of the service
    /// too.
    ///
    /// Giriş sürüyorsa sıradaki adım, sayfanın adresine `#sign-in=` ile eklenir; `#` işaretinden sonrası
    /// hiçbir sunucuya gitmez.\
    /// If the sign-in goes on, the next step is added to the address of the page with `#sign-in=`; what comes
    /// after the `#` goes to no server.
    #[cfg(feature = "external")]
    pub fn external(mut self, back: impl Into<String>, after: impl Into<String>) -> Self {
        (self.outside.back, self.outside.after) = (back.into(), after.into());
        self
    }

    /// Telefon veya masaüstü uygulamasının dönüş adresini ekler, örneğin `com.example.app:/signed-in`. İstek
    /// yalnız eklenmiş bir adresi isteyebilir.\
    /// Adds the address a phone or desktop app is returned to, for example `com.example.app:/signed-in`. A
    /// request can ask only for an address that was added.
    #[cfg(feature = "external")]
    pub fn also_back(mut self, address: impl Into<String>) -> Self {
        self.outside.apps.push(address.into());
        self
    }

    /// Doğrulama uygulamasının listesinde görünen ürün adı.\
    /// The name of the product seen in the list of the authenticator app.
    #[cfg(feature = "authenticator")]
    pub fn product(mut self, name: impl Into<String>) -> Self {
        self.product = name.into();
        self
    }

    /// Hesaplar.\
    /// The accounts.
    pub const fn accounts(&self) -> &Accounts {
        &self.accounts
    }

    /// Hazır yollar. Uygulama kendi yolunu yazmak isterse bunları eklemez; [`Accounts`] işlevlerini kendisi
    /// çağırır.\
    /// The ready routes. An app that wants to write its own does not add them and calls the functions of
    /// [`Accounts`] itself.
    ///
    /// Yanıtları `turevia-api` paketinin işlevleri okur: girişin adımını `read_step`, oturumları
    /// `read_sessions`, ötekileri `Fields`. İstekler de `Fields` ile yazılır.\
    /// The responses are read by the functions of the `turevia-api` package: a step of signing in by
    /// `read_step`, the sessions by `read_sessions` and the others by `Fields`. The requests are written with
    /// `Fields` too.
    pub fn routes<S>(&self) -> Router<S>
    where
        S: Clone + Send + Sync + 'static,
        Self: FromRef<S>,
    {
        let at = |path: &str| format!("{}{path}", self.path);
        let all = Router::new()
            .route(&at("/choose"), post(choose))
            .route(&at("/second"), post(crate::second::second))
            .route(&at("/second/set-up"), post(crate::second::set_up))
            .route(&at("/renew"), post(renew))
            .route(&at("/sign-out"), post(sign_out))
            .route(&at("/me"), get(me))
            .route(&at("/tenants"), get(tenants))
            .route(&at("/switch"), post(switch))
            .route(&at("/sessions"), get(sessions))
            .route(&at("/sessions/close"), post(close_session))
            .route(&at("/sessions/close-others"), post(close_others))
            .route(&at("/steps"), get(crate::second::steps))
            .route(&at("/steps/add"), post(crate::second::add_step))
            .route(&at("/steps/confirm"), post(crate::second::confirm_step))
            .route(&at("/steps/remove"), post(crate::second::remove_step))
            .route(&at("/invitation"), post(invitation))
            .route(&at("/accept"), post(accept));
        #[cfg(feature = "codes")]
        let all = all.route(&at("/second/send"), post(crate::second::send));
        #[cfg(feature = "password")]
        let all = all
            .route(&at("/sign-in"), post(sign_in))
            .route(&at("/password"), post(change_password))
            .route(&at("/forgot"), post(forgot))
            .route(&at("/reset"), post(reset));
        #[cfg(feature = "external")]
        let all = all
            .route(&at("/external"), get(crate::outside::services))
            .route(&at("/external/go"), post(crate::outside::go))
            .route(&at("/external/add"), post(crate::outside::add))
            .route(&at("/external/remove"), post(crate::outside::remove))
            .route(&at("/external/back"), get(crate::outside::back))
            .route(&at("/external/arrive"), post(crate::outside::arrive));
        all
    }

    pub(crate) fn visit(&self, parts: &Parts) -> Visit {
        let device = parts.headers.get(USER_AGENT);
        let device = device.and_then(|one| one.to_str().ok()).unwrap_or_default();
        let visit = Visit::new((self.address)(parts), device);
        match parts.extensions.get::<turevia_log::Request>() {
            Some(request) => visit.request(request.id()),
            None => visit,
        }
    }

    pub(crate) fn name(&self, name: &str) -> String {
        let start = if self.plain { "" } else { "__Secure-" };
        format!("{start}turevia-{name}")
    }

    /// Tek bir çerez. `HttpOnly` olduğu için sayfadaki kod okuyamaz, `SameSite` olduğu için başka sitenin
    /// formuyla gitmez.\
    /// One cookie. With `HttpOnly` the code of the page cannot read it and with `SameSite` it does not go with
    /// a form of another site.
    pub(crate) fn cookie(
        &self,
        response: &mut Response,
        name: &str,
        value: &str,
        path: &str,
        seconds: Option<u64>,
    ) {
        let secure = if self.plain { "" } else { "; Secure" };
        let age = seconds.map(|all| format!("; Max-Age={all}"));
        let text = format!(
            "{}={value}; Path={path}; HttpOnly; SameSite=Lax{secure}{}",
            self.name(name),
            age.unwrap_or_default()
        );
        if let Ok(value) = HeaderValue::from_str(&text) {
            response.headers_mut().append(SET_COOKIE, value);
        }
    }

    pub(crate) fn read_cookie(&self, headers: &HeaderMap, name: &str) -> Option<String> {
        let name = self.name(name);
        let all = headers.get_all(COOKIE).iter();
        let all = all.filter_map(|one| one.to_str().ok());
        let mut all = all.flat_map(|one| one.split(';'));
        all.find_map(|one| {
            let (own, value) = one.trim().split_once('=')?;
            (own == name).then(|| value.to_owned())
        })
    }

    fn forget(&self, response: &mut Response) {
        self.cookie(response, ACCESS, "", "/", Some(0));
        let path = format!("{}/renew", self.path);
        self.cookie(response, RENEWAL, "", &path, Some(0));
    }

    fn keep(&self, response: &mut Response, opened: &Opened, now: i64) {
        let left = |ends: i64| u64::try_from((ends - now) / 1000).unwrap_or(0);
        // Giriş anahtarının çerezi, anahtarın kendisinden önce bitmesin diye oturum kadar durur; süresi
        // dolan anahtarı sunucu zaten kabul etmez.
        // The cookie of the access key lasts as long as the session, so that it does not end before the key;
        // the server does not accept a key whose time is over anyway.
        let age = opened.stay.then(|| left(opened.renewal_ends.0));
        self.cookie(response, ACCESS, opened.access.reveal(), "/", age);
        let path = format!("{}/renew", self.path);
        self.cookie(response, RENEWAL, opened.renewal.reveal(), &path, age);
    }

    pub(crate) fn opened(&self, opened: &Opened, visitor: &Visitor) -> Response {
        let now = self.accounts.now().0;
        let left = u64::try_from((opened.access_ends.0 - now) / 1000).unwrap_or(0);
        let keys = visitor.in_body.then(|| {
            let access = opened.access.reveal().to_owned();
            (access, opened.renewal.reveal().to_owned())
        });
        let in_cookies = keys.is_none();
        let step = SignInStep::Open(SessionKeys { left, keys });
        let mut response = json(200, write_step(&step));
        if in_cookies {
            self.keep(&mut response, opened, now);
        }
        response
    }

    pub(crate) fn next(&self, next: &Next, visitor: &Visitor) -> Result<Response, Fail> {
        if let Next::Open(opened) = next {
            return Ok(self.opened(opened, visitor));
        }
        Ok(json(200, write_step(&step(next)?)))
    }
}

/// Oturum açılmadıysa sıradaki adım; açık oturumu çağıran ayrıca işler.\
/// The next step if the session is not open; the caller handles an open session apart.
pub(crate) fn step(next: &Next) -> Result<SignInStep, Fault> {
    Ok(match next {
        Next::Choose { key, tenants } => SignInStep::Choose {
            key: key.reveal().to_owned(),
            tenants: tenants.iter().map(named).collect(),
        },
        Next::Second { key, ways } => SignInStep::Second {
            key: key.reveal().to_owned(),
            ways: ways.iter().map(|way| way.id().to_owned()).collect(),
        },
        Next::SetUp { key } => SignInStep::SetUp {
            key: key.reveal().to_owned(),
        },
        _ => return Err(Fault::new(Kind::Unexpected)),
    })
}

fn named(tenant: &turevia_db::Tenant) -> (String, String) {
    (tenant.id().to_string(), tenant.name().to_owned())
}

const ACCESS: &str = "access";
const RENEWAL: &str = "renewal";

/// İsteği yapan: nereden geldiği, gönderdikleri ve anahtarları nasıl istediği.\
/// Who makes the request: where it comes from, what was sent and how the keys are wanted.
pub(crate) struct Visitor {
    pub gate: Gate,
    pub visit: Visit,
    pub fields: Fields,
    pub headers: HeaderMap,
    pub in_body: bool,
}

/// Gönderilebilecek en uzun istek.\
/// The longest request that can be sent.
const LONGEST: usize = 64 * 1024;

impl<S> FromRequest<S> for Visitor
where
    S: Send + Sync,
    Gate: FromRef<S>,
{
    type Rejection = Fail;

    async fn from_request(request: Request, state: &S) -> Result<Self, Fail> {
        let gate = Gate::from_ref(state);
        let (parts, body) = request.into_parts();
        let in_body = parts.headers.contains_key(KEYS_IN_BODY);
        same_site(&parts)?;
        let strange = || Fail(Fault::new(Kind::InvalidInput));
        let body = axum::body::to_bytes(body, LONGEST).await;
        let body = body.map_err(|_| strange())?;
        let body = std::str::from_utf8(&body).map_err(|_| strange())?;
        let fields = Fields::read(body)?;
        let visit = gate.visit(&parts).stay(fields.flag("stay"));
        Ok(Self {
            gate,
            visit,
            fields,
            headers: parts.headers,
            in_body,
        })
    }
}

/// Başka sitenin yaptırdığı isteği geri çevirir. Çerez başka sitenin formuyla gitmez; bu denetim eski
/// tarayıcılar ve aynı alan adının öteki siteleri içindir.\
/// Turns away a request another site has the browser make. The cookie does not go with a form of another
/// site; this check is for old browsers and for other sites under the same domain.
fn same_site(parts: &Parts) -> Result<(), Fail> {
    if matches!(parts.method, Method::GET | Method::HEAD) {
        return Ok(());
    }
    let header = |name: &str| parts.headers.get(name).and_then(|one| one.to_str().ok());
    let right = match header("sec-fetch-site") {
        Some(from) => matches!(from, "same-origin" | "none"),
        None => match (header(ORIGIN.as_str()), header(HOST.as_str())) {
            (Some(origin), Some(host)) => origin
                .split_once("://")
                .is_some_and(|(_, from)| from == host),
            (Some(_), None) => false,
            // Tarayıcı olmayan uygulama bu başlıkları göndermez; çerezi de yoktur.
            // An app that is not a browser does not send these headers and has no cookie either.
            (None, _) => true,
        },
    };
    if right {
        return Ok(());
    }
    Err(Fail(Fault::new(Kind::NotAllowed)))
}

/// Girmiş kişinin oturumu. Yolun işlevine yazılınca oturumu olmayan istek işleve hiç girmez; çerezle gelen
/// istek başka siteden geliyorsa da geri çevrilir. Günlük satırlarına kişi ve kurum eklenir.\
/// The session of a signed-in person. When it is written in the function of a route, a request without a
/// session never enters it; a request with a cookie that comes from another site is turned away too. The
/// person and the tenant are added to the lines of the log.
///
/// Bütün yolları birden kapatmak için yolların çevresine konur; işlevine yazan yol oturumu ikinci kez aramaz.\
/// To close all routes at once it is put around them; a route that has it in its function does not look for the
/// session a second time.
///
/// ```
/// use axum::{Router, middleware, routing::get};
/// use turevia_axum::{Gate, Signed};
///
/// fn app(gate: Gate) -> Router {
///     let signed = middleware::from_extractor_with_state::<Signed, Gate>(gate.clone());
///     Router::new()
///         .route("/customers", get(|| async { "…" }))
///         .route_layer(signed)
///         // Giriş yolları dışarıda kalır.
///         // The sign-in routes stay outside.
///         .merge(gate.routes())
///         .with_state(gate)
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signed(pub Session);

impl<S> FromRequestParts<S> for Signed
where
    S: Send + Sync,
    Gate: FromRef<S>,
{
    type Rejection = Fail;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Fail> {
        if let Some(known) = parts.extensions.get::<Self>() {
            return Ok(known.clone());
        }
        let gate = Gate::from_ref(state);
        let given = parts.headers.get(AUTHORIZATION);
        let given = given.and_then(|one| one.to_str().ok());
        let given = given.and_then(|one| one.strip_prefix("Bearer "));
        let key = if let Some(key) = given {
            key.to_owned()
        } else {
            same_site(parts)?;
            let none = || Fail(Fault::new(Kind::SignInRequired));
            gate.read_cookie(&parts.headers, ACCESS).ok_or_else(none)?
        };
        let session = gate.accounts.session(&key).await?;
        if let Some(request) = parts.extensions.get::<turevia_log::Request>() {
            request.user(&session.account.to_string());
            if let Some(tenant) = session.tenant {
                request.tenant(&tenant.to_string());
            }
        }
        let signed = Self(session);
        parts.extensions.insert(signed.clone());
        Ok(signed)
    }
}

/// Hesabı değiştiren önemli bir işten önce kişinin kendisi olduğuna bakar: oturum yeni açıldıysa yeter, yoksa
/// parola sorulur. Açık bırakılmış bilgisayarı bulan kişi ikinci adımı kaldıramaz.\
/// Checks that it is the person before an important change of the account: a session opened just now is enough,
/// otherwise the password is asked for. Someone who finds a computer left open cannot remove the second step.
pub(crate) async fn sure(gate: &Gate, own: &Session, fields: &Fields) -> Result<Id, Fail> {
    const NEW: i64 = 10 * 60 * 1000;
    let account = own.owner()?;
    if gate.accounts.now().0 - own.started.0 < NEW {
        return Ok(account);
    }
    #[cfg(feature = "password")]
    if !fields.text("old_password").is_empty() {
        let password = fields.text("old_password");
        gate.accounts.check_password(own, password).await?;
        return Ok(account);
    }
    let _ = (gate, fields);
    let missing = turevia_validation::Error::new(turevia_validation::Code::Required);
    Err(Fail(
        Fault::new(Kind::InvalidInput).field("old_password", missing),
    ))
}

pub(crate) fn done() -> Response {
    json(200, "{}".to_owned())
}

pub(crate) fn id(text: &str) -> Result<Id, Fail> {
    text.parse().map_err(|_| Fail(Fault::new(Kind::NotFound)))
}

/// Nereye girileceği: boş, `system` veya kurumun numarası.\
/// Where to sign in: empty, `system` or the number of the tenant.
#[cfg(any(feature = "password", feature = "external"))]
pub(crate) fn place(text: &str) -> Result<Place, Fail> {
    Ok(match text {
        "" => Place::Any,
        "system" => Place::System,
        tenant => Place::Tenant(id(tenant)?),
    })
}

#[cfg(feature = "password")]
async fn sign_in(visitor: Visitor) -> Result<Response, Fail> {
    let Visitor { gate, fields, .. } = &visitor;
    let (email, password) = (fields.text("email"), fields.text("password"));
    let place = place(fields.text("place"))?;
    let next = gate
        .accounts
        .password(email, password, place, &visitor.visit);
    gate.next(&next.await?, &visitor)
}

async fn choose(visitor: Visitor) -> Result<Response, Fail> {
    let Visitor { gate, fields, .. } = &visitor;
    let tenant = id(fields.text("tenant"))?;
    let next = gate
        .accounts
        .choose(fields.text("key"), tenant, &visitor.visit);
    gate.next(&next.await?, &visitor)
}

/// Yenileme anahtarı çerezden gelirse yenisi yine çerezle gider. Sayfaya sızan kod böylece bu yoldan
/// anahtar alamaz.\
/// If the renewal key comes from the cookie the new one goes back in the cookie too. So code that got into the
/// page cannot take a key this way.
async fn renew(mut visitor: Visitor) -> Result<Response, Fail> {
    let cookie = visitor.gate.read_cookie(&visitor.headers, RENEWAL);
    visitor.in_body = cookie.is_none();
    let key = cookie.unwrap_or_else(|| visitor.fields.text("renewal").to_owned());
    let gate = &visitor.gate;
    match gate.accounts.renew(&key, &visitor.visit).await {
        Ok(opened) => Ok(gate.opened(&opened, &visitor)),
        Err(error) => {
            let gone = error.kind() == Kind::SignInRequired;
            let mut response = axum::response::IntoResponse::into_response(Fail::from(error));
            if gone {
                gate.forget(&mut response);
            }
            Ok(response)
        }
    }
}

async fn sign_out(
    State(gate): State<Gate>,
    signed: Result<Signed, Fail>,
) -> Result<Response, Fail> {
    match signed {
        Ok(Signed(session)) => gate.accounts.sign_out(&session).await?,
        // Oturum zaten kapanmışsa da çerezler silinir.
        // The cookies are deleted even if the session was closed already.
        Err(Fail(fault)) if fault.kind == Kind::SignInRequired => {}
        Err(other) => return Err(other),
    }
    let mut response = done();
    gate.forget(&mut response);
    Ok(response)
}

async fn me(State(gate): State<Gate>, Signed(session): Signed) -> Result<Response, Fail> {
    let account = gate.accounts.account(session.account).await?;
    let tenant = session.tenant.map(|id| id.to_string());
    let fields = Fields::new()
        .with("id", account.id.to_string())
        .with("email", account.email)
        .with("name", account.name)
        .with("language", account.language)
        .with("tenant", tenant.unwrap_or_default())
        .with("session", session.id.to_string());
    Ok(json(200, fields.write()))
}

/// Kişinin kurumları; adlarıyla birlikte.\
/// The tenants of the person with their names.
async fn tenants(State(gate): State<Gate>, Signed(session): Signed) -> Result<Response, Fail> {
    let all = gate.accounts.tenants_of(session.account).await?;
    let all = all.iter().map(named);
    let all = all.fold(Fields::new(), |all, (id, name)| all.with(id, name));
    Ok(json(200, all.write()))
}

async fn switch(Signed(session): Signed, visitor: Visitor) -> Result<Response, Fail> {
    let Visitor { gate, fields, .. } = &visitor;
    let tenant = id(fields.text("tenant"))?;
    let opened = gate.accounts.switch(&session, tenant, &visitor.visit);
    let opened = opened.await?;
    gate.accounts.sign_out(&session).await?;
    Ok(gate.opened(&opened, &visitor))
}

async fn sessions(State(gate): State<Gate>, Signed(own): Signed) -> Result<Response, Fail> {
    let all = gate.accounts.sessions(own.owner()?).await?;
    let all = all.into_iter().map(|one| SessionInfo {
        is_own: one.id == own.id,
        id: one.id.to_string(),
        device: one.device,
        address: one.address,
        seen: one.seen.0,
    });
    Ok(json(200, write_sessions(&all.collect::<Vec<_>>())))
}

async fn close_session(Signed(own): Signed, visitor: Visitor) -> Result<Response, Fail> {
    let account = own.owner()?;
    let one = id(visitor.fields.text("id"))?;
    let accounts = &visitor.gate.accounts;
    accounts.close_session(&own.who(), account, one).await?;
    Ok(done())
}

async fn close_others(Signed(own): Signed, visitor: Visitor) -> Result<Response, Fail> {
    let account = own.owner()?;
    let accounts = &visitor.gate.accounts;
    accounts
        .close_sessions(&own.who(), account, Some(own.id))
        .await?;
    Ok(done())
}

#[cfg(feature = "password")]
async fn change_password(Signed(own): Signed, visitor: Visitor) -> Result<Response, Fail> {
    own.owner()?;
    let fields = &visitor.fields;
    let (old, new) = (fields.text("old_password"), fields.text("password"));
    visitor
        .gate
        .accounts
        .change_password(&own, old, new)
        .await?;
    Ok(done())
}

#[cfg(feature = "password")]
async fn forgot(visitor: Visitor) -> Result<Response, Fail> {
    let email = visitor.fields.text("email");
    let accounts = &visitor.gate.accounts;
    accounts.forgot(email, &visitor.visit).await?;
    Ok(done())
}

#[cfg(feature = "password")]
async fn reset(visitor: Visitor) -> Result<Response, Fail> {
    let fields = &visitor.fields;
    let accounts = &visitor.gate.accounts;
    accounts
        .reset(fields.text("key"), fields.text("password"))
        .await?;
    Ok(done())
}

async fn invitation(visitor: Visitor) -> Result<Response, Fail> {
    let found = visitor
        .gate
        .accounts
        .invited(visitor.fields.text("key"))
        .await?;
    let tenant = found.tenant.map(|one| one.name().to_owned());
    let fields = Fields::new()
        .with("email", found.invite.email)
        .with("tenant", tenant.unwrap_or_default())
        .with("has_account", found.has_account.to_string());
    Ok(json(200, fields.write()))
}

/// Daveti kabul eder; oturum açmaz, kişi sonra girer.\
/// Accepts an invitation; it opens no session, the person signs in afterwards.
async fn accept(visitor: Visitor) -> Result<Response, Fail> {
    let (accounts, fields) = (&visitor.gate.accounts, &visitor.fields);
    let (key, name) = (fields.text("key"), fields.text("name"));
    let language = fields.text("language");
    #[cfg(feature = "password")]
    if !fields.text("password").is_empty() {
        let password = fields.text("password");
        accounts
            .accept_with_password(key, name, language, password)
            .await?;
        return Ok(done());
    }
    accounts.accept(key, name, language).await?;
    Ok(done())
}
