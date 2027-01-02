# Değişiklik izi

Değişiklik izi; kimin, hangi kaydı, ne zaman ve neyden neye değiştirdiğini tutar. `turevia-audit` bunu değişiklikle aynı işin içinde yazar: iz yazılamazsa değişiklik de geri alınır. Uygulama her zamanki sorgusunu yazar; eski ve yeni değeri paket kendisi bulur.

```toml
[dependencies]
turevia-audit = { git = "https://github.com/atifdag/turevia" }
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

- Kişinin adını veya e-postasını değil, kaydının numarasını verin. İz silinemediği için kişisel bilgi taşımamalıdır; kimlik numarası gibi sütunları `secret` ile tanımlayın.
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

## Liste ve yinelenen istek

- `Listing`, `trail.entries()` sorgusuyla kurulur; süzmek ve sıralamak için `turevia_audit::column` sütunları verilir.
- İstek anahtarı kullanan uygulama işi `work.seal()` ile bitirir ve dönen işi yanıtla birlikte yazar: `commit(slot, work.seal().await?, reply)`. Böylece kayıt, izi ve yanıtı birlikte kalıcı olur.
