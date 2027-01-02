# Dil ve yazım

`turevia-locale` bir dilin yazım alışkanlıklarını tutar. Dil yedi bilgiden oluşur: kısa adı, yazı yönü, sayı yazımı, tarih yazımı, saat yazımı, haftanın ilk günü ve sayıya göre değişen biçimleri.

| Dil | Kısa adı | Yönü | Sayı | Tarih | Saat | Haftanın ilk günü |
| --- | --- | --- | --- | --- | --- | --- |
| Türkçe | `tr` | Soldan sağa | `1.234,50` | `25.12.2026` | `14:30` | Pazartesi |
| İngilizce | `en` | Soldan sağa | `1,234.50` | `12/25/2026` | `2:30 PM` | Pazar |
| Arapça | `ar` | Sağdan sola | `1,234.50` | `25/12/2026` | `2:30 م` | Cumartesi |

- Üç dil hazır gelir, liste kapalı değildir. Uygulama kendi dilini bu bilgilerle tanımlar.
- Uygulama dil vermezse ekran parçaları ortamın dilini kullanır: bilgisayarda ve telefonda işletim sisteminin, web'de tarayıcının dil listesindeki ilk hazır dil seçilir. Listede hazır dil yoksa İngilizce kullanılır. Bölge ayrılmaz: `tr-TR` ve `tr-CY` Türkçedir.
- Sunucuda çizilen web sayfasında dili, tarayıcının gönderdiği `Accept-Language` başlığından sunucu seçer; tarayıcı sayfayı aynı dille devralır.
- Uygulama sunduğu dilleri bildirebilir; ortamın dili o zaman yalnız onların arasından seçilir. Listeye kendi dilini ekleyebilir, hazır bir dili çıkarabilir. Listede İngilizce yoksa ilk dil onun yerini tutar.
- Uygulamanın veya kullanıcının seçtiği dil, ortamın dilinden önce gelir. Seçimi `Preferences` saklar; saklanan dil artık sunulmuyorsa ortamın diline dönülür.
- Dil türlerini yalnız bu paket verir; öteki paketler onları kendi adıyla yeniden sunmaz.
- Sayı, kesir basamaklarıyla birlikte tam sayı olarak tutulur: iki basamakta `1.234,50`, `123450` olur.
- Para, birimin işareti öne konarak yazılır: `₺1.234,50`. Birim; kodu, işareti ve kesir basamaklarının sayısıdır. Türk lirası, dolar ve avro hazır gelir, uygulama başkasını tanımlar.
- Para hesabı tam sayıyla yapılır: toplama, çarpma, yüzde, bölme, paylaştırma ve kurla çevirme. Yuvarlama sonuçta bir kez olur. Paylar toplanınca tutarın kendisi çıkar. Farklı para birimleri toplanmaz; sığmayan sonuç kesilmez, hata döner.
- İş günü hesabı kurumun hafta sonuna ve tatillerine göre yapılır. Türkiye'nin günü değişmeyen resmi tatilleri hazırdır; dini bayramları kurum ekler, çünkü günleri her yıl değişir. Vade tatile denk gelirse sonraki iş gününe kayar.
- Saat 24 saatlik yazılışıyla her dilde okunur; 12 saatlik dilde yanındaki işaret (`AM`, `PM`, `ص`, `م`) de okunur. Saniye tutulmaz.
- Tarih ile saat tek değer olarak `2026-12-25T14:30` biçiminde saklanır. Saat dilimi tutulmaz; değer kullanıcının yazdığı yerel saattir.
- Takvim Miladidir. Ay eklenince gün yeni ayda yoksa ayın son günü alınır: 31 Ocak'tan bir ay sonrası 28 Şubat'tır.
- Dosya boyutu 1024'ün katlarıyla ve en çok bir kesir basamağıyla yazılır: `1,5 MB`.
- Arap rakamları (`١٢٣` ve `۱۲۳`) her dilde okunur, `0`–`9` olarak saklanır.
- Başka dilin işaretleriyle yazılmış sayı okunmaz. Sıfırla başlayan `0.500` binlik sayılmaz.
- Metnin kendi yönünü ilk harfi belirler; harfi olmayan metnin yönü yoktur.
- Arama büyük ve küçük harfi ayırmaz; I, ı, İ ve i aynı sayılır. “yildiz” yazan “Yıldız”ı bulur. Boş arama hiçbir şey bulmaz.
- Paket bugünün tarihini kendisi okumaz, uygulama verir.

## Sıralama

Metin, seçili dilin `alphabet` değerindeki harf sırasıyla dizilir: Türkçede “ç” “c” ile “d”nin, “ı” “h” ile “i”nin arasında durur. Büyük ve küçük harf sırayı değiştirmez. Alfabede olmayan işaretli harf işaretsiz gibi dizilir: İngilizcede “ç” “c” sayılır. Rakam ve işaretler harflerden önce, başka yazının harfleri dilin kendi harflerinden sonra gelir.

## Çeviri dosyaları

Ekranda görünen veya ekran okuyucuda okunan yazılar kodda değil, dil başına bir dosyada durur: `tr.ftl`, `en.ftl`, `ar.ftl`. Dosya Fluent biçimindedir: `save = Kaydet`. Değişen yer `{ $limit }` ile yazılır; sayıya göre değişen yazı `one`, `few`, `other` gibi biçimlerini yan yana verir. Fluent'in öteki özellikleri kullanılmaz, kullanan yazı derlemeyi durdurur.

- Kütüphanenin hazır yazıları `turevia-messages/texts` klasöründedir: `messages` hata cümlelerini, `words` “Kaydet”, “Vazgeç” ve “Bugün” gibi ortak sözleri, `calendar` ay ve gün adlarını taşır.
- Uygulama kendi yazıları için aynı biçimde dosya ekler ve onları `texts!` ile okur. Dosyalar derlenirken okunur, program çalışırken dosya aranmaz.
- Bir dilde eksik, boş, fazla veya yinelenen yazı derlemeyi durdurur.
- Seçili dilin dosyası yoksa İngilizce dosya, o da yoksa ilk yazılan dosya kullanılır.
- Uygulama hazır yazıyı değiştirebilir ve onlara yeni dil ekleyebilir. Dosyasına yalnız değiştirdiği satırları yazar; kalanı temel aldığı dilden gelir. Hazır yazılarda bulunmayan anahtar derlemeyi durdurur. Değişiklik, kütüphanenin parçaları dahil o yazının kullanıldığı her yerde geçerlidir.
- Telefonda yazılar aynı dosyalardan, UniFFI üzerinden gelir; Kotlin ve Swift için ayrı çeviri dosyası tutulmaz.
- Depoda çeviri dosyası iki yerde durur: kütüphanenin hazır yazıları `turevia-messages/texts` klasöründe, örnek uygulamanın yazıları `src/examples/gallery/common/texts` klasöründe. Kitaptaki örnekler ayrı çeviri dosyası tutmaz, örnek uygulamanın yazı takımını kullanır. Tek ayrıcalık, hazır yazının değiştirilmesini gösteren ders dosyalarıdır (`tools/book/texts`).
- Aynı söz iki kez çevrilmez: bu iki yerde, bütün dillerde aynı yazılan iki anahtar hatadır. Örnek uygulama hazır sözü kendi dosyasına yazmaz, `Words` içinden alır. Yazısı aynı, anlamı ayrı olan söz denetime adıyla yazılır.
- Uygulamaya da aynısı önerilir: yazılar tek takımda durur, masaüstü, web ve telefon bölümleri onu paylaşır; hazır söz yeniden çevrilmez.
