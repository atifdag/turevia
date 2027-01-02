//! Dış giriş hizmetiyle giriş sınamaları. Hizmetin yerine, kendi anahtarıyla imzalayan sahte bir hizmet geçer.\
//! Tests of signing in with an external service. A fake one that signs with its own key stands in for the
//! service.

use std::sync::{Arc, Mutex};

use aws_lc_rs::rand::SystemRandom;
use aws_lc_rs::signature::{ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair, KeyPair};
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::{Value, json};
use turevia_account::{
    About, Accounts, Arrived, Ask, Message, NewAccount, NewService, Next, Opened, Place, Trip,
    Visit,
};
use turevia_audit::Who;
use turevia_config::Secret;
use turevia_db::{Clock, Id, Keyring, Result, Schema, Tenants};
use turevia_testing::{TestDatabase, clock};
use turevia_validation::Kind;

const ISSUER: &str = "https://giris.example";
const BACK: &str = "https://uygulama.example/donus";
const RIGHT: &str = "mavi kedi dokuz tepe";

fn wide(json: &Value) -> String {
    URL_SAFE_NO_PAD.encode(json.to_string())
}

fn visit() -> Visit {
    Visit::new("203.0.113.7", "Firefox, Linux")
}

fn admin() -> Who {
    Who::user("admin-1")
}

fn kind<T>(done: Result<T>) -> Kind {
    done.err().expect("reddedilir").kind()
}

/// Sahte hizmet. `twist` kimlik yazısını imzalanmadan önce değiştirir.\
/// The fake service. `twist` changes the identity text before it is signed.
struct Fake {
    key: Mutex<(String, EcdsaKeyPair)>,
    clock: Clock,
    subject: Mutex<String>,
    nonce: Mutex<String>,
    challenge: Mutex<String>,
    twist: Mutex<fn(&mut Value, &mut Value)>,
    asked: Mutex<Vec<Ask>>,
}

fn pair() -> EcdsaKeyPair {
    EcdsaKeyPair::generate(&ECDSA_P256_SHA256_FIXED_SIGNING).expect("anahtar")
}

impl Fake {
    fn new(clock: Clock) -> Self {
        Self {
            key: Mutex::new(("1".to_owned(), pair())),
            clock,
            subject: Mutex::default(),
            nonce: Mutex::default(),
            challenge: Mutex::default(),
            twist: Mutex::new(|_, _| ()),
            asked: Mutex::default(),
        }
    }

    fn answer(&self, ask: Ask) -> String {
        self.asked.lock().expect("kilit").push(ask.clone());
        let (id, key) = &*self.key.lock().expect("kilit");
        match ask
            .address
            .strip_prefix(ISSUER)
            .expect("yalnız hizmete gidilir")
        {
            "/.well-known/openid-configuration" => json!({
                "issuer": ISSUER,
                "authorization_endpoint": format!("{ISSUER}/gir"),
                "token_endpoint": format!("{ISSUER}/belge"),
                "jwks_uri": format!("{ISSUER}/anahtarlar"),
            }),
            "/anahtarlar" => {
                let point = key.public_key().as_ref();
                let part = |bytes| URL_SAFE_NO_PAD.encode(bytes);
                json!({ "keys": [{
                    "kid": id, "kty": "EC", "crv": "P-256", "use": "sig",
                    "x": part(&point[1..33]), "y": part(&point[33..]),
                }] })
            }
            "/belge" => {
                self.proved(&ask);
                let now = self.clock.now().0 / 1000;
                let mut head = json!({ "alg": "ES256", "kid": id });
                let mut body = json!({
                    "iss": ISSUER, "aud": "uygulama", "iat": now, "exp": now + 300,
                    "sub": *self.subject.lock().expect("kilit"),
                    "nonce": *self.nonce.lock().expect("kilit"),
                    "email": "ada@service.example", "name": "Ada Yıldız",
                });
                self.twist.lock().expect("kilit")(&mut head, &mut body);
                let text = format!("{}.{}", wide(&head), wide(&body));
                let sign = key
                    .sign(&SystemRandom::new(), text.as_bytes())
                    .expect("imza");
                json!({ "id_token": format!("{text}.{}", URL_SAFE_NO_PAD.encode(sign)) })
            }
            other => panic!("{other}"),
        }
        .to_string()
    }

