# Ayarlar

Fatura vadesi, hatırlatma iletisi veya para birimi gibi çalışırken değişen kuralları `turevia-settings` tutar. Her ayarın adı, türü, varsayılanı ve sınırı kodda bir kez yazılır. Değeri okumak, değiştirmek ve ekranda formunu göstermek için aynı tanım kullanılır.

Sunucunun adresi gibi uygulama açılırken okunan değerler ayrı bir konudur; [Kurulum ayarları](config.md) sayfasında anlatılır.

```toml
[dependencies]
turevia-audit = { git = "https://github.com/atifdag/turevia" }
turevia-settings = { git = "https://github.com/atifdag/turevia", features = ["database"] }
turevia-sqlite = { git = "https://github.com/atifdag/turevia" }
```

## Ayarı tanımlamak ve okumak

```rust
use turevia_audit::{Trail, Who};
use turevia_settings::{AnySetting, Changes, Setting, Settings};

// Her modül kendi ayarlarını bildirir. Ad kalıcıdır; yayımladıktan sonra değiştirmeyin.
const DUE_DAYS: Setting<i64> = Setting::number("invoice.due_days", 30).range(1, 365);
const CURRENCY: Setting<String> = Setting::choice("invoice.currency", &["TRY", "EUR"], "TRY");
const INVOICE: &[&dyn AnySetting] = &[&DUE_DAYS, &CURRENCY];

const REMIND: Setting<bool> = Setting::flag("mail.remind", true);
const MAIL: &[&dyn AnySetting] = &[&REMIND];

// Listede olmayan ayar okunamaz ve yazılamaz.
fn settings() -> Settings {
    Settings::new(INVOICE).and(MAIL)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let db = turevia_sqlite::memory();
    // Her değişikliğin izi tutulur; bu yüzden izin tabloları da kurulur.
    turevia_audit::schema().upgrade(&db).await?;
    turevia_settings::schema().upgrade(&db).await?;

    // Değer verilmemişse koddaki varsayılan gelir.
    let now = settings().system(&db).await?;
    assert_eq!(now.get(&DUE_DAYS), 30);

    let changes = Changes::new().set(&DUE_DAYS, 45).set(&REMIND, false);
    settings().change_system(&db, &Trail::new(), &Who::user("user-1"), &changes).await?;
    assert_eq!(settings().system(&db).await?.get(&DUE_DAYS), 45);
    Ok(())
}
```

