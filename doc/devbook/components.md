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
| Metin, çok satırlı metin, parola, e-posta, telefon, T.C. kimlik numarası, IBAN, vergi numarası, plaka, posta kodu, kart numarası, tek kullanımlık kod | Her yerde |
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

| Durum | Kullanılan parça |
| --- | --- |
| Sonucu ağır bir iş başlatılacak | Onay penceresi |
| İş bitti | Bildirim |
| Sorun sürüyor ve ekranı etkiliyor | Uyarı şeridi |
| Bir alan yanlış dolduruldu | Alanın altındaki hata |
| Liste ilk kez yükleniyor | Yüklenirken görünen taslak |
| Liste boş | Boş liste açıklaması ve yapılabilecek iş |

Beş tür vardır: sade, bilgi, başarı, uyarı ve hata. Tür, renkten başka simgeyle de belli olur; ekran okuyucu türün adını da okur.

| Parça | Davranışı |
| --- | --- |
| Bildirim | Yerini uygulama seçer: üstte veya altta; solda, ortada veya sağda. Sağ ve sol, yazının yönüyle değişmez. Seçilmezse sağ altta durur; dar ekranda ortalanır. Yenisi kenara en yakın yere gelir. Görünüşü üç türlüdür: dolu, çerçeveli ve yumuşak; seçilmezse doludur. Kapatma düğmesi kaldırılabilir, ama hatada hep durur. En çok beşi görünür, yer kalmayınca en eskisi kapanır, hatalar kapanmaz; yer açılmazsa yenisi sırasını bekler. Düğmesizi 5, düğmelisi 10 saniye durur; fare üstündeyken ve odak içindeyken süre işlemez. Hata, kullanıcı kapatana kadar kalır. En çok bir düğmesi olur. |
| Uyarı şeridi | Sorun bitene kadar kalır. Çözüm düğmesi varsa sonunda durur. |
| Pencere | Açıkken arkası kullanılamaz, Tab pencerede kalır. Esc ve çarpı kapatır, dışına basmak kapatmaz. Kapanınca odak açan öğeye döner. İş sürerken kapanmaz. |
| Onay penceresi | Başlığı işi ve kaydı söyler, düğmesi işin adını taşır; “Evet” ve “Hayır” yazılmaz. Açılınca odak “Vazgeç”tedir. Geri getirilemeyen her silme bu pencereyle sorulur; geri getirilebilen sorulmadan yapılır. |
| İlerleme çizgisi | İşin adını ve yüzdesini yazar. Süresi bilinmiyorsa çizgi hareket eder, yüzde yazmaz. |
| Dönen simge | Yanında yapılan işin adı yazar. 0,3 saniyeden kısa işte görünmez. |
| Taslak | Gelecek satırların yerini tutar; ekran okuyucu satırları değil yalnız “Yükleniyor” sözünü okur. |
| Durum rozeti | Durumu bir iki sözcükle yazar. Etkin durum ana renkle dolu, sade durum `selected` zeminlidir; bilgi, başarı, uyarı ve hata kendi rengindedir. |
| Sayı ve nokta rozeti | Öğenin köşesinde durur. Sayı sıfırken görünmez, 99'dan büyükse “99+” yazar. Ekran okuyucu “3 okunmamış ileti” gibi tam adını okur. |
| Boş liste açıklaması | Ne olmadığını ve ne yapılabileceğini yazar. |

Azaltılmış harekette dönen simge ve hareketli çizgi durur, yazısı kalır.

### Veri

