# Kurulum ayarları

Uygulamanın açılırken okuduğu değerlerdir: dinlenen kapı, veritabanının adresi, dosyaların yeri. Değişmesi için uygulama yeniden başlatılır. Her ayar kodda bir kez tanımlanır; değeri kuran kişi dosyadan, ortamdan veya komut satırından verir.

Bu parça ayrı pakettedir ve şimdilik crates.io yerine depodan alınır. İki satır aynı yerden gelmelidir:

```toml
[dependencies]
turevia = { git = "https://github.com/atifdag/turevia", features = ["messages"] }
turevia-config = { git = "https://github.com/atifdag/turevia" }
```

## Tanımlamak ve okumak

```rust
use std::time::Duration;

use turevia::locale::Locale;
use turevia_config::{Define, Reader, Secret, Setting};

// Varsayılanı olan ayar verilmezse bu değer kullanılır.
const PORT: Setting<u16> =
    Setting::new("server.port", "Sunucunun dinlediği kapı.").default("8080");
const WAIT: Setting<Duration> =
    Setting::new("server.wait", "Yanıt için beklenen en uzun süre.").default("30s");
// Varsayılanı olmayan ayar zorunludur. `Secret`, değeri bütün çıktılarda gizler.
const ADDRESS: Setting<Secret> = Setting::new("database.address", "Veritabanının adresi.");
// Verilmese de olan ayar `Option` ile yazılır.
const NOTICE: Setting<Option<String>> = Setting::new("notice", "Girişte görünen duyuru.");

const SETTINGS: &[&dyn Define] = &[&PORT, &WAIT, &ADDRESS, &NOTICE];

fn main() {
    // Dosya yoksa sorun olmaz; değerler ortamdan veya komut satırından da gelebilir.
    let read = Reader::new(SETTINGS)
        .file("shop.toml")
        .environment("SHOP")
        .command_line()
        .read();
    let config = match read {
        Ok(config) => config,
        Err(problems) => {
            // Eksik ve yanlış değerlerin hepsi birlikte yazılır; uygulama yarım açılmaz.
            eprintln!("{}", problems.text(&Locale::TURKISH));
            return;
        }
    };
    // Yanlış yazılmış adlar açılışı durdurmaz ama görülmelidir.
    for unknown in config.unknown() {
        eprintln!("{}", unknown.text(&Locale::TURKISH));
    }
    println!("{} {:?}", config.get(&PORT), config.get(&WAIT));
    // Gizli değer yalnız kullanılacağı yerde açılır.
    let _address: &str = config.get(&ADDRESS).reveal();
}
```

## Değer nereden gelir

Yukarıdaki sıra geçerlidir; ilk bulunan kullanılır.

| Yer | `server.port` nasıl yazılır |
| --- | --- |
| Komut satırı | `--server.port 9000` veya `--server.port=9000` |
| Ortam | `SHOP_SERVER_PORT=9000` |
| Gizli bilgi hizmeti | Yalnız gizli ayarlar için sorulur |
| Ayar dosyası | `[server]` bölümünde `port = 9000` |
| Kod | `default("8080")` |

- Ayar dosyasının yeri `--config` veya `SHOP_CONFIG` ile değişir. Bu yolla verilen dosya yoksa uygulama açılmaz.
- Süre `30s`, `5m`, `2h` gibi yazılır. Liste dosyada `["a", "b"]`, öteki yerlerde `a,b` biçimindedir.
- Kendi türünüz için `Read` yazın; `Expected::Choice` ile geçerli değerler hata cümlesinde ve örnek dosyada sayılır.

## Gizli değer

- Gizli değer komut satırında verilmez, çünkü bilgisayarın öteki kullanıcıları görebilir.
- Değeri ayrı bir dosyada tutmak için adın sonuna `_file` ekleyin: `address_file = "address.txt"` veya `SHOP_DATABASE_ADDRESS_FILE`. Ayar dosyasındaki yer, o dosyanın klasörüne göre okunur.
- Gizli bilgi hizmetini `vault` ile bağlayın. İşlev ayarın adını alır; değer yoksa `Ok(None)`, hizmete ulaşılamıyorsa nedenini verir.

## Örnek dosya

`sample`, bütün ayarları açıklaması, türü ve varsayılanıyla yazar. Uygulamanıza bir komut olarak ekleyin; dosya kodla birlikte güncel kalır.

```rust
use turevia::locale::Locale;
use turevia_config::{Define, Setting, sample};

const PORT: Setting<u16> =
    Setting::new("server.port", "Sunucunun dinlediği kapı.").default("8080");
const SETTINGS: &[&dyn Define] = &[&PORT];

fn main() {
    // `shop sample-config > shop.toml` komutu dosyayı üretir.
    if std::env::args().nth(1).as_deref() == Some("sample-config") {
        print!("{}", sample(SETTINGS, "SHOP", &Locale::TURKISH));
    }
}
```
