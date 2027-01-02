# Tabloyu ve formu sunucuya bağlamak

Kayıtların hepsi cihazda duramayacak kadar çoksa tablo, açık sayfayı sunucudan ister. Arama, filtre, sıralama ve sayfa değiştikçe yeni soru gider; kullanıcı yazarken her harfte değil, yazma durunca sorulur. Form da sunucuda aynı kurallarla yeniden denetlenir ve sunucunun bulduğu hata doğru kutunun altında görünür.

| Paket | Ne yapar |
| --- | --- |
| `turevia-api` | Soruyu, yanıtı ve formu iki uçta aynı biçimde yazar ve okur |
| `turevia-server` | Soruyu veritabanından yanıtlar, yinelenen isteği tanır |
| `turevia-axum` | Bunları Axum sunucusuna bağlar |

Sunucu paketleri şimdilik crates.io yerine depodan alınır ve hepsi aynı yerden gelmelidir:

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

## Ortak tanım

Tabloyu ve formu sunucunun da ekranın da kullandığı bir pakete koyun. Bu sayfada paketin adı `shop`'tur.

```rust
use turevia_data::{Column, Table};
use turevia_form::{Field, Form};
use turevia_locale::{Currency, Locale};
use turevia_validation::{Code, MoneyRule, TextRule};

// Yalnız sunucunun bilebildiği hata; adı iki uçta da aynıdır.
pub const NAME_TAKEN: Code = Code::Custom("name_taken");

// Ekrandaki tablo. Sunucu yalnız burada bildirilen sütunları kabul eder.
pub fn customer_table() -> Table {
    Table::new([Column::text("name"), Column::money("limit", Currency::LIRA).filtered()])
}

// Form ve kuralları. Ekran da sunucu da bunu çalıştırır.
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

## Sunucu

Tabloların tanımı [Veritabanı](database.md) sayfasında anlatılır.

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
    // Bildirilmeyen sütun, süzülemeyen sütun ve çok büyük sayfa reddedilir.
    let query = read_query(&body, table)?;
    let row = |row: &turevia_db::Row| {
        let cells = [Cell::from(row.get(&NAME)), Cell::from(row.get(&LIMIT))];
        Row::new(row.get(&ID).to_string(), cells)
    };
    let answer = app.customers.answer(&app.db, &query, row).await?;
    Ok(json(200, write_answer(&answer, table)))
}

async fn add(State(app): State<App>, headers: HeaderMap, body: String) -> Result<Response, Fail> {
    // Aynı istek ikinci kez geldiyse iş yapılmaz, ilk yanıt yeniden gönderilir.
    let slot = match begin(&app.keys, "", &headers, &body).await {
        Ok(slot) => slot,
        Err(response) => return Ok(response),
    };
    // Formun kuralları burada yeniden çalışır; ekranı atlayan istek de denetlenir.
    let values = read_form(&body, customer_form)?;
    let name = values.text("name").unwrap_or_default();
    let mut work = app.db.begin().await?;
    if work.first(&CUSTOMERS.select().filter(NAME.is(name))).await?.is_some() {
        // Hata alanın adıyla döner ve o kutunun altında görünür.
        let error = turevia_validation::Error::new(NAME_TAKEN);
        return Err(Fault::new(Kind::InvalidInput).field("name", error).into());
    }
    let id = Id::new();
    let row = CUSTOMERS.insert().set(&ID, id).set(&NAME, name).set(&LIMIT, values.number("limit"));
    work.run(&row).await?;
    // Kayıt ile isteğin yanıtı birlikte yazılır; biri yazılamazsa ikisi de yazılmaz.
    commit(slot, work, Reply { status: 201, body: format!("{{\"id\":\"{id}\"}}") }).await
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let db = turevia_sqlite::open("shop.db", Options::default());
    Schema::new("shop", &[&CUSTOMERS]).upgrade(&db).await?;
    // İstek anahtarlarının tablosu.
    turevia_server::schema().upgrade(&db).await?;
    let app = App {
        keys: Keys::database(&db, Duration::from_secs(24 * 60 * 60)),
        // Ekrandaki sütun ile veritabanındaki sütunun bağı. Eksik veya yanlış bağ açılışta söylenir.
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
        // Her isteğe numara verir, günlüğe yazar ve beklenmeyen hatayı yakalar.
        .layer(middleware::from_fn(requests))
        .with_state(app);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8090").await?;
    axum::serve(listener, routes).await?;
    Ok(())
}
```

