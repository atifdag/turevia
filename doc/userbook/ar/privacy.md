# الحقول المشفرة والبيانات الشخصية

يمكن أن تبقى قيم مثل رقم الهوية أو المعلومات الصحية مشفرة في قاعدة البيانات. وتُصدَّر بيانات الشخص كلها وتُمحى من خلال الأعمدة التي تعلّمها شخصية. تشرح هذه الصفحة الحقول المشفرة والمفتاح والإعدادات السرية والبيانات الشخصية والموافقة.

تقدم لك هذه الأجزاء أدوات، وأنت من يقرر وفق القانون مدة حفظ كل بيان ونص الموافقة. ولم يخضع التشفير بعد لمراجعة مستقلة.

```toml
[dependencies]
turevia-audit = { git = "https://github.com/atifdag/turevia", features = ["database"] }
turevia-db = { git = "https://github.com/atifdag/turevia" }
turevia-privacy = { git = "https://github.com/atifdag/turevia" }
turevia-sqlite = { git = "https://github.com/atifdag/turevia" }
turevia-validation = { git = "https://github.com/atifdag/turevia" }
```

## الحقول المشفرة

```rust
use turevia_db::{Column, Id, Keyring, Schema, Table};
use turevia_validation::Kind;

const ID: Column<Id> = Column::new("id").person();
const NAME: Column<String> = Column::text("name", 120).personal();
// تبقى مشفرة، ويُبحث عنها بالمطابقة التامة، ولا تُكتب القيمة نفسها مرتين.
const IDENTITY: Column<Option<String>> =
    Column::text("identity", 11).personal().sealed().matched().unique();
// تبقى مشفرة، ولا تُقرأ إلا مع سجلها.
const ALLERGY: Column<Option<String>> = Column::text("allergy", 200).personal().sealed();
const PATIENTS: Table = Table::new("patients", &[&ID, &NAME, &IDENTITY, &ALLERGY]);

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // المفتاح في المثال في الذاكرة، أما التطبيق الحقيقي فيقرؤه من ملف أو من بيئة التشغيل.
    let keys = Keyring::read(&Keyring::fresh()?)?;
    let db = turevia_sqlite::memory().with_keys(keys);
    Schema::new("clinic", &[&PATIENTS]).upgrade(&db).await?;

    let add = PATIENTS.insert().set(&ID, Id::new()).set(&NAME, "Ada");
    db.run(&add.set(&IDENTITY, "10000000146".to_owned())).await?;

    // تُشفَّر القيمة عند الكتابة وتُفتح عند القراءة، والاستعلام كالمعتاد.
    let found = db.one(&PATIENTS.select().filter(IDENTITY.is("10000000146"))).await?;
    assert_eq!(found.get(&IDENTITY).as_deref(), Some("10000000146"));

    let same = PATIENTS.insert().set(&ID, Id::new()).set(&NAME, "Lina");
    let refused = db.run(&same.set(&IDENTITY, "10000000146".to_owned())).await.unwrap_err();
    assert_eq!(refused.kind(), Kind::AlreadyExists);
    Ok(())
}
```

من يحصل على قاعدة البيانات أو نسختها الاحتياطية لا يستطيع قراءة القيمة المشفرة. والقيمة مرتبطة بجدولها وعمودها وسجلها، فإن نُقلت إلى سجل آخر لم تُفتح وظهر خطأ.

| ممكن | غير ممكن |
| --- | --- |
| قراءتها مع سجلها | **الترتيب** حسب القيمة |
| البحث عن قيمة مطابقة تمامًا باستخدام `matched` | **البحث داخل** القيمة (إيجادها بكتابة جزء منها) |
| منع كتابة القيمة نفسها مرتين باستخدام `matched` | التصفية بالأكبر أو الأصغر أو ما بينهما |

- لا تشفّر اسمًا يجب البحث عنه في قائمة. وإذا لزم البحث عن رقم الهوية بآخر أربعة أرقام فاحفظها في عمود مستقل.
- يحفظ `matched` بصمة للقيمة محسوبة بالمفتاح في العمود المجاور. لا تُقرأ القيمة من البصمة، لكن يُعرف أن سجلين يحملان القيمة نفسها. فلا تستخدمه لقيم قليلة الأنواع مثل «نعم، لا».
- عند تغيير عمود مشفر اختر السجل برقمه: `update(ID.is(id))`.
- لا يكتب سجل التغييرات القيمة المشفرة، بل يكتب أنها تغيّرت فقط.
- يقرأ التطبيق القيمة مكشوفة في أثناء عمله. فالتشفير لا يحمي ممن يدخل إلى التطبيق، بل تحمي منه الصلاحيات.

