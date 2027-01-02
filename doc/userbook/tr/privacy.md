# Şifreli alan ve kişisel veri

Kimlik numarası veya sağlık bilgisi gibi değerler veritabanında şifreli durabilir. Kişisel diye işaretlediğiniz sütunlar üzerinden bir kişinin bütün verisi dışa verilir ve silinir. Bu sayfa şifreli alanı, anahtarı, gizli ayarı, kişisel veriyi ve açık rızayı anlatır.

Bu parçalar size araç verir; hangi verinin ne kadar saklanacağını ve rıza metnini yasaya göre siz belirlersiniz. Şifreleme henüz bağımsız gözden geçirilmedi.

```toml
[dependencies]
turevia-audit = { git = "https://github.com/atifdag/turevia", features = ["database"] }
turevia-db = { git = "https://github.com/atifdag/turevia" }
turevia-privacy = { git = "https://github.com/atifdag/turevia" }
turevia-sqlite = { git = "https://github.com/atifdag/turevia" }
turevia-validation = { git = "https://github.com/atifdag/turevia" }
```

## Şifreli alan

```rust
use turevia_db::{Column, Id, Keyring, Schema, Table};
use turevia_validation::Kind;

const ID: Column<Id> = Column::new("id").person();
const NAME: Column<String> = Column::text("name", 120).personal();
// Şifreli durur; tam eşleşmeyle aranır ve aynısı ikinci kez yazılamaz.
const IDENTITY: Column<Option<String>> =
    Column::text("identity", 11).personal().sealed().matched().unique();
// Şifreli durur; yalnız kaydıyla birlikte okunur.
const ALLERGY: Column<Option<String>> = Column::text("allergy", 200).personal().sealed();
const PATIENTS: Table = Table::new("patients", &[&ID, &NAME, &IDENTITY, &ALLERGY]);

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Örnekte anahtar bellekte durur; gerçek uygulamada dosyadan veya ortamdan okunur.
    let keys = Keyring::read(&Keyring::fresh()?)?;
    let db = turevia_sqlite::memory().with_keys(keys);
    Schema::new("clinic", &[&PATIENTS]).upgrade(&db).await?;

    let add = PATIENTS.insert().set(&ID, Id::new()).set(&NAME, "Ada");
    db.run(&add.set(&IDENTITY, "10000000146".to_owned())).await?;

    // Değer yazılırken şifrelenir, okunurken açılır; sorgu alıştığınız gibidir.
    let found = db.one(&PATIENTS.select().filter(IDENTITY.is("10000000146"))).await?;
    assert_eq!(found.get(&IDENTITY).as_deref(), Some("10000000146"));

    let same = PATIENTS.insert().set(&ID, Id::new()).set(&NAME, "Lina");
    let refused = db.run(&same.set(&IDENTITY, "10000000146".to_owned())).await.unwrap_err();
    assert_eq!(refused.kind(), Kind::AlreadyExists);
    Ok(())
}
```

Veritabanını veya yedeğini ele geçiren kişi şifreli değeri okuyamaz. Değer tablosuna, sütununa ve kaydına bağlıdır; başka kayda taşınırsa açılmaz ve hata verir.

| Yapılabilir | Yapılamaz |
| --- | --- |
| Kaydıyla birlikte okumak | Değere göre **sıralamak** |
| `matched` ile tam eşleşen değeri aramak | Değerin **içinde aramak** (bir bölümünü yazıp bulmak) |
| `matched` ile aynısının yazılmasını önlemek | Büyük, küçük veya arada diye süzmek |

- Listede aranması gereken adı şifrelemeyin. Kimlik numarasının son dört hanesiyle arama gerekiyorsa onu ayrı sütunda tutun.
- `matched`, değerin anahtarlı özetini yanındaki sütunda tutar. Özetten değer okunmaz ama iki kaydın aynı değeri taşıdığı anlaşılır. “Evet, hayır” gibi az çeşitli değerlerde kullanmayın.
- Şifreli sütunu değiştirirken kaydı numarasıyla seçin: `update(ID.is(id))`.
- Değişiklik izi şifreli değeri yazmaz, yalnız değiştiğini yazar.
- Uygulama çalışırken değeri açık okur. Şifreleme, uygulamaya giren kişiye karşı korumaz; onu yetki korur.

