# الإعدادات

تحفظ `turevia-settings` القواعد التي تتغير في أثناء عمل التطبيق، مثل أجل الفاتورة ورسالة التذكير والعملة. يُكتب اسم كل إعداد ونوعه وقيمته الافتراضية وحدّه مرة واحدة في الشفرة. ويُستخدم التعريف نفسه لقراءة القيمة وتغييرها وإظهار نموذجها على الشاشة.

أما القيم التي تُقرأ عند فتح التطبيق، مثل عنوان الخادم، فموضوع آخر تشرحه صفحة [إعدادات التشغيل](config.md).

```toml
[dependencies]
turevia-audit = { git = "https://github.com/atifdag/turevia" }
turevia-settings = { git = "https://github.com/atifdag/turevia", features = ["database"] }
turevia-sqlite = { git = "https://github.com/atifdag/turevia" }
```

## تعريف الإعداد وقراءته

```rust
use turevia_audit::{Trail, Who};
use turevia_settings::{AnySetting, Changes, Setting, Settings};

// تعلن كل وحدة إعداداتها. الاسم دائم، فلا تغيّره بعد النشر.
const DUE_DAYS: Setting<i64> = Setting::number("invoice.due_days", 30).range(1, 365);
const CURRENCY: Setting<String> = Setting::choice("invoice.currency", &["TRY", "EUR"], "TRY");
const INVOICE: &[&dyn AnySetting] = &[&DUE_DAYS, &CURRENCY];

const REMIND: Setting<bool> = Setting::flag("mail.remind", true);
const MAIL: &[&dyn AnySetting] = &[&REMIND];

// الإعداد غير الموجود في القائمة لا يُقرأ ولا يُكتب.
fn settings() -> Settings {
    Settings::new(INVOICE).and(MAIL)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db = turevia_sqlite::memory();
    // يُسجَّل كل تغيير، لذلك تُنشأ جداول سجل التغييرات أيضًا.
    turevia_audit::schema().upgrade(&db).await?;
    turevia_settings::schema().upgrade(&db).await?;

    // إذا لم تُعطَ قيمة جاءت القيمة الافتراضية من الشفرة.
    let now = settings().system(&db).await?;
    assert_eq!(now.get(&DUE_DAYS), 30);

    let changes = Changes::new().set(&DUE_DAYS, 45).set(&REMIND, false);
    settings().change_system(&db, &Trail::new(), &Who::user("user-1"), &changes).await?;
    assert_eq!(settings().system(&db).await?.get(&DUE_DAYS), 45);
    Ok(())
}
```

- يكون الإعداد تشغيلًا أو إيقافًا (`flag`)، أو عددًا صحيحًا (`number`)، أو عددًا عشريًا (`decimal`)، أو نصًا (`text`)، أو خيارًا (`choice`).
- لا تُكتب القيمة الخارجة عن الحد. وإذا تغيرت عدة إعدادات معًا وتعذرت كتابة أحدها لم يُكتب أي منها، ويكون اسم الإعداد في الخطأ.
- لا تحفظ هنا قيمًا سرية مثل كلمة المرور أو مفتاح خدمة، فالقيم مقروءة في قاعدة البيانات وفي سجل التغييرات.
- يمكن قراءة القيم مرة واحدة في بداية الطلب واستخدامها طوال العمل، فالقيمة المقروءة لا تتغير بعد ذلك.

## قيمة المؤسسة وحد النظام

تأتي القيمة من المؤسسة أولًا، وإلا فمن النظام، وإلا فمن القيمة الافتراضية في الشفرة. وتشرح صفحة [فصل المؤسسات بعضها عن بعض](tenants.md) المؤسسات.

```rust
use turevia_audit::{Trail, Who};
use turevia_db::{Db, Result, TenantDb};
use turevia_settings::{Changes, Setting, Settings};

const DUE_DAYS: Setting<i64> = Setting::number("invoice.due_days", 30).range(1, 365);

async fn limits(db: &Db, tenant: &TenantDb, settings: &Settings, trail: &Trail) -> Result<()> {
    // مدير النظام: قيمته 45، وتختار المؤسسات بين 10 و60.
    let system = Changes::new().set(&DUE_DAYS, 45).limit(&DUE_DAYS, 10, 60);
    settings.change_system(db, trail, &Who::user("admin-1"), &system).await?;

    // مدير المؤسسة يعطي قيمته الخاصة.
    let own = Changes::new().set(&DUE_DAYS, 20);
    settings.change_tenant(db, tenant, trail, &Who::user("user-7"), &own).await?;
    assert_eq!(settings.tenant(db, tenant).await?.get(&DUE_DAYS), 20);

    // حين تترك المؤسسة قيمتها تعود إلى قيمة النظام.
    let back = Changes::new().reset(&DUE_DAYS);
    settings.change_tenant(db, tenant, trail, &Who::user("user-7"), &back).await?;
    assert_eq!(settings.tenant(db, tenant).await?.get(&DUE_DAYS), 45);
    Ok(())
}
```

