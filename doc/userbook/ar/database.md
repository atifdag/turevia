# قاعدة البيانات

يعرَّف الجدول مرة واحدة في الشيفرة. تُبنى الاستعلامات بهذا التعريف وتعطي النتيجة نفسها على PostgreSQL وSQL Server وSQLite. لا تكتب الاستعلام نصًا، ولا توضع القيمة التي كتبها المستخدم داخل الأمر أبدًا، بل ترسل منفصلة.

تؤخذ الحزم حاليًا من المستودع لا من crates.io، ويجب أن تأتي كلها من المكان نفسه. أضف حزمة قاعدة البيانات التي ستستخدمها فقط:

```toml
[dependencies]
turevia-db = { git = "https://github.com/atifdag/turevia" }
turevia-locale = { git = "https://github.com/atifdag/turevia" }
turevia-sqlite = { git = "https://github.com/atifdag/turevia" }
turevia-postgres = { git = "https://github.com/atifdag/turevia" }
turevia-sqlserver = { git = "https://github.com/atifdag/turevia" }
```

## تعريف جدول وإضافة السجلات وعرضها

```rust
use turevia_config::{Reader, Secret, Setting};
use turevia_db::{Address, Column, Db, Fixed, Id, Options, Result, Schema, Table};
use turevia_locale::Locale;

// العمود الأول هو رقم السجل، والتطبيق هو من ينشئ الرقم.
const ID: Column<Id> = Column::new("id");
// اسم يمكن البحث فيه ويرتب بالأبجدية العربية.
const NAME: Column<String> = Column::text("name", 120).searched().sorted(Locale::ARABIC);
const EMAIL: Column<Option<String>> = Column::text("email", 200).unique();
// يحفظ المبلغ بأصغر وحدة: يكتب 1250 للمبلغ 12.50.
const BALANCE: Column<i64> = Column::decimal("balance", 2).default(Fixed::Number(0));
// يزيد واحدًا كلما تغير السجل.
const VERSION: Column<i64> = Column::version("version");
const CUSTOMERS: Table = Table::new("customers", &[&ID, &NAME, &EMAIL, &BALANCE, &VERSION]);

const DATABASE: Setting<Secret> = Setting::new("database.address", "عنوان قاعدة البيانات.")
    .default("sqlite:shop.db");

fn open(text: &str) -> std::result::Result<Db, Box<dyn std::error::Error>> {
    let options = Options::default();
    // تختار قاعدة البيانات عند التثبيت ويبقى الباقي كما هو.
    Ok(match text.split_once(':') {
        Some(("sqlite", file)) => turevia_sqlite::open(file, options),
        Some(("postgres", _)) => {
            let address = Address::parse(text, turevia_postgres::PORT)?;
            turevia_postgres::open(&address, options)?
        }
        _ => {
            let address = Address::parse(text, turevia_sqlserver::PORT)?;
            turevia_sqlserver::open(&address, options)?
        }
    })
}

async fn add(db: &Db, name: &str, email: &str) -> Result<Id> {
    let id = Id::new();
    // يفحص الطول والإلزام قبل الوصول إلى قاعدة البيانات.
    let row = CUSTOMERS.insert().set(&ID, id).set(&NAME, name).set(&EMAIL, email.to_owned());
    db.run(&row).await?;
    Ok(id)
}

async fn list(db: &Db, searched: &str, page: u64) -> Result<(u64, Vec<String>)> {
    let found = CUSTOMERS.select().filter(CUSTOMERS.search(searched));
    let total = db.count(&found).await?;
    let rows = db.read(&found.up(&NAME).page(page, 20)).await?;
    Ok((total, rows.iter().map(|row| row.get(&NAME)).collect()))
}

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let config = Reader::new(&[&DATABASE]).environment("SHOP").read()?;
    let _real = open(config.get(&DATABASE).reveal())?;
    // يعمل هذا المثال بقاعدة بيانات في الذاكرة.
    let db = turevia_sqlite::memory();
    Schema::new("shop", &[&CUSTOMERS]).upgrade(&db).await?;

    add(&db, "أحمد العلي", "a@example.com").await?;
    add(&db, "سارة حسن", "b@example.com").await?;
    assert_eq!(list(&db, "أحمد", 1).await?, (1, vec!["أحمد العلي".to_owned()]));
    Ok(())
}
```

