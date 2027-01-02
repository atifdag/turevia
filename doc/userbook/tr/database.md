# Veritabanı

Tablo kodda bir kez tanımlanır. Sorgu bu tanımla kurulur ve PostgreSQL, SQL Server ve SQLite'ta aynı sonucu verir. Sorguyu yazı olarak hazırlamazsınız; kullanıcının yazdığı değer de komutun içine hiçbir zaman eklenmez, ayrı gönderilir.

Paketler şimdilik crates.io yerine depodan alınır ve hepsi aynı yerden gelmelidir. Yalnız kullanacağınız veritabanının paketini ekleyin:

```toml
[dependencies]
turevia-db = { git = "https://github.com/atifdag/turevia" }
turevia-locale = { git = "https://github.com/atifdag/turevia" }
turevia-sqlite = { git = "https://github.com/atifdag/turevia" }
turevia-postgres = { git = "https://github.com/atifdag/turevia" }
turevia-sqlserver = { git = "https://github.com/atifdag/turevia" }
```

## Tablo tanımlamak, kayıt eklemek ve listelemek

```rust
use turevia_config::{Reader, Secret, Setting};
use turevia_db::{Address, Column, Db, Fixed, Id, Options, Result, Schema, Table};
use turevia_locale::Locale;

// İlk sütun kaydın numarasıdır; numarayı uygulama üretir.
const ID: Column<Id> = Column::new("id");
// Aranan ve Türkçe alfabeyle sıralanan ad.
const NAME: Column<String> = Column::text("name", 120).searched().sorted(Locale::TURKISH);
const EMAIL: Column<Option<String>> = Column::text("email", 200).unique();
// Tutar kuruşla tutulur: 12,50 için 1250 yazılır.
const BALANCE: Column<i64> = Column::decimal("balance", 2).default(Fixed::Number(0));
// Kayıt her değiştiğinde bir artar.
const VERSION: Column<i64> = Column::version("version");
const CUSTOMERS: Table = Table::new("customers", &[&ID, &NAME, &EMAIL, &BALANCE, &VERSION]);

const DATABASE: Setting<Secret> = Setting::new("database.address", "Veritabanının adresi.")
    .default("sqlite:shop.db");

fn open(text: &str) -> std::result::Result<Db, Box<dyn std::error::Error>> {
    let options = Options::default();
    // Hangi veritabanının kullanılacağı kurulumda seçilir; gerisi aynı kalır.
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
    // Uzunluk ve zorunluluk veritabanına gitmeden denetlenir.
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
    // Bu örnek bellekte duran bir veritabanıyla çalışır.
    let db = turevia_sqlite::memory();
    Schema::new("shop", &[&CUSTOMERS]).upgrade(&db).await?;

    add(&db, "Işık Kaya", "a@example.com").await?;
    add(&db, "Cem Ak", "b@example.com").await?;
    assert_eq!(list(&db, "IŞIK", 1).await?, (1, vec!["Işık Kaya".to_owned()]));
    Ok(())
}
```

- `searched`, büyük küçük harfi ve “ı” ile “i” ayrımını gözetmeden aratır. `sorted`, verdiğiniz dilin alfabesiyle sıralatır. İkisi için sütunun yanında birer yardımcı sütun tutulur; bunları paket kendisi doldurur.
- Boş değerler her iki yönde de sonda gelir. Ekrandaki tablo da böyle sıralar.
- `page` verdiğinizde sıra hep tamamlanır; sayfalar arasında kayıt kaybolmaz.
- Çok büyük listede `count_to(&sorgu, 10_000)` saymayı 10.000'de bırakır; ekranda “10.000'den çok” yazarsınız.
- Koşullar `is`, `less`, `at_least`, `is_one_of`, `is_empty`, `holds` ve `starts_with` ile yazılır, `and`, `or` ve `not` ile birleşir.
- Hazır sorgular yetmediğinde `Sql` ile kendi komutunuzu yazın. Komutun yazısı kodda sabittir; değerleri `value` ekler. Aranan veya sıralanan sütunu bu yolla değiştirmeyin, yardımcı sütunlar eski kalır.

## Hatalar

Veritabanının hatası [ortak hata türlerine](faults.md) ayrılır ve `Fault`'a çevrilir:

| Ne oldu | Tür |
| --- | --- |
| Tek olması gereken değer zaten var | `AlreadyExists`; `column_name` tekrar eden sütunu söyler |
| Silinen kaydı başka kayıtlar kullanıyor | `InUse` |
| Kayıt veya bağlandığı kayıt yok | `NotFound` |
| `version` ile yazılan kaydı bu sırada başkası değiştirdi | `ChangedByOther` |
| Değer sütuna uymuyor | `InvalidInput` |
| Bağlantı koptu, veritabanı meşgul, süre doldu | `Temporary`; yeniden denenebilir |

`update` ve `delete` tek kaydı değiştirmek içindir; kayıt yoksa hata verir. Koşula uyan bütün kayıtlar için `update_all` ve `delete_all` kullanılır.

