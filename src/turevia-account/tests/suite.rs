//! Hesap, giriş ve oturum sınamaları; aynı takım üç veritabanında koşulur.\
//! Tests of accounts, signing in and sessions; the same tests run on three databases.

use std::error::Error as StdError;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use turevia_account::{
    About, Accounts, By, Limit, Message, Method, NewAccount, Next, Opened, Place, Rules, Times,
    Visit, Way,
};
use turevia_audit::{Entry, Trail, Who};
use turevia_config::Secret;
use turevia_db::{Clock, Db, Error, Id, Keyring, Result, Schema, Tenants};
use turevia_privacy::People;
use turevia_testing::{TestDatabase, clock};
use turevia_validation::{AuthenticatorKey, Kind};

const RIGHT: &str = "mavi kedi dokuz tepe";
const WRONG: &str = "yeşil kuş yedi dere";

fn minutes(count: u64) -> Duration {
    Duration::from_secs(count * 60)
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

fn opened(next: Next) -> Opened {
    match next {
        Next::Open(opened) => *opened,
        other => panic!("oturum açılmalı: {other:?}"),
    }
}

async fn sign_in(accounts: &Accounts, email: &str, place: Place) -> Opened {
    let next = accounts.password(email, RIGHT, place, &visit()).await;
    opened(next.expect("girilir"))
}

async fn person(accounts: &Accounts, email: &str) -> Id {
    let new = NewAccount::new(email, "Ada").password(RIGHT);
    accounts.add(&admin(), new).await.expect("eklenir")
}

/// Neden: yanıt hesabın var olduğunu, kapandığını veya başka kurumda durduğunu belli ederse saldırgan
/// adresleri tek tek dener. Nasıl: beş ayrı nedenle başarısız giriş yapılır, hatalar karşılaştırılır; izde
/// beşi de bulunur, adres bulunmaz.\
/// Why: if the answer tells that an account exists, was closed or is in another tenant, an attacker tries
/// the addresses one by one. How: sign-ins fail for five different reasons and the errors are compared; all
/// five are in the record of changes and no address is.
async fn every_refusal_looks_the_same(accounts: &Accounts, db: &Db, north: Id, south: Id) {
    let ada = person(accounts, "ada@same.example").await;
    accounts.join(&admin(), ada, north).await.expect("katılır");
    let closed = person(accounts, "kapali@same.example").await;
    accounts
        .join(&admin(), closed, north)
        .await
        .expect("katılır");
    accounts
        .set_open(&admin(), closed, false)
        .await
        .expect("kapanır");
    person(accounts, "uyesiz@same.example").await;
    let north = Place::Tenant(north);
    for (email, password, place) in [
        ("yok@same.example", RIGHT, north),
        ("bozuk adres", RIGHT, north),
        ("ada@same.example", WRONG, north),
        ("ada@same.example", RIGHT, Place::Tenant(south)),
        ("ada@same.example", RIGHT, Place::System),
        ("kapali@same.example", RIGHT, north),
        ("uyesiz@same.example", RIGHT, Place::Any),
    ] {
        let done = accounts.password(email, password, place, &visit()).await;
        assert_eq!(kind(done), Kind::WrongSignIn, "{email} {place:?}");
    }
    // Büyük harfle yazılan adres aynı hesaptır.
    // An address written in capitals is the same account.
    sign_in(accounts, " ADA@Same.Example ", north).await;
    let entries = db.read(&Trail::new().entries().first(8)).await;
    let entries: Vec<Entry> = entries.expect("okunur").iter().map(Entry::from).collect();
    assert_eq!(entries[0].action, "signed_in");
    assert!(
        entries[1..]
            .iter()
            .all(|one| one.action == "sign_in_failed")
    );
    assert!(!format!("{entries:?}").contains("same.example"));
    let again = NewAccount::new("Ada@same.example", "Başka");
    let again = accounts.add(&admin(), again).await;
    assert_eq!(kind(again), Kind::AlreadyExists);
    for (password, code) in [("kısa", "too_short"), ("Parola2027!!", "leaked_password")] {
        let weak = NewAccount::new("zayif@same.example", "Ada").password(password);
        let error = accounts.add(&admin(), weak).await.expect_err("zayıf");
        assert_eq!(
            turevia_validation::Fault::from(&error).fields[0]
                .1
                .code
                .id(),
            code
        );
    }
}

/// Neden: sınır yalnız arka arkaya gelen istekleri sayarsa aynı anda gönderilen yüzlerce parola denenmiş
/// olur. Nasıl: on iki yanlış deneme birlikte gönderilir, yalnız izinli sayıda olanı denenir; süre dolunca
/// yeniden denenir ve doğru parola sayıyı siler.\
/// Why: if the limit counts only requests that come one after another, hundreds of passwords sent at once are
/// tried. How: twelve wrong tries are sent together and only the allowed number is tried; they can be tried
/// again when the time is over and the right password deletes the count.
async fn tries_at_once_do_not_pass_the_limit(accounts: &Accounts, clock: &Clock) {
    let free = Limit {
        free: 3,
        first: minutes(1),
        longest: minutes(10),
        forget: minutes(60),
    };
    let address = Limit { free: 1000, ..free };
    let accounts = accounts.clone().limits(free, address);
    person(&accounts, "ada@limit.example").await;
    let attempt = |password: &'static str| {
        let accounts = accounts.clone();
        tokio::spawn(async move {
            let visit = visit();
            let done = accounts.password("ada@limit.example", password, Place::System, &visit);
            kind(done.await)
        })
    };
    let all: Vec<_> = (0..12).map(|_| attempt(WRONG)).collect();
    let mut tried = 0;
    for one in all {
        match one.await.expect("biter") {
            Kind::WrongSignIn => tried += 1,
            other => assert_eq!(other, Kind::TooManyRequests),
        }
    }
    assert_eq!(tried, 3);
    let wait = accounts
        .password("ada@limit.example", WRONG, Place::System, &visit())
        .await;
    let fault = turevia_validation::Fault::from(&wait.expect_err("beklemeli"));
    assert!(
        fault.wait.is_some_and(|wait| wait <= minutes(2)),
        "{fault:?}"
    );
    clock.advance(fault.wait.expect("süre"));
    assert_eq!(attempt(WRONG).await.expect("biter"), Kind::WrongSignIn);
    assert_eq!(attempt(WRONG).await.expect("biter"), Kind::TooManyRequests);
}

