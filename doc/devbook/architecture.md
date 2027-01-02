# Mimari

## Depo düzeni

```text
src/turevia*/           Rust paketleri
src/android/            Kotlin ekran parçaları
src/ios/                Swift ekran parçaları
src/examples/gallery/   örnek uygulama: common, web, desktop, mobile (telefonların Rust bölümü), android, ios
src/examples/records/   ekranından veritabanına kadar çalışan örnek: server, web
tools/                  bütün araçları çalıştıran xtask, yazı tiplerini üreten paket, telefon hazırlığı, kitap örneklerini derleyen paket, tarayıcı testleri
doc/devbook/            geliştirme belgeleri, Türkçe
doc/userbook/           mdBook ile derlenen kullanım kitabı: tr, en, ar
```

Depoda tek bir Cargo çalışma alanı bulunur; `Cargo.toml` ve `Cargo.lock` dosyaları `src` klasöründedir, derleme çıktıları da `src/target` klasörüne yazılır. `tools` altındaki Rust paketleri de aynı çalışma alanına bağlıdır. Bir paketin klasörü, ilk çalışan koduyla birlikte açılır.

## Katmanlar

Bağımlılık hep aşağı doğrudur: ekran davranışı bilir, davranış ekranı bilmez.

| Katman | Paketler | Neye bağlıdır |
| --- | --- | --- |
| Ekran | `web`, `desktop`, `mobile` | Davranış, görünüm ve bir ekran kütüphanesi |
| Görünüm | `theme`, `fonts` | Hiçbir pakete |
| Davranış | `form`, `data`, `shell`, `screens`, `export` | Kurallara |
| Sunucu | `config`, `log` | Kurallara |
| Kurallar | `locale`, `validation`, `messages` | `locale` hiçbir pakete, ötekiler ona |

Seçme, sıralama, taşıma, grafiği yerleştirme ve bir tuşun ne yapacağı gibi kararlar davranış katmanındadır ve ekran açmadan sınanır. Ekran paketi yalnız çizer, olayı iletir ve sonucu gösterir.

## Paketler

| Paket | Görevi | Bağlı olduğu Turevia paketleri | Yayın |
| --- | --- | --- | --- |
| `turevia-locale` | Dili ve yönünü tanımlar; çeviri dosyalarını okur; sayı, para, tarih ve saati yazar ve okur; takvimi hesaplar; I, ı, İ ve i harflerini ayırmadan arar | Yok | crates.io |
| `turevia-validation` | Yazılanı okur, düzeltir ve denetler; hatayı kodla bildirir | locale | crates.io |
| `turevia-messages` | Hata kodunu cümleye çevirir; “Kaydet”, “Bugün” gibi ortak sözleri üç dilde verir | locale, validation | crates.io |
| `turevia-form` | Alanların değerini, görünen hatayı, gönderme durumunu ve adımları tutar | locale, validation | crates.io |
| `turevia-data` | Süzer, sıralar, seçer, sayfalar; ağacı, hesap tablosunu ve grafiği hesaplar | form, locale, validation | crates.io |
| `turevia-export` | Kayıtları Excel dosyasına ve yazdırılacak sayfaya yazar | locale, data, messages | crates.io |
| `turevia-shell` | Bildirimlerin sırasını, gezinmeyi, çerçevenin bölgelerini ve panellerini, komut paletini ve kısayolları yönetir; saklama yerini ve tercihleri tanımlar | locale, messages, theme | crates.io |
| `turevia-screens` | Takvim, iş panosu, yazışma, e-posta, not ve zaman çizelgesinin davranışını tutar | locale, messages, theme | crates.io |
| `turevia-theme` | Renkleri, temaları, ölçüleri ve simgeleri tanımlar; CSS, Kotlin ve Swift karşılıklarını üretir | Yok | crates.io |
| `turevia-fonts` | Açık lisanslı yazı tipi dosyalarını taşır | Yok | crates.io |
| `turevia-web` | Leptos ile yazılan ekran parçaları | Kurallar, davranış, görünüm | crates.io |
| `turevia-desktop` | Iced ile yazılan ekran parçaları | Kurallar, davranış, görünüm | crates.io |
| `turevia-mobile` | UniFFI ile kuralları, yazıları ve davranışı Kotlin'e ve Swift'e açar | Kurallar, davranış | Yayımlanmaz |
| `turevia-config` | Uygulamanın açılırken okuduğu ayarları tanımlar, kaynaklardan okur, eksik ve yanlış değeri anlatır | locale, messages | Örnek üründe çalışınca |
| `turevia-api` | Ekran ile sunucu arasındaki yazıları hazırlar ve okur: hata yanıtı, hata kodu, istek anahtarı, cihazdaki hatanın bildirimi, tablonun sorusu ve yanıtı, formun değerleri, girişin adımları ve açık oturumlar | data, form, locale, shell, validation | Örnek üründe çalışınca |
| `turevia-log` | `tracing` satırlarına isteğin bilgisini ekler, gizli değerleri yıldızlar, seçilen yerlere yazar | api, config, locale, validation; seçilirse db | Örnek üründe çalışınca |
| `turevia-db` | Tabloları tanımlar, sorguyu kurar, bağlantıları paylaştırır, tabloları yeni sürüme geçirir, kurumları ayırır | locale, messages, validation | Örnek üründe çalışınca |
| `turevia-postgres`, `turevia-sqlserver`, `turevia-sqlite` | Sorguyu kendi veritabanının diline çevirir, çalıştırır ve hatasını ortak türe ayırır | db, locale, validation | Örnek üründe çalışınca |
| `turevia-audit` | Değişikliğin izini değişiklikle aynı işte yazar, oynanmış kaydı bulur | db, validation | Örnek üründe çalışınca |
| `turevia-settings` | Ayarı tanımlar, kurum, sistem ve varsayılan sırasıyla okur, formunu çıkarır; tablolar `database` özelliğindedir | config, form, validation; `database` ile audit, db | Örnek üründe çalışınca |
| `turevia-account` | Hesap, kurum üyeliği, giriş yöntemleri, ikinci adım, davet, parola yenileme, giriş kuralları ve oturum | audit, config, db, locale, validation | Örnek üründe çalışınca |
| `turevia-access` | Modül, izin, rol, birim, paylaşım ve menü; karar ve rollü davet | audit, db, validation; `account` özelliğiyle account |
| `turevia-privacy` | Kişisel sütunlar üzerinden kişinin verisini dışa verir ve siler, rızayı kaydeder | audit, db | Örnek üründe çalışınca |
| `turevia-server` | Tablonun sorusunu veritabanından yanıtlar, yinelenen isteği tanır | data, db, validation | Örnek üründe çalışınca |
| `turevia-axum` | Axum sunucusunda hatayı yanıta çevirir, isteği numaralar, kullanıcının dilini okur; `account` özelliğiyle giriş yollarını ve çerezleri yönetir | account, api, db, locale, log, server, validation | Örnek üründe çalışınca |
| `turevia-testing` | Uygulamanın sınamalarına uydurma veri, geçici veritabanı, saat, ileti kutusu ve bellekte ekran verir | db, locale; seçilirse desktop ve veritabanları | Örnek üründe çalışınca |
| `turevia` | Paketleri özellik adıyla açar; kendi kodu yoktur | Seçilenler | crates.io |