| Parça | Bulunduğu yer |
| --- | --- |
| Tablo: sıralama, seçim, sayfalama, sütun ayarları | Web ve bilgisayar; telefonda ve web'in dar ekranında aynı kayıtlar liste olarak görünür: ilk sütun başlık, ötekiler adıyla birer satırdır |
| Arama ve filtre çubuğu, ağaç, konum yolu, bilgi listesi | Her yerde |
| Grafik: sütun, yığılı sütun, yatay çubuk, çizgi, alan, halka | Her yerde |
| Özet kartı ve kutuları taşınan özet panosu | Her yerde; telefonda kutuların yerini uygulama belirler |
| Hesap tablosu | Her yerde; telefonda bir seferde tek hücre düzenlenir |
| Excel ve PDF dosyasına aktarma | Her yerde |

| Parça | Davranışı |
| --- | --- |
| Tablo | Sütunları, sıralaması, sayfaları ve seçimi [veri davranışına](data.md#tablo) uyar. Metin başa, sayı sona yaslanır. Sığmayan yazı üç noktayla kısalır, tamamı ipucunda okunur. Tablo sığmazsa kendi içinde yana kayar. Seçilen satır, renginden başka kenarındaki çizgiyle de belli olur. Satırın düğmeleri fareyle üstüne gelince veya odak satırdayken görünür, dokunmatik ekranda hep görünür. |
| Tablonun üst şeridi | Başında seçilenlerin sayısı ve seçimi bırakma düğmesi, sonunda sütun ve sıralama menüleri ile uygulamanın düğmeleri durur. |
| Sütun genişliği | Başlığın sonundaki tutamaçla değişir: sürüklenir veya odaktayken sağ ve sol okla ayarlanır; çift tıklama ve Enter ilk genişliğe döndürür. |
| Satır taşıma | Satır başındaki tutamaçla sürüklenir, odaktayken yukarı ve aşağı okla yürür. Tablo sıralıyken taşınmaz. |
| Filtre çubuğu | Arama kutusu ve “Filtre ekle” düğmesi durur. Seçilen filtre “Şehir: Konya” gibi bir etiket olur; basınca değerleri açılır, çarpısı filtreyi kaldırır, “Temizle” aramayı ve hepsini kaldırır. |
| Bekleme ve boş tablo | Kayıtlar ilk kez beklenirken taslak, yenilenirken üstte yürüyen çizgi görünür; 0,3 saniyeden kısa bekleyiş ekranı oynatmaz. Sonuç yoksa bunu söyler ve “Temizle” düğmesini gösterir. |
| Grafik | [Ölçüleri](data.md#grafik) ortaktır. Fare üstüne gelince veya ok tuşlarıyla gezilince o yerdeki bütün değerler okunur; Home ve End başa ve sona gider, Esc bırakır. Birden çok serinin adı üstünde yazar. Düğmesi aynı değerleri tablo olarak gösterir. Tek serili çubuğun değeri ucunda, halkanın toplamı ortasında yazar. |
| Özet kartı | Değerin adını, kendisini, öncekine göre değişimini ve eğilimini gösterir. Değişimin yönü okla, iyi veya kötü olduğu renkle belli olur; ekran okuyucu “Artış” veya “Azalış” der. |
| Hesap tablosu | Tuşları, yapıştırması ve kaydı [hesap tablosu davranışına](data.md#hesap-tablosu) uyar. Başında satır numarası durur. Tarih ve saat hücresinde seçici, seçenek hücresinde aranan liste açılır. Değişen hücre renklenir; altta hatanın cümlesi, hücrenin önceki değeri ve kaydedilmemiş satır sayısı görünür. Alttaki düğmeler: düzenle, satırı sil, geri al, değişiklikleri bırak, kaydet. Kaydedilmemiş değişiklik varken sayfadan çıkmadan önce tarayıcı sorar. |
| Dışa aktarma | Tablonun üst şeridindeki “Dışa aktar” menüsü Excel ve PDF seçeneklerini açar. Menü başlığı ve iki seçeneğin adı her platformda seçili dilin ortak sözlerinden alınır. İçerik [dışa aktarma kurallarına](data.md#dışa-aktarma) uyar. |
| Pano | Kutu başlığından sürüklenir ve imleci izler, bırakılacağı yer görünür. Bütün kenarlarından ve köşelerinden boyutlanır; başlıkta tutma işareti, sondaki alt köşede boyutlandırma işareti durur. Esc sürüklemeyi geri alır. “…” menüsü aynı işleri klavyeyle yapar ve kutuyu gizler, “Kutu ekle” gizleneni geri getirir. Parmak kutuyu yalnız tutma işaretinden taşır ve işaretli köşesinden boyutlandırır, başka yerde sayfayı kaydırır. Kutular tek sütundayken yalnız menü taşır. Kutudaki grafik kutunun boyuna uzar. |
| Ağaç | Tuşları [ağaç davranışına](data.md#ağaç) uyar. Dalın okuna basmak veya dala çift tıklamak açar ve kapatır. İçeriği yüklenen dalın altında dönen simge görünür. |
| Konum yolu | Adıma basınca oraya gidilir; bulunulan yer düğme değildir. Sığmayan adımlar “…” menüsündedir. |
| Bilgi listesi | Etiketleri ve değerleri satır satır gösterir; boş değerin yerinde “Boş” yazar. |

### Uygulama çerçevesi

| Parça | Bulunduğu yer |
| --- | --- |
| Gezinme, sayfa başlığı, sekmeler, açılıp kapanan bölüm, menü, ikili düğme | Her yerde |
| Yan ve alt paneller, durum çubuğu, komut paleti, kısayollar | Web ve bilgisayar |
| Sağ tık menüsü; telefonda basılı tutunca açılır | Her yerde |
| Çerçevenin içinde çalışma alanı, ayrıntı paneli ve alt panel | Web ve bilgisayar |
| Pencere başlığı ve pencere düğmeleri | Bilgisayar |
| Adın yanındaki seçim menüsü | Bilgisayar |
| Ayarlar, giriş, açılış ve hakkında ekranı | Her yerde |

| Parça | Davranışı |
| --- | --- |
| Çerçeve | [Bölgelere](shell.md#bölgeler) ayrılır. Üst çubukta gezinme panelinin düğmesi, logo, ad, öteki panellerin düğmeleri ve uygulamanın düğmeleri; başta gezinme paneli; altta durum çubuğu durur. Klavyeyle ilk durak, menüyü atlayan “İçeriğe geç” bağlantısıdır. Telefonda durum çubuğu ve bu bağlantı yoktur; menünün yeri [telefon düzenine](shell.md#telefon) uyar. |
| Çalışma alanı | Sayfa burada durur. Masaüstünde kendi zemini ve çerçevesi vardır. |
| Ayrıntı paneli | Çalışma alanının sonunda durur, seçili kaydın bilgilerini gösterir. Sağdan sola dilde sola geçer, dar yerde sayfanın üstünde açılır. Kapatılınca seçim korunur. |
| Alt panel | Çalışma alanının altında durur, yapılan işin sonucunu gösterir. İki panel birbirinden bağımsız kapanır ve incelir, kenarından boyutlanır ve kendi içinde kayar. |
| Seçim menüsü | Kurum, şube veya çalışma alanı gibi, uygulamanın hangi kayıtlarla çalıştığını seçtirir. Üst çubukta adın yanında, aramanın önünde durur; düğmesinde simge ve seçili olanın adı yazar. Yeri yetmezse yalnız simgesi kalır; adı ekran okuyucuda, masaüstünde ipucunda da okunur. Dar pencerede hep simgedir. Seçim temaya, dile ve görünüme dokunmaz. |
| Gezinme menüsü | [Gezinme davranışına](shell.md#gezinme) uyar. Üstünde arama kutusu, altında Ayarlar gibi sabit yerler durur. Bulunulan yer zemini ve kalın yazısıyla ayrılır. |
| Komut paleti | [Arama kurallarına](shell.md#komut-paleti) uyar. Oklar gezer, Enter çalıştırır, Esc kapatır. Her satırda işin bölümü ve kısayolu yazar. |
| Menü, ikili düğme, sağ tık menüsü | Tuşları [menü davranışına](shell.md#menü) uyar. Sağ tık menüsü basılan yerde, klavyenin menü tuşuyla öğenin üstünde açılır. Masaüstünde yazı kutularının kesme ve yapıştırma menüsü hazırdır; o açıkken odak ve seçili yazı kutuda kalır. İkili düğmenin başı asıl işi yapar, sonundaki ok öteki seçenekleri açar. |
| Sayfa başlığı | Sayfanın tek büyük başlığıdır; sonunda sayfanın düğmeleri durur. |
| Sekmeler | Uzun sayfayı bölümlere ayırır. Web'de ve masaüstünde ana sekmeler ince bir çizginin üstünde, ilk sekmenin yazısı sayfa başlığıyla aynı hizada durur; seçili olanın yazısı ve altındaki kalın çizgi temanın ana rengindedir. Sekmenin içeriği ayrıca çerçevelenmez, doğrudan çalışma alanında durur. Alt sekmelerin çizgisi yoktur, seçilisi hafif renkli bir zeminle ayrılır. Android'de ana sekmeler sistemin altı çizgili sekmeleridir; iPhone'da sistemin seçim çubuğu görünüşündedir. Alt sekmeler ikisinde de web'deki gibidir. Tab bir kez durur, sağ ve sol ok komşu sekmeyi açar, Home ve End başa ve sona gider. Sığmayan sekmeler yatay kaydırılır. |
| Açılıp kapanan bölüm | Başlığına basınca veya Enter ile açılır. |
| Panel | [Panel davranışına](shell.md#paneller) uyar. Kenarı sürüklenir; odaktayken oklarla yürür, Enter paneli kapatır. Dar ekranda sayfanın altına iner. |
| Pencere başlığı | [Pencere davranışına](shell.md#pencere) uyar. |
| Kişi resmi | Resim yoksa adın baş harflerini yazar. |
| Ayarlar | Her satırda ayarın adı ve açıklaması başta, seçimi sondadır. Seçim hemen uygulanır, “Kaydet” düğmesi yoktur. |
| Hakkında | Logoyu, adı, sürümü ve kullanılanların lisanslarını gösterir. |
| Giriş | Eksik alanı gönderince söyler ve odağı oraya taşır. Giriş olmazsa nedeni formun üstünde yazar; e-postanın kayıtlı olup olmadığı belli edilmez. İş sürerken ikinci kez gönderilmez. Web'de ve masaüstünde giriş düğmeleri metin kutularıyla aynı yüksekliktedir ve alanların arasında hata yazısına yer bırakılır. |
| Açılış ekranı | Logo, ad ve ilerleme görünür. Uygulama hazırlanamazsa nedeni ve “Yeniden dene” düğmesi çıkar. |

### Hazır ekranlar

| Parça | Bulunduğu yer |
| --- | --- |
| Takvim, iş panosu, onay akışı, zaman çizelgesi, kişiler | Her yerde |
| Yazışma, e-posta, notlar, kayan kartlar | Her yerde |
| Tanıtım, kayıt ve parola yenileme sayfaları | Web |
| Kod düzenleyicisi, konsol, günlük listesi | Bilgisayar |

| Parça | Davranışı |
| --- | --- |
| İş panosu | [Pano davranışına](screens.md#iş-panosu) uyar. Sütun başlığında adı, kart sayısı ve ekleme düğmesi; kartta numara, önceliğin renkli noktası, başlık, etiketler, kişiler, bitiş günü, biten adımların ve yorumların sayısı durur. Önceliğin adını ve sayıların anlamını ekran okuyucu okur. Kart sürüklenir, telefonda bunun için basılı tutulur; kenara gelince pano kayar. Menüsü aynı taşımayı sürüklemeden yapar. Dar ekranda sütunlar kendi içinde yana kayar. |
| Takvim | Tuşları [takvim davranışına](screens.md#takvim) uyar. Bugünün numarası dolu zeminlidir. Güne basınca olayları pencerede açılır. Telefonda yana kaydırmak ayı değiştirir. Dar yerde olaylar çizgiye iner ve seçili günün olayları takvimin altında yazar. |
| Zaman çizelgesi | [Akış kuralına](screens.md#akış) uyar. Her kayıtta kim, ne yaptı ve saati yazar; kişinin resminin köşesinde, kişi yoksa tek başına renkli simge durur. Altında ilgili kayıt, değişen değerlerin eskisi ile yenisi ve yorum yer alır. İlgili kayda basılınca açılabilir. Eski kayıtlar sondaki düğmeyle gelir. |
| Onay akışı | [Akışın kurallarına](screens.md#onay-akışı) uyar. Noktalar yukarıdan aşağıya bağlı durur; her birinde türünün simgesi, adı, kişileri, süresi ve durumu yazar. Basılan noktanın ayarları yandaki, dar yerde alttaki panelde açılır ve değişen hemen işlenir; telefonda pencerede açılır ve Kaydet'e basınca işlenir. Noktaların arasındaki düğme oraya yenisini ekler. Kişisi olmayan nokta uyarı renginde ve yazıyla belirtilir. |
| Yazışma, e-posta | [Sohbet](screens.md#sohbet) ve [e-posta](screens.md#e-posta) davranışına uyar. Liste başta, açık olan sondadır; dar ekranda açılan, listenin yerine geçer ve ok geri döner. |
| Yazışmanın iletileri | Kullanıcının yazdıkları sonda, başkalarınınki baştadır. Kullanıcı en sondaysa yeni ileti görünür; yukarı kaydırdıysa okuduğu yer değişmez. Her iletinin kopyalama düğmesi vardır; telefonda ileti basılı tutulup kopyalanır. |
| Notlar | [Not davranışına](screens.md#notlar) uyar. Yapılacaklar notun üstünden işaretlenir, bitenin üstü çizilir. Notun başlığına veya metnine basınca düzenleme penceresi açılır; altındaki düğmeler onu düzenler, sabitler, arşivler ve siler. |
| Kayan kartlar | [Kayan kart davranışına](screens.md#kayan-kartlar) uyar. Parmakla, düğmelerle ve noktalarla gezilir; içinde resim, yazı veya hazır kart durur. Yalnız kayan kartta duran önemli bilgi olmaz. |
| Kod düzenleyicisi | [Kod davranışına](screens.md#kod-düzenleyicisi) uyar. Satır numaraları başta durur. Sığmayan satır bölünmez, alan yana kayar ve imleç hep görünür. |
| Konsol, günlük listesi | [Konsol](screens.md#konsol) ve [günlük](screens.md#günlük-listesi) davranışına uyar. Eş genişlikli yazıyla, soldan sağa yazılır. |
| Kişi kartı, kişi resimleri | Kartta resim, ad, kısa bilgi ve düğmeler durur. Yan yana resimlerin sığmayanları “+1” gibi sayılır; ekran okuyucu adlarını okur. |
| Kişi süzmesi | Basılan resim seçilir, yeniden basılınca bırakılır; birkaç kişi birlikte seçilebilir. Seçim varken ötekiler soluklaşır. Hiçbiri seçili değilse liste süzülmez. |
| Tanıtım | Üstte bağlantılar, başta büyük başlık ve düğmeler, yanda canlı örnek durur. İlk ekranın zemini her görünümde koyudur; arkasında sessiz bir video dönebilir. Video bilgi taşımaz ve ekran okuyucu onu atlar. Köşedeki düğme videoyu kapatır; az hareket isteyen kullanıcıda video inmez, ilk karesi durur. |
| Kayıt | Parola en az on iki karakterdir ve koşullar kabul edilmeden gönderilmez. |
| Parola yenileme | Gönderince adresin kayıtlı olup olmadığını söylemez. |

## Davranışlar

### Düğme

Türleri ana (`primary`), ikinci (`secondary`), sessiz (`quiet`) ve silme (`danger`) düğmesidir. Bir ekranda bir ana düğme bulunur.

- Enter ve boşluk tuşu basar.
- Pasif düğme basılmaz.
- Bekleyen düğme basılmaz ama odağı kaybetmez, dönen simge gösterir ve beklediğini ekran okuyucuya bildirir. Hareket azaltılmışsa simge dönmez.
- Formu gönderen düğme beklerken form yeniden gönderilmez.
- Yalnız simge taşıyan düğmenin adı ekran okuyucuda okunur ve ipucunda görünür.
- Masaüstünde düğmenin yazısı ile simgesi dikeyde ortalanır.

### Yan yana seçim düğmesi

Seçeneklerden biri hep seçilidir. Tab grupta bir kez durur, ok tuşları seçer; sağdan sola dilde sağ ve sol ok yer değiştirir. Seçenekler dolu bir şeritte durur; seçili olanın adı ana renktedir ve renginden başka şeritten kabarık durmasıyla da belli olur. E-posta klasörleri gibi yerlerde adın önünde simge bulunabilir.

### İpucu

Fare üstünde yarım saniye bekleyince, klavyeyle odaklanınca ve dokunmatik ekranda basılı tutunca açılır; basılı tutmak düğmeye basmaz. Esc ile, düğmeye basınca ve odak gidince kapanır. Pencerenin dışına taşmaz. Yapmak için bilinmesi şart olan bilgi yalnız ipucunda durmaz.

### Kaydırma alanı

Adı ekran okuyucuda okunur. Tab ile odaklanır ve ok tuşlarıyla kayar.

### Form parçaları

Alan çerçevesi ve kutular tek başına da kullanılır. Forma bağlı alan, [alanın türüne](form.md#alanlar) uygun kutuyu kendisi seçer.

| Parça | Davranışı |
| --- | --- |
| Alan çerçevesi | Etiketi, açıklamayı ve hatayı kutuya bağlar. Yazı ve seçim kutusunun etiketi kutunun içindedir: boşken ortada durur, kutuya geçilince veya kutu dolunca küçülüp yukarı çıkar. Kutusu olmayan parçaların etiketi üstlerinde durur. Zorunlu olmayan alanın etiketinde “isteğe bağlı” yazar, zorunlu alana ayrıca işaret konmaz. Hata, açıklamanın yerini alır; kutunun çerçevesi ve etiketi de kırmızı olur. Tek satırlık hata satır arasındaki boşluğa sığar, alttaki düğme kaymaz. |
| Alanların dizilişi | Alanlar genişliğe göre bir ile dört eşit sütuna dizilir; uzun metin, IBAN, dosya ve çoklu seçim bütün satırı kaplar. Tab sırası okuma sırasıdır. Düğmeler sonda durur, asıl iş en sondadır. |
| Metin kutusu | Bilginin türüne uygun ekran klavyesini açar. Yazılan düzeltilince imleç aynı iki karakterin arasında kalır. Parolanın yanında göster ve gizle düğmesi bulunur. Paranın birimi kutunun başında yazar; sayı ve para sona yaslanır. |
| Tarih ve saat kutusu | Yazılabilir; yanındaki düğme takvimi, saat listesini veya ikisini birden açar. Seçince pencere kapanır ve odak kutuya döner; tarih ve saat birlikte seçilirken pencere saat seçilince kapanır. Telefonda sistemin takvimi ve saati açılır. İkisi birlikte istenirse Android'de önce takvim, sonra saat gelir; iPhone'da ikisi aynı pencerede seçilir ve seçim “Tamam” ile biter. Yazılmış saat korunur, saat yoksa uydurulmaz. |
| Takvim | Tab bir kez durur, tuşlar [form davranışına](form.md#listeler-takvim-ve-sürgü) uyar. Bugün, seçili gün ve seçilemeyen gün renkten başka bir işaretle de ayrılır. Komşu ayın günleri soluk yazılır. Altında “Temizle” ve “Bugün” düğmeleri durur. |
| Saat listesi | Saatler on beş dakika arayla dizilir, aradaki dakikalar elle yazılır. Seçili saatten, yoksa şimdiki saatten başlar. |
| Onay kutusu, açma kapama | Etikete dokununca ve boşluk tuşuyla değişir. |
| Tek seçim, onay listesi | Seçeneklerin hepsi görünür ve yan yana dizilir. Tek seçimde Tab bir kez durur, oklar seçer. |
| Seçim listesi | Kapalıyken seçileni, seçim yoksa “Seçin” veya uygulamanın verdiği metni yazar. Listenin başındaki boş satır seçimi kaldırır ve aynı metni taşır; uygulama onu kapatabilir. Biri hep seçili olan listede boş satır bulunmaz. |
| Aranan liste | Yazınca daralır. Çoklu seçimde liste açık kalır; seçilenler kutunun altında durur ve tek tek veya “Temizle” ile hep birlikte kaldırılır. Listenin altındaki “Tümünü seç” görünen seçenekleri ekler. Sonuç yoksa bunu söyler. |
| İki liste arasında taşıma | Seçenekler ve seçilenler ayrı karttadır. Her kartta arama kutusu, hepsini işaretleyen kutu ve işaretli sayısı bulunur. İşaretlenenler ortadaki düğmelerle, çift tıklayarak veya sürükleyerek taşınır; telefonda yalnız düğmeler kullanılır. Seçilenlerin sırası yukarı ve aşağı düğmesiyle de değişir. |
| Açılan pencere | Takvim, saat, seçenek listesi ve düğmenin küçük penceresi kutunun altında, yer yoksa üstünde açılır; içinde durduğu kart veya pencere onu kesmez. |
| Sürgü | Değeri yanında yazar. |
| Renk seçici | Kutunun başında rengin örneği, sonunda seçme düğmesi durur; renk yazılarak da değiştirilir. Seçici, grafik serilerinin renklerini hazır renk olarak gösterir. Renk yazılmamışsa örnek görünmez. |
| Dosya seçme | Düğmeyle seçilir; bilgisayarda ve web'de alana da bırakılır, dosya üstündeyken alan belirginleşir. Her dosyanın adı, boyutu ve durumu yazar; dosya kaldırılır, gönderilemeyen yeniden denenir. |
| Adımlar | Bulunulan, biten ve kalan adım renkten başka numara veya işaretle de ayrılır. |
| Salt okunur bölüm | Etiket ve değerleri gösterir; boş değere “Boş” yazar. |

## Klavye odağı

Tab, parçaları ekranda göründükleri sırayla gezer; Shift ile geri döner. Odak çerçevesi klavyeyle gelince görünür, fareyle basınca görünmez.

iPhone'da klavyeyi sistemin Tam Klavye Erişimi yönetir: odağı o gösterir, seçim düğmesinin her seçeneği ayrı duraktır ve ipucu yalnız basılı tutunca açılır.

## Ekran okuyucu

Iced ekran okuyucuya bilgi vermez. `turevia-desktop` bu bağı üç bilgisayar sisteminde de AccessKit ile kurar ve gerekli sistem çağrılarını tek bir klasörde toplar. Öteki paketlerde elle yazılmış `unsafe` kod bulunmaz. Iced'in yayımlanmış sürümü kullanılır, kopyası çıkarılıp değiştirilmez.

Metin kutusunda imlecin yeri ve seçili harfler Windows ve Linux'ta okunur; macOS'te okunmaması kabul edilen sınırdır ve kitapta yazar.
