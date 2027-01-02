# Ürün kapsamı

Turevia, Rust ile web, masaüstü ve telefon uygulaması geliştirenler için açık kaynak bir arayüz kütüphanesidir. Renklerden veri tablosuna, form alanından takvim ekranına kadar bir uygulamanın arayüzünü kuran parçaları ve bunların kullanım kurallarını verir.

## Amaç

Bir uygulamanın kuralı ve davranışı bir kez yazılır; web'de, bilgisayarda ve telefonda aynı sonucu verir. Ekran ise her platformun alışkanlığına uyar.

Benzer kütüphanelerden farkı dört noktadadır:

- Türkiye'ye özgü bilgileri tanır: T.C. kimlik numarası, telefon, IBAN, vergi numarası, plaka, posta kodu, resmi tatiller, sayı ve tarih yazımı.
- Türkçe, İngilizce ve Arapça hazırdır; sağdan sola yazılan dillerde yerleşim baştan sona döner.
- Klavye, ekran okuyucu ve büyütülmüş yazı her parçanın bitme koşuludur.
- Parçalar birbirinden ayrı kullanılır. Yalnız doğrulama isteyen bir servis hiçbir ekran kütüphanesi indirmez.

## Kapsam

Turevia altı grubun hepsini bütün platformlarda içerir.

1. [Temel](components.md#temel)
2. [Form](components.md#form)
3. [Geri bildirim](components.md#geri-bildirim)
4. [Veri](components.md#veri)
5. [Uygulama çerçevesi](components.md#uygulama-çerçevesi)
6. [Hazır ekranlar](components.md#hazır-ekranlar)

Platformlar web, Windows, macOS, Linux, Android ve iPhone'dur; koşulları [platformlar](platforms.md) belgesindedir.

### Kapsam dışında kalanlar

- Ekran paketlerinde ağ isteği, oturum yönetimi, önbellek ve veritabanı. Bunlar [sunucu paketlerinin](server.md) işidir; ekranı kullanan uygulama onları almak zorunda değildir. Giriş ekranı yalnız ekrandır; kimliği uygulama denetler.
- Kullanıcının verisini saklamak. Kütüphane yalnız tercihleri, düzenleri ve istenirse yarım kalan formu saklar; kayıtlar uygulamanındır.
- Yeni bir çizim altyapısı.
- Tarayıcıda betik kapalıyken çalışan sayfa. Sunucuda hazırlanan sayfa betiksiz okunur, etkileşimi betikle çalışır.
- Hesap tablosunda formül.

### Kaçınılacak sonuçlar

- Aynı kuralın iki yerde yazılması.
- Doğrulama paketinin bir ekran kütüphanesine bağlanması.
- Denenmemiş bir platformun destekleniyor diye duyurulması.

## Örnek uygulama

`src/examples/gallery`, bütün parçaları gruplarına göre gösteren tek bir uygulamadır ve her platformda çalışır. Kayıtları uydurmadır; hiçbir yere bilgi göndermez. Dil, tema, açık veya koyu görünüm ve yazı boyutu uygulamanın içinden değişir. Elle yapılan denemeler bu uygulamayla yapılır.

`src/examples/records` ise kayıtlarını gerçekten saklar: web ekranı, Axum sunucusu ve SQLite ile çalışır. Sunucu paketleri bu örnekte baştan sona denenir; her aşamada yeni parçalarla büyür.

Uzun sayfalar sekmelere ayrılır. Beklerken ve bağlantı kopunca görünenler ayrı bir sayfadadır: bağlantı hızlı, yavaş veya kopuk seçilir; tablo, bölümleri ayrı gelen sayfa ve uzun iş o hıza göre davranır.

Form bölümünde ad, e-posta, telefon, doğum tarihi ve bildirim tercihi olan bir profil formu bulunur. Sahte kayıt işlemi kısa bir süre bekler ve istenirse hata üretir.
