# ربط الجدول والنموذج بالخادم

إذا كانت السجلات أكثر من أن تبقى كلها على الجهاز، طلب الجدول الصفحة المفتوحة من الخادم. يخرج سؤال جديد كلما تغير البحث أو المرشحات أو الترتيب أو الصفحة، وأثناء الكتابة يُرسل عند توقفها لا مع كل حرف. ويُفحص النموذج على الخادم مرة أخرى بالقواعد نفسها، ويظهر الخطأ الذي يجده الخادم تحت المربع الصحيح.

| الحزمة | ماذا تفعل |
| --- | --- |
| `turevia-api` | تكتب السؤال والجواب والنموذج وتقرؤها بالصورة نفسها في الطرفين |
| `turevia-server` | تجيب عن السؤال من قاعدة البيانات وتعرف الطلب المكرر |
| `turevia-axum` | تربط ذلك كله بخادم Axum |

تؤخذ حزم الخادم حاليًا من المستودع لا من crates.io، ويجب أن تأتي كلها من المكان نفسه:

```toml
[dependencies]
turevia-api = { git = "https://github.com/atifdag/turevia" }
turevia-axum = { git = "https://github.com/atifdag/turevia" }
turevia-data = { git = "https://github.com/atifdag/turevia" }
turevia-db = { git = "https://github.com/atifdag/turevia" }
turevia-form = { git = "https://github.com/atifdag/turevia" }
turevia-locale = { git = "https://github.com/atifdag/turevia" }
turevia-server = { git = "https://github.com/atifdag/turevia" }
turevia-sqlite = { git = "https://github.com/atifdag/turevia" }
turevia-validation = { git = "https://github.com/atifdag/turevia" }
axum = { version = "0.8", default-features = false, features = ["http1", "tokio"] }
tokio = { version = "1", features = ["macros", "net", "rt-multi-thread"] }
```

## التعريف المشترك

ضع الجدول والنموذج في حزمة يستخدمها الخادم والشاشة معًا. اسم هذه الحزمة في هذه الصفحة `shop`.

```rust
use turevia_data::{Column, Table};
use turevia_form::{Field, Form};
use turevia_locale::{Currency, Locale};
use turevia_validation::{Code, MoneyRule, TextRule};

// خطأ لا يعرفه إلا الخادم، واسمه واحد في الطرفين.
pub const NAME_TAKEN: Code = Code::Custom("name_taken");

// الجدول الذي على الشاشة. لا يقبل الخادم إلا الأعمدة المعلنة هنا.
pub fn customer_table() -> Table {
    Table::new([Column::text("name"), Column::money("limit", Currency::LIRA).filtered()])
}

// النموذج وقواعده. تشغّله الشاشة والخادم معًا.
pub fn customer_form(locale: Locale) -> Form {
    Form::new(
        locale,
        [
            Field::text_with("name", TextRule::new().min(3).max(60)).required(),
            Field::money("limit", MoneyRule::new(Currency::LIRA).min(0)),
        ],
    )
}
```

## الخادم

تشرح صفحة [قاعدة البيانات](database.md) كيف تُعرَّف الجداول.