- Kurallar katmanı, `form`, `data`, `shell`, `screens` ve `theme` başka üreticinin paketine bağlı değildir. `export` yalnız dosya biçimlerinin gerektirdiği paketleri kullanır.
- Sunucu paketleri ekran ve görünüm paketlerine bağlanmaz; `turevia` giriş paketine girmez, ayrıca eklenir. Bir sunucu paketi, bir örnek üründe baştan sona çalıştığı görülene kadar `publish = false` taşır. Ortak davranışları [sunucu belgesindedir](server.md).
- Leptos'a yalnız `turevia-web`, Iced'e yalnız `turevia-desktop`, UniFFI'ye yalnız `turevia-mobile` ve onun kodunu üreten `tools/phone` bağlıdır.
- Yazı tipi dosyaları büyüktür ve kendi lisansını taşır; bu yüzden ayrı pakettedir ve istemeyen uygulamaya inmez.

## Giriş paketi

Özellikler paketlerin adını taşır: `locale`, `validation`, `messages`, `form`, `data`, `export`, `shell`, `screens`, `theme`, `fonts`, `web` ve `desktop`. Hiçbiri kendiliğinden açık değildir. `web` ve `desktop`, çizdikleri davranışı da açar; `export` ve `fonts` ayrıca seçilir. `gpu`, `desktop` ekranını ekran kartına çizdirir; [platformlar belgesi](platforms.md#masaüstünde-ekran-kartı) anlatır. `vault`, masaüstünde işletim sisteminin şifreli kasasını açar; sunucusu olmayan uygulamaya kasa paketleri inmez.

## Web

Parça tek bir Leptos kaynağından hem sunucuda hem tarayıcıda çizilir. `turevia-web`, Leptos'un `csr`, `ssr` ve `hydrate` özelliklerinden hiçbirini açmaz; hangisinin kullanılacağını uygulama seçer. İki yolda aynı HTML'in çıktığı testle denetlenir. Parça ilk çiziminde ekran genişliği, saat veya tarayıcı ayarı okumaz; yoksa sunucudan gelen sayfa tarayıcıda değişirdi. Sunucunun çizdiği sayfanın dili sayfanın kendisinden okunur.
