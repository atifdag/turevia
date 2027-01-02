# Değişiklik izi

Değişiklik izi; kimin, hangi kaydı, ne zaman ve neyden neye değiştirdiğini tutar. `turevia-audit` bunu değişiklikle aynı işin içinde yazar: iz yazılamazsa değişiklik de geri alınır. Uygulama her zamanki sorgusunu yazar; eski ve yeni değeri paket kendisi bulur.

```toml
[dependencies]
turevia-audit = { git = "https://github.com/atifdag/turevia", features = ["database"] }
turevia-db = { git = "https://github.com/atifdag/turevia" }
turevia-sqlite = { git = "https://github.com/atifdag/turevia" }
```

## İlk iz

```rust
use turevia_audit::{Entry, Trail, Who, column};
use turevia_db::{Column, Id, Schema, Table};

const ID: Column<Id> = Column::new("id");
const NAME: Column<String> = Column::text("name", 120);
const LIMIT: Column<i64> = Column::decimal("credit_limit", 2);
// Gizli sütunun yalnız değiştiği yazılır, değeri yazılmaz.
const TAX: Column<String> = Column::text("tax_number", 11).secret();
const CUSTOMERS: Table = Table::new("customers", &[&ID, &NAME, &LIMIT, &TAX]);

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db = turevia_sqlite::memory();
    // İzin tabloları kendi sürümüyle kurulur.
    Schema::new("shop", &[&CUSTOMERS]).upgrade(&db).await?;
    turevia_audit::schema().upgrade(&db).await?;

    // İzin nasıl tutulacağı uygulama açılırken bir kez seçilir.
    let trail = Trail::new();
    let id = Id::new();
    let mut work = trail.begin(&db, &Who::user("user-7")).await?;
    let add = CUSTOMERS.insert().set(&ID, id).set(&NAME, "Ada");
    work.run(&add.set(&LIMIT, 1250).set(&TAX, "1234567890")).await?;
    work.run(&CUSTOMERS.update(ID.is(id)).set(&LIMIT, 5000)).await?;
    // Değişiklikler ve izleri birlikte kalıcı olur. Çağrılmazsa ikisi de geri alınır.
    work.commit().await?;

    // Bir kaydın geçmişi, en yenisi önde.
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

- Kişinin adını veya e-postasını değil, kaydının numarasını verin. Değeri izde hiç görünmeyecek sütunu `secret` ile, kişisel sütunu `personal` ile tanımlayın; kişisel değer, [kişinin verisi silinince](privacy.md#kişinin-verisini-vermek-ve-silmek) izden de gider.
- Kesirli sayı basamağıyla yazılır: `12.50`. 2000 harften uzun metnin yalnız başı, ham bilginin ise yalnız değiştiği yazılır.
- İzi tutulan tabloyu hep bu yolla değiştirin. `Db` ile doğrudan yapılan değişikliğin izi olmaz.
- Sayaç artırmak gibi önemsiz bir değişikliği ve kendi yazdığınız komutu `work.quiet()` ile aynı işin içinde, izsiz yaparsınız.
- Aynı kurumda izi tutulan işler birbirini bekler; numaranın boşluksuz kalması bundandır. İşi kısa tutun ve arasında dış hizmet çağırmayın.

## Uygulamanın kendi olayı

Rapor indirmek veya giriş yapmak bir kaydı değiştirmez ama izde bulunması gerekebilir.

```rust
use turevia_audit::{Event, Trail, Who};
use turevia_db::{Db, Result};

async fn downloaded(db: &Db, trail: &Trail, user: &str, request: &str) -> Result<()> {
    // İsteğin numarası verilirse aynı istek günlükte de bulunur.
    let who = Who::user(user).request(request);
    let event = Event::new("report_downloaded").about("reports", "sales").with("month", "2027-01");
    trail.note(db, &who, event).await
}
```

Değişiklikle birlikte yazılacak olayı `work.note` ile ekleyin.

## Neyin yazılacağı

| Seçim | Sonuç |
| --- | --- |
| `Trail::new()` | Değerler yazılır, kayıtlar birbirine bağlanır |
| `.without_values()` | Yalnız kimin, hangi kayıtta, ne zaman ne yaptığı yazılır |
| `.without_chain()` | Kayıtlar birbirine bağlanmaz; oynanan kayıt yakalanamaz, yalnız eksik numara bulunur |

## Oynanan kaydı bulmak

Her kayıt bir öncekinin özetini taşır. Veritabanında elle bir kayıt silinir veya değiştirilirse denetim bunu ve yerini söyler. Denetimi yöneticinin çalıştırdığı bir komuttan veya zamanlı bir işten çağırın.

```rust
use turevia_audit::{Checked, Mark, Trail};
use turevia_db::{Result, TenantDb};

