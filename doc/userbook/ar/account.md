# الحسابات وتسجيل الدخول

يدخل الشخص إلى التطبيق بالبريد الإلكتروني وكلمة المرور، أو عبر خدمة مثل Google. ويمكنه أن يضيف خطوة ثانية إلى الدخول، وأن يرى جلساته المفتوحة ويغلقها. تشرح هذه الصفحة الحسابات على الخادم، ومسارات الدخول الجاهزة، والقواعد، وشاشات الدخول في البيئات الأربع.

**لم تخضع هذه الحزمة بعد لمراجعة مستقلة.** الشيفرة التي تحوّل كلمات المرور إلى بصمات وتشفّر القيم تعود إلى مكتبات معروفة، لكن لم يفحص خبير من الخارج بعد الشيفرة التي تجمع هذه المكتبات. اتخذ قرارك وأنت تعلم ذلك.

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

لكل طريقة دخول ميزة مستقلة: `password` لكلمة المرور، و`authenticator` لتطبيق المصادقة في الهاتف، و`codes` لرموز الرسائل القصيرة والبريد، و`external` لخدمات الدخول الخارجية. لا تفعّل ما لا تستخدمه.

## خادم فيه تسجيل دخول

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

// تأخذ المسارات الجاهزة البوابة مما يتشاركه التطبيق.
impl FromRef<App> for Gate {
    fn from_ref(app: &App) -> Self {
        app.gate.clone()
    }
}

// لا يصل طلب بلا جلسة إلى دالة فيها `Signed`، بل يُرد بخطأ «يلزم تسجيل الدخول».
async fn hello(State(app): State<App>, Signed(session): Signed) -> Result<String, Fail> {
    let account = app.gate.accounts().account(session.account).await?;
    Ok(account.name)
}

