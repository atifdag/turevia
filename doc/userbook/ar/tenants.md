# فصل المؤسسات بعضها عن بعض

إذا استخدمت عدة مؤسسات التطبيق نفسه فيجب ألا يظهر سجل مؤسسة لأخرى بأي طريق. يُعرَّف الجدول الخاص بالمؤسسات بـ `TenantTable`. ولا يُوصل إليه إلا بـ `TenantDb` المفتوح باسم مؤسسة معينة؛ والاستعلام الذي لا تُعرف مؤسسته لا يُترجَم أصلًا. ولا تكتب شرط المؤسسة بنفسك، فالحزمة تضيفه إلى كل قراءة وتغيير وحذف.

```toml
[dependencies]
turevia-db = { git = "https://github.com/atifdag/turevia" }
turevia-sqlite = { git = "https://github.com/atifdag/turevia" }
```

## تطبيق بمؤسستين

```rust
use turevia_db::{Across, Column, Id, Result, Schema, TenantDb, TenantTable, Tenants};

const ID: Column<Id> = Column::new("id");
// البريد فريد داخل المؤسسة، ويمكن أن يوجد البريد نفسه في مؤسستين.
const EMAIL: Column<String> = Column::text("email", 200).unique();
const CUSTOMERS: TenantTable = TenantTable::new("customers", &[&ID, &EMAIL]);
// لا يشير إلا إلى عميل في المؤسسة نفسها.
const CUSTOMER: Column<Id> = Column::new("customer").links_tenant(&CUSTOMERS);
const ORDERS: TenantTable = TenantTable::new("orders", &[&ID, &CUSTOMER]);

fn schema() -> Schema {
    Schema::new("shop", &[&CUSTOMERS, &ORDERS])
}

// لا يُكتب شرط المؤسسة، ولا يأتي إلا عملاء هذه المؤسسة.
async fn emails(db: &TenantDb) -> Result<Vec<String>> {
    let rows = db.read(&CUSTOMERS.select().up(&EMAIL)).await?;
    Ok(rows.iter().map(|row| row.get(&EMAIL)).collect())
}

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let db = turevia_sqlite::memory();
    let tenants = Tenants::shared(&db);
    // أمر التثبيت ينشئ قائمة المؤسسات والجداول.
    for one in tenants.upgrade(&schema()).await? {
        one.done?;
    }
    tenants.add("kuzey", "Kuzey Ltd.").await?;
    tenants.add("guney", "Güney A.Ş.").await?;

    // تُعرف المؤسسة من العنوان الذي جاء منه الطلب: kuzey.example.com
    let north = tenants.open(Across::Address("kuzey")).await?;
    let south = tenants.open(Across::Address("guney")).await?;
    let id = Id::new();
    let ada = CUSTOMERS.insert().set(&ID, id).set(&EMAIL, "ada@example.com");
    north.run(&ada).await?;
    assert_eq!(emails(&north).await?, ["ada@example.com"]);
    assert!(emails(&south).await?.is_empty());

    // لا يمكن كتابة طلب لعميل المؤسسة الأخرى ولا حذف ذلك العميل.
    let order = ORDERS.insert().set(&ID, Id::new()).set(&CUSTOMER, id);
    assert!(south.run(&order).await.is_err());
    assert!(south.run(&CUSTOMERS.delete(ID.is(id))).await.is_err());
    Ok(())
}
```

- الطلب الموجه إلى سجل مؤسسة أخرى يأخذ جواب «السجل غير موجود» نفسه الذي يأخذه طلب سجل لا وجود له. وهكذا لا يعرف أحد أن السجل موجود.
- أنشئ رقم السجل (`Id`) على الخادم ولا تأخذه من المستخدم. الرقم فريد في التثبيت كله.
- في الجدول الذي مفتاحه رمز لا رقم يكون الرمز فريدًا داخل المؤسسة.
- الجداول التي يستخدمها الجميع، مثل قائمة المدن، تبقى `Table` وتُقرأ بـ `Db`.
- تبدأ الأعمال التي تُنجز معًا بـ `TenantDb::begin`، والباقي كما في صفحة [قاعدة البيانات](database.md).

## جداول مشتركة أم قواعد بيانات منفصلة

تختار مرة واحدة عند فتح التطبيق. واستعلاماتك هي نفسها في الطريقين.

| الطريق | متى |
| --- | --- |
| `Tenants::shared` | مؤسسات صغيرة كثيرة. قاعدة بيانات واحدة يسهل تثبيتها ونسخها الاحتياطي وتحديثها. |
| `Tenants::separate` | إذا أرادت المؤسسة أن تبقى بياناتها منفصلة أو كانت كبيرة جدًا. تُنسخ كل مؤسسة احتياطيًا وحدها، ويجري التحديث مؤسسة بعد أخرى. |

```rust
use turevia_db::{Db, Options, Result, Schema, Stop, TenantDb, Tenants};

fn tenants(common: &Db) -> Tenants {
    Tenants::separate(common, |tenant| {
        // رقم المؤسسة لا يتغير أبدًا، فيبقى ملفها نفسه ولو تغير عنوانها.
        let file = format!("data/{}.db", tenant.id());
        Ok(turevia_sqlite::open(file, Options::default()))
    })
}

// إذا تعذر تحديث مؤسسة تابعت الأخرى. وعند تشغيل الأمر من جديد تُحدَّث الباقية فقط.
async fn update_tables(tenants: &Tenants, schema: &Schema) -> std::result::Result<(), Stop> {
    for one in tenants.upgrade(schema).await? {
        let name = one.tenant.as_ref().map_or("-", |tenant| tenant.name());
        match one.done {
            Ok(moved) => println!("{name}: {} -> {}", moved.from, moved.to),
            Err(stop) => println!("{name}: {stop}"),
        }
    }
    Ok(())
}

// التطبيق الذي لا يريد فصل المؤسسات يستخدم الحزم نفسها بمؤسسة واحدة.
async fn single(common: &Db) -> Result<TenantDb> {
    Tenants::shared(common).only("Kuzey Ltd.").await
}
```