## Anahtar

Anahtar üç yerden gelebilir:

| Yer | Çağrı |
| --- | --- |
| Sunucudaki dosya (önerilen başlangıç) | `Keyring::file_or_new(yol)` |
| Ortam değişkeni | `Keyring::read(&yazı)`; yazıyı `Keyring::fresh()` üretir |
| Kendi anahtar hizmetiniz | `Keyring::new(anahtar, &eskiler)` |

```rust
use turevia_db::{Db, Keyring, Result, Schema};

// Dosya yoksa yeni anahtarla kurulur ve yalnız sahibine açılır.
fn open(db: Db) -> Result<Db> {
    Ok(db.with_keys(Keyring::file_or_new("/var/lib/clinic/keys")?))
}

// Yeni anahtarı dosyanın başına ekler, eski değerleri onunla yeniden yazar.
async fn change_key(db: Db, schema: &Schema) -> Result<()> {
    let db = db.with_keys(Keyring::change_file("/var/lib/clinic/keys")?);
    let done = schema.reseal(&db).await?;
    println!("{} / {}", done.changed, done.seen);
    Ok(())
}
```

- **Anahtar kaybolursa şifreli değerler bir daha okunamaz.** Dosyayı yedekleyin ama veritabanının yedeğiyle aynı yere koymayın.
- Anahtar değişirken uygulama çalışabilir. Önce bütün sunuculara yeni anahtarı verin, sonra `reseal` çağırın. İş yarıda kalırsa yeniden çağırın; kaldığı yerden sürer.
- `reseal` ikinci çağrıda hiçbir kaydı değiştirmediyse eski anahtarı dosyadan silebilirsiniz. Eski yedekleri açmak için eski anahtarı ayrıca saklayın.
- Kurumlu uygulamada `tenants.reseal(&schema)` bütün kurumları gezer.

## Gizli ayar

Parola ve hizmet anahtarı gibi değerler [ayar](settings.md) olarak tanımlanır ama şifreli durur. Ekranda, iz listesinde ve günlükte görünmez.

```rust
use turevia_audit::{Trail, Who};
use turevia_db::{Db, Result};
use turevia_settings::{Changes, Secret, Setting, Settings};

const PASSWORD: Setting<Secret> = Setting::secret("mail.password", 200);

async fn save(db: &Db, settings: &Settings, trail: &Trail, typed: &str) -> Result<()> {
    let changes = Changes::new().secret(&PASSWORD, typed);
    settings.change_system(db, trail, &Who::user("admin-1"), &changes).await
}

async fn connect(db: &Db, settings: &Settings) -> Result<()> {
    // Parolayı yalnız bağlanacak kod okur.
    if let Some(password) = settings.system_secret(db, &PASSWORD).await? {
        sign_in(password.reveal());
    }
    Ok(())
}

fn sign_in(_password: &str) {}
```

- Ayar ekranında kutu hep boş açılır ve değerin kayıtlı olup olmadığı yazar. Kutu boş bırakılırsa değer değişmez, “Kaldır” düğmesi değeri siler.
- Kayıttan sonra `current.clear_secrets(&mut form)` çağırın; yazılan parola ekranda kalmaz.
- Kurumun değeri `tenant_secret` ile okunur; kurum kendi değerini vermediyse sistemin değeri gelir.

## Kişinin verisini vermek ve silmek

Kişisel sütunu `personal`, kaydın hangi kişiye ait olduğunu gösteren sütunu `person` ile işaretleyin. Kişisel sütunu olup kişisi belli olmayan tablo kurulmaz; böylece hiçbir tablo unutulmaz.

