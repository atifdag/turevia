//! Hesap ve oturum yollarının sınaması.\
//! Tests of the routes of accounts and sessions.

use std::time::Duration;

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::FromRef;
use axum::http::header::{COOKIE, LOCATION, SET_COOKIE};
use axum::http::{HeaderMap, Request};
use axum::routing::get;
use tower::ServiceExt;
use turevia_account::{Accounts, NewAccount, Way};
use turevia_api::{
    Fields, Own, Returned, SignInStep, read_fault, read_returned, read_sessions, read_step,
};
use turevia_audit::Who;
use turevia_axum::{Gate, KEYS_IN_BODY, Signed};
use turevia_db::{Clock, Keyring, Stamp};
use turevia_validation::{AuthenticatorKey, Kind};

const PASSWORD: &str = "mavi kedi dokuz tepe";

#[derive(Clone)]
struct App {
    gate: Gate,
}

impl FromRef<App> for Gate {
    fn from_ref(app: &App) -> Self {
        app.gate.clone()
    }
}

async fn hello(Signed(session): Signed) -> String {
    session.account.to_string()
}

struct Server {
    app: Router,
    accounts: Accounts,
    clock: Clock,
}

async fn server() -> Server {
    let keys = Keyring::read(&Keyring::fresh().expect("anahtar")).expect("anahtar okunur");
    let db = turevia_sqlite::memory().with_keys(keys);
    for schema in [turevia_audit::schema(), turevia_account::schema()] {
        schema.upgrade(&db).await.expect("tablolar kurulur");
    }
    let clock = Clock::stopped(Stamp(1_767_344_400_000));
    let accounts = Accounts::new(&db).with_clock(clock.clone());
    let ada = NewAccount::new("ada@example.com", "Ada").password(PASSWORD);
    accounts.add(&Who::job("test"), ada).await.expect("eklenir");
    let gate = Gate::new(accounts.clone())
        .product("Ürün")
        .external("https://app.example/account/external/back", "/in");
    let app = Router::new()
        .route("/hello", get(hello).post(hello))
        .merge(gate.routes())
        .with_state(App { gate });
    Server {
        app,
        accounts,
        clock,
    }
}

struct Answer {
    status: u16,
    headers: HeaderMap,
    body: String,
}

impl Answer {
    /// Yanıtın yazdığı çerezler, tarayıcının geri göndereceği biçimde.\
    /// The cookies the response writes, in the form the browser sends back.
    fn cookies(&self) -> String {
        let all = self.headers.get_all(SET_COOKIE).iter();
        let all = all.map(|one| one.to_str().expect("yazı"));
        let all: Vec<_> = all.filter_map(|one| one.split(';').next()).collect();
        all.join("; ")
    }

    fn fault(&self) -> Kind {
        read_fault(self.status, &self.body, Own::default()).kind
    }
}

impl Server {
    async fn ask(&self, path: &str, fields: Option<Fields>, headers: &[(&str, &str)]) -> Answer {
        let method = if fields.is_some() { "POST" } else { "GET" };
        let mut request = Request::builder().method(method).uri(path);
        for (name, value) in headers {
            request = request.header(*name, *value);
        }
        let body = fields.map(|one| one.write()).unwrap_or_default();
        let request = request.body(Body::from(body)).expect("istek");
        let answer = self.app.clone().oneshot(request).await.expect("yanıt");
        let (status, headers) = (answer.status().as_u16(), answer.headers().clone());
        let body = to_bytes(answer.into_body(), 1_000_000).await;
        let body = String::from_utf8(body.expect("gövde").to_vec()).expect("yazı");
        Answer {
            status,
            headers,
            body,
        }
    }
}

fn sign_in() -> Option<Fields> {
    let fields = Fields::new().with("email", "ada@example.com");
    Some(fields.with("password", PASSWORD).with("stay", "true"))
}

