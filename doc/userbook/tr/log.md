# Günlük tutmak

Günlük, uygulamanın çalışırken ne yaptığının ve nerede takıldığının teknik kaydıdır. Kod, yaygın `tracing` kütüphanesiyle yazar; `turevia-log` satırlara isteğin numarasını, kullanıcıyı, kurumu ve modülü ekler, gizli değerleri yıldızlar ve satırları seçtiğiniz yerlere yazar.

Paketler şimdilik crates.io yerine depodan alınır ve hepsi aynı yerden gelmelidir:

```toml
[dependencies]
tracing = "0.1"
turevia-config = { git = "https://github.com/atifdag/turevia" }
turevia-log = { git = "https://github.com/atifdag/turevia" }
```

## Kurmak

```rust
use tracing::{info, warn};
use turevia_config::{Reader, Setting};
use turevia_log::{Format, Levels, Request, RollingFile, Screen, Setup};

// Ayrıntı düzeyi kurulum ayarından gelir: `info, shop::orders=debug`.
const LEVELS: Setting<Levels> = Setting::new("log.levels", "Günlüğün ayrıntısı.").default("info");

fn main() {
    let config = Reader::new(&[&LEVELS]).environment("SHOP").read().expect("ayarlar doğru");
    let folder = std::env::temp_dir().join("shop-log");
    // `log` uygulama kapanana kadar tutulur; bırakılınca bekleyen satırlar yazılır.
    let log = Setup::new(config.get(&LEVELS).clone())
        .to(Screen::new(Format::Plain))
        // Her gün ve 10 MB dolunca yeni dosya açılır, son 14 dosya kalır.
        .to(RollingFile::new(folder, "shop").format(Format::Json))
        // Uygulamanın kendi gizli alanı; bilinen adlar zaten yıldızlanır.
        .hide(["blood_type"])
        .start()
        .expect("günlük bir kez kurulur");

    save_order("42");

    // Düzey, uygulama durdurulmadan değişir.
    let levels = log.levels().module("shop::orders", tracing::level_filters::LevelFilter::DEBUG);
    log.set_levels(levels);
}

fn save_order(user: &str) {
    // Her istek bir numara alır; içindeki bütün satırlar onu kendiliğinden taşır.
    let request = Request::new();
    request.span().in_scope(|| {
        // Kişinin adı değil, kaydının numarası yazılır.
        request.user(user);
        request.module("orders");
        info!(order = 7, "order saved");
        // Parolanın yerine *** yazılır.
        warn!(password = "a1b2", "weak password");
    });
}
```

Ekrandaki satır şöyle görünür:

```text
2027-01-02T10:28:47.773Z INFO  shop request=7K3M9QX2V0AB user=42 module=orders: order saved order=7
```

- Günlük iletileri kullanıcıya gösterilmez; kısa ve tek dilde yazılır.
- Bekleyen (`async`) işte isteğin bilgisini `.instrument(request.span().clone())` taşır.
- Öndeki sunucudan gelen numarayı `Request::from` ile sürdürün. Uygun yazılmamış numaranın yerine yenisi verilir.
- `current_request`, çalışan isteğin numarasını verir; hata yanıtına bu numarayı koyun. Kullanıcı numarayı söyleyince bütün satırları onunla bulursunuz.

## Gizli değerler

Parola, anahtar, kart numarası, IBAN ve kimlik numarası gibi bilinen adların değeri yazılmaz. Ad `apiKey`, `api-key` veya `API_KEY` diye yazılsa da tanınır; yazının içindeki `token=…` ve adresteki parola da yıldızlanır. `hide` ile kendi adlarınızı ekleyin. Değeri tanınmayan bir adla veya düz cümlenin içinde vermeyin; bunu hiçbir araç anlayamaz.

## Yazılacak yer

| Yer | Ne zaman |
| --- | --- |
| `Screen` | Çıkışı çalıştırma ortamı topluyorsa |
| `RollingFile` | Uygulama tek bilgisayarda çalışıyorsa |
| `Collector` | Birden çok sunucunun günlüğü tek yerde aranacaksa |
| `Database` | Günlük uygulamanın kendi ekranında aranacaksa |
| Kendi `Place` parçanız | Başka bir yere yazılacaksa |

Birden çok yer birlikte kullanılabilir. `Collector`, izleme hizmetlerinin ortak yazımı olan OpenTelemetry ile gönderir; aynı ağdaki toplayıcı için `http` özelliğini açıp `Collector::http` kullanın, şifreli bağlantı isteyen hizmette gönderme işini `Collector::new` ile siz verin. Hizmet kapalıyken satırlar bekletilir.

## Veritabanında aramak

`database` özelliğini açınca satırlar [veritabanına](database.md) da yazılır:

```rust
use std::time::Duration;
use turevia_config::Setting;
use turevia_db::{Db, Result};
use turevia_log::{Database, Levels, Line, Log, LogSearch, Setup, schema};

// Süresi dolan satırlar kendiliğinden silinir.
const KEEP: Setting<Duration> = Setting::new("log.keep", "Günlüğün saklanacağı süre.").default("30d");

// Yöneticinin güncelleme komutunda, uygulamanın kendi tablolarıyla birlikte çağrılır.
async fn update_tables(db: &Db) {
    schema().upgrade(db).await.expect("günlük tablosu kurulur");
}

fn start(db: &Db, keep: Duration) -> Log {
    Setup::new(Levels::default()).to(Database::new(db, keep)).start().expect("günlük bir kez kurulur")
}

// Kullanıcının söylediği hata koduyla bütün satırlar bulunur.
async fn find(db: &Db, code: &str) -> Result<Vec<Line>> {
    LogSearch::new().request(code).read(db, 1, 50).await
}
```

`LogSearch`; düzeye, istek numarasına, kullanıcıya, kuruma, bölüme, zamana ve iletinin yazısına göre arar. En yeni satır öndedir. Yazma kendi bağlantısını kullanır, uygulamanın bağlantılarını tüketmez. Kullanıcı numarası kişisel bilgi sayılabilir; saklama süresini buna göre seçin.
