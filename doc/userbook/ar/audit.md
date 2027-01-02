# سجل التغييرات

يحفظ سجل التغييرات من غيّر أي سجل، ومتى، ومن أي قيمة إلى أي قيمة. وتكتبه الحزمة `turevia-audit` ضمن العمل نفسه الذي يجري فيه التغيير: إذا تعذرت كتابة السجل أُلغي التغيير أيضًا. يكتب التطبيق استعلامه المعتاد، وتجد الحزمة القيمة القديمة والجديدة بنفسها.

```toml
[dependencies]
turevia-audit = { git = "https://github.com/atifdag/turevia", features = ["database"] }
turevia-db = { git = "https://github.com/atifdag/turevia" }
turevia-sqlite = { git = "https://github.com/atifdag/turevia" }
```

## أول قيد

```rust
use turevia_audit::{Entry, Trail, Who, column};
use turevia_db::{Column, Id, Schema, Table};

const ID: Column<Id> = Column::new("id");
const NAME: Column<String> = Column::text("name", 120);
const LIMIT: Column<i64> = Column::decimal("credit_limit", 2);
// العمود السري يُكتب أنه تغيّر فقط، ولا تُكتب قيمته.
const TAX: Column<String> = Column::text("tax_number", 11).secret();
const CUSTOMERS: Table = Table::new("customers", &[&ID, &NAME, &LIMIT, &TAX]);

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db = turevia_sqlite::memory();
    // تُنشأ جداول السجل بإصدارها الخاص.
    Schema::new("shop", &[&CUSTOMERS]).upgrade(&db).await?;
    turevia_audit::schema().upgrade(&db).await?;

    // تُختار طريقة حفظ السجل مرة واحدة عند فتح التطبيق.
    let trail = Trail::new();
    let id = Id::new();
    let mut work = trail.begin(&db, &Who::user("user-7")).await?;
    let add = CUSTOMERS.insert().set(&ID, id).set(&NAME, "Ada");
    work.run(&add.set(&LIMIT, 1250).set(&TAX, "1234567890")).await?;
    work.run(&CUSTOMERS.update(ID.is(id)).set(&LIMIT, 5000)).await?;
    // تثبت التغييرات وسجلها معًا. وإن لم يُستدعَ هذا أُلغي الاثنان.
    work.commit().await?;

    // تاريخ سجل واحد، الأحدث أولًا.
    let own = column::RECORD.is(id.to_string());
    for row in db.read(&trail.entries().filter(own).first(20)).await? {
        let entry = Entry::from(&row);
        println!("{} {} {}", entry.number, entry.at, entry.action);
        for field in &entry.fields {
            println!("  {}: {:?} -> {:?}", field.name, field.before, field.after);
        }
    }
    Ok(())
}
```

- أعطِ رقم سجل الشخص لا اسمه ولا بريده. وعرّف العمود الذي يجب ألا تظهر قيمته في السجل بـ `secret`، والعمود الشخصي بـ `personal`، فتزول القيمة الشخصية من السجل أيضًا [عند محو بيانات الشخص](privacy.md).
- يُكتب العدد العشري بمنازله: `12.50`. ولا يُكتب من النص الأطول من 2000 حرف إلا أوله، ولا من البيانات الخام إلا أنها تغيّرت.
- غيّر الجدول الذي يُحفظ سجله بهذه الطريقة دائمًا. التغيير المباشر بـ `Db` لا يُسجَّل.
- بـ `work.quiet()` تجري تغييرًا غير مهم، مثل زيادة عداد، أو أمرًا كتبته بنفسك، ضمن العمل نفسه ومن غير قيد.
- الأعمال المسجَّلة في المؤسسة نفسها ينتظر بعضها بعضًا، ولهذا لا تترك الأرقام فراغًا. اجعل العمل قصيرًا ولا تستدعِ خدمة خارجية في أثنائه.

## حدث التطبيق نفسه

تنزيل تقرير أو تسجيل الدخول لا يغيّر سجلًا، لكن قد يلزم أن يظهر في سجل التغييرات.