// الحزمة لا ترسل الرسائل، بل تخبر هذه الدالة بما يُرسل ولمن. اكتب النص بلغة `message.language`.
async fn send(message: Message) -> Result<(), Box<dyn Error + Send + Sync>> {
    let text = match &message.about {
        About::Code(code) => code.reveal().to_owned(),
        About::Reset(key) => format!("https://example.com/#reset={}", key.reveal()),
        About::Invite { key, .. } => format!("https://example.com/#invite={}", key.reveal()),
        About::PasswordChanged => "…".to_owned(),
        _ => return Ok(()),
    };
    match &message.by {
        // هنا تُستدعى خدمة البريد وخدمة الرسائل القصيرة لديك.
        By::Email(address) => drop((address, text)),
        By::Sms(phone) => drop((phone, text)),
        _ => {}
    }
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // يبقى مفتاح تطبيق المصادقة مشفرًا، فاحفظ نسخة من هذا الملف بعيدًا عن قاعدة البيانات.
    let keys = Keyring::file_or_new("shop.db.key")?;
    let db = turevia_sqlite::open("shop.db", Options::default()).with_keys(keys);
    turevia_audit::schema().upgrade(&db).await?;
    turevia_account::schema().upgrade(&db).await?;

    let accounts = Accounts::new(&db).sends(send);
    // يُضاف الشخص الأول عند التثبيت، ويُدعى الآخرون.
    if accounts.find("ada@example.com").await?.is_none() {
        let password = std::env::var("SHOP_FIRST_PASSWORD")?;
        let ada = NewAccount::new("ada@example.com", "Ada Brook").password(password);
        accounts.add(&Who::job("setup"), ada).await?;
    }

    let gate = Gate::new(accounts).product("Shop");
    let app = Router::new()
        .route("/hello", get(hello))
        // الدخول والخروج والتجديد والدعوة وبقية المسارات الجاهزة.
        .merge(gate.routes())
        .with_state(App { gate })
        // يحتاج حد المحاولات إلى معرفة العنوان الذي جاء منه الطلب.
        .into_make_service_with_connect_info::<SocketAddr>();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8080").await?;
    axum::serve(listener, app).await?;
    Ok(())
}
```

- لا تقل كلمة المرور عن 12 حرفًا، ولا تُقبل الكلمات الشائعة. ولا تحفظ قاعدة البيانات كلمة المرور نفسها، بل بصمة لا يمكن عكسها.
- يتلقى البريد الخاطئ وكلمة المرور الخاطئة الرد نفسه، فلا يُعرف من له حساب. وهناك حد للمحاولات لكل حساب ولكل عنوان.
- إن كان أمام تطبيقك خادم وسيط فاقرأ العنوان الحقيقي بـ `Gate::address` من الترويسة التي يكتبها. ويجب ألا يستطيع كتابة هذه الترويسة إلا الخادم الوسيط.
- اكتب `Gate::plain` في أثناء التطوير على حاسوبك، وإلا فلن يرسل المتصفح ملفات الارتباط عبر اتصال غير مشفر. ولا تستخدمه عند النشر.
- يُكتب الدخول والخروج وتغيير كلمة المرور في [سجل التغييرات](audit.md). وتشرح صفحة [البيانات الشخصية](privacy.md) محو بيانات الشخص.

## المسارات الجاهزة

كلها تحت `/account`، ولمكان آخر اكتب `Gate::at`. الطلبات والردود نصوص لها أسماء، تُكتب وتُقرأ في Rust بالنوع `Fields` من حزمة `turevia-api`، وفي الهواتف بـ `write_fields` و`read_fields`.

| المسار | ما يُرسل | ما يفعله |
| --- | --- | --- |
| `POST /sign-in` | `email`، `password`، `stay` | يبدأ الدخول ويعطي الخطوة التالية |
| `POST /choose` | `key`، `tenant` | اختيار من له أكثر من مؤسسة |
| `POST /second/send` | `key`، `way` | يرسل الرمز برسالة قصيرة أو بالبريد |
| `POST /second` | `key`، `way`، `code` | يفحص الرمز ويعطي الخطوة التالية |
| `POST /second/set-up` | `key`، `way`، `phone` | يُعدّ الخطوة الثانية في أثناء الدخول إن طلبتها القواعد |
| `POST /renew` | `renewal` | يجدد الجلسة، ولا يرسل المتصفح شيئًا |
| `POST /sign-out` | | يغلق الجلسة |
| `GET /me` | | اسم الشخص وبريده ولغته ومؤسسته |
| `GET /tenants`، `POST /switch` | `tenant` | مؤسسات الشخص والانتقال بينها |
| `GET /sessions` | | الجلسات المفتوحة |
| `POST /sessions/close`، `/sessions/close-others` | `id` | يغلق جلسة أو كل الجلسات الأخرى |
| `GET /steps` | | الخطوات الثانية المُعدّة |
| `POST /steps/add`، `/steps/confirm`، `/steps/remove` | `way`، `code`، `phone`، `old_password` | يُعدّ خطوة ثانية ويؤكدها ويزيلها |
| `POST /password` | `old_password`، `password` | يغيّر كلمة المرور |
| `POST /forgot`، `/reset` | `email`؛ `key`، `password` | يطلب رابط إعادة التعيين، ويكتب كلمة المرور الجديدة |
| `POST /invitation`، `/accept` | `key`؛ `key`، `name`، `language`، `password` | يعرض الدعوة ويقبلها |

المسارات الثلاثة التي يسير بها الدخول (`sign-in` و`choose` و`second`) تعطي الرد نفسه: فُتحت الجلسة، أو يُختار مؤسسة، أو يُكتب رمز، أو تُعدّ خطوة ثانية. وتفتح الشاشة البطاقة التالية بحسب هذا الرد. يقرؤه `read_step` في Rust و`read_sign_in` في الهواتف.

`way` هو طريق وصول الرمز: `authenticator` أو `sms` أو `email`. وعند تغيير كلمة المرور أو الخطوة الثانية يُطلب `old_password` أيضًا إن لم يكن الشخص قد دخل في الدقائق العشر الأخيرة.

## أين تُحفظ المفاتيح؟

تستمر الجلسة بمفتاحين. مفتاح الدخول يذهب مع كل طلب وينتهي بعد 15 دقيقة. ومفتاح التجديد يأتي بمفتاح جديد ولا يُقبل إلا مرة واحدة. فإن جاء مفتاح التجديد نفسه مرة ثانية عُدّ مسروقًا وأُغلقت الجلسة.

- **الويب:** المفاتيح في ملفات ارتباط لا تستطيع شيفرة الصفحة قراءتها. ويُرفض الطلب الذي يأتي من موقع آخر. ولا شأن للصفحة بالمفاتيح.
- **سطح المكتب والهاتف:** ضع في الطلب الترويسة `x-turevia-keys: 1` فتأتي المفاتيح في الرد. وأضف إلى الطلبات التالية الترويسة `Authorization: Bearer …`. واحفظ مفتاح التجديد في خزنة نظام التشغيل المشفرة، لا بجانب [التفضيلات](store.md).

## شاشات الدخول

| البطاقة | الويب وسطح المكتب | Android وiPhone |
| --- | --- | --- |
| البريد وكلمة المرور | `SignInForm` | `TureviaSignIn` |
| رمز التحقق | `CodeForm` | `TureviaCodeCard` |
| اختيار المؤسسة | `TenantChoice` | `TureviaTenantChoice` |
| إعداد التطبيق برمز QR | `AuthenticatorSetup` | `TureviaAuthenticatorSetup` |
| طلب الرابط | `ResetForm` | `TureviaResetCard` |
| كلمة مرور جديدة | `NewPasswordForm` | `TureviaNewPasswordCard` |
| الدعوة | `InvitationForm` | `TureviaInvitationCard` |
| الجلسات المفتوحة | `DeviceList` | `TureviaDevices` |

لا تتصل البطاقات بالخادم بنفسها، بل تعطيك ما كُتب وتخبرها أنت بالنتيجة. وكلها في تبويب «خطوات الدخول» من صفحة «البيانات» في التطبيق النموذجي. أما مسار الدخول الكامل في الويب فهو في الملف `account.rs` من المثال `src/examples/records/web`.

لا توجد بطاقة خاصة لإعداد الخطوة الثانية برقم هاتف. اطلب الرقم [بنموذج](form.md) عادي فيه حقل `Field::phone`، ثم افتح بطاقة رمز التحقق.

### الجلسة في الويب

```rust
use leptos::prelude::*;
use turevia::validation::Fault;
use turevia::web::use_renewal;

