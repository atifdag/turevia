# Hesap ve giriş

Kişi uygulamaya e-posta ve parolayla veya Google gibi bir hizmetle girer. İsterse girişe ikinci bir adım ekler, açık oturumlarını görür ve kapatır. Bu sayfa sunucudaki hesapları, hazır giriş yollarını, kuralları ve dört ortamdaki giriş ekranlarını anlatır.

**Bu paket henüz bağımsız gözden geçirilmedi.** Parolayı özetleyen ve değerleri şifreleyen kod bilinen kütüphanelerindir; ama bu kütüphaneleri birleştiren kodu dışarıdan bir uzman daha incelemedi. Kararınızı bunu bilerek verin.

```toml
[dependencies]
axum = "0.8"
tokio = { version = "1", features = ["macros", "net", "rt-multi-thread"] }
turevia-account = { git = "https://github.com/atifdag/turevia", features = ["password", "authenticator", "codes"] }
turevia-audit = { git = "https://github.com/atifdag/turevia", features = ["database"] }
turevia-axum = { git = "https://github.com/atifdag/turevia", features = ["password", "authenticator", "codes"] }
turevia-db = { git = "https://github.com/atifdag/turevia" }
turevia-sqlite = { git = "https://github.com/atifdag/turevia" }
```

Her giriş yöntemi ayrı bir özelliktir: `password` parola, `authenticator` telefondaki doğrulama uygulaması, `codes` SMS ve e-posta kodu, `external` dış giriş hizmetleri. Kullanmadığınızı açmayın.

## Girişli bir sunucu

```rust,no_run
use std::error::Error;
use std::net::SocketAddr;

use axum::extract::{FromRef, State};
use axum::{Router, routing::get};
use turevia_account::{About, Accounts, By, Message, NewAccount};
use turevia_audit::Who;
use turevia_axum::{Fail, Gate, Signed};
use turevia_db::{Keyring, Options};

#[derive(Clone)]
struct App {
    gate: Gate,
}

// Hazır yollar kapıyı uygulamanın ortak bilgisinden alır.
impl FromRef<App> for Gate {
    fn from_ref(app: &App) -> Self {
        app.gate.clone()
    }
}

// `Signed` yazan işleve oturumu olmayan istek hiç girmez; yanıtı “giriş gerekli” hatasıdır.
async fn hello(State(app): State<App>, Signed(session): Signed) -> Result<String, Fail> {
    let account = app.gate.accounts().account(session.account).await?;
    Ok(account.name)
}

// Paket ileti göndermez; kime ne gönderileceğini bu işleve söyler. Yazıyı `message.language` dilinde kurun.
async fn send(message: Message) -> Result<(), Box<dyn Error + Send + Sync>> {
    let text = match &message.about {
        About::Code(code) => code.reveal().to_owned(),
        About::Reset(key) => format!("https://example.com/#reset={}", key.reveal()),
        About::Invite { key, .. } => format!("https://example.com/#invite={}", key.reveal()),
        About::PasswordChanged => "…".to_owned(),
        _ => return Ok(()),
    };
    match &message.by {
        // Burada e-posta ve SMS hizmetiniz çağrılır.
        By::Email(address) => drop((address, text)),
        By::Sms(phone) => drop((phone, text)),
        _ => {}
    }
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // Doğrulama uygulamasının anahtarı şifreli durur; bu dosyayı veritabanından ayrı yedekleyin.
    let keys = Keyring::file_or_new("shop.db.key")?;
    let db = turevia_sqlite::open("shop.db", Options::default()).with_keys(keys);
    turevia_audit::schema().upgrade(&db).await?;
    turevia_account::schema().upgrade(&db).await?;

    let accounts = Accounts::new(&db).sends(send);
    // İlk kişi kurulumda eklenir, ötekiler davet edilir.
    if accounts.find("ada@example.com").await?.is_none() {
        let password = std::env::var("SHOP_FIRST_PASSWORD")?;
        let ada = NewAccount::new("ada@example.com", "Ada Brook").password(password);
        accounts.add(&Who::job("setup"), ada).await?;
    }

    let gate = Gate::new(accounts).product("Shop");
    let app = Router::new()
        .route("/hello", get(hello))
        // Giriş, çıkış, yenileme, davet ve öteki hazır yollar.
        .merge(gate.routes())
        .with_state(App { gate })
        // Deneme sınırı, isteğin geldiği adresi bilmek ister.
        .into_make_service_with_connect_info::<SocketAddr>();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080").await?;
    axum::serve(listener, app).await?;
    Ok(())
}
```