```rust,no_run
use std::error::Error;
use std::time::Duration;

use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::Response;
use axum::{Router, middleware, routing::post};
use shop::{NAME_TAKEN, customer_form, customer_table};
use turevia_api::{read_form, read_query, write_answer};
use turevia_axum::{Fail, begin, commit, json, requests};
use turevia_data::{Cell, Row};
use turevia_db::{Column, Db, Id, Options, Schema, Table};
use turevia_locale::Locale;
use turevia_server::{Keys, Listing, Reply};
use turevia_validation::{Fault, Kind};

const ID: Column<Id> = Column::new("id");
const NAME: Column<String> = Column::text("name", 60).searched().sorted(Locale::TURKISH).unique();
const LIMIT: Column<Option<i64>> = Column::decimal("credit_limit", 2);
const CUSTOMERS: Table = Table::new("customers", &[&ID, &NAME, &LIMIT]);

#[derive(Clone)]
struct App {
    db: Db,
    keys: Keys,
    customers: Listing,
}

async fn list(State(app): State<App>, body: String) -> Result<Response, Fail> {
    let table = app.customers.table();
    // يُرفض العمود غير المعلن، والعمود الذي لا يُصفّى، والصفحة الكبيرة جدًا.
    let query = read_query(&body, table)?;
    let row = |row: &turevia_db::Row| {
        let cells = [Cell::from(row.get(&NAME)), Cell::from(row.get(&LIMIT))];
        Row::new(row.get(&ID).to_string(), cells)
    };
    let answer = app.customers.answer(&app.db, &query, row).await?;
    Ok(json(200, write_answer(&answer, table)))
}

async fn add(State(app): State<App>, headers: HeaderMap, body: String) -> Result<Response, Fail> {
    // إذا جاء الطلب نفسه من قبل فلا يُنفَّذ شيء، ويُرسل الرد الأول مرة أخرى.
    let slot = match begin(&app.keys, "", &headers, &body).await {
        Ok(slot) => slot,
        Err(response) => return Ok(response),
    };
    // تعمل قواعد النموذج هنا مرة أخرى، فيُفحص أيضًا الطلب الذي يتجاوز الشاشة.
    let values = read_form(&body, customer_form)?;
    let name = values.text("name").unwrap_or_default();
    let mut work = app.db.begin().await?;
    if work.first(&CUSTOMERS.select().filter(NAME.is(name))).await?.is_some() {
        // يعود الخطأ باسم الحقل ويظهر تحت ذلك المربع.
        let error = turevia_validation::Error::new(NAME_TAKEN);
        return Err(Fault::new(Kind::InvalidInput).field("name", error).into());
    }
    let id = Id::new();
    let row = CUSTOMERS.insert().set(&ID, id).set(&NAME, name).set(&LIMIT, values.number("limit"));
    work.run(&row).await?;
    // يُكتب السجل والرد معًا، فإذا تعذرت كتابة أحدهما لم يُكتب أي منهما.
    commit(slot, work, Reply { status: 201, body: format!("{{\"id\":\"{id}\"}}") }).await
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let db = turevia_sqlite::open("shop.db", Options::default());
    Schema::new("shop", &[&CUSTOMERS]).upgrade(&db).await?;
    // جدول مفاتيح الطلبات.
    turevia_server::schema().upgrade(&db).await?;
    let app = App {
        keys: Keys::database(&db, Duration::from_secs(24 * 60 * 60)),
        // الصلة بين عمود الشاشة وعمود قاعدة البيانات. تُعلن الصلة الناقصة أو الخاطئة عند البدء.
        customers: Listing::new(
            customer_table(),
            CUSTOMERS.select(),
            &[("name", &NAME), ("limit", &LIMIT)],
        ),
        db,
    };
    let routes = Router::new()
        .route("/customers", post(add))
        .route("/customers/list", post(list))
        // يعطي كل طلب رقمًا، ويكتبه في السجل، ويلتقط الخطأ غير المتوقع.
        .layer(middleware::from_fn(requests))
        .with_state(app);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8090").await?;
    axum::serve(listener, routes).await?;
    Ok(())
}
```

- يجري البحث في الأعمدة التي عليها `searched`. ويعمل الترتيب والتصفية في الأعمدة التي يسمح بها جدول الشاشة.
- تُعد السجلات المطابقة حتى 10,000 سجل. فإن زادت رأى المستخدم «10,000+» وتعطل زر «الصفحة الأخيرة». غيّر الحد بواسطة `count_to`، و`count_to(usize::MAX)` يعدّها كلها.
- إذا كان للمستخدم أن يرى بعض السجلات فقط فاستخدم `app.customers.only(filter)`. فلا يدخل القائمة ولا العدد إلا تلك السجلات.
- يحتفظ `Keys` بالمفتاح المدة التي تحددها. يكفي `Keys::memory` مع خادم واحد، وإذا تعددت الخوادم فاستخدم `Keys::database`. ويُعالج الطلب الذي لا يرسل مفتاحًا كالمعتاد.
- القيمة الثانية في `begin` هي صاحب الطلب. في تطبيق فيه تسجيل دخول أعطِ المعرّف القصير للمستخدم، كي لا يجلب مفتاح مستخدم رد مستخدم آخر.
- إذا لم تستخدم Axum فإن `read_query` و`write_answer` و`read_form` و`Listing` تعمل بالصورة نفسها مع مكتبة أخرى. وتفحص مفتاح الطلب بنفسك بواسطة `Keys::take`.

