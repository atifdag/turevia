# Mimari

## Depo düzeni

```text
crates/
  turevia-validation/   kurallar ve hata kodları
  turevia-messages/     hazır hata cümleleri
  turevia-form/         form davranışı
  turevia-theme/        renkler ve ölçüler
  turevia-web/          web ekran parçaları
  turevia-desktop/      masaüstü ekran parçaları
  turevia-android/      kuralları Kotlin'e açan köprü
  turevia/              seçilen paketleri tek adla veren giriş paketi
android/                Kotlin ekran parçaları
examples/profile/       örnek form: ortak tanım, web, desktop, android
tools/                  denetim ve derleme betikleri, kitap örneklerini derleyen paket
doc/devbook/            geliştirme belgeleri, Türkçe
doc/userbook/           kullanım kitabı: tr, en, ar
```

Depoda tek bir Cargo çalışma alanı ve tek bir `Cargo.lock` bulunur.

### Paketler

| Paket | Görevi | Bağlı olduğu Turevia paketleri | Yayın |
| --- | --- | --- | --- |
| `turevia-validation` | Yazılanı okur, düzeltir ve denetler; hatayı kodla bildirir | Yok | crates.io |
| `turevia-messages` | Hata kodunu seçilen dilde cümleye çevirir | validation | crates.io |
| `turevia-form` | Alanların değerini, görünen hatayı ve gönderme durumunu tutar | validation | crates.io |
| `turevia-theme` | Renkleri ve ölçüleri tanımlar; CSS ve Kotlin karşılıklarını üretir | Yok | crates.io |
| `turevia-web` | Leptos ile yazılan ekran parçaları | validation, form, theme | crates.io |
| `turevia-desktop` | Iced ile yazılan ekran parçaları | validation, form, theme | crates.io |
| `turevia-android` | UniFFI ile kuralları, formu ve cümleleri Kotlin'e açar | validation, messages, form | Yayımlanmaz |
| `turevia` | Paketleri özellik adıyla açar; kendi kodu yoktur | Seçilenler | crates.io |

`turevia-validation`, `turevia-messages`, `turevia-form` ve `turevia-theme` başka üreticinin paketine bağlı değildir. Kütüphane paketleri içinde Leptos'a yalnız `turevia-web`, Iced'e yalnız `turevia-desktop`, UniFFI'ye yalnız `turevia-android` bağlıdır.

Giriş paketinin özellikleri `validation`, `messages`, `form`, `web` ve `desktop` adlarını taşır. Hiçbiri kendiliğinden açık değildir. `web` ve `desktop`, `form` özelliğini de açar.