async fn renew() -> Result<u64, Fault> {
    // يُطلب `/account/renew` وتُعطى المدة (`left`) التي يقرؤها `read_step`.
    Ok(900)
}

#[component]
fn Session() -> impl IntoView {
    let signed_in = RwSignal::new(None::<bool>);
    // إن أُغلقت الجلسة عملت الدالة الثانية وفُتحت شاشة الدخول.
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
    // هكذا تعرف الصفحة عند فتحها هل ما زالت الجلسة مستمرة.
    renewal.now();
    view! { <p>{move || format!("{:?}", signed_in.get())}</p> }
}
```

تجدد التبويبات المفتوحة بالدور. استدعِ `renewal.start(left)` بعد الدخول و`renewal.stop()` بعد الخروج.

### الجلسة في سطح المكتب

فعّل الميزة `vault` في حزمة `turevia` لاستخدام `Vault`. والخزنة هي مدير بيانات الاعتماد في Windows، وسلسلة المفاتيح في macOS، وخدمة الأسرار في Linux.

```rust
use std::time::{Duration, SystemTime};

use iced::Subscription;
use turevia::desktop::{Vault, session_clock};
use turevia::shell::Renewal;
use turevia::validation::{Fault, Kind};
use turevia_api::{SessionKeys, SignInStep, read_step};