## الويب

```rust
use gloo_net::http::Request;
use leptos::prelude::*;
use shop::{NAME_TAKEN, ShopTexts, customer_table};
use turevia::data::{Answer, Query, Remote};
use turevia::validation::Fault;
use turevia::web::{ExportRecords, FilterBar, Records, TableView, text, use_locale};
use turevia_api::{Own, read_answer, read_fault, write_query};

const OWN: Own<'_> = Own { kinds: &[], codes: &[NAME_TAKEN] };

// ترسل سؤال الجدول وتقرأ الجواب.
async fn customers(query: Query) -> Result<Answer, Fault> {
    // إذا لم يأتِ رد فالحالة صفر، ويرى المستخدم زر «إعادة المحاولة».
    let lost = |_| read_fault(0, "", OWN);
    let request = Request::post("/customers/list").body(write_query(&query)).map_err(lost)?;
    let response = request.send().await.map_err(lost)?;
    let (status, body) = (response.status(), response.text().await.map_err(lost)?);
    if response.ok() { read_answer(&body, &customer_table()) } else { Err(read_fault(status, &body, OWN)) }
}

#[component]
fn Customers() -> impl IntoView {
    let locale = use_locale();
    let table = RwSignal::new(customer_table());
    // يطلب الصفحة الأولى، ثم يسأل من جديد كلما تغير البحث أو المرشحات أو الترتيب أو الصفحة.
    let records = Records::new(table, Remote::new(), customers);
    let title = text(|t: &ShopTexts| t.customers);
    let heading = move |column| {
        let texts = ShopTexts::of(&locale.get());
        if column == "limit" { texts.price } else { texts.customers }.to_owned()
    };
    view! {
        <FilterBar table heading />
        <TableView label=title table records heading>
            // يطلب من الخادم كل السجلات التي تمر من المرشحات ويكتبها في ملف.
            <ExportRecords title records heading />
        </TableView>
    }
}
```

- يبهت الجدول أثناء التحميل، وإذا جاء خطأ حلّت جملته وزر «إعادة المحاولة» مكان المحتوى.
- لزر «عرض المزيد» بدل أزرار الصفحات أعطِ `Remote::growing()`.
- يطلب `ExportRecords` خمسين ألف سجل على الأكثر، وتغيّر الحد بواسطة `most`. وإذا تجاوز العدد الحد قيل للمستخدم إن الملف غير كامل.

قد يتكرر طلب الحفظ عند انقطاع الاتصال. وبفضل مفتاح الطلب لا يضيف الخادم السجل نفسه مرتين:

```rust
use gloo_net::http::Request;
use leptos::prelude::*;
use leptos::task::spawn_local;
use shop::{NAME_TAKEN, ShopTexts, customer_form};
use turevia::messages::Words;
use turevia::validation::{Error, Fault};
use turevia::web::{
    Actions, Button, FormField, FormView, Notice, Records, text, use_locale, use_notices,
};
use turevia_api::{Own, REQUEST_KEY, new_request_key, read_fault, write_form};

const OWN: Own<'_> = Own { kinds: &[], codes: &[NAME_TAKEN] };

async fn add(body: String, key: String) -> Result<(), Fault> {
    let lost = |_| read_fault(0, "", OWN);
    let request = Request::post("/customers").header(REQUEST_KEY, &key).body(body).map_err(lost)?;
    let response = request.send().await.map_err(lost)?;
    let (status, body) = (response.status(), response.text().await.map_err(lost)?);
    if response.ok() { Ok(()) } else { Err(read_fault(status, &body, OWN)) }
}

#[component]
fn AddCustomer(records: Records) -> impl IntoView {
    let (locale, notices) = (use_locale(), use_notices());
    let form = RwSignal::new(customer_form(locale.get_untracked()));
    // آخر القيم المرسلة ومفتاحها. إذا أُرسلت القيم نفسها مرة أخرى لم يتغير المفتاح.
    let sent = StoredValue::new((String::new(), String::new()));
    let save = move |_| {
        let body = form.with_untracked(write_form);
        if sent.with_value(|(last, _)| *last != body) {
            sent.set_value((body, new_request_key()));
        }
        let (body, key) = sent.get_value();
        spawn_local(async move {
            match add(body, key).await {
                Ok(()) => {
                    form.update(|form| form.finish(true));
                    // تُطلب الصفحة المفتوحة من جديد ليظهر السجل الجديد في القائمة.
                    records.reload();
                }
                // تُكتب أخطاء الحقول تحت المربعات، ويظهر ما سواها في إشعار.
                Err(fault) => {
                    if form.try_update(|form| form.receive(&fault)) == Some(false) {
                        notices.show(Notice::fault(&fault, &locale.get_untracked()));
                    }
                }
            }
        });
    };
    // جملة خطأ التطبيق الخاص به، بلغة المستخدم.
    let explain = move |error: Error| {
        (error.code == NAME_TAKEN).then(|| ShopTexts::of(&locale.get()).name_taken.to_owned())
    };
    view! {
        <FormView id="customer" form on_submit=save explain>
            <FormField name="name" label=text(|w: &Words| w.full_name) />
            <FormField name="limit" label=text(|t: &ShopTexts| t.price) />
            <Actions>
                <Button label=text(|w: &Words| w.save) submit=true />
            </Actions>
        </FormView>
    }
}
```

