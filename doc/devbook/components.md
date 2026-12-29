# Ekran parçaları

## Ortak kurallar

- Parçanın içinde hazır yazı yoktur; etiketi ve başlığı uygulama verir. “Kaydet”, “Temizle” ve “Bugün” gibi ortak sözler üç dilde hazır gelir; uygulama onları yeniden çevirmez, isterse değiştirir.
- Her parça tek başına kullanılır. Kendi davranışını yazan uygulama değeri ve olay işleyicisini doğrudan verir.
- Yalnız sürükleyerek veya yalnız sağ tıkla yapılan iş yoktur; aynı iş bir düğmeyle de yapılır.
- Metin kendi yönünde yazılır; içindeki Arapça ad, Türkçe ekranın yerleşimini değiştirmez.
- Sistemin hazır parçası aynı işi görüyorsa o kullanılır: web'de tarayıcının form öğeleri, Android'de Material, iPhone'da SwiftUI.
- Uzun listede yalnız görünen satırlar çizilir.
- Renk, ölçü, simge ve yazı tipi [görünüm](appearance.md) belgesine uyar.

## Kabul koşulları

Her parça, bulunduğu her platformda bu koşulları sağlar:

| Durum | Beklenen sonuç |
| --- | --- |
| Yalnız klavye kullanılıyor | Parçanın her işi yapılır, odağın yeri görünür. |
| Ekran okuyucu kullanılıyor | Adı, türü, durumu ve hatası okunur. |
| Dil sağdan sola yazılıyor | Yerleşim ve yön tuşları döner; telefon ve e-posta soldan sağa kalır. |
| Tema veya görünüm değişiyor | Hiçbir bilgi yalnız renkle anlatılmaz; yanında yazı veya simge bulunur. |
| Yazı iki katına büyütülüyor | Yazı kesilmez, düğmeler ulaşılır kalır. |
| Sistemde hareket azaltılmış | Süs için olan hareket durur. |
| Ekran dar | İçerik sığar veya yalnız kendi bölümü kayar. |
| Dokunmatik ekran kullanılıyor | Dokunma alanı en az 48 birimdir. |

## Parçalar

“Her yerde”, web, Windows, macOS, Linux, Android ve iPhone demektir.

### Temel

| Parça | Bulunduğu yer |
| --- | --- |
| Düğme, simgeli düğme, yan yana seçim düğmesi | Her yerde |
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
| Gezinme, sayfa başlığı, sekmeler, açılıp kapanan bölüm, menü, ikili düğme | Her yerde |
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

## Davranışlar

### Düğme

Türleri ana (`primary`), ikinci (`secondary`), sessiz (`quiet`) ve silme (`danger`) düğmesidir. Bir ekranda bir ana düğme bulunur.

- Enter ve boşluk tuşu basar.
- Pasif düğme basılmaz.
- Bekleyen düğme basılmaz ama odağı kaybetmez, dönen simge gösterir ve beklediğini ekran okuyucuya bildirir. Hareket azaltılmışsa simge dönmez.
- Formu gönderen düğme beklerken form yeniden gönderilmez.
- Yalnız simge taşıyan düğmenin adı ekran okuyucuda okunur ve ipucunda görünür.

### Yan yana seçim düğmesi

Seçeneklerden biri hep seçilidir. Tab grupta bir kez durur, ok tuşları seçer; sağdan sola dilde sağ ve sol ok yer değiştirir. Seçili olan, renginden başka altındaki çizgiyle de belli olur.

### İpucu

Fare üstünde yarım saniye bekleyince, klavyeyle odaklanınca ve dokunmatik ekranda basılı tutunca açılır; basılı tutmak düğmeye basmaz. Esc ile, düğmeye basınca ve odak gidince kapanır. Pencerenin dışına taşmaz. Yapmak için bilinmesi şart olan bilgi yalnız ipucunda durmaz.

### Kaydırma alanı

