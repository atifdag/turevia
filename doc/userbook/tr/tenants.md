# Kurumları ayırmak

Aynı uygulamayı birden çok kurum kullanıyorsa bir kurumun kaydı ötekine hiçbir yoldan görünmemelidir. Kuruma ait tabloyu `TenantTable` ile tanımlarsınız. Bu tabloya yalnız bir kurum adına açılan `TenantDb` ile ulaşılır; kurumu belli olmayan sorgu derlenmez. Kurum koşulunu siz yazmazsınız, paket her okumaya, değişikliğe ve silmeye kendisi ekler.

```toml
[dependencies]
turevia-db = { git = "https://github.com/atifdag/turevia" }
turevia-sqlite = { git = "https://github.com/atifdag/turevia" }
```

## İki kurumlu uygulama

```rust
use turevia_db::{Across, Column, Id, Result, Schema, TenantDb, TenantTable, Tenants};

const ID: Column<Id> = Column::new("id");
// E-posta kurumun içinde tektir; iki kurumda aynı e-posta bulunabilir.
const EMAIL: Column<String> = Column::text("email", 200).unique();
const CUSTOMERS: TenantTable = TenantTable::new("customers", &[&ID, &EMAIL]);
// Yalnız aynı kurumun müşterisini gösterebilir.
const CUSTOMER: Column<Id> = Column::new("customer").links_tenant(&CUSTOMERS);
const ORDERS: TenantTable = TenantTable::new("orders", &[&ID, &CUSTOMER]);

fn schema() -> Schema {
    Schema::new("shop", &[&CUSTOMERS, &ORDERS])
}

// Kurum koşulu yazılmaz; yalnız bu kurumun müşterileri gelir.
async fn emails(db: &TenantDb) -> Result<Vec<String>> {
    let rows = db.read(&CUSTOMERS.select().up(&EMAIL)).await?;
    Ok(rows.iter().map(|row| row.get(&EMAIL)).collect())
}

#[tokio::main]
async fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let db = turevia_sqlite::memory();
    let tenants = Tenants::shared(&db);
    // Kurulum komutu kurum listesini ve tabloları kurar.
    for one in tenants.upgrade(&schema()).await? {
        one.done?;
    }
    tenants.add("kuzey", "Kuzey Ltd.").await?;
    tenants.add("guney", "Güney A.Ş.").await?;

    // Kurum, isteğin geldiği adresten bulunur: kuzey.example.com
    let north = tenants.open(Across::Address("kuzey")).await?;
    let south = tenants.open(Across::Address("guney")).await?;
    let id = Id::new();
    let ada = CUSTOMERS.insert().set(&ID, id).set(&EMAIL, "ada@example.com");
    north.run(&ada).await?;
    assert_eq!(emails(&north).await?, ["ada@example.com"]);
    assert!(emails(&south).await?.is_empty());

    // Öteki kurumun müşterisine sipariş yazılamaz ve o müşteri silinemez.
    let order = ORDERS.insert().set(&ID, Id::new()).set(&CUSTOMER, id);
    assert!(south.run(&order).await.is_err());
    assert!(south.run(&CUSTOMERS.delete(ID.is(id))).await.is_err());
    Ok(())
}
```

- Başka kurumun kaydına giden istek, hiç olmayan kayda giden istekle aynı “kayıt bulunamadı” yanıtını alır. Böylece kaydın var olduğu da öğrenilemez.
- Kayıt numarasını (`Id`) sunucuda üretin, kullanıcıdan almayın. Numara bütün kurulumda tektir.
- Anahtarı numara değil kod olan tabloda kod kurumun içinde tektir.
- İl ve ilçe listesi gibi herkesin kullandığı tablolar `Table` olarak kalır ve `Db` ile okunur.
- Birlikte yapılan işler `TenantDb::begin` ile başlar; gerisi [Veritabanı](database.md) sayfasındaki gibidir.

## Ortak tablolar mı, ayrı veritabanı mı

Seçimi uygulama açılırken bir kez yaparsınız. Sorgularınız iki yolda da aynıdır.

| Yol | Ne zaman |
| --- | --- |
| `Tenants::shared` | Çok sayıda küçük kurum. Tek veritabanı vardır; kurulumu, yedeği ve güncellemesi kolaydır. |
| `Tenants::separate` | Kurum verisinin ayrı durmasını istiyorsa veya çok büyükse. Her kurumun yedeği ayrı alınır; güncelleme kurum kurum yapılır. |