/// Neden: çalınan yenileme anahtarı fark edilmezse hırsız oturumu süresiz kullanır. Nasıl: anahtar yenilenir,
/// eskisi bir kez daha gönderilir; oturumun bütün anahtarları geçersiz olmalıdır. Yinelemeye izin verilince
/// yalnız kullanılmamış anahtarın yerine yenisi verilir.\
/// Why: if a stolen renewal key is not noticed the thief uses the session without end. How: the key is renewed
/// and the old one is sent once more; all keys of the session must become invalid. When repeating is allowed a
/// new key is given only in place of an unused one.
async fn a_key_used_twice_closes_the_session(accounts: &Accounts, clock: &Clock, tenant: Id) {
    let ada = person(accounts, "ada@renew.example").await;
    accounts.join(&admin(), ada, tenant).await.expect("katılır");
    let visit = visit();
    let first = sign_in(accounts, "ada@renew.example", Place::Any).await;
    let open = async |key: &Opened| accounts.session(key.access.reveal()).await;
    assert_eq!(open(&first).await.expect("açık").tenant, Some(tenant));
    clock.advance(minutes(16));
    assert_eq!(kind(open(&first).await), Kind::SignInRequired);
    let renew = async |accounts: &Accounts, key: &Opened| {
        accounts.renew(key.renewal.reveal(), &visit).await
    };
    let second = renew(accounts, &first).await.expect("yenilenir");
    assert_eq!(second.session.id, first.session.id);
    open(&second).await.expect("açık");
    assert_eq!(kind(renew(accounts, &first).await), Kind::SignInRequired);
    assert_eq!(kind(open(&second).await), Kind::SignInRequired);
    assert_eq!(kind(renew(accounts, &second).await), Kind::SignInRequired);

    let mut times = Times::default();
    times.repeat = Duration::from_secs(10);
    let patient = accounts.clone().times(times);
    let first = sign_in(&patient, "ada@renew.example", Place::Any).await;
    let lost = renew(&patient, &first).await.expect("yenilenir");
    let again = renew(&patient, &first)
        .await
        .expect("yanıtı kaybolmuş olabilir");
    assert_eq!(kind(open(&lost).await), Kind::SignInRequired);
    open(&again).await.expect("açık");
    assert_eq!(kind(renew(&patient, &lost).await), Kind::SignInRequired);
    assert_eq!(kind(open(&again).await), Kind::SignInRequired);

    // Kullanılmayan oturum süresi dolunca kapanır, açık kalması istenen sürer.
    // An unused session closes when its time is over; one that was asked to stay goes on.
    let short = sign_in(accounts, "ada@renew.example", Place::Any).await;
    let stay = visit.clone().stay(true);
    let long = accounts
        .password("ada@renew.example", RIGHT, Place::Any, &stay)
        .await;
    let long = opened(long.expect("girilir"));
    clock.advance(minutes(13 * 60));
    assert_eq!(accounts.sessions(ada).await.expect("okunur").len(), 1);
    assert_eq!(kind(renew(accounts, &short).await), Kind::SignInRequired);
    renew(accounts, &long).await.expect("sürer");
}