- Ayar; açık kapalı (`flag`), tam sayı (`number`), kesirli sayı (`decimal`), metin (`text`) veya seçenek (`choice`) olur.
- Sınırın dışındaki değer yazılmaz. Birden çok ayar birlikte değişirken biri yazılamazsa hiçbiri yazılmaz; hatada ayarın adı bulunur.
- Parola ve hizmet anahtarı gibi gizli değerleri bu türlerle tutmayın; değerler veritabanında ve değişiklik izinde açık durur. Onları [gizli ayar](privacy.md#gizli-ayar) olarak tanımlayın.
- Değerler istek başında bir kez okunup iş boyunca kullanılabilir; okunan değer sonradan değişmez.

## Kurumun değeri ve sistemin sınırı

Değer önce kurumdan, yoksa sistemden, o da yoksa koddaki varsayılandan gelir. Kurum ayrımı [Kurumları ayırmak](tenants.md) sayfasında anlatılır.

```rust
use turevia_audit::{Trail, Who};
use turevia_db::{Db, Result, TenantDb};
use turevia_settings::{Changes, Setting, Settings};

const DUE_DAYS: Setting<i64> = Setting::number("invoice.due_days", 30).range(1, 365);

async fn limits(db: &Db, tenant: &TenantDb, settings: &Settings, trail: &Trail) -> Result<()> {
    // Sistem yöneticisi: kendi değeri 45, kurumlar 10 ile 60 arasında seçer.
    let system = Changes::new().set(&DUE_DAYS, 45).limit(&DUE_DAYS, 10, 60);
    settings.change_system(db, trail, &Who::user("admin-1"), &system).await?;

    // Kurum yöneticisi kendi değerini verir.
    let own = Changes::new().set(&DUE_DAYS, 20);
    settings.change_tenant(db, tenant, trail, &Who::user("user-7"), &own).await?;
    assert_eq!(settings.tenant(db, tenant).await?.get(&DUE_DAYS), 20);

    // Kendi değerini bırakınca sistemin değerine döner.
    let back = Changes::new().reset(&DUE_DAYS);
    settings.change_tenant(db, tenant, trail, &Who::user("user-7"), &back).await?;
    assert_eq!(settings.tenant(db, tenant).await?.get(&DUE_DAYS), 45);
    Ok(())
}
```

| Sistemin yaptığı | Kuruma etkisi |
| --- | --- |
| `limit` | Sayıyı yalnız verilen aralıkta seçer |
| `only` | Yalnız verilen seçeneklerden birini seçer |
| `fix` | Ayarı değiştiremez, sistemin değeri geçer |
| `free` | Sınır kalkar, koddaki sınır kalır |

- Sistem sınırı daraltınca dışında kalan eski değer uygulanmaz; kurum sistemin değeriyle çalışır. Sınır genişlerse eski değer geri gelir.
- Kurumun hiç göremeyeceği ayarı tanımda `system` ile işaretleyin.
- `now.source(&DUE_DAYS)` değerin nereden geldiğini söyler; ekranda “sistemin değeri” yazmak için kullanın.
- Kurumların tablolarını `turevia_settings::tenant_schema()` ve `turevia_audit::tenant_schema()` ile, `tenants.upgrade` çağrısında kurun.

## Ayar formu

Form tanımdan kendiliğinden çıkar: alanın türü, sınırı ve şimdiki değeri bellidir, kapalı ayar formda bulunmaz. Ekran, sunucudan gelen değerlerle aynı formu kurar; sunucu kaydederken aynı kuralları yeniden çalıştırır.

```rust
use turevia_api::read_form;
use turevia_audit::{Trail, Who};
use turevia_axum::Fail;
use turevia_db::{Db, TenantDb};
use turevia_settings::Settings;

// Ekrana giden değerler.
async fn show(db: &Db, tenant: &TenantDb, settings: &Settings) -> Result<String, Fail> {
    Ok(settings.tenant(db, tenant).await?.write())
}

async fn save(
    db: &Db,
    tenant: &TenantDb,
    settings: &Settings,
    who: &Who,
    body: &str,
) -> Result<(), Fail> {
    let now = settings.tenant(db, tenant).await?;
    // Kurallar sunucuda yeniden çalışır; hata alanın altında görünür.
    let values = read_form(body, |locale| now.form(locale))?;
    // Yalnız değişen ayar yazılır. Değişmeyen ayar sistemin değerini izlemeyi sürdürür.
    let changes = now.changes(&values);
    settings.change_tenant(db, tenant, &Trail::new(), who, &changes).await?;
    Ok(())
}
```

## Ayar ekranı

Hazır ekran ayarları modüllere ayırır. Her ayarın altında değerin nereden geldiği, kendi değerini bırakma düğmesi ve sistem yöneticisi için sınır düğmesi durur. Ekranda paketi `database` özelliği olmadan kullanın.

```rust
use leptos::prelude::*;
use turevia::form::Values;
use turevia::web::{SettingsView, use_locale};
use turevia_settings::{Current, Settings, Told};

// Yazıları uygulama verir; kendi yazı takımınızdan okuyun.
fn text(told: Told<'_>) -> Option<String> {
    let text = match told {
        Told::Module("invoice") => "Fatura",
        Told::Setting("invoice.due_days") => "Vade (gün)",
        Told::Help("invoice.due_days") => "Yeni faturada önerilir.",
        _ => return None,
    };
    Some(text.to_owned())
}

// `sent`, sunucunun gönderdiği değerlerdir.
#[component]
fn Screen(settings: Settings, sent: String, on_save: Callback<Values>, on_back: Callback<&'static str>) -> Option<impl IntoView> {
    let locale = use_locale();
    let now: Current = settings.current(&sent)?;
    let form = RwSignal::new(now.form(locale.get_untracked()));
    let groups = Signal::derive(move || now.groups(&locale.get(), text));
    Some(view! { <SettingsView id="settings" form groups on_submit=on_save on_back /> })
}
```

| İş | Ekranda | Sunucuda |
| --- | --- | --- |
| Kaydetmek | `on_submit` | `now.changes(&values)` |
| Kendi değerini bırakmak | `on_back` | `settings.reset(name)` |
| Kurumlara sınır çizmek | `on_limit`, `now.limit_form(name, locale)` | `now.limits(name, &values)` |

- Sunucu her yazmadan sonra yeni değerleri gönderirse ekran kaynağı ve sınırı hemen gösterir. Kendi değeri bırakılınca `now.refresh(&mut form, name)` yalnız o alanı yeniler; kaydedilmemiş öteki alanlar durur.
- `on_back` veya `on_limit` verilmezse düğmesi görünmez. Kurum yöneticisine sınır düğmesi vermeyin; yetkiyi sunucu denetler.
- Masaüstünde `SettingsView::new(ui, FormView, &groups)`, telefonlarda `TureviaSettings` aynı ekranı çizer. Telefonda bölümler Rust tarafında `setting_parts(groups)` ile hazırlanır.
- Kendi ekranınızı çizmek için [form](form.md) parçaları aynı `Form` değeriyle çalışır. Seçilebilecek kısa adları `current.options(&CURRENCY)` söyler.
- [İz listesinde](audit.md) ayar değişikliğinin adı ve değeri `settings.history_text(told, locale, tell)` ile okunur yazılır. Bu işlev yalnız ayar tablolarını tanır, öteki satırda `None` verir.