## سطح المكتب

```rust
use iced::{Element, Task};
use shop::{ShopTexts, customer_table};
use turevia::data::{Answer, Ask, Query, Remote, Table};
use turevia::desktop::{FilterBar, TableView, Ui, ask_records};
use turevia::validation::Fault;
use turevia_api::{Own, read_answer, read_fault, write_query};

// ترسل الطلب بمكتبة HTTP التي تستخدمها، وإذا لم يأتِ رد فالحالة صفر.
async fn post(path: &str, body: String) -> (u16, String) {
    let _ = (path, body);
    (0, String::new())
}

async fn customers(query: Query) -> Result<Answer, Fault> {
    let (status, body) = post("/customers/list", write_query(&query)).await;
    if status == 200 {
        read_answer(&body, &customer_table())
    } else {
        Err(read_fault(status, &body, Own::default()))
    }
}

#[derive(Clone)]
enum Message {
    Table(Box<Table>),
    Answer(Box<(Ask, Result<Answer, Fault>)>),
    Retry,
    More,
}

struct Customers {
    table: Table,
    remote: Remote,
}

impl Customers {
    fn new() -> (Self, Task<Message>) {
        let mut own = Self { table: customer_table(), remote: Remote::new() };
        // تُطلب الصفحة الأولى عند فتح الشاشة.
        let ask = own.remote.ask(&own.table);
        (own, send(ask))
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        // قد تعطي كل خطوة سؤالًا جديدًا للخادم، فإن لم تعطِ فلا يُنفَّذ شيء.
        let ask = match message {
            Message::Table(table) => {
                self.table = *table;
                self.remote.ask(&self.table)
            }
            Message::Answer(answer) => {
                let (ask, answer) = *answer;
                self.remote.receive(&mut self.table, &ask, answer)
            }
            Message::Retry => self.remote.retry(),
            Message::More => self.remote.load_more(),
        };
        send(ask)
    }

    fn view(&self, ui: &Ui) -> Element<'_, Message> {
        let texts = ShopTexts::of(&ui.locale);
        let heading = move |column: &str| {
            if column == "limit" { texts.price } else { texts.customers }.to_owned()
        };
        let change = |table| Message::Table(Box::new(table));
        let rows = self.remote.rows();
        let filters = FilterBar::new(ui, &self.table, heading, change);
        let table = TableView::new(ui, texts.customers, &self.table, rows, heading, change)
            // من هنا يأتي الانتظار والخطأ وزر «إعادة المحاولة» وأزرار الصفحات.
            .remote(&self.remote, Message::Retry, Message::More);
        ui.column(vec![filters.into(), table.into()]).into()
    }
}

fn send(ask: Option<Ask>) -> Task<Message> {
    ask_records(ask, customers).map(|answer| Message::Answer(Box::new(answer)))
}
```

- لكتابة كل السجلات في ملف اطلبها كلها بواسطة `all_records` وجهّز التقرير بواسطة `Report::of_answer`.
- إذا كان نص السجلات يتغير مع اللغة فاطلبها من جديد بواسطة `remote.reload(&table)`.

## Android وiPhone

