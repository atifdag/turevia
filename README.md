# Turevia

[English guide](https://github.com/atifdag/turevia/blob/main/doc/userbook/en/README.md) | [دليل الاستخدام بالعربية](https://github.com/atifdag/turevia/blob/main/doc/userbook/ar/README.md)

Turevia; web, Windows, macOS, Linux, Android ve iPhone uygulamaları için açık kaynak bir Rust arayüz kütüphanesidir. Kapsamında temalar, form alanları, veri tablosu, grafik, uygulama çerçevesi ve hazır ekranlar bulunur. Türkçe, İngilizce ve Arapçayı destekler.

Geliştirme aşamasındadır, crates.io'da yayımlanmamıştır. Çalışan bölümü doğrulamadır: e-postayı, telefonu, T.C. kimlik numarasını, sayıyı ve tarihi okur, yazarken düzeltir, hatayı üç dilden birinde bir cümleyle anlatır. Hazır ekran parçası yoktur.

## Örnek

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

## Paketler

| Paket | Görevi |
| --- | --- |
| `turevia` | Giriş paketi. `validation` ve `messages` özelliklerinden seçileni açar. |
| `turevia-validation` | Kurallar ve hata kodları |
| `turevia-messages` | Türkçe, İngilizce ve Arapça hazır hata cümleleri |

Bu paketler başka üreticinin paketine bağlı değildir.

## Platformlar

Kurallar ve cümleler başka pakete bağlı olmadan her Rust projesinde kullanılır. Her platformun deneme durumu [platformlar belgesinde](https://github.com/atifdag/turevia/blob/main/doc/devbook/platforms.md) yazar.

## Belgeler

- [Kullanım kitabı](https://github.com/atifdag/turevia/blob/main/doc/userbook/tr/README.md)
- [Geliştirme belgeleri](https://github.com/atifdag/turevia/blob/main/doc/devbook/README.md)
- [Değişiklik listesi](https://github.com/atifdag/turevia/blob/main/CHANGELOG.md)
- [Katkı](https://github.com/atifdag/turevia/blob/main/CONTRIBUTING.md) ve [güvenlik açığı bildirme](https://github.com/atifdag/turevia/blob/main/SECURITY.md)

## Lisans

[MIT](https://github.com/atifdag/turevia/blob/main/LICENSE-MIT) veya [Apache 2.0](https://github.com/atifdag/turevia/blob/main/LICENSE-APACHE); kullanan ikisinden birini seçer. Aksini açıkça belirtmediğiniz sürece, projeye gönderdiğiniz katkı da ek koşul olmadan bu iki lisansla dağıtılır.
