# Ürün kapsamı

Turevia, Rust ile web, masaüstü ve telefon uygulaması geliştirenler için açık kaynak bir arayüz kütüphanesidir. Renklerden veri tablosuna, form alanından takvim ekranına kadar bir uygulamanın arayüzünü kuran parçaları ve bunların kullanım kurallarını verir.

## Amaç

Bir uygulamanın kuralı ve davranışı bir kez yazılır; web'de, bilgisayarda ve telefonda aynı sonucu verir. Ekran ise her platformun alışkanlığına uyar.

Benzer kütüphanelerden farkı dört noktadadır:

- Türkiye'ye özgü bilgileri tanır: T.C. kimlik numarası, telefon, sayı ve tarih yazımı.
- Türkçe, İngilizce ve Arapça hazırdır; sağdan sola yazılan dillerde yerleşim baştan sona döner.
- Klavye, ekran okuyucu ve büyütülmüş yazı her parçanın bitme koşuludur.
- Parçalar birbirinden ayrı kullanılır. Yalnız doğrulama isteyen bir servis hiçbir ekran kütüphanesi indirmez.

## Kapsam

İlk sürüm altı grubun hepsini, bütün platformlarda içerir. Gruplar tamamlanmadan sürüm yayımlanmaz.

| Grup | İçindekiler |
| --- | --- |
| Temel | Renkler, dört tema, açık ve koyu görünüm, cam etkisi, yazı tipi, simgeler, ölçüler, düğme, klavye ve ekran okuyucu altyapısı |
| Form | Doğrulama, hata cümleleri, form davranışı, bütün form alanları, dosya yükleme, adım adım form |
| Geri bildirim | Bildirim, onay penceresi, uyarı şeridi, ilerleme, rozet |
| Veri | Tablo, filtre, arama, sıralama, ağaç, grafik, özet kartları, hesap tablosu, dışa aktarma |
| Uygulama çerçevesi | Gezinme, paneller, menüler, komut paleti, kısayollar, ayarlar, giriş ve açılış ekranı |
| Hazır ekranlar | Takvim, iş panosu, yazışma, e-posta, notlar, zaman çizelgesi, kişiler, tanıtım sayfaları, kod düzenleyicisi ve konsol |

Parçaların tam listesi ve hangi platformda bulundukları [ekran parçaları](components.md) belgesindedir. Platformlar web, Windows, macOS, Linux, Android ve iPhone'dur; koşulları [platformlar](platforms.md) belgesindedir.

### Kapsam dışında kalanlar

- Ağ istekleri, oturum yönetimi, önbellek ve veritabanı. Giriş ekranı yalnız ekrandır; kimliği uygulama denetler.
- Kullanıcının verisini ve ayarlarını saklamak. Kütüphane neyin saklanacağını bildirir, uygulama saklar.
- Yeni bir çizim altyapısı.
- Tarayıcıda betik kapalıyken çalışan sayfa. Sunucuda hazırlanan sayfa betiksiz okunur, etkileşimi betikle çalışır.
- Hesap tablosunda formül.

### Kaçınılacak sonuçlar

- Aynı kuralın iki yerde yazılması.
- Doğrulama paketinin bir ekran kütüphanesine bağlanması.
- Denenmemiş bir platformun destekleniyor diye duyurulması.

## Örnek uygulama

`examples/gallery`, bütün parçaları gruplarına göre gösteren tek bir uygulamadır ve her platformda çalışır. Kayıtları uydurmadır; hiçbir yere bilgi göndermez. Dil, tema, açık veya koyu görünüm ve yazı boyutu uygulamanın içinden değişir. Elle yapılan denemeler bu uygulamayla yapılır.

Form bölümünde ad, e-posta, telefon, doğum tarihi ve bildirim tercihi olan bir profil formu bulunur. Sahte kayıt işlemi kısa bir süre bekler ve istenirse hata üretir.

## Kabul koşulları

### Her parça

| Durum | Beklenen sonuç |
| --- | --- |
| Yalnız klavye kullanılıyor | Parçanın her işi yapılır, odağın yeri görünür. |
| Ekran okuyucu kullanılıyor | Adı, türü, durumu ve hatası okunur. |
| Dil Arapça | Yerleşim ve yön tuşları döner; telefon ve e-posta soldan sağa yazılır. |
| Görünüm veya tema değişiyor | Yazı okunur kalır, hiçbir bilgi yalnız renkle anlatılmaz. |
| Yazı iki katına büyütülüyor | Yazı kesilmez, düğmeler ulaşılır kalır. |
| Sistemde hareket azaltılmış | Süs için olan hareket durur. |
| Ekran dar | İçerik sığar veya yalnız kendi bölümü kayar. |

### Form

| Durum | Beklenen sonuç |
| --- | --- |
| Ad yalnız boşluktan oluşuyor | `required` döner, odak ada gider. |
| Ad “Çağrı”, e-posta doğru | Türkçe harfler korunur, kayıt bir kez çağrılır. |
| Düğmeye art arda basılıyor | İlk kayıt bitmeden ikincisi başlamaz. |
| Kayıt başarısız oluyor | Yazılanlar korunur, yeniden denenebilir. |
| Dil değişiyor | Hata kodu aynı kalır, cümle ve yazım değişir. |
| Telefonda ekran klavyesi açık | Yazılan alan ve hatası görünür kalır. |

### Bağımsız kullanım

Boş bir projeye yalnız doğrulama eklendiğinde hiçbir ekran kütüphanesi indirilmez.

Bir grubun kendine özgü koşulları, o grubun kurallarıyla birlikte kendi belgesinde yazar.
