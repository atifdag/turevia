# Turevia

[English guide](https://github.com/atifdag/turevia/blob/main/doc/userbook/en/README.md) | [دليل الاستخدام بالعربية](https://github.com/atifdag/turevia/blob/main/doc/userbook/ar/README.md)

Turevia, Rust ile web, masaüstü ve telefon uygulaması geliştirenler için açık kaynak bir arayüz kütüphanesidir. Bir uygulamanın ekranını kuran parçaları, bu parçaların ortak davranışını ve görünümünü birlikte verir: düğmeden form alanına, veri tablosundan grafiğe, menüden takvim ekranına kadar.

- **Altı platform:** Web, Windows, macOS, Linux, Android ve iPhone. Kurallar ve davranış bir kez yazılır, ekran her platformun alışkanlığına uyar.
- **Üç dil:** Türkçe, İngilizce ve Arapça hazır gelir; sağdan sola yerleşim desteklenir. Uygulama başka dil ekleyebilir.
- **Beş tema:** Turevia, Bahar, Yaz, Güz ve Kış; her biri açık ve koyu. Uygulama kendi temasını ekleyebilir.
- **Herkes için kullanım:** Her parça klavyeyle, ekran okuyucuyla ve büyütülmüş yazıyla kullanılır.
- **Parça parça kurulum:** Yalnız gereken paket eklenir. Doğrulama isteyen bir servis ekran kütüphanesi indirmez.

## Bölümler ve durumları

İlk sürüm bütün bölümleri içerir.

| Bölüm | İçindekiler | Durum |
| --- | --- | --- |
| Temel | Temalar, yazı tipi, simgeler, ölçüler, cam etkisi, düğme, klavye ve ekran okuyucu altyapısı | Geliştiriliyor |
| Form | Doğrulama kuralları ve hata cümleleri | Kullanılabilir |
| Form | Metin, sayı, tarih, seçim, renk ve dosya alanları, adım adım form | Sırada |
| Geri bildirim | Bildirim, onay penceresi, uyarı, ilerleme, rozet | Sırada |
| Veri | Tablo, filtre, arama, ağaç, grafik, özet kartları, hesap tablosu, Excel ve PDF'e aktarma | Sırada |
| Uygulama çerçevesi | Gezinme, paneller, menüler, komut paleti, kısayollar, ayarlar, giriş ekranı | Sırada |
| Hazır ekranlar | Takvim, iş panosu, yazışma, e-posta, notlar, zaman çizelgesi, kişiler, tanıtım sayfaları, kod düzenleyicisi | Sırada |

Parçaların tam listesi [geliştirme belgelerindedir](https://github.com/atifdag/turevia/blob/main/doc/devbook/components.md).

## Örnek

Kullanılabilir bölümden bir örnek: telefon numarasını okumak ve hatayı Türkçe anlatmak.

```toml
[dependencies]
turevia = { git = "https://github.com/atifdag/turevia", features = ["messages"] }
```

```rust
use turevia::messages::Messages;
use turevia::validation::{Locale, PhoneRule, Rule, require};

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

## Kullanılabilen paketler

| Paket | Görevi |
| --- | --- |
| `turevia` | Giriş paketi. `validation` ve `messages` özelliklerinden seçileni açar. |
| `turevia-validation` | Metin, e-posta, telefon, T.C. kimlik numarası, sayı ve tarih kuralları; hata kodları |
| `turevia-messages` | Türkçe, İngilizce ve Arapça hazır hata cümleleri |

Bu paketler başka üreticinin paketine bağlı değildir ve Rust'ın çalıştığı her yerde kullanılır. Her platformun deneme durumu [platformlar belgesindedir](https://github.com/atifdag/turevia/blob/main/doc/devbook/platforms.md).

## Belgeler

- [Kullanım kitabı](https://github.com/atifdag/turevia/blob/main/doc/userbook/tr/README.md)
- [Geliştirme belgeleri](https://github.com/atifdag/turevia/blob/main/doc/devbook/README.md)
- [Değişiklik listesi](https://github.com/atifdag/turevia/blob/main/CHANGELOG.md)
- [Katkı](https://github.com/atifdag/turevia/blob/main/CONTRIBUTING.md) ve [güvenlik açığı bildirme](https://github.com/atifdag/turevia/blob/main/SECURITY.md)

## Lisans

[MIT](https://github.com/atifdag/turevia/blob/main/LICENSE-MIT) veya [Apache 2.0](https://github.com/atifdag/turevia/blob/main/LICENSE-APACHE); kullanan ikisinden birini seçer. Aksini açıkça belirtmediğiniz sürece, projeye gönderdiğiniz katkı da ek koşul olmadan bu iki lisansla dağıtılır.