- Parola en az 12 karakterdir ve çok kullanılan parolalar kabul edilmez. Veritabanında parolanın kendisi değil, geri çevrilemeyen özeti durur.
- Yanlış e-posta ile yanlış parola aynı yanıtı alır; kimin hesabı olduğu anlaşılmaz. Hesap ve adres başına deneme sınırı vardır.
- Uygulamanızın önünde bir ara sunucu varsa gerçek adresi `Gate::address` ile onun yazdığı başlıktan okuyun. Başlığa yalnız ara sunucu yazabilmelidir.
- Kendi bilgisayarınızda geliştirirken `Gate::plain` yazın; yoksa tarayıcı çerezleri şifresiz bağlantıda göndermez. Yayında kullanmayın.
- Giriş, çıkış ve parola değişikliği [değişiklik izine](audit.md) yazılır. Kişinin verisini silmeyi [kişisel veri](privacy.md) sayfası anlatır.

## Hazır yollar

Hepsi `/account` altındadır; başka yer için `Gate::at` yazın. İstek ve yanıt, adları olan yazılardır; Rust'ta `turevia-api` paketinin `Fields` türüyle, telefonlarda `write_fields` ve `read_fields` ile yazılıp okunur.

| Yol | Gönderilen | Ne yapar |
| --- | --- | --- |
| `POST /sign-in` | `email`, `password`, `stay` | Girişi başlatır, sıradaki adımı verir |
| `POST /choose` | `key`, `tenant` | Birden çok kurumu olan kişinin seçimi |
| `POST /second/send` | `key`, `way` | Kodu SMS veya e-postayla gönderir |
| `POST /second` | `key`, `way`, `code` | Kodu denetler, sıradaki adımı verir |
| `POST /second/set-up` | `key`, `way`, `phone` | Kural istiyorsa ikinci adımı girişin ortasında kurar |
| `POST /renew` | `renewal` | Oturumu yeniler; tarayıcı bir şey göndermez |
| `POST /sign-out` | | Oturumu kapatır |
| `GET /me` | | Kişinin adı, e-postası, dili ve kurumu |
| `GET /tenants`, `POST /switch` | `tenant` | Kişinin kurumları ve kurum değiştirme |
| `GET /sessions` | | Açık oturumlar |
| `POST /sessions/close`, `/sessions/close-others` | `id` | Bir oturumu veya ötekilerin hepsini kapatır |
| `GET /steps` | | Kurulu ikinci adımlar |
| `POST /steps/add`, `/steps/confirm`, `/steps/remove` | `way`, `code`, `phone`, `old_password` | İkinci adımı kurar, doğrular, kaldırır |
| `POST /password` | `old_password`, `password` | Parolayı değiştirir |
| `POST /forgot`, `/reset` | `email`; `key`, `password` | Yenileme bağlantısı ister, yeni parolayı yazar |
| `POST /invitation`, `/accept` | `key`; `key`, `name`, `language`, `password` | Daveti gösterir, kabul eder |

Girişi süren üç yol (`sign-in`, `choose`, `second`) aynı yanıtı verir: oturum açıldı, kurum seçilecek, kod yazılacak veya ikinci adım kurulacak. Ekran bu yanıta göre sıradaki kartı açar. Bunu Rust'ta `read_step`, telefonlarda `read_sign_in` okur.

