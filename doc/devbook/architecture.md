# Mimari

## Depo düzeni

```text
crates/
  turevia-locale/       diller, sayı, tarih ve saat yazımı, takvim, arama
  turevia-validation/   kurallar ve hata kodları
  turevia-messages/     hazır hata cümleleri ve parçaların sözleri
  turevia-form/         form davranışı
  turevia-data/         tablo, filtre, ağaç, grafik ve hesap tablosu davranışı
  turevia-export/       Excel ve PDF dosyası
  turevia-shell/        bildirim sırası, gezinme, komut paleti ve kısayollar
  turevia-screens/      takvim, pano, yazışma, e-posta ve not davranışı
  turevia-theme/        renkler, temalar, ölçüler ve simgeler
  turevia-fonts/        yazı tipi dosyaları
  turevia-web/          web ekran parçaları
  turevia-desktop/      masaüstü ekran parçaları
  turevia-mobile/       kuralları Kotlin'e ve Swift'e açan köprü
  turevia/              seçilen paketleri tek adla veren giriş paketi
android/                Kotlin ekran parçaları
ios/                    Swift ekran parçaları
examples/gallery/       örnek uygulama: ortak bölüm, web, desktop, android, ios
tools/                  denetim ve derleme betikleri, kitap örneklerini derleyen paket
doc/devbook/            geliştirme belgeleri, Türkçe
doc/userbook/           kullanım kitabı: tr, en, ar
```

Depoda tek bir Cargo çalışma alanı ve tek bir `Cargo.lock` bulunur. Bir paketin klasörü, ilk çalışan koduyla birlikte açılır.

## Katmanlar

Bağımlılık hep aşağı doğrudur: ekran davranışı bilir, davranış ekranı bilmez.

| Katman | Paketler | Neye bağlıdır |
| --- | --- | --- |
| Ekran | `web`, `desktop`, `mobile` | Davranış, görünüm ve bir ekran kütüphanesi |
| Görünüm | `theme`, `fonts` | Hiçbir pakete |
| Davranış | `form`, `data`, `shell`, `screens`, `export` | Kurallara |
| Kurallar | `locale`, `validation`, `messages` | `locale` hiçbir pakete, ötekiler ona |

Seçme, sıralama, taşıma, grafiği yerleştirme ve bir tuşun ne yapacağı gibi kararlar davranış katmanındadır ve ekran açmadan sınanır. Ekran paketi yalnız çizer, olayı iletir ve sonucu gösterir.

## Paketler

| Paket | Görevi | Bağlı olduğu Turevia paketleri | Yayın |
| --- | --- | --- | --- |
| `turevia-locale` | Dili ve yönünü tanımlar; sayı, para, tarih ve saati yazar ve okur; takvimi hesaplar; I, ı, İ ve i harflerini ayırmadan arar | Yok | crates.io |
| `turevia-validation` | Yazılanı okur, düzeltir ve denetler; hatayı kodla bildirir | locale | crates.io |
| `turevia-messages` | Hata kodunu cümleye çevirir; “Temizle”, “Bugün” gibi parça sözlerini üç dilde verir | locale, validation | crates.io |
| `turevia-form` | Alanların değerini, görünen hatayı, gönderme durumunu ve adımları tutar | locale, validation | crates.io |
| `turevia-data` | Süzer, sıralar, seçer, sayfalar; ağacı, hesap tablosunu ve grafiği hesaplar | locale, validation | crates.io |
| `turevia-export` | Kayıtları Excel ve PDF dosyasına yazar | locale, data | crates.io |
| `turevia-shell` | Bildirimlerin sırasını, gezinmeyi, panelleri, komut paletini ve kısayolları yönetir | locale | crates.io |
| `turevia-screens` | Takvim, iş panosu, yazışma, e-posta, not ve zaman çizelgesinin davranışını tutar | locale | crates.io |
| `turevia-theme` | Renkleri, temaları, ölçüleri ve simgeleri tanımlar; CSS, Kotlin ve Swift karşılıklarını üretir | Yok | crates.io |
| `turevia-fonts` | Açık lisanslı yazı tipi dosyalarını taşır | Yok | crates.io |
| `turevia-web` | Leptos ile yazılan ekran parçaları | Kurallar, davranış, görünüm | crates.io |
| `turevia-desktop` | Iced ile yazılan ekran parçaları | Kurallar, davranış, görünüm | crates.io |
| `turevia-mobile` | UniFFI ile kuralları ve davranışı Kotlin'e ve Swift'e açar | Kurallar, davranış | Yayımlanmaz |
| `turevia` | Paketleri özellik adıyla açar; kendi kodu yoktur | Seçilenler | crates.io |

- Kurallar katmanı, `form`, `data`, `shell`, `screens` ve `theme` başka üreticinin paketine bağlı değildir. `export` yalnız dosya biçimlerinin gerektirdiği paketleri kullanır.
- Leptos'a yalnız `turevia-web`, Iced'e yalnız `turevia-desktop`, UniFFI'ye yalnız `turevia-mobile` bağlıdır.
- Yazı tipi dosyaları büyüktür ve kendi lisansını taşır; bu yüzden ayrı pakettedir ve istemeyen uygulamaya inmez.

## Giriş paketi

Özellikler paketlerin adını taşır: `locale`, `validation`, `messages`, `form`, `data`, `export`, `shell`, `screens`, `theme`, `fonts`, `web` ve `desktop`. Hiçbiri kendiliğinden açık değildir. `web` ve `desktop`, çizdikleri davranışı da açar; `export` ve `fonts` ayrıca seçilir.

## Web

Parça tek bir Leptos kaynağından hem sunucuda hem tarayıcıda çizilir. `turevia-web`, Leptos'un `csr`, `ssr` ve `hydrate` özelliklerinden hiçbirini açmaz; hangisinin kullanılacağını uygulama seçer. İki yolda aynı HTML'in çıktığı testle denetlenir. Parça ilk çiziminde ekran genişliği, saat veya tarayıcı ayarı okumaz; yoksa sunucudan gelen sayfa tarayıcıda değişirdi.