- Arama, `searched` olan sütunlarda yapılır. Sıralama ve filtre, ekrandaki tablonun izin verdiği sütunlarda çalışır.
- Soruya uyan kayıtlar en çok 10.000'e kadar sayılır. Daha çoksa kullanıcı “10.000+” görür ve “Son sayfa” düğmesi kapanır. Sınırı `count_to` ile değiştirirsiniz; `count_to(usize::MAX)` hepsini saydırır.
- Kullanıcının yalnız bazı kayıtları görmesi gerekiyorsa `app.customers.only(filtre)` kullanın. Listeye de sayıya da yalnız o kayıtlar girer.
- `Keys` anahtarı verdiğiniz süre boyunca tutar. Tek sunucuda `Keys::memory` yeter; birden çok sunucu varsa `Keys::database` kullanın. Anahtar göndermeyen istek olağan biçimde işlenir.
- `begin` işlevinin ikinci değeri isteğin sahibidir. Girişli uygulamada kullanıcının kısa adını verin; böylece bir kullanıcının anahtarı başkasının yanıtını getirmez.
- Axum kullanmıyorsanız `read_query`, `write_answer`, `read_form` ve `Listing` başka kütüphanede de aynı biçimde çalışır. İstek anahtarını `Keys::take` ile siz yoklarsınız.

## Web

```rust
use gloo_net::http::Request;
use leptos::prelude::*;
use shop::{NAME_TAKEN, ShopTexts, customer_table};
use turevia::data::{Answer, Query, Remote};
use turevia::validation::Fault;
use turevia::web::{ExportRecords, FilterBar, Records, TableView, text, use_locale};
use turevia_api::{Own, read_answer, read_fault, write_query};

const OWN: Own<'_> = Own { kinds: &[], codes: &[NAME_TAKEN] };

// Tablonun sorusunu gönderir, yanıtını okur.
async fn customers(query: Query) -> Result<Answer, Fault> {
    // Yanıt hiç gelmediyse durum sıfırdır; kullanıcı “yeniden dene” düğmesini görür.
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
    // İlk sayfayı ister; arama, filtre, sıralama veya sayfa değişince yeniden sorar.
    let records = Records::new(table, Remote::new(), customers);
    let title = text(|t: &ShopTexts| t.customers);
    let heading = move |column| {
        let texts = ShopTexts::of(&locale.get());
        if column == "limit" { texts.price } else { texts.customers }.to_owned()
    };
    view! {
        <FilterBar table heading />
        <TableView label=title table records heading>
            // Filtreden geçen bütün kayıtları sunucudan isteyip dosyaya yazar.
            <ExportRecords title records heading />
        </TableView>
    }
}
```

- Yüklenirken tablo solar, hata gelince içeriğin yerinde cümlesi ve “Yeniden dene” düğmesi durur.
- Sayfa düğmelerinin yerine “Daha fazla göster” düğmesi için `Remote::growing()` verin.
- `ExportRecords` en çok 50.000 kayıt ister; sınırı `most` ile değiştirirsiniz. Sınır aşılırsa kullanıcıya dosyanın eksik olduğu söylenir.

Kaydetme isteği, bağlantı koptuğunda yinelenebilir. İstek anahtarı sayesinde sunucu aynı kaydı iki kez eklemez:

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
    // Son gönderilen değerler ve anahtarı. Aynı değerler yeniden gönderilirse anahtar değişmez.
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
                    // Yeni kayıt listede görünsün diye açık sayfa yeniden istenir.
                    records.reload();
                }
                // Alan hataları kutuların altına yazılır; gerisi bildirimde görünür.
                Err(fault) => {
                    if form.try_update(|form| form.receive(&fault)) == Some(false) {
                        notices.show(Notice::fault(&fault, &locale.get_untracked()));
                    }
                }
            }
        });
    };
    // Uygulamanın kendi hatasının cümlesi, kullanıcının dilinde.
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

## Masaüstü