/// Neden: üyeliği biten, hesabı kapanan veya parolası değişen kişinin eski oturumu sürerse işlem etkisiz
/// kalır. Nasıl: iki kuruma üye kişi kurum seçerek girer; üyelik biter, parola değişir, hesap kapanır ve her
/// adımda hangi oturumların kaldığına bakılır.\
/// Why: if an old session goes on after the membership ended, the account was closed or the password changed,
/// the action has no effect. How: a member of two tenants signs in by choosing one; the membership ends, the
/// password changes, the account closes and in every step the sessions that are left are looked at.
async fn sessions_end_with_their_reason(accounts: &Accounts, north: Id, south: Id) {
    let ada = person(accounts, "ada@end.example").await;
    for tenant in [north, south] {
        accounts.join(&admin(), ada, tenant).await.expect("katılır");
        accounts
            .join(&admin(), ada, tenant)
            .await
            .expect("ikinci kez de olur");
    }
    assert_eq!(accounts.members(south).await.expect("okunur").len(), 1);
    let next = accounts
        .password("ada@end.example", RIGHT, Place::Any, &visit())
        .await;
    let Next::Choose { key, tenants } = next.expect("girilir") else {
        panic!("kurum sorulmalı");
    };
    assert_eq!(tenants.len(), 2);
    let choose = async |tenant| accounts.choose(key.reveal(), tenant, &visit()).await;
    assert_eq!(kind(choose(Id::new()).await), Kind::NotFound);
    let chosen = opened(choose(south).await.expect("seçilir"));
    assert_eq!(chosen.session.tenant, Some(south));
    assert_eq!(kind(choose(north).await), Kind::SignInRequired);

    let other = sign_in(accounts, "ada@end.example", Place::Tenant(north)).await;
    accounts.leave(&admin(), ada, south).await.expect("ayrılır");
    let open = async |key: &Opened| accounts.session(key.access.reveal()).await;
    assert_eq!(kind(open(&chosen).await), Kind::SignInRequired);
    let session = open(&other).await.expect("öteki kurumda açık");

    let third = sign_in(accounts, "ada@end.example", Place::Any).await;
    let change = async |old, new| accounts.change_password(&session, old, new).await;
    assert_eq!(kind(change(WRONG, WRONG).await), Kind::InvalidInput);
    change(RIGHT, WRONG).await.expect("değişir");
    assert_eq!(kind(open(&third).await), Kind::SignInRequired);
    open(&other).await.expect("değiştiren oturum açık kalır");
    let old = accounts
        .password("ada@end.example", RIGHT, Place::Any, &visit())
        .await;
    assert_eq!(kind(old), Kind::WrongSignIn);

    accounts
        .set_open(&admin(), ada, false)
        .await
        .expect("kapanır");
    assert_eq!(kind(open(&other).await), Kind::SignInRequired);
    assert!(accounts.sessions(ada).await.expect("okunur").is_empty());
}

/// Gönderilen iletiler; sınama kodları ve anahtarları buradan okur.\
/// The messages that were sent; the tests read the codes and the keys here.
#[derive(Clone, Default)]
struct Sent(Arc<Mutex<Vec<Message>>>);

impl Sent {
    async fn send(self, message: Message) -> Result<(), Box<dyn StdError + Send + Sync>> {
        self.0.lock().expect("kilit").push(message);
        Ok(())
    }