## المفتاح

يأتي المفتاح من أحد ثلاثة أماكن:

| المكان | الاستدعاء |
| --- | --- |
| ملف على الخادم (البداية المقترحة) | `Keyring::file_or_new(path)` |
| متغير في بيئة التشغيل | `Keyring::read(&text)`، ويُنشئ النصَّ `Keyring::fresh()` |
| خدمة المفاتيح الخاصة بك | `Keyring::new(key, &older)` |

```rust
use turevia_db::{Db, Keyring, Result, Schema};

// إن لم يوجد الملف أُنشئ بمفتاح جديد ولا يفتحه إلا صاحبه.
fn open(db: Db) -> Result<Db> {
    Ok(db.with_keys(Keyring::file_or_new("/var/lib/clinic/keys")?))
}

// تضيف مفتاحًا جديدًا إلى أول الملف وتعيد كتابة القيم القديمة به.
async fn change_key(db: Db, schema: &Schema) -> Result<()> {
    let db = db.with_keys(Keyring::change_file("/var/lib/clinic/keys")?);
    let done = schema.reseal(&db).await?;
    println!("{} / {}", done.changed, done.seen);
    Ok(())
}
```

- **إذا ضاع المفتاح فلن تُقرأ القيم المشفرة أبدًا.** احفظ نسخة احتياطية من الملف، لكن ليس في مكان النسخة الاحتياطية لقاعدة البيانات.
- يمكن أن يعمل التطبيق في أثناء تغيير المفتاح. أعطِ المفتاح الجديد لجميع الخوادم أولًا ثم استدعِ `reseal`. وإذا انقطع العمل فاستدعِه مجددًا فيكمل من حيث توقف.
- إذا لم يغيّر الاستدعاء الثاني لـ `reseal` أي سجل أمكنك حذف المفتاح القديم من الملف. واحفظ المفتاح القديم في مكان آخر لفتح النسخ الاحتياطية القديمة.
- في تطبيق متعدد المؤسسات يمر `tenants.reseal(&schema)` على جميع المؤسسات.

## الإعدادات السرية

تُعرَّف قيم مثل كلمة المرور أو مفتاح الخدمة بوصفها [إعدادًا](settings.md) لكنها تبقى مشفرة. ولا تظهر على الشاشة ولا في قائمة التغييرات ولا في سجل التشغيل.

```rust
use turevia_audit::{Trail, Who};
use turevia_db::{Db, Result};
use turevia_settings::{Changes, Secret, Setting, Settings};

const PASSWORD: Setting<Secret> = Setting::secret("mail.password", 200);

async fn save(db: &Db, settings: &Settings, trail: &Trail, typed: &str) -> Result<()> {
    let changes = Changes::new().secret(&PASSWORD, typed);
    settings.change_system(db, trail, &Who::user("admin-1"), &changes).await
}

async fn connect(db: &Db, settings: &Settings) -> Result<()> {
    // لا يقرأ كلمة المرور إلا الجزء الذي يتصل.
    if let Some(password) = settings.system_secret(db, &PASSWORD).await? {
        sign_in(password.reveal());
    }
    Ok(())
}

fn sign_in(_password: &str) {}
```

- في شاشة الإعدادات يُفتح المربع فارغًا دائمًا ويُكتب هل القيمة محفوظة. وإذا تُرك فارغًا لم تتغير القيمة، ويحذفها زر «إزالة».
- استدعِ `current.clear_secrets(&mut form)` بعد الحفظ فلا تبقى كلمة المرور المكتوبة على الشاشة.
- تُقرأ قيمة المؤسسة بـ `tenant_secret`، وإن لم تحدد المؤسسة قيمة جاءت قيمة النظام.

## تسليم بيانات الشخص ومحوها

علّم العمود الشخصي بـ `personal`، والعمود الذي يبيّن لأي شخص يعود السجل بـ `person`. ولا يُنشأ جدول فيه عمود شخصي دون أن يُعرف صاحبه، فلا يُنسى أي جدول.