```rust
use iced::{Element, Task};
use shop::{ShopTexts, customer_table};
use turevia::data::{Answer, Ask, Query, Remote, Table};
use turevia::desktop::{FilterBar, TableView, Ui, ask_records};
use turevia::validation::Fault;
use turevia_api::{Own, read_answer, read_fault, write_query};

// İsteği kullandığınız HTTP kütüphanesiyle siz gönderirsiniz; yanıt gelmediyse durum sıfırdır.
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
        // İlk sayfa, ekran açılınca istenir.
        let ask = own.remote.ask(&own.table);
        (own, send(ask))
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        // Her adım, sunucuya gidecek yeni bir soru verebilir; vermezse iş yapılmaz.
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
            // Bekleme, hata, “yeniden dene” ve sayfa düğmeleri buradan gelir.
            .remote(&self.remote, Message::Retry, Message::More);
        ui.column(vec![filters.into(), table.into()]).into()
    }
}

fn send(ask: Option<Ask>) -> Task<Message> {
    ask_records(ask, customers).map(|answer| Message::Answer(Box::new(answer)))
}
```

- Bütün kayıtları dosyaya yazmak için `all_records` ile hepsini isteyin ve raporu `Report::of_answer` ile hazırlayın.
- Dil değişince kayıtların yazısı da değişiyorsa `remote.reload(&table)` ile yeniden isteyin.

## Android ve iPhone

Soru Rust bölümünden gider; ekran bekler, hatayı gösterir ve sayfaları çevirir:

```rust,ignore
// src/lib.rs
use std::sync::Arc;

use shop::{NAME_TAKEN, ShopTexts, customer_form, customer_table};
use turevia::data::{Query, Remote};
use turevia_api::{Own, read_answer, read_fault, write_query};
use turevia_mobile::{Language, PhoneForm, PhoneTable};

#[uniffi::export]
pub fn basket_table(language: &Language) -> Arc<PhoneTable> {
    // `post`, isteği gönderip yanıtı bekleyen kendi işlevinizdir; ekran onu arka planda çağırır.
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
    // Uygulamanın kendi hatasının cümlesi, kullanıcının dilinde.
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
    // Sayfalar ekran açılınca ve kullanıcı ararken kendiliğinden istenir.
    val table = rememberTureviaTable(::basketTable)
    TureviaFilterBar(table)
    TureviaTableView(
        texts.basket,
        table,
        // Filtreden geçen bütün kayıtları sunucudan isteyip dosyaya yazar.
        tools = { TureviaExport(texts.basket, table) },
    )
    // Kayıt ekledikten veya sildikten sonra da bunu çağırın.
    TureviaButton(Turevia.words.retry, { table.reload() })
}
```

```swift
import SwiftUI
import Turevia

struct Customers: View {
    @Environment(\.turevia) private var turevia
    // Sayfalar ekran açılınca ve kullanıcı ararken kendiliğinden istenir.
    @State private var table = TureviaTable { basketTable(language: $0) }
    let texts: ShopTexts

    var body: some View {
        TureviaFilterBar(table)
        // Filtreden geçen bütün kayıtları sunucudan isteyip dosyaya yazar.
        TureviaTableView(
            texts.basket, table: table,
            tools: { TureviaExport(texts.basket, table: table) }
        )
        // Kayıt ekledikten veya sildikten sonra da bunu çağırın.
        TureviaButton(turevia.words.retry) { table.reload() }
    }
}
```

- `reload`, `retry` ve `loadMore` işleri arka planda yürür; ekran donmaz.
- Formu göndermek [Hata yönetimi](faults.md#android-ve-iphone) sayfasındaki gibidir. Formun yazısını Rust'ta `form.with(|form| write_form(form))` verir.

## Çalışan örnek

Depodaki `src/examples/records` bu sayfadaki işlerin hepsini yapar: 12.500 müşteriyi SQLite'ta tutar, listeler, ekler, düzenler ve siler. Önce `src` klasöründe sunucuyu, sonra `src/examples/records/web` klasöründe ekranı çalıştırın:

```bash
cargo run -p records-server -- customers.db
```

```bash
trunk serve
```

Örnek girişle açılır: e-posta `ada@example.com`, parola `mavi kedi dokuz tepe`. Parolayı unuttuğunuzda istenen bağlantı, e-posta yerine sunucunun çalıştığı pencereye yazılır.