struct Session {
    vault: Vault,
    // مفتاح الدخول في الذاكرة فقط.
    access: Option<String>,
    renewal: Renewal,
}

impl Session {
    // تُستدعى إن فتح رد `/account/sign-in` أو `/account/renew` الجلسة.
    fn opened(&mut self, body: &str) -> Result<(), Fault> {
        let SignInStep::Open(SessionKeys { left, keys: Some((access, renewal)) }) = read_step(body)? else {
            return Err(Fault::new(Kind::Unexpected));
        };
        self.vault.write("renewal", Some(&renewal));
        self.access = Some(access);
        self.renewal.opened(SystemTime::now(), Duration::from_secs(left));
        Ok(())
    }

    // تُسأل مع كل دقة من الساعة، فإن أعادت مفتاحًا طُلب `/account/renew`.
    fn to_send(&mut self) -> Option<String> {
        if self.renewal.begin(SystemTime::now()) { self.vault.read("renewal") } else { None }
    }

    // تُستدعى إن لم ينجح التجديد. وعند انقطاع الاتصال تبقى الجلسة ويُعاد التجديد.
    fn failed(&mut self, fault: &Fault) {
        if fault.kind == Kind::SignInRequired {
            self.access = None;
            self.vault.write("renewal", None);
            self.renewal.closed();
        } else {
            self.renewal.failed(SystemTime::now());
        }
    }

    // تخبر كل بضع ثوانٍ.
    fn subscription(&self) -> Subscription<()> {
        if self.access.is_some() { session_clock() } else { Subscription::none() }
    }
}
```

- إن كان في الخزنة مفتاح عند فتح التطبيق فجدد فورًا، وإلا فافتح شاشة الدخول.
- قد لا توجد خزنة في حاسوب Linux، فيعطي `write` القيمة `false` ويدخل الشخص من جديد في المرة التالية. لا تكتب المفتاح في ملف بدلًا منها.

### الجلسة في الهواتف

يحفظ `TureviaSession` المفاتيح في خزنة الهاتف المشفرة ويجددها قبل أن تنتهي. والطلبات التي تأتي معًا تنتظر تجديدًا واحدًا. اجعل في التطبيق واحدًا منه فقط.

```kotlin
package com.example.shop

import android.content.Context
import io.github.atifdag.turevia.PhoneStep
import io.github.atifdag.turevia.TureviaSession
import io.github.atifdag.turevia.TureviaVault
import io.github.atifdag.turevia.readSignIn
import io.github.atifdag.turevia.writeFields
import java.io.IOException

// الدالة التي ترسل الطلبات من عندك، وتضع في كل طلب الترويسة `x-turevia-keys: 1`.
class Signing(context: Context, private val post: suspend (path: String, body: String) -> Pair<Int, String>) {
    // ترسل مفتاح التجديد وتعطي المفاتيح الجديدة.
    val session = TureviaSession(TureviaVault(context)) { renewal ->
        val (status, text) = post("/account/renew", writeFields(mapOf("renewal" to renewal)))
        // أُغلقت الجلسة، ومع `null` تُحذف المفاتيح. وتبقى الجلسة عند الأخطاء الأخرى.
        if (status == 401) return@TureviaSession null
        val step = readSignIn(text) as? PhoneStep.Open
        step?.keys ?: throw IOException("$status")
    }

    // يخبر الرد أي بطاقة تُفتح. فإن كان `null` فاقرأ الخطأ بـ `PhoneFault.read`.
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

// الدالة التي ترسل الطلبات من عندك، وتضع في كل طلب الترويسة `x-turevia-keys: 1`.
typealias Post = @Sendable (_ path: String, _ body: String) async throws -> (status: Int, text: String)

struct NoAnswer: Error {}

struct Signing {
    let post: Post
    let session: TureviaSession