`way`, kodun geldiği yoldur: `authenticator`, `sms` veya `email`. Parola ve ikinci adım değiştirilirken kişi son on dakikada girmediyse `old_password` da istenir.

## Anahtarlar nerede durur?

Oturum iki anahtarla sürer. Giriş anahtarı her istekte gider ve 15 dakikada biter. Yenileme anahtarı yenisini alır ve bir kez geçer. Aynı yenileme anahtarı ikinci kez gelirse çalınmış sayılır ve oturum kapanır.

- **Web:** anahtarlar, sayfadaki kodun okuyamadığı çerezlerde durur. Başka sitenin yaptırdığı istek geri çevrilir. Sayfanın anahtarla bir işi yoktur.
- **Masaüstü ve telefon:** isteğe `x-turevia-keys: 1` başlığını koyun; anahtarlar yanıtın içinde gelir. Sonraki isteklere `Authorization: Bearer …` başlığını ekleyin. Yenileme anahtarını işletim sisteminin şifreli kasasında tutun, [tercihlerin](store.md) yanına yazmayın.

## Giriş ekranları

| Kart | Web ve masaüstü | Android ve iPhone |
| --- | --- | --- |
| E-posta ve parola | `SignInForm` | `TureviaSignIn` |
| Doğrulama kodu | `CodeForm` | `TureviaCodeCard` |
| Kurum seçme | `TenantChoice` | `TureviaTenantChoice` |
| Karekodla uygulama kurma | `AuthenticatorSetup` | `TureviaAuthenticatorSetup` |
| Bağlantı isteme | `ResetForm` | `TureviaResetCard` |
| Yeni parola | `NewPasswordForm` | `TureviaNewPasswordCard` |
| Davet | `InvitationForm` | `TureviaInvitationCard` |
| Açık oturumlar | `DeviceList` | `TureviaDevices` |

Kartlar sunucuya kendileri gitmez; yazılanı size verir, sonucu siz söylersiniz. Hepsi örnek uygulamada “Veri” sayfasının “Giriş adımları” sekmesindedir. Web'deki bütün akış `src/examples/records/web` örneğinin `account.rs` dosyasındadır.

Telefon numarasıyla ikinci adım kuran ayrı bir kart yoktur. Numarayı `Field::phone` alanı olan olağan bir [formla](form.md) sorun, ardından doğrulama kodu kartını açın.

### Web'de oturum

```rust
use leptos::prelude::*;
use turevia::validation::Fault;
use turevia::web::use_renewal;

async fn renew() -> Result<u64, Fault> {
    // `/account/renew` istenir ve `read_step` ile okunan süre (`left`) verilir.
    Ok(900)
}

#[component]
fn Session() -> impl IntoView {
    let signed_in = RwSignal::new(None::<bool>);
    // Oturum kapandıysa ikinci işlev çalışır ve giriş ekranı açılır.
    let renewal = use_renewal(
        move || async move {
            let left = renew().await;
            if left.is_ok() {
                signed_in.set(Some(true));
            }
            left
        },
        move |_| signed_in.set(Some(false)),
    );
    // Sayfa açılınca oturumun sürüp sürmediği böyle öğrenilir.
    renewal.now();
    view! { <p>{move || format!("{:?}", signed_in.get())}</p> }
}
```

Açık sekmeler sırayla yeniler. Girişten sonra `renewal.start(left)`, çıkıştan sonra `renewal.stop()` çağırın.

### Masaüstünde oturum

`Vault` için `turevia` paketinin `vault` özelliğini açın. Kasa Windows'ta Kimlik Bilgileri Yöneticisi, macOS'ta Anahtar Zinciri, Linux'ta masaüstünün gizli bilgi hizmetidir.