    /// Kodu isteyen, girişi başlatan mı?
    /// Is the one who asks with the code the one who started the sign-in?
    fn proved(&self, ask: &Ask) {
        let form = ask.form.as_ref().expect("form");
        let field = |name| {
            let found = form.iter().find(|(one, _)| *one == name);
            found
                .map(|(_, value)| value.reveal().to_owned())
                .expect(name)
        };
        let digest = aws_lc_rs::digest::digest(
            &aws_lc_rs::digest::SHA256,
            field("code_verifier").as_bytes(),
        );
        assert_eq!(
            URL_SAFE_NO_PAD.encode(digest),
            *self.challenge.lock().expect("kilit")
        );
        assert_eq!(field("redirect_uri"), BACK);
        let (name, secret) = ask.basic.as_ref().expect("kimlik");
        assert_eq!((name.as_str(), secret.reveal()), ("uygulama", "gizli"));
    }

    /// Kişi hizmette girer ve dönüş adresindeki `state` değerini getirir.
    /// The person signs in at the service and brings the `state` value of the address.
    fn visited(&self, trip: &Trip, subject: &str) -> String {
        let query = trip
            .address
            .strip_prefix("https://giris.example/gir?")
            .expect("adres");
        let value = |name: &str| {
            let mut all = query.split('&').filter_map(|one| one.split_once('='));
            all.find(|(one, _)| *one == name)
                .expect("değer")
                .1
                .to_owned()
        };
        *self.nonce.lock().expect("kilit") = value("nonce");
        *self.challenge.lock().expect("kilit") = value("code_challenge");
        subject.clone_into(&mut self.subject.lock().expect("kilit"));
        value("state")
    }
}

async fn arrive(accounts: &Accounts, fake: &Fake, trip: &Trip, subject: &str) -> Result<Arrived> {
    let state = fake.visited(trip, subject);
    accounts.arrive(&trip.key, &state, "kod", &visit()).await
}

fn opened(arrived: Result<Arrived>) -> Opened {
    match arrived.expect("girilir") {
        Arrived::SignIn(Next::Open(opened)) => *opened,
        other => panic!("oturum açılmalı: {other:?}"),
    }
}

/// Neden: imzası, alıcısı veya süresi denetlenmeyen kimlik yazısını herkes kendi yazar. Nasıl: sahte hizmet
/// her seferinde yazının bir yerini bozar; hiçbiri kabul edilmemeli, bozulmamışı edilmelidir.\
/// Why: if the signature, the receiver or the time of an identity text is not checked, anyone can write one.
/// How: the fake service breaks one part of the text each time; none must be accepted and the whole one must.
async fn a_broken_identity_is_refused(accounts: &Accounts, fake: &Fake, service: Id) {
    let twists: [fn(&mut Value, &mut Value); 9] = [
        |head, _| head["alg"] = json!("none"),
        |head, _| head["alg"] = json!("HS256"),
        |head, _| head["crit"] = json!(["b64"]),
        |_, body| body["iss"] = json!("https://baska.example"),
        |_, body| body["aud"] = json!("baska"),
        |_, body| body["aud"] = json!(["uygulama", "baska"]),
        |_, body| body["exp"] = json!(body["exp"].as_i64().unwrap_or(0) - 600),
        |_, body| body["iat"] = json!(body["iat"].as_i64().unwrap_or(0) + 600),
        |_, body| body["nonce"] = json!("eski"),
    ];
    let go = || accounts.depart(service, Place::Any, BACK, &VISIT);
    for (at, twist) in twists.into_iter().enumerate() {
        *fake.twist.lock().expect("kilit") = twist;
        let trip = go().await.expect("gidilir");
        let done = arrive(accounts, fake, &trip, "ada-1").await;
        assert_eq!(kind(done), Kind::WrongSignIn, "{at}");
    }
    *fake.twist.lock().expect("kilit") = |_, _| ();

    // Başkasının başlattığı giriş ve ikinci kez gelen dönüş.
    // A sign-in someone else started and a return that comes twice.
    let (own, other) = (go().await.expect("gidilir"), go().await.expect("gidilir"));
    let state = fake.visited(&other, "ada-1");
    let mixed = accounts.arrive(&own.key, &state, "kod", &VISIT).await;
    assert_eq!(kind(mixed), Kind::SignInRequired);
    opened(arrive(accounts, fake, &other, "ada-1").await);
    assert_eq!(
        kind(arrive(accounts, fake, &other, "ada-1").await),
        Kind::SignInRequired
    );

    // Hizmet anahtarını değiştirince yenisi kendiliğinden okunur; eski anahtarla imzalanan geçmez.
    // When the service changes its key the new one is read by itself.
    fake.clock.advance(std::time::Duration::from_secs(61));
    *fake.key.lock().expect("kilit") = ("2".to_owned(), pair());
    let trip = go().await.expect("gidilir");
    opened(arrive(accounts, fake, &trip, "ada-1").await);
    // Numarası aynı ama kendisi başka anahtar.
    // A key with the same number that is another key.
    *fake.key.lock().expect("kilit") = ("2".to_owned(), pair());
    let trip = go().await.expect("gidilir");
    assert_eq!(
        kind(arrive(accounts, fake, &trip, "ada-1").await),
        Kind::WrongSignIn
    );
    fake.clock
        .advance(std::time::Duration::from_secs(25 * 60 * 60));
}