    /// Son iletiyi alır. Parola yenileme iletisi arkada gönderildiği için kısa süre beklenir.
    /// Takes the last message. It waits for a short time, since the message for renewing the password is sent
    /// behind.
    async fn last(&self) -> (By, String) {
        for _ in 0..500 {
            if let Some(message) = self.0.lock().expect("kilit").pop() {
                let text = match message.about {
                    About::Code(key) | About::Reset(key) | About::Invite { key, .. } => key,
                    _ => turevia_config::Secret::new(""),
                };
                return (message.by, text.reveal().to_owned());
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("ileti gelmedi");
    }
}

fn second(next: Result<Next>) -> (Secret, Vec<Way>) {
    match next.expect("girilir") {
        Next::Second { key, ways } => (key, ways),
        other => panic!("ikinci adım sorulmalı: {other:?}"),
    }
}

/// Yanlış ama biçimi doğru bir kod.
/// A code that is wrong but has the right form.
fn other_code(code: &str) -> String {
    let first = if code.starts_with('1') { '2' } else { '1' };
    format!("{first}{}", &code[1..])
}

/// Neden: iki adım zorunluyken parolayı bilen saldırgan ikinci adımı atlayabilir, kendi telefonunu
/// ekleyebilir veya aynı kodu bir daha kullanabilirse kural işe yaramaz. Nasıl: kurum kuralı sıkılaştırır;
/// e-posta kodu, doğrulama uygulaması ve telefon sırayla denenir, atlatma yolları reddedilir.\
/// Why: if two steps are required and an attacker who knows the password can skip the second one, add their own
/// phone or use the same code again, the rule is of no use. How: the tenant makes its rule tighter; the e-mail
/// code, the authenticator app and the phone are tried in turn and the ways around them are refused.
async fn the_second_step_cannot_be_skipped(
    accounts: &Accounts,
    clock: &Clock,
    out: &Sent,
    tenant: Id,
) {
    let email = "ada@second.example";
    let ada = person(accounts, email).await;
    accounts.join(&admin(), ada, tenant).await.expect("katılır");
    let place = Place::Tenant(tenant);
    let visit = visit();
    let enter = async || accounts.password(email, RIGHT, place, &visit).await;
    let answer = async |key: &Secret, way, code: &str| {
        accounts.second(key.reveal(), way, code, &visit).await
    };
    let before = opened(enter().await.expect("tek adım yeter"));
    let set = async |rules: Rules| accounts.set_tenant_rules(&admin(), tenant, &rules).await;
    set(Rules::new().two_steps()).await.expect("yazılır");
    let closed = accounts.session(before.access.reveal()).await;
    assert_eq!(kind(closed), Kind::SignInRequired);

    // E-postaya gelen kod; başkası kendi yolunu ekleyemez.
    // The code that comes by e-mail; someone else cannot add their own way.
    let (key, ways) = second(enter().await);
    assert_eq!(ways, [Way::Email]);
    assert_eq!(
        kind(accounts.setting_up(key.reveal()).await),
        Kind::NotAllowed
    );
    assert_eq!(
        kind(accounts.send_code(key.reveal(), Way::Sms).await),
        Kind::NotAllowed
    );
    accounts
        .send_code(key.reveal(), Way::Email)
        .await
        .expect("gider");
    let (by, code) = out.last().await;
    assert_eq!(by, By::Email(email.to_owned()));
    assert_eq!(
        kind(answer(&key, Way::Email, &other_code(&code)).await),
        Kind::InvalidInput
    );
    assert_eq!(
        kind(answer(&key, Way::Sms, &code).await),
        Kind::InvalidInput
    );
    let spaced = format!("{} {}", &code[..3], &code[3..]);
    let done = opened(answer(&key, Way::Email, &spaced).await.expect("girilir"));
    assert_eq!(done.session.steps, 2);
    assert_eq!(
        kind(answer(&key, Way::Email, &code).await),
        Kind::SignInRequired
    );

    // Kodun süresi dolar.
    // The time of a code is over.
    let (key, _) = second(enter().await);
    accounts
        .send_code(key.reveal(), Way::Email)
        .await
        .expect("gider");
    let (_, code) = out.last().await;
    clock.advance(minutes(6));
    assert_eq!(
        kind(answer(&key, Way::Email, &code).await),
        Kind::InvalidInput
    );

    // E-posta sayılmazsa kişi doğrulama uygulamasını kurar.
    // If e-mail does not count the person sets up an authenticator app.
    set(Rules::new().two_steps().without_email_code())
        .await
        .expect("yazılır");
    let Next::SetUp { key } = enter().await.expect("girilir") else {
        panic!("kurulum istenmeli");
    };
    let id = accounts.setting_up(key.reveal()).await.expect("hesap");
    let app = accounts
        .add_authenticator(id, "Örnek")
        .await
        .expect("eklenir");
    let app = AuthenticatorKey::parse(app.text.reveal()).expect("anahtar");
    let code = || app.code_at(u64::try_from(clock.now().0 / 1000).expect("saat"));
    let first = code();
    opened(
        answer(&key, Way::Authenticator, &first)
            .await
            .expect("girilir"),
    );
    let (key, ways) = second(enter().await);
    assert_eq!(ways, [Way::Authenticator]);
    assert_eq!(
        kind(accounts.setting_up(key.reveal()).await),
        Kind::NotAllowed
    );
    assert_eq!(
        kind(answer(&key, Way::Authenticator, &first).await),
        Kind::InvalidInput
    );
    clock.advance(Duration::from_secs(60));
    let next = code();
    let both = tokio::join!(
        answer(&key, Way::Authenticator, &next),
        answer(&key, Way::Authenticator, &next)
    );
    assert_ne!(
        both.0.is_ok(),
        both.1.is_ok(),
        "aynı kod yalnız bir kez geçer"
    );

    // Telefon.
    // The phone.
    let who = Who::user(ada.to_string());
    accounts
        .add_phone(ada, "+905550000000")
        .await
        .expect("gider");
    let (by, code) = out.last().await;
    assert_eq!(by, By::Sms("+905550000000".to_owned()));
    let wrong = accounts.confirm_phone(&who, ada, &other_code(&code)).await;
    assert_eq!(kind(wrong), Kind::InvalidInput);
    accounts
        .confirm_phone(&who, ada, &code)
        .await
        .expect("eklenir");
    let steps = accounts.second_steps(ada).await.expect("okunur");
    assert_eq!(steps, [Way::Authenticator, Way::Sms]);
    accounts
        .remove_second_step(&who, ada, Way::Authenticator)
        .await
        .expect("kalkar");
    let (key, ways) = second(enter().await);
    assert_eq!(ways, [Way::Sms]);
    clock.advance(minutes(2));
    accounts
        .send_code(key.reveal(), Way::Sms)
        .await
        .expect("gider");
    let (_, code) = out.last().await;
    opened(answer(&key, Way::Sms, &code).await.expect("girilir"));
    // Art arda gönderilen kodlar sınırlıdır; SMS parayla gider.
    // Codes sent one after another are limited; an SMS costs money.
    let (key, _) = second(enter().await);
    let mut last = Ok(());
    for _ in 0..8 {
        last = accounts.send_code(key.reveal(), Way::Sms).await;
    }
    assert_eq!(kind(last), Kind::TooManyRequests);
    out.0.lock().expect("kilit").clear();
}

/// Neden: kurum sistemin kapattığı yöntemi açabilirse sistemin kuralı boşa çıkar. Nasıl: sistem yalnız iki
/// yönteme izin verir; kurum üçüncüyü açamaz, parolayı kapatınca parolayla açılan oturumlar kapanır ve
/// uygulamanın kendi yöntemiyle girilir.\
/// Why: if a tenant can open a method the system closed, the rule of the system is of no use. How: the system
/// allows only two methods; the tenant cannot open a third, closing the password closes the sessions opened
/// with it and the person signs in with the app's own method.
async fn a_tenant_only_tightens_the_rules(accounts: &Accounts, tenant: Id) {
    let email = "ada@rules.example";
    let ada = person(accounts, email).await;
    accounts.join(&admin(), ada, tenant).await.expect("katılır");
    let place = Place::Tenant(tenant);
    let both = Rules::new().only(["password", "directory"]);
    accounts
        .set_system_rules(&admin(), &both)
        .await
        .expect("yazılır");
    let set = async |rules: Rules| accounts.set_tenant_rules(&admin(), tenant, &rules).await;
    assert_eq!(
        kind(set(Rules::new().only(["external"])).await),
        Kind::InvalidInput
    );
    assert_eq!(
        kind(set(Rules::new().only([""; 0])).await),
        Kind::InvalidInput
    );
    let old = sign_in(accounts, email, place).await;
    set(Rules::new().only(["directory"]))
        .await
        .expect("yazılır");
    let closed = accounts.session(old.access.reveal()).await;
    assert_eq!(kind(closed), Kind::SignInRequired);
    let done = accounts.password(email, RIGHT, place, &visit()).await;
    assert_eq!(kind(done), Kind::NotAllowed);
    // Kurum sorulmadan girilince de kuralı uygulanır.
    // Its rule holds too if the person signs in without naming the tenant.
    let done = accounts.password(email, RIGHT, Place::Any, &visit()).await;
    assert_eq!(kind(done), Kind::NotAllowed);
    let own = Method::new("directory");
    let visit = visit();
    let known = accounts.enter(own, "ada", place, &visit, async { Ok(Some(ada)) });
    let done = opened(known.await.expect("girilir"));
    assert_eq!(done.session.method, "directory");
    let unknown = accounts.enter(own, "ada", place, &visit, async { Ok(None) });
    assert_eq!(kind(unknown.await), Kind::WrongSignIn);
    accounts
        .set_system_rules(&admin(), &Rules::new())
        .await
        .expect("yazılır");
}

/// Neden: kullanılmış davet veya yenileme bağlantısı bir daha geçerse e-postayı sonradan okuyan kişi hesaba
/// girer. Nasıl: davetle hesap açılır, ikinci kuruma davet kabul edilir, geri alınan davet denenir; parola
/// yenilenir ve eski anahtarların geçmediğine bakılır.\
/// Why: if a used invitation or renewal link works again, someone who reads the e-mail later gets into the
/// account. How: an account is made with an invitation, an invitation to a second tenant is accepted and one
/// that was taken back is tried; the password is renewed and the old keys are seen not to work.
async fn links_work_only_once(
    accounts: &Accounts,
    clock: &Clock,
    out: &Sent,
    north: Id,
    south: Id,
) {
    let email = "yeni@link.example";
    let invite = async |tenant| {
        let sent = accounts.invite(&admin(), email, "en", Some(tenant)).await;
        sent.expect("gider");
        out.last().await.1
    };
    let lost = invite(north).await;
    let key = invite(north).await;
    assert_eq!(kind(accounts.invited(&lost).await), Kind::SignInRequired);
    let page = accounts.invited(&key).await.expect("okunur");
    assert!(!page.has_account);
    assert_eq!(page.tenant.expect("kurum").id(), north);
    let accept = async |key, password| {
        accounts
            .accept_with_password(key, "Yeni", "en", password)
            .await
    };
    assert_eq!(kind(accept(&key, "kısa").await), Kind::InvalidInput);
    let id = accept(&key, RIGHT).await.expect("açılır");
    assert_eq!(kind(accept(&key, RIGHT).await), Kind::SignInRequired);
    let key = invite(south).await;
    assert_eq!(accept(&key, WRONG).await.expect("katılır"), id);
    assert_eq!(accounts.tenants_of(id).await.expect("okunur").len(), 2);
    let key = invite(south).await;
    let waiting = accounts.invites(Some(south)).await.expect("okunur");
    accounts
        .withdraw(&admin(), Some(north), waiting[0].id)
        .await
        .expect("onun değil");
    accounts.invited(&key).await.expect("durur");
    accounts
        .withdraw(&admin(), Some(south), waiting[0].id)
        .await
        .expect("geri alınır");
    assert_eq!(
        kind(accounts.accept(&key, "", "en").await),
        Kind::SignInRequired
    );

    // Davetteki parola var olan parolayı değiştirmedi.
    // The password of the invitation did not change the one there was.
    let open = sign_in(accounts, email, Place::Tenant(north)).await;
    accounts
        .forgot("yok@link.example", &visit())
        .await
        .expect("yanıt aynıdır");
    accounts.forgot(email, &visit()).await.expect("gider");
    let (by, key) = out.last().await;
    assert_eq!(by, By::Email(email.to_owned()));
    assert_eq!(kind(accounts.reset(&key, "kısa").await), Kind::InvalidInput);
    accounts.reset(&key, WRONG).await.expect("yenilenir");
    out.last().await;
    assert_eq!(
        kind(accounts.reset(&key, RIGHT).await),
        Kind::SignInRequired
    );
    assert_eq!(
        kind(accounts.session(open.access.reveal()).await),
        Kind::SignInRequired
    );
    let next = accounts
        .password(email, WRONG, Place::Tenant(south), &visit())
        .await;
    let here = opened(next.expect("yeni parolayla girilir"));
    let there = accounts
        .switch(&here.session, north, &visit())
        .await
        .expect("geçilir");
    assert_eq!(there.session.tenant, Some(north));
    assert_eq!(
        kind(accounts.switch(&here.session, Id::new(), &visit()).await),
        Kind::NotFound
    );
    accounts.forgot(email, &visit()).await.expect("gider");
    let (_, key) = out.last().await;
    clock.advance(minutes(31));
    assert_eq!(
        kind(accounts.reset(&key, RIGHT).await),
        Kind::SignInRequired
    );
}

/// Neden: silinen kişinin adresi bir oturumda veya izde kalırsa silme yapılmamış olur. Nasıl: hesap bitirilir
/// ve kişisel veri silinir; kişinin dışa verilen verisi ve izi boş kalmalı, adres yeniden kullanılabilmelidir.\
/// Why: if the address of an erased person stays in a session or in the record of changes, it was not erased.
/// How: the account is ended and the personal data erased; the exported data of the person and the record must
/// be empty of it and the address can be used again.
async fn an_erased_person_leaves_no_address(accounts: &Accounts, db: &Db, tenant: Id) {
    let email = "sil@erase.example";
    let ada = person(accounts, email).await;
    accounts.join(&admin(), ada, tenant).await.expect("katılır");
    let open = sign_in(accounts, email, Place::Tenant(tenant)).await;
    accounts.end(&admin(), ada).await.expect("biter");
    let closed = accounts.session(open.access.reveal()).await;
    assert_eq!(kind(closed), Kind::SignInRequired);
    let people = People::of(&turevia_account::schema());
    let erased = people.erase(db, &Trail::new(), &admin(), ada).await;
    assert!(erased.expect("silinir").entries > 0);
    let left = people.export(db, ada).await.expect("okunur").json();
    let record = db.read(&Trail::new().entries().first(60)).await;
    let record = record.expect("okunur");
    let record = record.iter().map(|row| format!("{:?}", Entry::from(row)));
    // Başka kişilerin satırlarında aynı cihaz bulunur.
    // The entries of other people hold the same device.
    let own = [ada.to_string(), open.session.id.to_string()];
    let record = record.filter(|entry| own.iter().any(|id| entry.contains(id)));
    let left: String = record.chain([left]).collect();
    for gone in ["erase.example", "203.0.113.7", "Firefox"] {
        assert!(!left.contains(gone), "{gone}: {left}");
    }
    person(accounts, email).await;
}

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
    let accounts = Accounts::new(&db)
        .tenants(&tenants)
        .with_clock(clock.clone());
    every_refusal_looks_the_same(&accounts, &db, north, south).await;
    sessions_end_with_their_reason(&accounts, north, south).await;
    tries_at_once_do_not_pass_the_limit(&accounts, &clock).await;
    a_key_used_twice_closes_the_session(&accounts, &clock, north).await;
    a_tenant_only_tightens_the_rules(&accounts, north).await;
    accounts
        .set_tenant_rules(&admin(), north, &Rules::new())
        .await
        .expect("yazılır");
    let out = Sent::default();
    let sender = out.clone();
    let accounts = accounts.sends(move |message| sender.clone().send(message));
    an_erased_person_leaves_no_address(&accounts, &db, north).await;
    links_work_only_once(&accounts, &clock, &out, north, south).await;
    the_second_step_cannot_be_skipped(&accounts, &clock, &out, south).await;
    // Süresi dolan bütün kayıtlar temizlenir; hesaplar durur.
    // All records whose time is over are cleaned; the accounts stay.
    clock.advance(minutes(100 * 24 * 60));
    assert!(accounts.clean().await.expect("temizlenir") > 0);
    assert_eq!(accounts.clean().await.expect("temizlenir"), 0);
    assert!(
        accounts
            .find("ada@end.example")
            .await
            .expect("okunur")
            .is_some()
    );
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

/// Web sunucusu işleri iş parçacıkları arasında taşır; bu derlenmezse orada kullanılamaz.\
/// A web server moves its work between threads; if this does not compile it cannot be used there.
#[allow(dead_code, clippy::manual_async_fn)]
fn is_send(accounts: Accounts) -> impl Future<Output = Result<(), Error>> + Send {
    async move {
        let opened = accounts.renew("", &visit()).await?;
        accounts.sign_out(&opened.session).await?;
        accounts
            .password("", "", Place::Any, &visit())
            .await
            .map(|_| ())
    }
}