- مع قواعد البيانات المنفصلة لا تحفظ القاعدة المشتركة إلا قائمة المؤسسات. وينشئ قاعدة البيانات الفارغة من يقوم بالتثبيت، أما ملف SQLite فينشأ من تلقاء نفسه.
- استدعِ `upgrade` بعد إضافة مؤسسة بـ `add`، فتُنشأ جداول المؤسسة الجديدة.
- يبيّن `versions` أي مؤسسة على أي إصدار.
- الجدول المشترك الذي يرتبط به جدول المؤسسة يجب أن يكون في `Schema` نفسه. ومع القواعد المنفصلة تكون لكل مؤسسة نسخة منه.

## الطرق التي تفتح مؤسسة

لا يُوصل إلى سجلات المؤسسة إلا بثلاث طرق، ولا يمكن إضافة طريق إلى القائمة. ويُكتب كل فتح في السجل التقني.

| الطريق | أين |
| --- | --- |
| `Across::Address` | من عنوان الطلب، ومن شاشة الدخول |
| `Across::Record` | من سجل يحفظه الخادم، مثل الجلسة أو العمل المنتظر |
| `Across::Support` | حين ينظر من يقدم الدعم، ويُكتب من هو والسبب في السجل التقني، وفي [سجل التغييرات](audit.md) إن أردت |

- لا تستخدم مع `Across::Record` رقم مؤسسة جاء من الشاشة أو من الطلب، فقد يغيّر المستخدم الرقم ويفتح مؤسسة أخرى.
- معرفة المؤسسة من العنوان لا تعني أن الشخص يحق له العمل فيها. تحقق على حدة من أنه مستخدم في تلك المؤسسة.
- المؤسسة التي تُغلق بـ `set_open` لا يمكن الوصول إليها فورًا، وتعطي جواب مؤسسة لا وجود لها. تبقى سجلاتها، ويفتحها طريق الدعم.

## الأمر الذي تكتبه بنفسك

لا تستطيع الحزمة إضافة الشرط إلى أمر تكتبه بـ `Sql`. أنت تضع رقم المؤسسة بـ `tenant`، والأمر الذي لا يحمله لا يعمل.

```rust
use turevia_db::{Column, Result, Sql, TenantDb};

const CITY: Column<String> = Column::text("city", 60);
const COUNT: Column<i64> = Column::new("count");

async fn by_city(db: &TenantDb) -> Result<Vec<(String, i64)>> {
    // إذا جمعت عدة جداول فقارن العمود tenant_id في كل واحد منها.
    let sql = Sql::new("SELECT city, COUNT(*) AS count FROM customers WHERE tenant_id = ")
        .tenant()
        .text(" GROUP BY city ORDER BY city")
        .gives(&[&CITY, &COUNT]);
    let rows = db.read_sql(&sql).await?;
    Ok(rows.iter().map(|row| (row.get(&CITY), row.get(&COUNT))).collect())
}
```

## القائمة والطلب المكرر

يُنشأ `Listing` بجدول المؤسسة أيضًا، وتأخذ الجواب بـ `TenantDb`. اكتب `keys.tenant(&db)` لاستخدام مفاتيح الطلبات باسم المؤسسة. وإذا كانت المفاتيح في قاعدة البيانات فأنشئ جدول `turevia_server::tenant_schema()` أيضًا بـ `tenants.upgrade` في أمر التثبيت. وتُشرح هذه الأجزاء في صفحة [ربط الجدول والنموذج بالخادم](records.md).

```rust
use axum::http::HeaderMap;
use axum::response::Response;
use turevia_axum::{Fail, begin, commit};
use turevia_db::{Across, Column, Id, TenantTable, Tenants};
use turevia_server::{Keys, Reply};

const ID: Column<Id> = Column::new("id");
const ORDERS: TenantTable = TenantTable::new("orders", &[&ID]);

async fn add(
    tenants: Tenants,
    keys: Keys,
    headers: HeaderMap,
    body: String,
) -> Result<Response, Fail> {
    // الطلب الذي يأتي من kuzey.example.com يخص مؤسسة Kuzey.
    let host = headers.get("host").and_then(|host| host.to_str().ok());
    let address = host.and_then(|host| host.split('.').next()).unwrap_or_default();
    let db = tenants.open(Across::Address(address)).await?;
    // إذا جاء المفتاح نفسه في مؤسسة أخرى فلا يُعطى لها هذا الجواب.
    let slot = match begin(&keys.tenant(&db), "user-7", &headers, &body).await {
        Ok(slot) => slot,
        Err(response) => return Ok(response),
    };
    let id = Id::new();
    let mut work = db.begin().await?;
    work.run(&ORDERS.insert().set(&ID, id)).await?;
    let body = format!("{{\"id\":\"{id}\"}}");
    commit(slot, work, Reply { status: 201, body }).await
}
```