static VISIT: std::sync::LazyLock<Visit> = std::sync::LazyLock::new(visit);

async fn suite(db: TestDatabase) {
    let db = db.clone().with_keys(Keyring::new([4; 32], &[]));
    let tenants = Tenants::shared(&db);
    for schema in [
        Tenants::schema(),
        turevia_audit::schema(),
        turevia_account::schema(),
    ] {
        schema.upgrade(&db).await.expect("tablolar kurulur");
    }
    let add = async |name: &str| tenants.add(name, name).await.expect("eklenir").id();
    let (north, south) = (add("kuzey").await, add("guney").await);
    let clock = clock();
    let fake = Arc::new(Fake::new(clock.clone()));
    let keys = Arc::new(Mutex::new(String::new()));
    let (service, sent) = (Arc::clone(&fake), Arc::clone(&keys));
    let accounts = Accounts::new(&db)
        .tenants(&tenants)
        .with_clock(clock)
        .fetches(move |ask| {
            let answer = service.answer(ask);
            async move { Ok(answer) }
        })
        .sends(move |message: Message| {
            if let About::Invite { key, .. } = message.about {
                key.reveal().clone_into(&mut sent.lock().expect("kilit"));
            }
            async { Ok(()) }
        });
    let new = || NewService::new("Şirket", ISSUER, "uygulama").secret(Secret::new("gizli"));
    let plain = NewService::new("Şirket", "http://giris.example", "uygulama");
    let plain = accounts.add_service(&admin(), None, plain).await;
    assert_eq!(kind(plain), Kind::InvalidInput);
    let all = accounts
        .add_service(&admin(), None, new())
        .await
        .expect("eklenir");

    // Aynı e-postayı taşıyan hesapla kendiliğinden birleştirilmez.
    // It is not merged by itself with an account that has the same e-mail.
    let ada = NewAccount::new("ada@service.example", "Ada").password(RIGHT);
    let ada = accounts.add(&admin(), ada).await.expect("eklenir");
    for tenant in [north, south] {
        accounts.join(&admin(), ada, tenant).await.expect("katılır");
    }
    let in_north = Place::Tenant(north);
    let trip = accounts
        .depart(all, in_north, BACK, &VISIT)
        .await
        .expect("gidilir");
    assert_eq!(
        kind(arrive(&accounts, &fake, &trip, "ada-1").await),
        Kind::WrongSignIn
    );

    // Kişi hesabına girer ve kimliğini ekler.
    // The person signs in to the account and adds the identity.
    let next = accounts
        .password("ada@service.example", RIGHT, in_north, &VISIT)
        .await;
    let Next::Open(own) = next.expect("girilir") else {
        panic!("oturum açılmalı");
    };
    let trip = accounts
        .depart_to_add(&own.session, all, BACK)
        .await
        .expect("gidilir");
    let done = arrive(&accounts, &fake, &trip, "ada-1").await;
    assert!(matches!(done, Ok(Arrived::Added)));
    assert_eq!(accounts.identities(ada).await.expect("okunur").len(), 1);
    accounts.leave(&admin(), ada, south).await.expect("ayrılır");
    a_broken_identity_is_refused(&accounts, &fake, all).await;
    accounts.join(&admin(), ada, south).await.expect("katılır");

    // Davetle gelen yeni kişi; aynı kimlik ikinci hesaba eklenemez.
    // A new person who comes with an invitation; the same identity cannot be added to a second account.
    let invite = async |email: &str| {
        let done = accounts.invite(&admin(), email, "en", Some(south)).await;
        done.expect("gider");
        keys.lock().expect("kilit").clone()
    };
    let key = invite("ada@service.example").await;
    let mine = accounts.depart_to_accept(all, &key, BACK, &VISIT).await;
    assert_eq!(kind(mine), Kind::AlreadyExists);
    let key = invite("can@service.example").await;
    let trip = accounts.depart_to_accept(all, &key, BACK, &VISIT).await;
    let trip = trip.expect("gidilir");
    assert_eq!(
        kind(arrive(&accounts, &fake, &trip, "ada-1").await),
        Kind::AlreadyExists
    );
    let trip = accounts.depart_to_accept(all, &key, BACK, &VISIT).await;
    let can = opened(arrive(&accounts, &fake, &trip.expect("gidilir"), "can-1").await);
    assert_eq!(can.session.tenant, Some(south));
    let account = accounts.account(can.session.account).await.expect("okunur");
    assert_eq!(
        (account.name.as_str(), account.language.as_str()),
        ("Ada Yıldız", "en")
    );

    a_service_of_a_tenant_stays_in_it(&accounts, &fake, new(), &own, [north, south]).await;

    // Sistemin hizmeti kapanınca oturumları da kapanır.
    // When the service of the system closes its sessions close too.
    accounts
        .set_service_open(&admin(), None, all, false)
        .await
        .expect("kapanır");
    let closed = accounts.session(can.access.reveal()).await;
    assert_eq!(kind(closed), Kind::SignInRequired);
    let gone = accounts.depart(all, Place::Any, BACK, &VISIT).await;
    assert_eq!(kind(gone), Kind::NotFound);
    accounts
        .remove_service(&admin(), None, all)
        .await
        .expect("silinir");
    assert!(
        accounts
            .identities(ada)
            .await
            .expect("okunur")
            .iter()
            .all(|one| one.service != all)
    );
}