يخرج السؤال من قسم Rust، والشاشة تنتظر وتعرض الخطأ وتقلب الصفحات:

```rust,ignore
// src/lib.rs
use std::sync::Arc;

use shop::{NAME_TAKEN, ShopTexts, customer_form, customer_table};
use turevia::data::{Query, Remote};
use turevia_api::{Own, read_answer, read_fault, write_query};
use turevia_mobile::{Language, PhoneForm, PhoneTable};

#[uniffi::export]
pub fn basket_table(language: &Language) -> Arc<PhoneTable> {
    // `post` دالتك التي ترسل الطلب وتنتظر الرد، وتستدعيها الشاشة في الخلفية.
    let fetch = |query: Query| {
        let (status, body) = post("/customers/list", write_query(&query));
        if status == 200 {
            read_answer(&body, &customer_table())
        } else {
            Err(read_fault(status, &body, Own::default()))
        }
    };
    let table = PhoneTable::new(customer_table(), language.locale(), |column, locale| {
        let texts = ShopTexts::of(locale);
        if column == "limit" { texts.price } else { texts.customers }
    });
    Arc::new(table.from_server(Remote::new(), fetch))
}

#[uniffi::export]
pub fn join_form(language: &Language) -> Arc<PhoneForm> {
    // جملة خطأ التطبيق الخاص به، بلغة المستخدم.
    let form = PhoneForm::new(customer_form(language.locale())).explain(|error, locale| {
        (error.code == NAME_TAKEN).then(|| ShopTexts::of(locale).name_taken.to_owned())
    });
    Arc::new(form)
}
```

```kotlin
package com.example.shop

import androidx.compose.runtime.Composable
import io.github.atifdag.turevia.Turevia
import io.github.atifdag.turevia.TureviaButton
import io.github.atifdag.turevia.TureviaExport
import io.github.atifdag.turevia.TureviaFilterBar
import io.github.atifdag.turevia.TureviaTableView
import io.github.atifdag.turevia.rememberTureviaTable

@Composable
fun Customers(texts: ShopTexts) {
    // تُطلب الصفحات من تلقاء نفسها عند فتح الشاشة وأثناء البحث.
    val table = rememberTureviaTable(::basketTable)
    TureviaFilterBar(table)
    TureviaTableView(
        texts.basket,
        table,
        // يطلب من الخادم كل السجلات التي تمر من المرشحات ويكتبها في ملف.
        tools = { TureviaExport(texts.basket, table) },
    )
    // استدعِ هذا أيضًا بعد إضافة سجل أو حذفه.
    TureviaButton(Turevia.words.retry, { table.reload() })
}
```

```swift
import SwiftUI
import Turevia

struct Customers: View {
    @Environment(\.turevia) private var turevia
    // تُطلب الصفحات من تلقاء نفسها عند فتح الشاشة وأثناء البحث.
    @State private var table = TureviaTable { basketTable(language: $0) }
    let texts: ShopTexts

    var body: some View {
        TureviaFilterBar(table)
        // يطلب من الخادم كل السجلات التي تمر من المرشحات ويكتبها في ملف.
        TureviaTableView(
            texts.basket, table: table,
            tools: { TureviaExport(texts.basket, table: table) }
        )
        // استدعِ هذا أيضًا بعد إضافة سجل أو حذفه.
        TureviaButton(turevia.words.retry) { table.reload() }
    }
}
```

- تعمل `reload` و`retry` و`loadMore` في الخلفية فلا تتجمد الشاشة.
- إرسال النموذج كما في صفحة [إدارة الأخطاء](faults.md). وفي Rust يعطي `form.with(|form| write_form(form))` نص النموذج.

## مثال يعمل

يقوم `src/examples/records` في المستودع بكل ما في هذه الصفحة: يحفظ 12,500 عميل في SQLite ويعرضهم ويضيف ويعدل ويحذف. شغّل الخادم أولًا في مجلد `src`، ثم الشاشة في مجلد `src/examples/records/web`:

```bash
cargo run -p records-server -- customers.db
```

```bash
trunk serve
```

يُفتح المثال بتسجيل الدخول: البريد `ada@example.com` وكلمة المرور `mavi kedi dokuz tepe`. يُكتب رابط كلمة المرور المنسية في نافذة الخادم بدل إرساله بالبريد.