/// Neden: sayfaya sızan kod anahtarı okuyabilirse veya başka site tarayıcıya istek yaptırabilirse oturum
/// çalınır. Nasıl: tarayıcı gibi çerezle girilir; çerezin korumalarına, yanıtta anahtar olmadığına, başka
/// siteden gelen isteğin geri çevrildiğine, yenilemeye ve çıkışa bakılır.\
/// Why: if code that got into the page can read the key or another site can have the browser make a request, the
/// session is stolen. How: signing in with cookies like a browser; the protections of the cookie, no key in
/// the response, a request from another site being turned away, the renewal and signing out are looked at.
#[tokio::test]
async fn a_browser_never_sees_its_keys() {
    let server = server().await;
    let opened = server.ask("/account/sign-in", sign_in(), &[]).await;
    let SignInStep::Open(open) = read_step(&opened.body).expect("adım") else {
        panic!("oturum açılmalı: {}", opened.body);
    };
    assert_eq!((open.left, open.keys), (15 * 60, None));
    let written: Vec<_> = opened.headers.get_all(SET_COOKIE).iter().collect();
    assert_eq!(written.len(), 2);
    for one in written {
        let one = one.to_str().expect("yazı");
        for needed in [
            "__Secure-",
            "; HttpOnly",
            "; SameSite=Lax",
            "; Secure",
            "; Max-Age=",
        ] {
            assert!(one.contains(needed), "{needed}");
        }
    }
    let cookies = opened.cookies();
    let own = [(COOKIE.as_str(), cookies.as_str())];
    assert_eq!(server.ask("/hello", None, &own).await.status, 200);
    assert_eq!(
        server.ask("/hello", None, &[]).await.fault(),
        Kind::SignInRequired
    );

    let post = || Some(Fields::new());
    for foreign in [
        ("sec-fetch-site", "cross-site"),
        ("sec-fetch-site", "same-site"),
        ("origin", "https://evil.example"),
    ] {
        let headers = [own[0], foreign, ("host", "app.example")];
        let answer = server.ask("/hello", post(), &headers).await;
        assert_eq!(answer.fault(), Kind::NotAllowed, "{foreign:?}");
        let answer = server.ask("/account/sign-in", sign_in(), &headers).await;
        assert_eq!(answer.fault(), Kind::NotAllowed, "{foreign:?}");
    }
    let same = [
        own[0],
        ("origin", "https://app.example"),
        ("host", "app.example"),
    ];
    assert_eq!(server.ask("/hello", post(), &same).await.status, 200);

    // Anahtar yanıtta istense de çerezle gelen oturumun anahtarı sayfaya verilmez.
    // Even if the key is asked for in the response, the key of a session that came in a cookie is not given.
    let asks = [own[0], (KEYS_IN_BODY, "1")];
    let renewed = server.ask("/account/renew", post(), &asks).await;
    assert!(!renewed.body.contains("renewal"), "{}", renewed.body);
    let cookies = renewed.cookies();
    let own = [(COOKIE.as_str(), cookies.as_str())];
    let gone = server.ask("/account/sign-out", post(), &own).await;
    assert!(
        gone.headers[SET_COOKIE]
            .to_str()
            .expect("yazı")
            .contains("Max-Age=0")
    );
    assert_eq!(
        server.ask("/hello", None, &own).await.fault(),
        Kind::SignInRequired
    );
    assert_eq!(
        server.ask("/account/sign-out", post(), &own).await.status,
        200
    );
}