```rust
use turevia_audit::{Trail, Who};
use turevia_db::{Column, Common, Db, Id, Result, Schema, Table};
use turevia_privacy::People;

const PATIENT: Column<Id> = Column::new("id").person();
const NAME: Column<String> = Column::text("name", 120).personal();
const PATIENTS: Table = Table::new("patients", &[&PATIENT, &NAME]);

const NUMBER: Column<Id> = Column::new("id");
// Kayıt hangi kişiye aitse o sütun işaretlenir.
const OWNER: Column<Id> = Column::new("patient").links(&PATIENTS).person();
const STREET: Column<String> = Column::text("street", 200).personal();
const ADDRESSES: Table = Table::new("addresses", &[&NUMBER, &OWNER, &STREET]);

fn people() -> People<Common> {
    let clinic = Schema::new("clinic", &[&PATIENTS, &ADDRESSES]);
    // Adresler bütünüyle silinir; hasta kaydı kalır, kişisel değerleri boşalır.
    People::of(&clinic).deletes(&ADDRESSES)
}

// Kişiye verilecek JSON yazısı.
async fn give(db: &Db, patient: Id) -> Result<String> {
    Ok(people().export(db, patient).await?.json())
}

// Kaç kaydın boşaldığını, silindiğini ve kaç iz satırının temizlendiğini söyler.
async fn forget(db: &Db, trail: &Trail, clerk: &str, patient: Id) -> Result<()> {
    let done = people().erase(db, trail, &Who::user(clerk), patient).await?;
    println!("{} {} {}", done.cleared, done.deleted, done.entries);
    Ok(())
}
```

- Tek olması gereken kişisel sütunu boş kalabilir tanımlayın (`Option`), yoksa iki silinmiş kişi aynı boş yazıyla çakışır. Zorunlu kalacaksa en az 36 harflik yer verin; yerine rastgele bir yazı konur.
- Silinen kaydın zorunlu metni boş yazıya, boş kalabilen değeri boşa döner. Fatura gibi saklanması gereken kayıt durur.
- Tablolar ve [değişiklik izi](audit.md) aynı işte değişir; biri olmazsa hiçbiri olmaz. İzde kimin neyi ne zaman değiştirdiği kalır, kişisel değerler gider ve iz bozulmaz. Silmenin kendisi de ize yazılır.
- Birden çok modülün tablosu varsa `People::of(&clinic).and(&billing)` yazın. Kurumlu uygulamada `db` yerine kuruma açılmış `TenantDb` verin; yalnız o kurumdaki veri silinir.
- **Yedekler, günlük dosyaları ve dışarıya gönderdiğiniz kopyalar silinmez.** Yedeklerin ne kadar saklandığını kişiye bildirin. Yedekten dönerseniz silmeyi yeniden çalıştırın.

## Açık rıza

```rust
use turevia_db::Id;
use turevia_privacy::{Consent, Consents};

// Metin değişince sayıyı artırın; rıza yeniden sorulur.
const NEWS: Consent = Consent::new("newsletter", 1);

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db = turevia_sqlite::memory();
    turevia_privacy::schema().upgrade(&db).await?;
    let consents = Consents::new(&[NEWS]);
    let ada = Id::new();

    // Kişiye sorulacak konular.
    assert_eq!(consents.to_ask(&db, ada).await?, [NEWS]);
    consents.give(&db, ada, NEWS, "user-7").await?;
    assert!(consents.is_given(&db, ada, NEWS).await?);

    // Rızayı geri almak ve baştan reddetmek aynı işlevdir.
    consents.refuse(&db, ada, NEWS, "user-7").await?;
    assert!(!consents.is_given(&db, ada, NEWS).await?);

    // Eski yanıtlar silinmez; kimin, ne zaman, hangi metne yanıt verdiği durur.
    assert_eq!(consents.history(&db, ada).await?.len(), 2);
    Ok(())
}
```

- Hiç yanıt verilmemiş konu ve metni değişen konu `to_ask` listesinde çıkar. Reddeden kişiye, metin değişmedikçe yeniden sorulmaz.
- Eski metinleri sürüm numarasıyla saklayın; kişinin neye rıza verdiğini böyle gösterirsiniz.
- Kişinin verisi silinince rıza kayıtları kalır, çünkü yalnız numarasını taşır.
- Kurumlu uygulamada tabloyu `turevia_privacy::tenant_schema()` ile kurun.
