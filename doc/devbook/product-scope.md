# Ürün kapsamı

Turevia, Rust ile web, masaüstü ve telefon uygulaması geliştirenler için açık kaynak bir kütüphane ailesidir.

## Amaç

Bir geliştirici form alanının kuralını bir kez yazar. Aynı kural tarayıcıda, Windows'ta ve Android'de aynı sonucu verir. Yalnız doğrulama isteyen bir servis hiçbir ekran kütüphanesi indirmez.

Genel amaçlı doğrulama paketlerinden farkı üç noktadadır:

- Türkiye'ye özgü bilgileri tanır: T.C. kimlik numarası, telefon, sayı ve tarih yazımı.
- Her hata için hem değişmeyen bir kod hem de Türkçe, İngilizce ve Arapça hazır cümle verir.
- Doğrulama ile form ekranı arasındaki davranışı da üstlenir: hatanın ne zaman görüneceği, odağın nereye gideceği, ikinci gönderimin nasıl engelleneceği.

## Kapsam

### İlk sürümde olanlar

- Doğrulama: zorunlu alan, metin uzunluğu, e-posta, telefon, T.C. kimlik numarası, sayı ve tarih.
- Hata kodları ve üç dilde hazır hata cümleleri.
- Form davranışı.
- Dört ekran parçası: metin kutusu, onay kutusu, düğme ve bunları etiket, açıklama ve hatayla birleştiren form alanı.
- Açık ve koyu görünüm, sağdan sola yazılan dillerde doğru yerleşim.
- Web, Windows ve Android'de çalışan aynı profil formu örneği.
- Türkçe, İngilizce ve Arapça kullanım kitabı.

### İlk sürümde olmayanlar

- iPhone, macOS ve Linux uygulamaları.
- Takvim penceresi, seçim listesi, tablo ve menü. Sayı ve tarih metin kutusuna yazılır.
- Sunucuda çizilen web sayfası.
- Ağ istekleri, oturum açma, önbellek ve veritabanı.
- Yeni bir çizim altyapısı.

### Kaçınılacak sonuçlar

- Aynı kuralın iki yerde yazılması.
- Doğrulama paketinin bir ekran kütüphanesine bağlanması.
- Denenmemiş bir platformun destekleniyor diye duyurulması.

## Örnek uygulama

Profil formunda ad, e-posta, isteğe bağlı telefon, isteğe bağlı doğum tarihi ve bildirim tercihi bulunur. Alanların tanımı, etiketleri ve sahte kayıt işlemi ortak pakettedir; üç uygulama yalnız ekranı çizer. Kayıt hiçbir yere gönderilmez. Kısa bir bekleme ve istenirse hata üretir. Dil ve görünüm uygulamanın içinden değişir.

## Kabul koşulları

| Durum | Beklenen sonuç |
| --- | --- |
| Ad yalnız boşluktan oluşuyor | `required` döner, odak ada gider. |
| Ad “Çağrı”, e-posta doğru | Türkçe harfler korunur, kayıt bir kez çağrılır. |
| Düğmeye art arda basılıyor | İlk kayıt bitmeden ikincisi başlamaz. |
| Kayıt başarısız oluyor | Yazılanlar korunur, yeniden denenebilir. |
| Dil değişiyor | Kod aynı kalır, cümle ve yazım değişir. |
| Dil Arapça | Form sağdan sola dizilir, telefon ve e-posta soldan sağa yazılır. |
| Yalnız klavye kullanılıyor | Form baştan sona doldurulur ve gönderilir. |
| Ekran okuyucu kullanılıyor | Etiket, açıklama, hata ve bekleme durumu okunur. |
| Android'de ekran klavyesi açık | Yazılan alan ve hatası görünür kalır. |
| Boş bir projeye yalnız doğrulama ekleniyor | Hiçbir ekran kütüphanesi indirilmez. |

Bu durumlar üç platformda denenir. Ekran okuyucu denemesi web'de ve Windows'ta Windows Ekran Okuyucusu, Android'de TalkBack ile yapılır. Sesli okumayı ve gerçek Android telefondaki denemeyi proje sahibi, hazır bir adım listesiyle yapar; sürüm bu denemeler geçince yayımlanır. Sonuçlar kullanılan sürümlerle birlikte `doc/devbook/platforms.md` dosyasına yazılır.