- يتيح `searched` البحث في العمود دون التفريق بين الحروف الكبيرة والصغيرة. ويرتب `sorted` العمود بأبجدية اللغة التي تعطيها. يُحفظ لكل منهما عمود مساعد بجانب العمود، وتملؤه الحزمة بنفسها.
- تأتي القيم الفارغة في النهاية في الاتجاهين. والجدول على الشاشة يرتب بالطريقة نفسها.
- عندما تعطي `page` يُكمَّل الترتيب دائمًا، فلا يضيع سجل بين الصفحات.
- في القائمة الكبيرة جدًا يتوقف `count_to(&query, 10_000)` عن العد عند 10000، فتعرض على الشاشة “أكثر من 10000”.
- تُكتب الشروط بـ `is` و`less` و`at_least` و`is_one_of` و`is_empty` و`holds` و`starts_with`، وتُجمع بـ `and` و`or` و`not`.
- إذا لم تكف الاستعلامات الجاهزة فاكتب أمرك بـ `Sql`. نص الأمر ثابت في الشيفرة، ويضيف `value` القيم. لا تغيّر بهذه الطريقة عمودًا يُبحث فيه أو يُرتب، لأن أعمدته المساعدة ستبقى قديمة.

## الأخطاء

يُصنف خطأ قاعدة البيانات ضمن [أنواع الأخطاء المشتركة](faults.md) ويحوَّل إلى `Fault`:

| ما حدث | النوع |
| --- | --- |
| القيمة التي يجب ألا تتكرر موجودة من قبل | `AlreadyExists`، ويذكر `column_name` العمود المتكرر |
| سجلات أخرى تستخدم السجل المراد حذفه | `InUse` |
| السجل أو السجل المرتبط به غير موجود | `NotFound` |
| غيّر شخص آخر في هذه الأثناء السجل المكتوب مع `version` | `ChangedByOther` |
| القيمة لا تناسب العمود | `InvalidInput` |
| انقطع الاتصال أو قاعدة البيانات مشغولة أو انتهت المدة | `Temporary`، ويمكن إعادة المحاولة |

يستخدم `update` و`delete` لتغيير سجل واحد، ويعطيان خطأ إذا لم يوجد. ولكل السجلات التي تطابق الشرط يستخدم `update_all` و`delete_all`.

## الأعمال التي تتم معًا

إما أن تُكتب كلها أو لا يُكتب منها شيء:

```rust
use turevia_db::{Column, Db, Filter, Id, Result, Table};

const ID: Column<Id> = Column::new("id");
const BALANCE: Column<i64> = Column::decimal("balance", 2);
const ACCOUNTS: Table = Table::new("accounts", &[&ID, &BALANCE]);

async fn pay(db: &Db, from: Id, to: Id, amount: i64) -> Result<()> {
    let mut work = db.begin().await?;
    // إذا لم يكف الرصيد فلن يوجد سجل ويتوقف العمل هنا.
    let enough = Filter::all([ID.is(from), BALANCE.at_least(amount)]);
    work.run(&ACCOUNTS.update(enough).add(&BALANCE, -amount)).await?;
    work.run(&ACCOUNTS.update(ID.is(to)).add(&BALANCE, amount)).await?;
    // إذا توقف العمل قبل هذا السطر فلن يكتب شيء.
    work.commit().await
}
```

إذا فشل أمر في الوسط فلا تعمل الأوامر التالية أيضًا، ويعيد `commit` خطأ. ويضيف `insert_all` سجلات كثيرة معًا.

## تغيير الجدول في إصدار جديد