```rust
use std::time::{Duration, SystemTime};

use iced::Subscription;
use turevia::desktop::{Vault, session_clock};
use turevia::shell::Renewal;
use turevia::validation::{Fault, Kind};
use turevia_api::{SessionKeys, SignInStep, read_step};

struct Session {
    vault: Vault,
    // Giriş anahtarı yalnız bellekte durur.
    access: Option<String>,
    renewal: Renewal,
}

impl Session {
    // `/account/sign-in` ve `/account/renew` yanıtı oturumu açtıysa çağrılır.
    fn opened(&mut self, body: &str) -> Result<(), Fault> {
        let SignInStep::Open(SessionKeys { left, keys: Some((access, renewal)) }) = read_step(body)? else {
            return Err(Fault::new(Kind::Unexpected));
        };
        self.vault.write("renewal", Some(&renewal));
        self.access = Some(access);
        self.renewal.opened(SystemTime::now(), Duration::from_secs(left));
        Ok(())
    }

    // Saat her vurduğunda sorulur; anahtar dönerse `/account/renew` istenir.
    fn to_send(&mut self) -> Option<String> {
        if self.renewal.begin(SystemTime::now()) { self.vault.read("renewal") } else { None }
    }

    // Yenileme olmadıysa çağrılır. Bağlantı yoksa oturum durur ve yeniden denenir.
    fn failed(&mut self, fault: &Fault) {
        if fault.kind == Kind::SignInRequired {
            self.access = None;
            self.vault.write("renewal", None);
            self.renewal.closed();
        } else {
            self.renewal.failed(SystemTime::now());
        }
    }

    // Birkaç saniyede bir haber verir.
    fn subscription(&self) -> Subscription<()> {
        if self.access.is_some() { session_clock() } else { Subscription::none() }
    }
}
```

- Uygulama açılırken kasada anahtar varsa hemen yenileyin; yoksa giriş ekranını açın.
- Linux'ta kasa bulunmayabilir; `write` o zaman `false` verir ve kişi sonraki açılışta yeniden girer. Anahtarı onun yerine dosyaya yazmayın.

### Telefonlarda oturum

`TureviaSession` anahtarları telefonun şifreli kasasında tutar ve süresi dolmadan yeniler. Aynı anda gelen istekler tek yenilemeyi bekler. Uygulamada bir tane bulunsun.

```kotlin
package com.example.shop

import android.content.Context
import io.github.atifdag.turevia.PhoneStep
import io.github.atifdag.turevia.TureviaSession
import io.github.atifdag.turevia.TureviaVault
import io.github.atifdag.turevia.readSignIn
import io.github.atifdag.turevia.writeFields
import java.io.IOException

// İstek gönderen işlev sizindir; her isteğe `x-turevia-keys: 1` başlığını koyar.
class Signing(context: Context, private val post: suspend (path: String, body: String) -> Pair<Int, String>) {
    // Yenileme anahtarını gönderir, yeni anahtarları verir.
    val session = TureviaSession(TureviaVault(context)) { renewal ->
        val (status, text) = post("/account/renew", writeFields(mapOf("renewal" to renewal)))
        // Oturum kapatılmış; `null` verilince anahtarlar silinir. Öteki hatalarda oturum durur.
        if (status == 401) return@TureviaSession null
        val step = readSignIn(text) as? PhoneStep.Open
        step?.keys ?: throw IOException("$status")
    }

    // Yanıt, açılacak kartı söyler. `null` ise hatayı `PhoneFault.read` ile okuyun.
    suspend fun signIn(email: String, password: String): PhoneStep? {
        val fields = mapOf("email" to email, "password" to password, "stay" to "true")
        val (status, text) = post("/account/sign-in", writeFields(fields))
        val step = if (status == 200) readSignIn(text) else null
        if (step is PhoneStep.Open) session.open(step.keys)
        return step
    }
}
```