```rust
use turevia_audit::{Event, Trail, Who};
use turevia_db::{Db, Result};

async fn downloaded(db: &Db, trail: &Trail, user: &str, request: &str) -> Result<()> {
    // إذا أُعطي رقم الطلب أمكن العثور على الطلب نفسه في السجل التقني أيضًا.
    let who = Who::user(user).request(request);
    let event = Event::new("report_downloaded").about("reports", "sales").with("month", "2027-01");
    trail.note(db, &who, event).await
}
```

أضف الحدث الذي يُكتب مع تغيير بـ `work.note`.

## ما الذي يُكتب

| الاختيار | النتيجة |
| --- | --- |
| `Trail::new()` | تُكتب القيم وتُربط القيود بعضها ببعض |
| `.without_values()` | لا يُكتب إلا من فعل ماذا وفي أي سجل ومتى |
| `.without_chain()` | لا تُربط القيود، فلا يُكشف القيد الذي عُبث به، ولا يُعثر إلا على الرقم الناقص |

## العثور على قيد عُبث به

يحمل كل قيد بصمة القيد الذي قبله. فإذا حُذف قيد أو غُيّر باليد في قاعدة البيانات أخبر الفحص بذلك وبمكانه. استدعِ الفحص من أمر يشغّله المدير أو من عمل مجدول.

```rust
use turevia_audit::{Checked, Mark, Trail};
use turevia_db::{Result, TenantDb};

// العلامة التي أعطاها الفحص الأخير تدخل في الفحص التالي.
async fn check(db: &TenantDb, trail: &Trail, kept: Option<Mark>) -> Result<Option<Mark>> {
    match trail.check(db, kept.as_ref()).await? {
        // احفظ هذه العلامة خارج قاعدة البيانات.
        Checked::Whole(mark) => Ok(Some(mark)),
        Checked::Broken(how) => {
            eprintln!("{}: {how}", db.tenant().name());
            Ok(None)
        }
    }
}
```

ليس للبصمة مفتاح سري. فمن يستطيع الكتابة في قاعدة البيانات ويعرف هذه الشفرة يمكنه حساب السجل كله من جديد، ولا تكشفه إلا علامة محفوظة خارج قاعدة البيانات. تُحوَّل العلامة إلى نص بـ `to_string` وتُقرأ بـ `parse`.

## تطبيق بمؤسسات

- يعمل `trail.begin` أيضًا مع `TenantDb` المفتوح باسم مؤسسة. سجل كل مؤسسة منفصل ويبدأ ترقيمه من 1. أنشئ جداوله بـ `turevia_audit::tenant_schema()` في استدعاء `tenants.upgrade`.
- سجل الأعمال التي لا تخص أي مؤسسة، مثل إضافة مؤسسة، يكون في جداول `turevia_audit::schema()`.
- لكي يُكتب من تلقاء نفسه أي مؤسسة فتحها من يقدم الدعم، راقب المؤسسات:

```rust
use turevia_audit::Trail;
use turevia_db::{Across, Id, Result, TenantDb, Tenants};

async fn look(tenants: Tenants, trail: &Trail, tenant: Id, who: &str) -> Result<TenantDb> {
    // يُكتب الفتح في سجل تلك المؤسسة، وإن تعذرت كتابته لا تُفتح.
    let tenants = trail.watch(tenants);
    tenants.open(Across::Support { tenant, who, reason: "#41" }).await
}
```

## الإجابة عن القائمة على الخادم

تُصفّى القائمة الجاهزة حسب الشخص والعملية والقسم والسجل واليوم. وتستخدم الشاشة والخادم التعريف نفسه: `History::table`.