```rust
use turevia_db::{Db, Options, Result, Schema, Stop, TenantDb, Tenants};

fn tenants(common: &Db) -> Tenants {
    Tenants::separate(common, |tenant| {
        // Kurumun numarası hiç değişmez; adresi değişse de dosyası aynı kalır.
        let file = format!("data/{}.db", tenant.id());
        Ok(turevia_sqlite::open(file, Options::default()))
    })
}

// Bir kurum güncellenemezse ötekiler sürer. Komut yeniden çalıştırılınca yalnız kalanlar güncellenir.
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

// Kurum ayrımı istemeyen uygulama aynı paketleri tek kurumla kullanır.
async fn single(common: &Db) -> Result<TenantDb> {
    Tenants::shared(common).only("Kuzey Ltd.").await
}
```

- Ayrı veritabanında ortak veritabanı yalnız kurumların listesini tutar. Boş veritabanını kurulumu yapan açar; SQLite dosyası kendiliğinden oluşur.
- `add` ile kurum ekledikten sonra `upgrade` çağırın; yeni kurumun tabloları kurulur.
- `versions`, hangi kurumun hangi sürümde olduğunu gösterir.
- Kuruma ait tablonun bağlandığı ortak tablo da aynı `Schema` içinde olmalıdır. Ayrı veritabanında her kurumda bir kopyası durur.

## Kurumu açan yollar

Bir kurumun kayıtlarına yalnız üç yoldan ulaşılır; listeye yeni yol eklenemez. Her açılış günlüğe yazılır.

| Yol | Nerede |
| --- | --- |
| `Across::Address` | İsteğin adresinden, giriş ekranından |
| `Across::Record` | Sunucunun sakladığı bir kayıttan: oturum veya sıradaki iş gibi |
| `Across::Support` | Destek veren kişi bakarken; kim olduğu ve nedeni günlüğe yazılır, istenirse [değişiklik izine](audit.md) de |

- Ekrandan veya istekten gelen kurum numarasını `Across::Record` ile kullanmayın; kullanıcı numarayı değiştirip başka kurumu açabilir.
- Adresten bulunan kurum, kişinin o kurumda çalışabileceği anlamına gelmez. Kişinin o kurumun kullanıcısı olduğunu ayrıca denetleyin.
- `set_open` ile kapatılan kurum hemen erişilmez olur ve hiç olmayan kurumla aynı yanıtı verir. Kayıtları durur; destek yolu yine açar.

## Kendi yazdığınız komut

`Sql` ile yazdığınız komuta koşulu paket ekleyemez. Kurumun numarasını `tenant` ile siz koyarsınız; numarayı taşımayan komut çalışmaz.

```rust
use turevia_db::{Column, Result, Sql, TenantDb};

const CITY: Column<String> = Column::text("city", 60);
const COUNT: Column<i64> = Column::new("count");

async fn by_city(db: &TenantDb) -> Result<Vec<(String, i64)>> {
    // Birden çok tablo birleştiriyorsanız her birinin tenant_id sütununu karşılaştırın.
    let sql = Sql::new("SELECT city, COUNT(*) AS count FROM customers WHERE tenant_id = ")
        .tenant()
        .text(" GROUP BY city ORDER BY city")
        .gives(&[&CITY, &COUNT]);
    let rows = db.read_sql(&sql).await?;
    Ok(rows.iter().map(|row| (row.get(&CITY), row.get(&COUNT))).collect())
}
```

## Liste ve yinelenen istek

`Listing`, kuruma ait tabloyla da kurulur; yanıtı `TenantDb` ile alırsınız. İstek anahtarlarını kurumun adına kullanmak için `keys.tenant(&db)` yazın. Anahtarlar veritabanındaysa kurulum komutunda `turevia_server::tenant_schema()` tablosunu da `tenants.upgrade` ile kurun. Bu parçalar [Tabloyu ve formu sunucuya bağlamak](records.md) sayfasında anlatılır.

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
    // kuzey.example.com adresinden gelen istek Kuzey kurumunundur.
    let host = headers.get("host").and_then(|host| host.to_str().ok());
    let address = host.and_then(|host| host.split('.').next()).unwrap_or_default();
    let db = tenants.open(Across::Address(address)).await?;
    // Aynı anahtar başka kurumda gelirse bu yanıt ona verilmez.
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