```swift
import Turevia

// İstek gönderen işlev sizindir; her isteğe `x-turevia-keys: 1` başlığını koyar.
typealias Post = @Sendable (_ path: String, _ body: String) async throws -> (status: Int, text: String)

struct NoAnswer: Error {}

struct Signing {
    let post: Post
    let session: TureviaSession

    init(post: @escaping Post) {
        self.post = post
        // Yenileme anahtarını gönderir, yeni anahtarları verir.
        session = TureviaSession { renewal in
            let answer = try await post("/account/renew", writeFields(fields: ["renewal": renewal]))
            // Oturum kapatılmış; `nil` verilince anahtarlar silinir. Öteki hatalarda oturum durur.
            if answer.status == 401 { return nil }
            guard case .open(let keys)? = readSignIn(text: answer.text) else { throw NoAnswer() }
            return keys
        }
    }

    // Yanıt, açılacak kartı söyler. `nil` ise hatayı `PhoneFault.read` ile okuyun.
    func signIn(email: String, password: String) async throws -> PhoneStep? {
        let fields = ["email": email, "password": password, "stay": "true"]
        let answer = try await post("/account/sign-in", writeFields(fields: fields))
        guard answer.status == 200, let step = readSignIn(text: answer.text) else { return nil }
        if case .open(let keys) = step { await session.open(keys) }
        return step
    }
}
```

Her istekten önce `session.access()` çağırın ve gelen anahtarı `Authorization` başlığına koyun. Boş gelirse giriş ekranını açın. Çıkışta `/account/sign-out` isteğinden sonra `session.close()` çağırın.

## Üyelik, davet ve giriş kuralları

```rust
use turevia_account::{About, Accounts, Message, NewAccount, Rules};
use turevia_audit::Who;
use turevia_db::{Schema, Tenants};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db = turevia_sqlite::memory();
    let tenants = Tenants::shared(&db);
    for one in tenants.upgrade(&Schema::new("shop", &[])).await? {
        one.done?;
    }
    turevia_audit::schema().upgrade(&db).await?;
    turevia_account::schema().upgrade(&db).await?;
    let accounts = Accounts::new(&db).tenants(&tenants).sends(|message: Message| async move {
        // Davetin bağlantısı burada gönderilir.
        assert!(matches!(message.about, About::Invite { .. }));
        Ok(())
    });
    let north = tenants.add("north", "North Ltd.").await?.id();
    let setup = Who::job("setup");

    // Kişinin bir hesabı vardır; kurumlara üyelikle bağlanır.
    let ada = NewAccount::new("ada@example.com", "Ada Brook").password("seven green kites fly");
    let ada = accounts.add(&setup, ada).await?;
    accounts.join(&setup, ada, north).await?;
    assert_eq!(accounts.members(north).await?.len(), 1);

    // Davet 7 gün geçerlidir. Adresin hesabı olup olmadığı davet edene söylenmez.
    let by = Who::user(ada.to_string());
    accounts.invite(&by, "lina@example.com", "en", Some(north)).await?;
    assert_eq!(accounts.invites(Some(north)).await?.len(), 1);

    // Sistem herkesten iki adım ister.
    accounts.set_system_rules(&setup, &Rules::new().two_steps()).await?;
    // Kurum kuralı yalnız sıkılaştırır; sistemin istediği ikinci adımı kaldıramaz.
    let own = Rules::new().only(["password"]).without_email_code();
    accounts.set_tenant_rules(&by, north, &own).await?;
    let now = accounts.rules(Some(north)).await?;
    assert!(now.needs_two() && !now.allows("external") && !now.takes_email_code());
    Ok(())
}
```

Oturumun kurumu `session.tenant` alanındadır. Kurumun kayıtlarını onunla açın; kurum numarasını istekten almayın:

```rust
use turevia_account::Session;
use turevia_db::{Across, Error, Result, TenantDb, Tenants};
use turevia_validation::Kind;

async fn own_records(tenants: &Tenants, session: &Session) -> Result<TenantDb> {
    // Kurumsuz oturum: sistem yöneticisi veya hiçbir kuruma üye olmayan kişi.
    let none = || Error::new(Kind::NotAllowed, "the session has no tenant");
    tenants.open(Across::Record(session.tenant.ok_or_else(none)?)).await
}
```

Hesabın kendisini değiştiren kendi yollarınızda `session.account` yerine `session.owner()` kullanın. Kurumun kendi yöntemiyle açılan oturum, kişinin öteki kurumlarda da geçen hesabını değiştiremez; `owner` bunu geri çevirir.

Kişinin neyi yapabileceğini oturum söylemez. Yetkiyi her istekte sunucudaki kayıttan okuyun.

## Dış giriş hizmeti

`external` özelliğini açın ve uygulamanızı önce hizmetin kendi sayfasında tanıtın.

```rust
use turevia_account::{Accounts, NewService};
use turevia_audit::Who;
use turevia_axum::Gate;
use turevia_config::Secret;
use turevia_db::{Id, Result};

// Sistemin hizmetini herkes, kurumun hizmetini yalnız o kurumun üyeleri kullanır.
async fn add(accounts: &Accounts, who: &Who, north: Id, secret: Secret) -> Result<()> {
    let google = NewService::google("1234.apps.googleusercontent.com").secret(secret);
    accounts.add_service(who, None, google).await?;
    // OpenID Connect konuşan her hizmet adresiyle eklenir.
    let own = NewService::new("North", "https://sign-in.north.example", "shop");
    accounts.add_service(who, Some(north), own).await?;
    Ok(())
}

// İlk adres hizmetin sayfasına da yazılır, ikincisi girişten sonra açılan sayfadır. Telefon uygulamasının adresi ayrıca eklenir.
fn gate(accounts: Accounts) -> Gate {
    Gate::new(accounts)
        .external("https://example.com/account/external/back", "https://example.com/")
        .also_back("com.example.shop:/signed-in")
}
```

- Ekran `GET /account/external` ile hizmetleri alır, `POST /account/external/go` ile gidilecek adresi öğrenir. Telefon uygulaması dönünce `POST /account/external/arrive` yolunu çağırır.
- Dış kimlik, aynı e-postalı hesapla kendiliğinden birleştirilmez. Kişi önce hesabına girer, sonra `POST /account/external/add` ile ekler.
- Kurumun hizmetiyle açılan oturum yalnız o kurumda geçer.

## Süreler, parola ve temizlik

```rust
use std::time::Duration;

use turevia_account::{Accounts, Passwords, Times};

fn stricter(accounts: Accounts) -> Accounts {
    let mut times = Times::default();
    // Yarım saat kullanılmayan oturum kapanır; varsayılan 12 saattir.
    times.idle = Duration::from_secs(30 * 60);
    // Yanıtı yolda kaybolan yenileme birkaç saniye içinde yinelenebilir. Bağlantısı sık kopan telefonlar için açın.
    times.repeat = Duration::from_secs(5);
    // Sızmış parolaların listesi; “Have I Been Pwned” hizmetinden indirilen dosya.
    let passwords = Passwords::new().least(14).leaked("leaked-passwords.txt");
    accounts.times(times).passwords(passwords)
}

// Bitmiş oturumları ve eski denemeleri siler. Günde bir kez çalıştırın; çalışmazsa yalnız tablolar büyür.
async fn every_day(accounts: &Accounts) -> turevia_db::Result<u64> {
    accounts.clean().await
}
```

- “Oturum açık kalsın” seçilirse oturum 30 gün, seçilmezse 12 saat kullanılmayınca kapanır. Her oturum en çok 90 gün sürer.
- Parola değişince kişinin öteki oturumları kapanır ve kendisine haber verilir.
- Kendi giriş yönteminizi `Accounts::enter` ile ekleyin: kişiyi siz tanırsınız; kurallar, ikinci adım ve oturum pakette kalır.