/// Neden: kendi hizmetini yöneten kurum yöneticisi, üyesinin adına o hizmetten kimlik üretebilir; bununla
/// öteki kurumlara geçilememelidir. Nasıl: kurumun hizmetiyle girilir, başka kuruma gitme ve hesabı
/// değiştirme yolları denenir.\
/// Why: an administrator who runs the service of a tenant can make an identity there in the name of a member;
/// it must not lead into other tenants. How: the person signs in with the service of the tenant, and the ways
/// to another tenant and to change the account are tried.
async fn a_service_of_a_tenant_stays_in_it(
    accounts: &Accounts,
    fake: &Fake,
    new: NewService,
    own: &Opened,
    [north, south]: [Id; 2],
) {
    let service = accounts.add_service(&admin(), Some(north), new).await;
    let service = service.expect("eklenir");
    let there = accounts
        .depart(service, Place::Tenant(south), BACK, &VISIT)
        .await;
    assert_eq!(kind(there), Kind::NotFound);
    let removed = accounts
        .remove_service(&admin(), Some(south), service)
        .await;
    assert_eq!(kind(removed), Kind::NotFound);
    assert_eq!(
        accounts.services(Some(south)).await.expect("okunur").len(),
        1
    );
    assert_eq!(
        accounts.services(Some(north)).await.expect("okunur").len(),
        2
    );

    let next = accounts.password("ada@service.example", RIGHT, Place::Tenant(north), &VISIT);
    let Next::Open(mine) = next.await.expect("girilir") else {
        panic!("oturum açılmalı");
    };
    assert_eq!(mine.session.account, own.session.account);
    let trip = accounts.depart_to_add(&mine.session, service, BACK).await;
    let done = arrive(accounts, fake, &trip.expect("gidilir"), "ada-k").await;
    assert!(matches!(done, Ok(Arrived::Added)));
    let trip = accounts.depart(service, Place::Any, BACK, &VISIT).await;
    let open = opened(arrive(accounts, fake, &trip.expect("gidilir"), "ada-k").await);
    assert_eq!(open.session.tenant, Some(north));
    let session = accounts.session(open.access.reveal()).await.expect("açık");
    assert!(session.is_bound);
    let moved = accounts.switch(&session, south, &VISIT).await;
    assert_eq!(kind(moved), Kind::NotAllowed);
    let added = accounts.depart_to_add(&session, service, BACK).await;
    assert_eq!(kind(added), Kind::NotAllowed);
    accounts
        .switch(&mine.session, south, &VISIT)
        .await
        .expect("kendi oturumuyla geçilir");
}

fn empty() -> Schema {
    Schema::new("empty", &[])
}

#[tokio::test(flavor = "multi_thread")]
async fn sqlite() {
    suite(TestDatabase::memory(&empty()).await).await;
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "TUREVIA_TEST_POSTGRES ister"]
async fn postgres() {
    server("TUREVIA_TEST_POSTGRES").await;
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "TUREVIA_TEST_SQLSERVER ister"]
async fn sqlserver() {
    server("TUREVIA_TEST_SQLSERVER").await;
}

async fn server(name: &str) {
    let address = std::env::var(name).expect("sunucunun adresi verilmeli");
    suite(TestDatabase::server(&address, &empty()).await).await;
}