/// Neden: açık bırakılmış cihazı bulan kişi ikinci adımı kaldırabilirse hesabı ele geçirir. Nasıl: telefon gibi
/// anahtarla girilir, ikinci adım kurulur; on dakika geçince kaldırma parolasız geri çevrilir, parolayla olur.
/// Ardından ikinci adımlı giriş ve oturum listesi denenir.\
/// Why: if someone who finds a device left open can remove the second step, they take over the account. How:
/// signing in with a key like a phone and setting up the second step; after ten minutes removing it is refused
/// without the password and done with it. Then a sign-in with two steps and the list of sessions are tried.
#[tokio::test]
async fn the_second_step_is_removed_only_by_the_person() {
    let server = server().await;
    let phone = (KEYS_IN_BODY, "1");
    let keys = async |path: &str, fields| {
        let answer = server.ask(path, fields, &[phone]).await;
        assert!(answer.headers.get(SET_COOKIE).is_none());
        match read_step(&answer.body).expect("adım") {
            SignInStep::Open(open) => open.keys.expect("anahtarlar"),
            other => panic!("oturum açılmalı: {other:?}"),
        }
    };
    let (access, _) = keys("/account/sign-in", sign_in()).await;
    let own = format!("Bearer {access}");
    let own = [("authorization", own.as_str())];
    let way = |name: &str| Fields::new().with("way", name);

    let new = server
        .ask("/account/steps/add", Some(way("authenticator")), &own)
        .await;
    let new = Fields::read(&new.body).expect("anahtar");
    assert!(new.text("link").starts_with("otpauth://totp/"));
    let key = AuthenticatorKey::parse(new.text("text")).expect("okunur");
    let code = || {
        let now = server.clock.now().0 / 1000;
        key.code_at(u64::try_from(now).expect("an"))
    };
    let confirm = way("authenticator").with("code", code());
    let done = server
        .ask("/account/steps/confirm", Some(confirm), &own)
        .await;
    assert_eq!(done.status, 200, "{}", done.body);
    let steps = server.ask("/account/steps", None, &own).await;
    assert!(
        Fields::read(&steps.body)
            .expect("yollar")
            .flag("authenticator")
    );

    server.clock.advance(Duration::from_secs(11 * 60));
    let remove = || way("authenticator");
    let refused = server
        .ask("/account/steps/remove", Some(remove()), &own)
        .await;
    let fault = read_fault(refused.status, &refused.body, Own::default());
    assert_eq!(fault.fields[0].0, "old_password");

    let asked = server.ask("/account/sign-in", sign_in(), &[phone]).await;
    let SignInStep::Second { key, ways } = read_step(&asked.body).expect("adım") else {
        panic!("ikinci adım sorulmalı: {}", asked.body);
    };
    assert_eq!(ways, [Way::Authenticator.id()]);
    let second = way("authenticator").with("key", key).with("code", code());
    keys("/account/second", Some(second)).await;
    let all = server.ask("/account/sessions", None, &own).await;
    let all = read_sessions(&all.body).expect("oturumlar");
    assert_eq!(
        (all.len(), all.iter().filter(|one| one.is_own).count()),
        (2, 1)
    );

    let remove = remove().with("old_password", PASSWORD);
    let done = server
        .ask("/account/steps/remove", Some(remove), &own)
        .await;
    assert_eq!(done.status, 200, "{}", done.body);
    let ada = server
        .accounts
        .find("ada@example.com")
        .await
        .expect("okunur");
    let left = server.accounts.second_steps(ada.expect("hesap").id).await;
    assert!(left.expect("okunur").is_empty());
}

/// Neden: dış hizmetten dönen kişi boş bir sayfada kalmamalı, başkasının başlattığı giriş de bitmemelidir.
/// Nasıl: çerezsiz dönülür; kişi sayfaya gider ve neden olmadığını adresten okur.\
/// Why: a person coming back from an external service must not be left on an empty page and a sign-in someone
/// else started must not be finished. How: coming back without the cookie; the person goes to the page and
/// reads from the address why it failed.
#[tokio::test]
async fn coming_back_always_leads_to_the_page() {
    let server = server().await;
    let back = "/account/external/back?state=a%20b&code=c";
    let answer = server
        .ask(back, None, &[("sec-fetch-site", "cross-site")])
        .await;
    assert_eq!(answer.status, 303);
    let address = answer.headers[LOCATION].to_str().expect("adres");
    let (page, rest) = address.split_once('#').expect("sonuç");
    let Some(Returned::Failed(fault)) = read_returned(rest) else {
        panic!("hata okunmalı: {rest}");
    };
    assert_eq!((page, fault.kind), ("/in", Kind::SignInRequired));
}