Adı ekran okuyucuda okunur. Tab ile odaklanır ve ok tuşlarıyla kayar.

### Form parçaları

Alan çerçevesi ve kutular tek başına da kullanılır. Forma bağlı alan, [alanın türüne](form.md#alanlar) uygun kutuyu kendisi seçer.

| Parça | Davranışı |
| --- | --- |
| Alan çerçevesi | Etiketi, açıklamayı ve hatayı kutuya bağlar. Hata, açıklamanın yerini alır; simgesi vardır. Açıklamanın bir satırlık yeri hep ayrılmıştır; hata çıkınca alttaki düğme kaymaz. Zorunlu alan “Zorunlu” sözüyle belli olur. |
| Metin kutusu | Etiketi kutu doluyken de görünür. Bilginin türüne uygun ekran klavyesini açar. Yazılan düzeltilince imleç aynı iki karakterin arasında kalır. Parolanın yanında göster ve gizle düğmesi bulunur. Paranın birimi kutunun içinde yazar. |
| Tarih kutusu | Yazılabilir; yanındaki düğme takvimi açar. Gün seçilince takvim kapanır ve odak kutuya döner. Tarih ve saatte yazılmış saat korunur, saat yoksa uydurulmaz. |
| Takvim | Tab bir kez durur, tuşlar [form davranışına](form.md#listeler-takvim-ve-sürgü) uyar. Bugün, seçili gün ve seçilemeyen gün renkten başka bir işaretle de ayrılır. Komşu ayın günleri soluk yazılır. |
| Onay kutusu, açma kapama | Etikete dokununca ve boşluk tuşuyla değişir. |
| Tek seçim, onay listesi | Seçeneklerin hepsi görünür. Tek seçimde Tab bir kez durur, oklar seçer. |
| Seçim listesi | Kapalıyken seçileni, seçim yoksa “Seçin” yazar. |
| Aranan liste | Yazınca daralır. Çoklu seçimde liste açık kalır; seçilenler kutunun üstünde durur ve tek tek kaldırılır. Sonuç yoksa bunu söyler. |
| İki liste arasında taşıma | Seçenekler ve seçilenler ayrı listededir; “Ekle” ve “Kaldır” düğmeleri taşır. |
| Sürgü | Değeri yanında yazar. |
| Renk seçici | Rengin yazısı ve örneği birlikte durur; ikisi de değiştirilebilir. Renk yazılmamışsa örnek boştur. |
| Dosya seçme | Düğmeyle seçilir; bilgisayarda ve web'de alana da bırakılır. Her dosyanın adı, boyutu ve durumu yazar; dosya kaldırılır, gönderilemeyen yeniden denenir. |
| Adımlar | Bulunulan, biten ve kalan adım renkten başka numara veya işaretle de ayrılır. |
| Salt okunur bölüm | Etiket ve değerleri gösterir; boş değere “Boş” yazar. |

## Klavye odağı

Tab, parçaları ekranda göründükleri sırayla gezer; Shift ile geri döner. Odak çerçevesi klavyeyle gelince görünür, fareyle basınca görünmez.

iPhone'da klavyeyi sistemin Tam Klavye Erişimi yönetir: odağı o gösterir, seçim düğmesinin her seçeneği ayrı duraktır ve ipucu yalnız basılı tutunca açılır.

## Ekran okuyucu

Iced ekran okuyucuya bilgi vermez. `turevia-desktop` bu bağı üç bilgisayar sisteminde de AccessKit ile kurar ve gerekli sistem çağrılarını tek bir klasörde toplar. Öteki paketlerde elle yazılmış `unsafe` kod bulunmaz. Iced'in yayımlanmış sürümü kullanılır, kopyası çıkarılıp değiştirilmez.

Masaüstündeki metin kutusunda imlecin yerinin ve seçili harflerin okunmaması kabul edilen sınırdır ve kitapta yazar.