    init(post: @escaping Post) {
        self.post = post
        // ترسل مفتاح التجديد وتعطي المفاتيح الجديدة.
        session = TureviaSession { renewal in
            let answer = try await post("/account/renew", writeFields(fields: ["renewal": renewal]))
            // أُغلقت الجلسة، ومع `nil` تُحذف المفاتيح. وتبقى الجلسة عند الأخطاء الأخرى.
            if answer.status == 401 { return nil }
            guard case .open(let keys)? = readSignIn(text: answer.text) else { throw NoAnswer() }
            return keys
        }
    }

    // يخبر الرد أي بطاقة تُفتح. فإن كان `nil` فاقرأ الخطأ بـ `PhoneFault.read`.
    func signIn(email: String, password: String) async throws -> PhoneStep? {
        let fields = ["email": email, "password": password, "stay": "true"]
        let answer = try await post("/account/sign-in", writeFields(fields: fields))
        guard answer.status == 200, let step = readSignIn(text: answer.text) else { return nil }
        if case .open(let keys) = step { await session.open(keys) }
        return step
    }
}
```

استدعِ `session.access()` قبل كل طلب وضع المفتاح الذي تعطيه في الترويسة `Authorization`. فإن لم تعطِ شيئًا فافتح شاشة الدخول. وعند الخروج استدعِ `session.close()` بعد طلب `/account/sign-out`.

## العضوية والدعوات وقواعد الدخول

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
        // يُرسل رابط الدعوة هنا.
        assert!(matches!(message.about, About::Invite { .. }));
        Ok(())
    });
    let north = tenants.add("north", "North Ltd.").await?.id();
    let setup = Who::job("setup");

    // للشخص حساب واحد، وينتمي إلى المؤسسات بالعضوية.
    let ada = NewAccount::new("ada@example.com", "Ada Brook").password("seven green kites fly");
    let ada = accounts.add(&setup, ada).await?;
    accounts.join(&setup, ada, north).await?;
    assert_eq!(accounts.members(north).await?.len(), 1);

    // الدعوة صالحة 7 أيام. ولا يُخبَر الداعي هل للعنوان حساب.
    let by = Who::user(ada.to_string());
    accounts.invite(&by, "lina@example.com", "en", Some(north)).await?;
    assert_eq!(accounts.invites(Some(north)).await?.len(), 1);

    // يطلب النظام من الجميع خطوتين.
    accounts.set_system_rules(&setup, &Rules::new().two_steps()).await?;
    // لا تستطيع المؤسسة إلا أن تشدد القواعد، فلا تلغي الخطوة الثانية التي يطلبها النظام.
    let own = Rules::new().only(["password"]).without_email_code();
    accounts.set_tenant_rules(&by, north, &own).await?;
    let now = accounts.rules(Some(north)).await?;
    assert!(now.needs_two() && !now.allows("external") && !now.takes_email_code());
    Ok(())
}
```

مؤسسة الجلسة في `session.tenant`. افتح بها سجلات المؤسسة، ولا تأخذ رقم المؤسسة من الطلب:

```rust
use turevia_account::Session;
use turevia_db::{Across, Error, Result, TenantDb, Tenants};
use turevia_validation::Kind;

async fn own_records(tenants: &Tenants, session: &Session) -> Result<TenantDb> {
    // جلسة بلا مؤسسة: مدير النظام أو شخص ليس عضوًا في أي مؤسسة.
    let none = || Error::new(Kind::NotAllowed, "the session has no tenant");
    tenants.open(Across::Record(session.tenant.ok_or_else(none)?)).await
}
```

في مساراتك التي تغيّر الحساب نفسه استخدم `session.owner()` بدل `session.account`. فالجلسة المفتوحة بطريقة المؤسسة الخاصة لا تستطيع تغيير حساب يستخدمه الشخص في مؤسسات أخرى أيضًا، و`owner` يرفض ذلك.

لا تخبر الجلسة بما يُسمح للشخص أن يفعله. اقرأ الصلاحية من السجلات على الخادم مع كل طلب.

## خدمات الدخول الخارجية

فعّل الميزة `external`، وسجّل تطبيقك أولًا في صفحة الخدمة نفسها.

```rust
use turevia_account::{Accounts, NewService};
use turevia_audit::Who;
use turevia_axum::Gate;
use turevia_config::Secret;
use turevia_db::{Id, Result};

// خدمة النظام للجميع، وخدمة المؤسسة لأعضائها فقط.
async fn add(accounts: &Accounts, who: &Who, north: Id, secret: Secret) -> Result<()> {
    let google = NewService::google("1234.apps.googleusercontent.com").secret(secret);
    accounts.add_service(who, None, google).await?;
    // تُضاف أي خدمة تتحدث OpenID Connect بعنوانها.
    let own = NewService::new("North", "https://sign-in.north.example", "shop");
    accounts.add_service(who, Some(north), own).await?;
    Ok(())
}

// يُكتب العنوان الأول في صفحة الخدمة أيضًا، والثاني هو الصفحة التي تُفتح بعد الدخول. ويُضاف عنوان تطبيق الهاتف على حدة.
fn gate(accounts: Accounts) -> Gate {
    Gate::new(accounts)
        .external("https://example.com/account/external/back", "https://example.com/")
        .also_back("com.example.shop:/signed-in")
}
```

- تأخذ الشاشة الخدمات بـ `GET /account/external`، وتعرف العنوان الذي تذهب إليه بـ `POST /account/external/go`. وعندما يعود تطبيق الهاتف يستدعي المسار `POST /account/external/arrive`.
- لا تُدمج الهوية الخارجية من تلقاء نفسها مع حساب له البريد نفسه. يدخل الشخص إلى حسابه أولًا ثم يضيفها بـ `POST /account/external/add`.
- الجلسة المفتوحة بخدمة مؤسسة لا تصلح إلا في تلك المؤسسة.

## المدد وكلمات المرور والتنظيف

```rust
use std::time::Duration;

use turevia_account::{Accounts, Passwords, Times};

fn stricter(accounts: Accounts) -> Accounts {
    let mut times = Times::default();
    // تُغلق الجلسة التي لم تُستخدم نصف ساعة، والمدة المعتادة 12 ساعة.
    times.idle = Duration::from_secs(30 * 60);
    // يمكن إعادة التجديد الذي ضاع رده في الطريق خلال بضع ثوانٍ. فعّله للهواتف التي ينقطع اتصالها كثيرًا.
    times.repeat = Duration::from_secs(5);
    // قائمة كلمات المرور المسربة: الملف الذي يُنزَّل من خدمة «Have I Been Pwned».
    let passwords = Passwords::new().least(14).leaked("leaked-passwords.txt");
    accounts.times(times).passwords(passwords)
}

// يحذف الجلسات المنتهية والمحاولات القديمة. شغّله مرة في اليوم، وإن لم يعمل فلا يحدث إلا أن تكبر الجداول.
async fn every_day(accounts: &Accounts) -> turevia_db::Result<u64> {
    accounts.clean().await
}
```

- تُغلق الجلسة بعد 30 يومًا بلا استخدام إن اختير «أبقني مسجلًا»، وبعد 12 ساعة إن لم يُختر. ولا تدوم أي جلسة أكثر من 90 يومًا.
- عند تغيير كلمة المرور تُغلق جلسات الشخص الأخرى ويُخبَر بذلك.
- أضف طريقة الدخول الخاصة بك بـ `Accounts::enter`: أنت تتعرف إلى الشخص، وتبقى القواعد والخطوة الثانية والجلسة في الحزمة.