لا تحذف التعريف وتكتبه من جديد، بل تضيف الإصدار الذي جاء فيه التغيير. `since` هو الإصدار الذي أضيف فيه العمود، و`until` هو الإصدار الذي أزيل فيه. إصدار الجداول هو أكبر رقم في التعريفات.

```rust
use turevia_db::{Column, Db, Id, Schema, Sql, Stop, Table};

const ID: Column<Id> = Column::new("id");
const NAME: Column<String> = Column::text("name", 120);
// يزال في الإصدار الثالث.
const PHONE: Column<Option<String>> = Column::text("phone", 20).until(3);
// يضاف في الإصدار الثاني.
const MOBILE: Column<Option<String>> = Column::text("mobile", 20).since(2);
const CUSTOMERS: Table = Table::new("customers", &[&ID, &NAME, &PHONE, &MOBILE]);

fn schema() -> Schema {
    Schema::new("shop", &[&CUSTOMERS]).step(2, |work| {
        Box::pin(async move {
            // تنقل المعلومة القديمة قبل إزالة العمود القديم.
            let copy = Sql::new("UPDATE customers SET mobile = phone");
            work.run_sql(&copy).await.map(|_| ())
        })
    })
}

// يستدعى فقط من أمر يشغله المدير.
async fn update_tables(db: &Db) -> Result<(), Stop> {
    let moved = schema().upgrade(db).await?;
    println!("{} -> {}", moved.from, moved.to);
    Ok(())
}

// يستدعى عند فتح التطبيق، ولا يفتح التطبيق إذا اختلف الإصدار.
async fn start(db: &Db) -> Result<(), Stop> {
    schema().check(db).await
}
```

- كل إصدار إما أن يُكتب كاملًا أو يُلغى. إذا توقف في المنتصف فشغّل الأمر مرة أخرى، وسيتابع من الإصدار الذي توقف عنده.
- لا يبدأ تحديث ثانٍ في الوقت نفسه، بل يتوقف دون أن يغير شيئًا.
- يخبر `Stop::text` من يقوم بالتثبيت بما عليه فعله بثلاث لغات.
- أعط `default` للعمود الإلزامي الذي يضاف لاحقًا، فتأخذ السجلات القديمة هذه القيمة.
- لا تغيّر تعريف إصدار نشرته، بل أضف إصدارًا جديدًا. يمر العملاء القدامى بتلك الإصدارات واحدًا بعد الآخر.
- خذ نسخة احتياطية قبل التحديث.

## أي قاعدة بيانات

| الحزمة | متى |
| --- | --- |
| `turevia-sqlite` | تطبيق يعمل على حاسوب واحد، والتثبيت الصغير، والاختبار. لا تحتاج إلى خادم منفصل، والبيانات في ملف واحد. |
| `turevia-postgres` | تطبيق يكتب فيه عدة مستخدمين أو خوادم |
| `turevia-sqlserver` | إذا كانت المؤسسة تستخدم SQL Server من قبل |

- عنوان الخادم على شكل `postgres://user:password@host/database`، ويبدأ مع SQL Server بـ `sqlserver://`. وتُكتب `@` في كلمة المرور `%40`.
- الاتصال بخادم على حاسوب آخر مشفر. إذا كان للمؤسسة شهادتها الخاصة فأضف `?ca=/path/root.pem` إلى نهاية العنوان. ولا توقف التشفير بـ `?tls=off` إلا في شبكة تثق بها.
- في SQL Server فعّل إعداد `READ_COMMITTED_SNAPSHOT` لقاعدة البيانات كي لا ينتظر القراء من يكتبون.
- يتغير عدد الاتصالات ومدد الانتظار بـ `Options`. ويدخل الأمر الذي يطول في السجل التقني تحذيرًا، ولا تُكتب القيم التي فيه.
- لقاعدة بيانات أخرى اكتب الأنواع `Driver` و`Connection` و`Dialect` ومررها بالاختبارات المشتركة في الخاصية `suite`.