```rust
use turevia_api::{read_query, write_answer};
use turevia_audit::{Entry, History, LISTED, Told, Trail, name_rows};
use turevia_axum::Fail;
use turevia_db::{Db, Zone};
use turevia_server::Listing;

// الأوقات وتصفية اليوم بتوقيت هذه المنطقة: متقدم على التوقيت العالمي بثلاث ساعات.
const ZONE: Zone = Zone::fixed(3 * 60);

async fn changes(db: &Db, trail: &Trail, body: &str) -> Result<String, Fail> {
    let listing = Listing::new(History::table(), trail.entries(), LISTED).zone(ZONE);
    let query = read_query(body, listing.table())?;
    let mut answer = listing.answer(db, &query, |row| Entry::from(row).row(ZONE)).await?;
    // لا يحتوي سجل التغييرات إلا على الأرقام. يقرأ التطبيق الأسماء من جدوله ويكتبها.
    name_rows(&mut answer.rows, |told| match told {
        Told::User("user-7") => Some("Ada".to_owned()),
        _ => None,
    });
    Ok(write_answer(&answer, listing.table()))
}
```

- يعطي `people_in` و`records_in` الأرقام الموجودة في الصفوف، فتُقرأ الأسماء باستعلام واحد.
- لعرض تاريخ سجل واحد ضيّق القائمة على الخادم: `listing.only(column::SUBJECT.is("customers").and(column::RECORD.is(id)))`. فتصفية الشاشة لا تقوم مقام الصلاحية.
- في تطبيق بمؤسسات تعمل الشفرة نفسها مع `TenantDb` بدل `Db`، ولا تعرض القائمة إلا تغييرات تلك المؤسسة.
- استخدم `Zone::changing` لمنطقة تطبق التوقيت الصيفي، و`Zone::fixed` لمنطقة لا تتغير ساعتها.

## عرض القائمة

استخدم الحزمة على الشاشة من غير الخاصية `database`. يعطي التطبيق النص المقروء للأسماء القصيرة، وما لا يعرفه يظهر بنصه الجاهز، فإن لم يوجد ظهر الاسم القصير.

```rust
use leptos::prelude::*;
use turevia::data::{Answer, Query, Remote, Row};
use turevia::validation::{Fault, Kind};
use turevia::web::{HistoryView, Records, use_locale};
use turevia_audit::{History, Told};

fn history() -> History {
    let history = History::new(|told, _| {
        let text = match told {
            Told::Subject("customers") => "العملاء",
            Told::Field { name: "credit_limit", .. } => "حد الائتمان",
            _ => return None,
        };
        Some(text.to_owned())
    });
    // الأقسام التي تبقى في المصفاة ولو لم تكن في القائمة الآن.
    history.subjects(&["customers"])
}

// يُرسل الطلب هنا.
async fn ask(query: Query) -> Result<Answer, Fault> {
    let _ = query;
    Err(Fault::new(Kind::Temporary))
}

#[component]
fn Changes() -> impl IntoView {
    let locale = use_locale();
    let table = RwSignal::new(History::table());
    let records = Records::new(table, Remote::growing(), ask);
    let options = move |column: &'static str| {
        let rows = records.with(|remote| remote.rows().to_vec());
        table.with(|table| history().options(column, table, &rows, &locale.get()))
    };
    let moments = move |rows: Vec<Row>| history().moments(&rows, &locale.get());
    let heading = move |column: &'static str| History::heading(column, &locale.get());
    view! { <HistoryView records moments heading options /> }
}
```

| البيئة | الجزء |
| --- | --- |
| الويب | `HistoryView` |
| سطح المكتب | `HistoryView::new(…).filters(heading, options)` |
| أندرويد | `TureviaHistory(table)` |
| آيفون | `TureviaHistory(table)` |

- أوقف التصفية في صفحة السجل الواحد: أعطِ `filters` القيمة `false` في الويب والهاتف، ولا تستدعِ `filters` على سطح المكتب.
- يعطي `on_open` السجل الذي ضُغط عليه، ويقسمه `History::pressed` إلى القسم والرقم.
- يُبنى الجدول في الهاتف من جهة Rust بـ `PhoneTable::new(History::table(), …).moments(…).from_server(…)`.
- لعرض تغييرات الإعدادات بنص مقروء استخدم [`Settings::history_text`](settings.md).

## الطلب المكرر

التطبيق الذي يستخدم مفاتيح الطلبات ينهي العمل بـ `work.seal()` ويكتب ما يعود منه مع الجواب: `commit(slot, work.seal().await?, reply)`. وهكذا يثبت السجل وقيده والجواب معًا.