| ما يفعله النظام | أثره في المؤسسة |
| --- | --- |
| `limit` | تختار العدد في المدى المعطى فقط |
| `only` | تختار أحد الخيارات المعطاة فقط |
| `fix` | لا تستطيع تغيير الإعداد وتسري قيمة النظام |
| `free` | يزول الحد ويبقى الحد الذي في الشفرة |

- إذا ضيّق النظام الحد فلا تُستخدم القيمة القديمة التي بقيت خارجه، وتعمل المؤسسة بقيمة النظام. وإذا اتسع الحد عادت القيمة القديمة.
- ضع `system` في تعريف الإعداد الذي يجب ألا تراه المؤسسة أبدًا.
- يخبر `now.source(&DUE_DAYS)` من أين جاءت القيمة؛ استخدمه لكتابة «قيمة النظام» على الشاشة.
- أنشئ جداول المؤسسات بـ `turevia_settings::tenant_schema()` و`turevia_audit::tenant_schema()` في استدعاء `tenants.upgrade`.

## نموذج الإعدادات

يأتي النموذج من التعريف من تلقاء نفسه: نوع الحقل وحدّه وقيمته الحالية معروفة، والإعداد المغلق لا يكون في النموذج. تبني الشاشة النموذج نفسه بالقيم الآتية من الخادم، ويشغّل الخادم القواعد نفسها من جديد عند الحفظ.

```rust
use turevia_api::read_form;
use turevia_audit::{Trail, Who};
use turevia_axum::Fail;
use turevia_db::{Db, TenantDb};
use turevia_settings::Settings;

// القيم التي تذهب إلى الشاشة.
async fn show(db: &Db, tenant: &TenantDb, settings: &Settings) -> Result<String, Fail> {
    Ok(settings.tenant(db, tenant).await?.write())
}

async fn save(
    db: &Db,
    tenant: &TenantDb,
    settings: &Settings,
    who: &Who,
    body: &str,
) -> Result<(), Fail> {
    let now = settings.tenant(db, tenant).await?;
    // تعمل القواعد من جديد على الخادم، ويظهر الخطأ تحت حقله.
    let values = read_form(body, |locale| now.form(locale))?;
    // لا يُكتب إلا الإعداد الذي تغيّر. وما لم يتغير يبقى تابعًا لقيمة النظام.
    let changes = now.changes(&values);
    settings.change_tenant(db, tenant, &Trail::new(), who, &changes).await?;
    Ok(())
}
```

استخدم الحزمة على الشاشة من غير الخاصية `database`. مثال للويب:

```rust
use leptos::prelude::*;
use turevia::web::{FormField, FormView, use_locale};
use turevia_settings::Settings;

// يعطي التطبيق العناوين؛ اقرأها من مجموعة نصوصك.
fn title(name: &str) -> &'static str {
    match name {
        "invoice.due_days" => "الأجل (بالأيام)",
        "mail.remind" => "رسالة التذكير",
        _ => "إعداد آخر",
    }
}

// الإرسال كما في أي نموذج آخر.
#[component]
fn SettingsForm(settings: Settings, sent: String, on_save: Callback<()>) -> Option<impl IntoView> {
    let locale = use_locale();
    let form = settings.current(&sent)?.form(locale.get_untracked());
    let names: Vec<_> = form.fields().map(|field| field.name()).collect();
    let form = RwSignal::new(form);
    let fields = names.into_iter().map(|name| view! { <FormField name label=title(name) /> });
    Some(view! { <FormView id="settings" form on_submit=move |_| on_save.run(())>{fields.collect_view()}</FormView> })
}
```

- في الإعداد ذي الخيارات تُعطى `options` أيضًا للجزء `FormField`. ويخبر `current.options(&CURRENCY)` بالأسماء القصيرة التي يمكن اختيارها.
- وعلى سطح المكتب والهاتف تُرسم أجزاء [النموذج](form.md) بقيمة `Form` نفسها.
