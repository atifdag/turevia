# اختبار التطبيق

تعطي `turevia-testing` أدوات تسهل كتابة الاختبارات: بيانات مختلقة، وقاعدة بيانات مؤقتة، وساعة تُحرَّك باليد، وصندوق رسائل وهمي، وشاشة سطح مكتب تُفتح في الذاكرة. لا تدخل في التطبيق، بل تستخدم في الاختبار فقط.

```toml
[dev-dependencies]
turevia-testing = { git = "https://github.com/atifdag/turevia", features = ["database", "desktop"] }
```

## بيانات مختلقة وقاعدة بيانات مؤقتة

```rust
use turevia_db::{Column, Id, Result, Schema, Table};
use turevia_locale::{Currency, Locale};
use turevia_testing::{Samples, TestDatabase};

const ID: Column<Id> = Column::new("id");
const NAME: Column<String> = Column::text("name", 120).searched();
const PHONE: Column<String> = Column::text("phone", 20);
const LIMIT: Column<i64> = Column::decimal("credit_limit", 2);
const CUSTOMERS: Table = Table::new("customers", &[&ID, &NAME, &PHONE, &LIMIT]);

#[tokio::main]
async fn main() -> Result<()> {
    // يفتح كل اختبار قاعدة بيانات فارغة خاصة به، فلا تؤثر الاختبارات بعضها في بعض.
    let db = TestDatabase::memory(&Schema::new("shop", &[&CUSTOMERS])).await;
    // قيمة البداية نفسها تعطي البيانات نفسها دائمًا.
    let mut samples = Samples::new(7, Locale::ARABIC);
    let rows: Vec<_> = (0..200)
        .map(|_| {
            let person = samples.person();
            let limit = samples.money(100_000, 5_000_000, Currency::DOLLAR);
            CUSTOMERS
                .insert()
                .set(&ID, Id::new())
                .set(&NAME, person.name)
                .set(&PHONE, person.phone)
                .set(&LIMIT, limit.value)
        })
        .collect();
    db.insert_all(&rows).await?;
    assert_eq!(db.count(&CUSTOMERS.select()).await?, 200);
    Ok(())
}
```

- ينشئ `Samples` أشخاصًا ومؤسسات وعناوين وهواتف وأرقام IBAN وأرقام الهوية والضريبة التركية ولوحات المركبات ومبالغ وتواريخ ومنتجات وملاحظات. القيم بثلاث لغات وتجتاز قواعد النموذج.
- الأرقام مختلقة لكن خانات التحقق فيها صحيحة، فقد يطابق أحدها رقمًا حقيقيًا بالمصادفة. لا ترسل رسائل إلى الهواتف المنشأة.
- يمكنك استخدام البيانات نفسها لعرض التطبيق على الآخرين.
- مع الخاصيتين `postgres` و`sqlserver` ينشئ `TestDatabase::server` قاعدة بيانات فارغة على الخادم الذي تعطيه ويحذفها عند انتهاء الاختبار. لا تعط عنوان قاعدة بيانات عميل، واستخدم خادمًا مخصصًا للاختبار فقط.

## الساعة والرسائل

يُختبر الرمز الذي تنتهي مدته والجلسة التي تغلق والعمل المجدول دون انتظار:

```rust
use std::time::Duration;
use turevia_db::{Clock, Stamp};
use turevia_testing::{Outbox, clock};

// تأخذ الشيفرة الساعة من الخارج، ويعطى في التطبيق `Clock::system()`.
fn is_valid(clock: &Clock, sent: Stamp) -> bool {
    clock.now() < sent.after(Duration::from_secs(5 * 60))
}

fn main() {
    let (clock, outbox) = (clock(), Outbox::new());
    let sent = clock.now();
    outbox.sms("+905000000000", "رمز الدخول: 482913");

    // يقرأ الرمز من الرسالة في الصندوق الوهمي.
    let message = outbox.last("+905000000000").expect("يجب أن تكون الرسالة قد أرسلت");
    assert_eq!(message.code(), Some("482913"));

    // يمر الوقت دون انتظار.
    clock.advance(Duration::from_secs(4 * 60));
    assert!(is_valid(&clock, sent));
    clock.advance(Duration::from_secs(60));
    assert!(!is_valid(&clock, sent));
}
```

## شاشة سطح المكتب

تُفتح الشاشة في الذاكرة، فلا تظهر نافذة ولا تلزم بطاقة رسوم:

```rust
use iced::Element;
use turevia::desktop::{Button, Ui};
use turevia_testing::desktop::{App, Role};

#[derive(Default)]
struct Cart {
    count: u32,
}

#[derive(Clone)]
struct Add;

fn view<'a>(ui: &Ui, cart: &'a Cart) -> Element<'a, Add> {
    Button::new(ui, format!("إضافة ({})", cart.count)).on_press(Add).into()
}

fn main() {
    let mut app = App::new((400.0, 200.0), Cart::default(), view, |cart, Add| cart.count += 1);
    // يعثر على الزر بالاسم الذي يقرؤه قارئ الشاشة وينقر بالفأرة.
    app.press_on(Role::Button, "إضافة (0)");
    assert_eq!(app.shown.count, 1);
    assert!(app.has(Role::Button, "إضافة (1)"));
    // لم يبق على الشاشة زر أو مربع بلا اسم.
    assert!(app.unnamed().is_empty());
}
```

- يكتب `write` نصًا، ويضغط `key` مفتاحًا، وينتقل `tab` إلى العنصر التالي، ويذهب `go` بمفتاح Tab إلى العنصر الذي يُعطى اسمه.
- يعطي `node` العنصر نفسه، ومنه تُعرف قيمته وهل هو مختار.
- غيّر اللغة بـ `app.locale` واختبر التخطيط من اليمين إلى اليسار أيضًا.

## الويب والهاتف

تحمل أجزاء Turevia على الويب النوع والاسم الصحيحين، فاختبر الصفحة بـ [Playwright](https://playwright.dev) بالأسماء التي يراها المستخدم:

```js
import { expect, test } from "playwright/test";

test("يضاف سجل", async ({ page }) => {
  await page.goto("/");
  await page.getByLabel("البريد الإلكتروني").fill("a@example.com");
  await page.getByRole("button", { name: "حفظ" }).click();
  // يقال الإشعار لقارئ الشاشة أيضًا.
  await expect(page.getByRole("status")).toContainText("تم الحفظ");
});
```

الزر الذي يُضغط قبل أن تصبح الصفحة جاهزة للمفاتيح لا يعمل، فانتظر في الصفحة المعدة على الخادم علامة تدل على أن التطبيق قد فُتح. ويستخدم البحث `onNodeWithText` و`onNodeWithContentDescription` في Compose على Android و`buttons["حفظ"]` في XCTest على iPhone الأسماء نفسها.