## Birlikte yapılan işler

Ya hepsi yazılır ya hiçbiri:

```rust
use turevia_db::{Column, Db, Filter, Id, Result, Table};

const ID: Column<Id> = Column::new("id");
const BALANCE: Column<i64> = Column::decimal("balance", 2);
const ACCOUNTS: Table = Table::new("accounts", &[&ID, &BALANCE]);

async fn pay(db: &Db, from: Id, to: Id, amount: i64) -> Result<()> {
    let mut work = db.begin().await?;
    // Bakiye yetmiyorsa kayıt bulunamaz ve iş burada durur.
    let enough = Filter::all([ID.is(from), BALANCE.at_least(amount)]);
    work.run(&ACCOUNTS.update(enough).add(&BALANCE, -amount)).await?;
    work.run(&ACCOUNTS.update(ID.is(to)).add(&BALANCE, amount)).await?;
    // Buraya gelmeden durulursa hiçbir şey yazılmaz.
    work.commit().await
}
```

Aradaki bir komut başarısız olursa sonraki komutlar da çalışmaz ve `commit` hata döndürür. Çok sayıda kaydı `insert_all` birlikte ekler.

## Tabloyu yeni sürümde değiştirmek

Tanımı silip yeniden yazmazsınız; değişikliğin hangi sürümde geldiğini eklersiniz. `since` sütunun eklendiği, `until` çıkarıldığı sürümdür. Tabloların sürümü, tanımlardaki en büyük sayıdır.

```rust
use turevia_db::{Column, Db, Id, Schema, Sql, Stop, Table};

const ID: Column<Id> = Column::new("id");
const NAME: Column<String> = Column::text("name", 120);
// Üçüncü sürümde çıkarılır.
const PHONE: Column<Option<String>> = Column::text("phone", 20).until(3);
// İkinci sürümde eklenir.
const MOBILE: Column<Option<String>> = Column::text("mobile", 20).since(2);
const CUSTOMERS: Table = Table::new("customers", &[&ID, &NAME, &PHONE, &MOBILE]);

fn schema() -> Schema {
    Schema::new("shop", &[&CUSTOMERS]).step(2, |work| {
        Box::pin(async move {
            // Eski bilgi, eski sütun çıkarılmadan taşınır.
            let copy = Sql::new("UPDATE customers SET mobile = phone");
            work.run_sql(&copy).await.map(|_| ())
        })
    })
}

// Yalnız yöneticinin çalıştırdığı komuttan çağrılır.
async fn update_tables(db: &Db) -> Result<(), Stop> {
    let moved = schema().upgrade(db).await?;
    println!("{} -> {}", moved.from, moved.to);
    Ok(())
}

// Uygulama açılırken çağrılır; sürüm farklıysa uygulama açılmaz.
async fn start(db: &Db) -> Result<(), Stop> {
    schema().check(db).await
}
```

- Her sürüm ya bütünüyle yazılır ya geri alınır. Yarıda kalırsa komutu yeniden çalıştırın; kaldığı sürümden sürer.
- Aynı anda ikinci bir güncelleme başlamaz ve hiçbir şeyi değiştirmeden durur.
- `Stop::text`, kuran kişiye ne yapacağını üç dilde söyler.
- Sonradan eklenen zorunlu sütuna `default` verin; eski kayıtlar bu değeri alır.
- Yayımladığınız bir sürümün tanımını değiştirmeyin; yeni sürüm ekleyin. Eski müşteriler o sürümlerden sırayla geçer.
- Güncellemeden önce yedek alın.

## Hangi veritabanı

| Paket | Ne zaman |
| --- | --- |
| `turevia-sqlite` | Tek bilgisayarda çalışan uygulama, küçük kurulum ve sınama. Ayrı sunucu istemez, veriler tek dosyadadır. |
| `turevia-postgres` | Birden çok kullanıcının veya sunucunun yazdığı uygulama |
| `turevia-sqlserver` | Kurumda SQL Server zaten kullanılıyorsa |

- Sunucunun adresi `postgres://kullanıcı:parola@sunucu/veritabanı` biçimindedir; SQL Server için `sqlserver://` ile başlar. Parolada `@` varsa `%40` yazılır.
- Başka bilgisayardaki sunucuya bağlantı şifrelidir. Kurumun kendi sertifikası varsa adresin sonuna `?ca=/yol/kok.pem` ekleyin. Yalnız güvendiğiniz ağda `?tls=off` ile kapatın.
- SQL Server'da okuyanların yazanları beklememesi için veritabanında `READ_COMMITTED_SNAPSHOT` ayarını açın.
- Bağlantı sayısı ve bekleme süreleri `Options` ile değişir. Uzun süren komut günlüğe uyarı olarak düşer; komuttaki değerler yazılmaz.
- Başka bir veritabanı için `Driver`, `Connection` ve `Dialect` türlerini yazıp `suite` özelliğindeki ortak sınamadan geçirin.
