# Turevia

[English guide](https://github.com/atifdag/turevia/blob/main/doc/userbook/en/index.md) | [دليل الاستخدام بالعربية](https://github.com/atifdag/turevia/blob/main/doc/userbook/ar/index.md)

Turevia, Rust ile web, masaüstü ve telefon uygulaması geliştirenler için açık kaynak bir arayüz kütüphanesidir. Bir uygulamanın ekranını kuran parçaları, bu parçaların ortak davranışını ve görünümünü birlikte verir: düğmeden form alanına, veri tablosundan grafiğe, menüden takvim ekranına kadar.

Turevia is an open source user interface library for people who build web, desktop and phone apps with Rust. It brings the components of an app, their shared behavior and their look together: from buttons and form fields to data tables, charts, menus and ready screens such as a calendar or a task board. It runs on the web, Windows, macOS, Linux, Android and iPhone, speaks Turkish, English and Arabic with right-to-left layout, and works with a keyboard and a screen reader. Start with the [English guide](https://github.com/atifdag/turevia/blob/main/doc/userbook/en/index.md) or try the [live example](https://atifdag.github.io/turevia/).

**Canlı örnek:** [atifdag.github.io/turevia](https://atifdag.github.io/turevia/). Bütün parçalar ve hazır ekranlar tarayıcıda denenebilir.

- **Altı platform:** Web, Windows, macOS, Linux, Android ve iPhone. Kurallar ve davranış bir kez yazılır, ekran her platformun alışkanlığına uyar.
- **Üç dil:** Türkçe, İngilizce ve Arapça hazır gelir; sağdan sola yerleşim desteklenir. Uygulama başka dil ekleyebilir.
- **Altı tema:** Sade, Turevia, Bahar, Yaz, Güz ve Kış; her biri açık ve koyu. Uygulama kendi temasını ekleyebilir.
- **Herkes için kullanım:** Her parça klavyeyle, ekran okuyucuyla ve büyütülmüş yazıyla kullanılır.
- **Parça parça kurulum:** Yalnız gereken paket eklenir. Doğrulama isteyen bir servis ekran kütüphanesi indirmez.

## Bölümler

| Bölüm | İçindekiler |
| --- | --- |
| Temel | Temalar, yazı tipi, simgeler, ölçüler, cam etkisi, düğme, klavye ve ekran okuyucu altyapısı |
| Form | Doğrulama, hata cümleleri, metin, sayı, tarih, seçim, renk ve dosya alanları, adım adım form |
| Geri bildirim | Bildirim, onay penceresi, uyarı, ilerleme, rozet |
| Veri | Tablo, filtre, arama, ağaç, grafik, özet kartları, hesap tablosu, Excel ve PDF'e aktarma |
| Uygulama çerçevesi | Gezinme, paneller, menüler, komut paleti, kısayollar, ayarlar, giriş ekranı |
| Hazır ekranlar | Takvim, iş panosu, yazışma, e-posta, notlar, zaman çizelgesi, kişiler, tanıtım sayfaları, kod düzenleyicisi |

Parçaların tam listesi [geliştirme belgelerindedir](https://github.com/atifdag/turevia/blob/main/doc/devbook/components.md).

## Örnek

Telefon numarasını okumak ve hatayı Türkçe anlatmak:

```toml
[dependencies]
turevia = { version = "0.1", features = ["messages"] }
```

```rust
use turevia::messages::Messages;
use turevia::locale::Locale;
use turevia::validation::{PhoneRule, Rule, require};

let locale = Locale::TURKISH;
assert_eq!(PhoneRule.read(&locale, "0312 000 00 00"), Ok(Some("+903120000000".to_owned())));

let error = PhoneRule.read(&locale, "0312").unwrap_err();
assert_eq!(error.code.id(), "invalid_phone");
assert_eq!(
    Messages::TURKISH.text(&error, &locale).unwrap(),
    "Numarayı ülke ve alan koduyla yazın: +90 312 000 00 00",
);
assert_eq!(require(PhoneRule.read(&locale, "").unwrap()).unwrap_err().code.id(), "required");
```

## Paketler

| Paket | Görevi |
| --- | --- |
| `turevia` | Giriş paketi. `locale`, `validation`, `messages`, `form`, `data`, `export`, `shell`, `screens`, `theme`, `fonts`, `web`, `desktop`, `gpu` ve `vault` özelliklerinden seçileni açar. |
| `turevia-locale` | Dillerin yönü, sayı, para, tarih ve saat yazımı, para hesabı, iş günü hesabı, takvim, arama, çeviri dosyaları |
| `turevia-validation` | Metin, e-posta, telefon, T.C. kimlik numarası, IBAN, vergi numarası, plaka, posta kodu, kart numarası, tek kullanımlık kod, sayı, para, tarih, saat, renk, seçim ve dosya kuralları; hata kodları |
| `turevia-messages` | Türkçe, İngilizce ve Arapça hazır hata cümleleri ve “Kaydet” gibi ortak sözler |
| `turevia-form` | Alanların değeri, görünen hata, gönderme ve adımlar; liste, takvim ve sürgü davranışı |
| `turevia-data` | Tablonun aranması, süzülmesi, sıralanması, sayfaları, seçimi ve sütun ayarları; grafiklerin ölçüleri, ağaç, konum yolu, pano ve hesap tablosu |
| `turevia-export` | Kayıtların Excel dosyasına yazılması ve yazdırılacak rapor |
| `turevia-theme` | Temalar, ölçüler ve simgeler; CSS, Kotlin ve Swift karşılıkları |
| `turevia-fonts` | Temaların yazı tipleri: Turevia Sans ve Turevia Serif |
| `turevia-shell` | Gezinme menüsü, menüler, komut paleti, kısayollar, paneller, bildirimlerin sırası ve tercihlerin saklanması |
| `turevia-screens` | İş panosu, takvim, akış, sohbet, e-posta, not ve kayan kartların davranışı |
| `turevia-web` | Leptos ile yazılan web parçaları |
| `turevia-desktop` | Iced ile yazılan masaüstü parçaları; klavye ve ekran okuyucu bağı |
| `turevia-config` | Uygulamanın açılırken okuduğu ayarlar: dosya, ortam ve komut satırı, gizli değerler; depodan kullanılır |
| `turevia-api` | Ekran ile sunucunun ortak dili: tablonun sorusu ve yanıtı, formun değerleri, girişin adımları, hata yanıtı, hata kodu, istek anahtarı, cihazdaki hatanın bildirilmesi; depodan kullanılır |
| `turevia-log` | Uygulamanın günlüğü: istek numarası, gizli değerlerin yıldızlanması, çalışırken değişen düzey, yazılacak yerler; depodan kullanılır |
| `turevia-db` | Veritabanı katmanı: tek tanımdan tablolar, yazı yazmadan kurulan sorgular, birlikte yapılan işler, sürümlü tablo değişikliği, kurumların kayıtlarını ayırmak; depodan kullanılır |
| `turevia-postgres`, `turevia-sqlserver`, `turevia-sqlite` | Veritabanı katmanının PostgreSQL, SQL Server ve SQLite bağlantıları; depodan kullanılır |
| `turevia-audit` | Değişiklik izi: kimin neyi neyden neye değiştirdiği, oynanmış kaydın bulunması; depodan kullanılır |
| `turevia-settings` | Ayarlar: tek tanım, kurumun ve sistemin değeri, sınırlar, kendiliğinden çıkan form; depodan kullanılır |
| `turevia-account` | Hesap, giriş, ikinci adım, davet, parola yenileme ve oturum; henüz bağımsız gözden geçirilmedi, depodan kullanılır |
| `turevia-access` | Modüller, izinler, roller, birimler ve menü: kimin neyi yapabileceğine sunucuda tek yerde karar verir; depodan kullanılır |
| `turevia-privacy` | Kişisel veri: bir kişinin bütün verisini dışa verme ve silme, açık rızanın kaydı; depodan kullanılır |
| `turevia-server` | Sunucuda sayfa sayfa liste ve yinelenen kayıt isteğinin tanınması; depodan kullanılır |
| `turevia-axum` | Sunucu parçalarının Axum bağlantısı: hata yanıtı, istek numarası, kullanıcının dili, giriş ve oturum yolları; depodan kullanılır |
| `turevia-testing` | Sınama araçları: uydurma veri, geçici veritabanı, elle ilerletilen saat, sahte ileti kutusu, bellekte açılan masaüstü ekranı; depodan kullanılır |
| `turevia-mobile` | Kuralları ve yazıları UniFFI ile Kotlin'e ve Swift'e açan köprü; depodan kullanılır |

Android parçaları Jetpack Compose ile yazılmıştır ve [`src/android`](https://github.com/atifdag/turevia/blob/main/src/android) klasöründedir; iPhone parçaları SwiftUI ile yazılmıştır ve [`src/ios`](https://github.com/atifdag/turevia/blob/main/src/ios) klasöründedir.

Ekran ve sunucu paketleri dışındaki paketler başka üreticinin paketine bağlı değildir ve Rust'ın çalıştığı her yerde kullanılır. Platformların koşulları [platformlar belgesindedir](https://github.com/atifdag/turevia/blob/main/doc/devbook/platforms.md).

## Belgeler

- [Kullanım kitabı](https://github.com/atifdag/turevia/blob/main/doc/userbook/tr/index.md)
- [Geliştirme belgeleri](https://github.com/atifdag/turevia/blob/main/doc/devbook/index.md)
- [Değişiklik listesi](https://github.com/atifdag/turevia/blob/main/CHANGELOG.md)
- [Katkı](https://github.com/atifdag/turevia/blob/main/CONTRIBUTING.md) ve [güvenlik açığı bildirme](https://github.com/atifdag/turevia/blob/main/SECURITY.md)

## Lisans

[MIT](https://github.com/atifdag/turevia/blob/main/LICENSE-MIT) veya [Apache 2.0](https://github.com/atifdag/turevia/blob/main/LICENSE-APACHE); kullanan ikisinden birini seçer. Aksini açıkça belirtmediğiniz sürece, projeye gönderdiğiniz katkı da ek koşul olmadan bu iki lisansla dağıtılır.