// Son denetimin verdiği nokta bir sonraki denetime girer.
async fn check(db: &TenantDb, trail: &Trail, kept: Option<Mark>) -> Result<Option<Mark>> {
    match trail.check(db, kept.as_ref()).await? {
        // Bu noktayı veritabanının dışında saklayın.
        Checked::Whole(mark) => Ok(Some(mark)),
        Checked::Broken(how) => {
            eprintln!("{}: {how}", db.tenant().name());
            Ok(None)
        }
    }
}
```

Özetin gizli bir anahtarı yoktur. Veritabanına yazabilen ve bu kodu bilen kişi bütün izi baştan hesaplayabilir; onu ancak veritabanının dışında saklanan nokta yakalar. Nokta `to_string` ile yazıya çevrilir, `parse` ile okunur.

## Kurumlu uygulama

- `trail.begin` bir kurum adına açılan `TenantDb` ile de çalışır. Her kurumun izi ayrıdır ve 1'den numaralanır. Tabloları `turevia_audit::tenant_schema()` ile, `tenants.upgrade` çağrısında kurun.
- Kurum eklemek gibi hiçbir kuruma ait olmayan işlerin izi `turevia_audit::schema()` tablolarında durur.
- Destek veren kişinin açtığı kurumu kendiliğinden yazmak için kurumları izleyin:

```rust
use turevia_audit::Trail;
use turevia_db::{Across, Id, Result, TenantDb, Tenants};

async fn look(tenants: Tenants, trail: &Trail, tenant: Id, who: &str) -> Result<TenantDb> {
    // Açılış o kurumun izine yazılır; yazılamazsa kurum açılmaz.
    let tenants = trail.watch(tenants);
    tenants.open(Across::Support { tenant, who, reason: "#41" }).await
}
```

## Listeyi sunucuda yanıtlamak

Hazır liste kişiye, işleme, bölüme, kayda ve güne göre süzülür. Ekran ve sunucu aynı tanımı kullanır: `History::table`.

```rust
use turevia_api::{read_query, write_answer};
use turevia_audit::{Entry, History, LISTED, Told, Trail, name_rows};
use turevia_axum::Fail;
use turevia_db::{Db, Zone};
use turevia_server::Listing;

// Saatler ve gün süzgeci bu bölgenin saatiyledir: dünya saatinden üç saat ileri.
const ZONE: Zone = Zone::fixed(3 * 60);

async fn changes(db: &Db, trail: &Trail, body: &str) -> Result<String, Fail> {
    let listing = Listing::new(History::table(), trail.entries(), LISTED).zone(ZONE);
    let query = read_query(body, listing.table())?;
    let mut answer = listing.answer(db, &query, |row| Entry::from(row).row(ZONE)).await?;
    // İzde yalnız numaralar durur. Adları uygulama kendi tablosundan okuyup yazar.
    name_rows(&mut answer.rows, |told| match told {
        Told::User("user-7") => Some("Ada".to_owned()),
        _ => None,
    });
    Ok(write_answer(&answer, listing.table()))
}
```

- `people_in` ve `records_in`, satırlarda geçen numaraları verir; adlar böylece tek sorguyla okunur.
- Tek kaydın geçmişi için listeyi sunucuda daraltın: `listing.only(column::SUBJECT.is("customers").and(column::RECORD.is(id)))`. Ekranın süzgeci yetki yerine geçmez.
- Kurumlu uygulamada aynı kod `Db` yerine `TenantDb` ile çalışır; liste yalnız o kurumun izini gösterir.
- Yaz saati uygulanan bölge için `Zone::changing`, saati değişmeyen bölge için `Zone::fixed` kullanın.

## Listeyi göstermek

Ekranda paketi `database` özelliği olmadan kullanın. Kısa adların okunur yazısını uygulama verir; bilmediğinde hazır yazı, o da yoksa kısa ad görünür.

```rust
use leptos::prelude::*;
use turevia::data::{Answer, Query, Remote, Row};
use turevia::validation::{Fault, Kind};
use turevia::web::{HistoryView, Records, use_locale};
use turevia_audit::{History, Told};

fn history() -> History {
    let history = History::new(|told, _| {
        let text = match told {
            Told::Subject("customers") => "Müşteriler",
            Told::Field { name: "credit_limit", .. } => "Kredi sınırı",
            _ => return None,
        };
        Some(text.to_owned())
    });
    // Listede o an geçmese de süzgeçte duran bölümler.
    history.subjects(&["customers"])
}

// İstek burada gönderilir.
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

| Ortam | Parça |
| --- | --- |
| Web | `HistoryView` |
| Masaüstü | `HistoryView::new(…).filters(başlık, seçenekler)` |
| Android | `TureviaHistory(table)` |
| iPhone | `TureviaHistory(table)` |

- Bir kaydın sayfasında süzgeçleri kapatın: web'de ve telefonlarda `filters` değerini `false` verin, masaüstünde `filters` çağırmayın.
- `on_open` basılan kaydı verir; `History::pressed` onu bölüm ve numara olarak ayırır.
- Telefonda tablo `PhoneTable::new(History::table(), …).moments(…).from_server(…)` ile Rust tarafında kurulur.
- Ayarların değişikliklerini okunur göstermek için [`Settings::history_text`](settings.md) kullanın.

## Yinelenen istek

İstek anahtarı kullanan uygulama işi `work.seal()` ile bitirir ve dönen işi yanıtla birlikte yazar: `commit(slot, work.seal().await?, reply)`. Böylece kayıt, izi ve yanıtı birlikte kalıcı olur.