```rust
use turevia_audit::{Trail, Who};
use turevia_db::{Column, Common, Db, Id, Result, Schema, Table};
use turevia_privacy::People;

const PATIENT: Column<Id> = Column::new("id").person();
const NAME: Column<String> = Column::text("name", 120).personal();
const PATIENTS: Table = Table::new("patients", &[&PATIENT, &NAME]);

const NUMBER: Column<Id> = Column::new("id");
// يُعلَّم العمود الذي يبيّن لأي شخص يعود السجل.
const OWNER: Column<Id> = Column::new("patient").links(&PATIENTS).person();
const STREET: Column<String> = Column::text("street", 200).personal();
const ADDRESSES: Table = Table::new("addresses", &[&NUMBER, &OWNER, &STREET]);

fn people() -> People<Common> {
    let clinic = Schema::new("clinic", &[&PATIENTS, &ADDRESSES]);
    // تُحذف العناوين كلها، ويبقى سجل المريض وتُفرَّغ قيمه الشخصية.
    People::of(&clinic).deletes(&ADDRESSES)
}

// نص JSON الذي يُعطى للشخص.
async fn give(db: &Db, patient: Id) -> Result<String> {
    Ok(people().export(db, patient).await?.json())
}

// يبيّن كم سجلًا فُرِّغ وكم سجلًا حُذف وكم قيدًا في سجل التغييرات نُظِّف.
async fn forget(db: &Db, trail: &Trail, clerk: &str, patient: Id) -> Result<()> {
    let done = people().erase(db, trail, &Who::user(clerk), patient).await?;
    println!("{} {} {}", done.cleared, done.deleted, done.entries);
    Ok(())
}
```

- عرّف العمود الشخصي الذي يجب ألا يتكرر بحيث يجوز أن يكون فارغًا (`Option`)، وإلا تعارض شخصان ممحوان بالنص الفارغ نفسه. وإن كان لا بد أن يكون إلزاميًا فأعطه مساحة 36 حرفًا على الأقل، فيوضع مكانه نص عشوائي.
- في السجل الممحو يصير النص الإلزامي نصًا فارغًا، وتُفرَّغ القيمة التي يجوز أن تكون فارغة. ويبقى السجل الذي يجب حفظه مثل الفاتورة.
- تتغير الجداول و[سجل التغييرات](audit.md) ضمن العمل نفسه، فإن تعذر أحدها لم يحدث شيء منها. ويبقى في السجل من غيّر ماذا ومتى، وتزول القيم الشخصية دون أن يفسد السجل. ويُكتب المحو نفسه في السجل أيضًا.
- إذا كانت الجداول لعدة وحدات فاكتب `People::of(&clinic).and(&billing)`. وفي تطبيق متعدد المؤسسات أعطِ `TenantDb` المفتوحة للمؤسسة بدل `db`، فتُمحى بيانات تلك المؤسسة وحدها.
- **لا تُمحى النسخ الاحتياطية ولا ملفات سجل التشغيل ولا النسخ التي أرسلتها إلى الخارج.** أخبر الشخص بمدة حفظ النسخ الاحتياطية. وإذا استعدت نسخة احتياطية فأعد تنفيذ المحو.

## الموافقة

```rust
use turevia_db::Id;
use turevia_privacy::{Consent, Consents};

// زد الرقم عند تغيير النص فتُطلب الموافقة من جديد.
const NEWS: Consent = Consent::new("newsletter", 1);

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db = turevia_sqlite::memory();
    turevia_privacy::schema().upgrade(&db).await?;
    let consents = Consents::new(&[NEWS]);
    let ada = Id::new();

    // المسائل التي يُسأل عنها الشخص.
    assert_eq!(consents.to_ask(&db, ada).await?, [NEWS]);
    consents.give(&db, ada, NEWS, "user-7").await?;
    assert!(consents.is_given(&db, ada, NEWS).await?);

    // سحب الموافقة ورفضها من البداية دالة واحدة.
    consents.refuse(&db, ada, NEWS, "user-7").await?;
    assert!(!consents.is_given(&db, ada, NEWS).await?);

    // لا تُحذف الإجابات القديمة، بل يبقى من أجاب وعن أي نص ومتى.
    assert_eq!(consents.history(&db, ada).await?.len(), 2);
    Ok(())
}
```

- تظهر في قائمة `to_ask` المسألة التي لم يُجب عنها والمسألة التي تغيّر نصها. ولا يُسأل من رفض مرة أخرى ما لم يتغير النص.
- احفظ النصوص القديمة بأرقام إصداراتها، فبها تُظهر على ماذا وافق الشخص.
- تبقى سجلات الموافقة عند محو بيانات الشخص لأنها لا تحمل إلا رقمه.
- في تطبيق متعدد المؤسسات أنشئ الجدول بـ `turevia_privacy::tenant_schema()`.
