# Ekran parçaları ve görünüm

## Ortak kurallar

- Parçanın içinde hazır yazı yoktur; etiketi ve başlığı uygulama verir. “Temizle” ve “Bugün” gibi parçaya ait sözler uygulamanın bir kez verdiği söz listesinden okunur; üç dildeki hazır liste `turevia-messages` içindedir.
- Her parça tek başına kullanılır. Kendi davranışını yazan uygulama değeri ve olay işleyicisini doğrudan verir.
- Yalnız sürükleyerek veya yalnız sağ tıkla yapılan iş yoktur; her iş klavyeyle ve bir düğmeyle de yapılır.
- Bilgi yalnız renkle anlatılmaz; yanında yazı veya simge bulunur.
- Sistemin hazır parçası aynı işi görüyorsa o kullanılır: web'de tarayıcının form öğeleri, Android'de Material, iPhone'da SwiftUI.
- Uzun listede yalnız görünen satırlar çizilir.

## Parçalar

“Her yerde”, web, Windows, macOS, Linux, Android ve iPhone demektir.

### Temel

| Parça | Bulunduğu yer |
| --- | --- |
| Düğme, simgeli düğme, ikili düğme, yan yana seçim düğmesi | Her yerde |
| Simge, ayırma çizgisi, kart, kaydırma alanı, ipucu | Her yerde |
| Cam etkisi | Web, Windows 11, macOS; iPhone kendi camını kullanır. Öteki yerlerde zemin opaktır. |

### Form

| Parça | Bulunduğu yer |
| --- | --- |
| Metin, çok satırlı metin, parola, e-posta, telefon, T.C. kimlik numarası | Her yerde |
| Sayı, para, tarih, saat, tarih ve saat | Her yerde |
| Onay kutusu, açma kapama, tek seçim, seçim listesi, aranan liste, çoklu seçim | Her yerde |
| İki liste arasında taşıma, sürgü, renk seçici | Her yerde |
| Dosya seçme ve yükleme listesi; bilgisayarda ve web'de dosya bırakma alanı | Her yerde |
| Form alanı, adım adım form, salt okunur bölüm | Her yerde |

### Geri bildirim

| Parça | Bulunduğu yer |
| --- | --- |
| Bildirim, uyarı şeridi, onay penceresi, pencere | Her yerde |
| İlerleme çizgisi, dönen simge, yüklenirken görünen taslak | Her yerde |
| Durum rozeti, sayı ve nokta rozeti, boş liste açıklaması | Her yerde |

### Veri

| Parça | Bulunduğu yer |
| --- | --- |
| Tablo: sıralama, seçim, sayfalama, sütun ayarları | Web ve bilgisayar; telefonda aynı kayıtlar liste olarak görünür |
| Arama ve filtre çubuğu, ağaç, konum yolu, bilgi listesi | Her yerde |
| Grafik: sütun, yığılı sütun, yatay çubuk, çizgi, alan, halka | Her yerde |
| Özet kartı ve kutuları taşınan özet panosu | Her yerde; telefonda kutuların yerini uygulama belirler |
| Hesap tablosu | Her yerde; telefonda bir seferde tek hücre düzenlenir |
| Excel ve PDF dosyasına aktarma | Her yerde |

### Uygulama çerçevesi

| Parça | Bulunduğu yer |
| --- | --- |
| Gezinme, sayfa başlığı, sekmeler, açılıp kapanan bölüm, menü | Her yerde |
| Yan ve alt paneller, durum çubuğu, komut paleti, kısayollar | Web ve bilgisayar |
| Sağ tık menüsü; telefonda basılı tutunca açılır | Her yerde |
| Pencere başlığı ve pencere düğmeleri | Bilgisayar |
| Ayarlar, giriş, açılış ve hakkında ekranı | Her yerde |

### Hazır ekranlar

| Parça | Bulunduğu yer |
| --- | --- |
| Takvim, iş panosu, zaman çizelgesi, kişiler | Her yerde |
| Yazışma, e-posta, notlar, kayan kartlar | Her yerde |
| Tanıtım, kayıt ve parola yenileme sayfaları | Web |
| Kod düzenleyicisi, konsol, günlük listesi | Bilgisayar |

## Form parçaları

| Parça | Davranışı |
| --- | --- |
| Metin kutusu | Etiketi kutu doluyken de görünür. Bilginin türüne uygun ekran klavyesini açar. Yazılan düzeltilince imleç aynı iki karakterin arasında kalır. |
| Onay kutusu | Etikete dokununca ve boşluk tuşuyla değişir. |
| Düğme | Olağan, pasif ve bekleyen hâlleri vardır. Beklerken basılmaz ve beklediğini ekran okuyucuya bildirir. |
| Form alanı | Etiketi, açıklamayı ve hatayı kutuya bağlar. Hata varsa açıklamanın yerini alır. |

## Ekran okuyucu

Iced ekran okuyucuya bilgi vermez. `turevia-desktop` bu bağı üç bilgisayar sisteminde de AccessKit ile kurar ve gerekli sistem çağrılarını tek bir dosyada toplar. Öteki paketlerde elle yazılmış `unsafe` kod bulunmaz. Iced'in yayımlanmış sürümü kullanılır, kopyası çıkarılıp değiştirilmez.

Masaüstündeki metin kutusunda imlecin yerinin ve seçili harflerin okunmaması kabul edilen sınırdır ve kitapta yazar.

## Görünüm

Renkler, ölçüler ve simgeler `turevia-theme` içinde bir kez tanımlanır. Web'in CSS değişkenleri, Android'in Kotlin ve iPhone'un Swift renkleri bu tanımdan üretilir; masaüstü onu doğrudan kullanır.

- Beş tema vardır: Turevia, Bahar, Yaz, Güz ve Kış. Koddaki adları `turevia`, `spring`, `summer`, `autumn` ve `winter` olur; seçilmemişse Turevia kullanılır; her birinin açık ve koyu hâli bulunur. Seçilmemişse açık veya koyu için sistemin ayarına uyulur.
- Uygulama kendi temasını ekleyebilir. Okunamayacak kadar yakın renk seçilmişse tema açık bir iletiyle reddedilir.
- Yazı ile zemini arasındaki karşıtlık en az 4,5'e 1, simge ve denetim çerçevesininki en az 3'e 1'dir. Her tema testle denetlenir.
- Yazı tipi Vazirmatn'dır ve `turevia-fonts` ile gelir. Latin ve Arapça harfler tek ailededir, rakamlar eşit genişliktedir, lisansı SIL Open Font License 1.1'dir. Uygulama isterse sistemin yazı tipini kullanır.
- Sistemin yazı boyutu, hareketi azaltma ve saydamlığı azaltma ayarlarına uyulur. Sistemin ayarı okutmadığı yerde kullanıcı uygulamadan seçer.
- Cam etkisi yalnız zemindedir; yazının karşıtlığı arkadaki görüntüye bağlı kalmaz.
