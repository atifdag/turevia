# Görünüm

Renkler, ölçüler ve simgeler `turevia-theme` içinde bir kez tanımlanır; değerleri yalnız o kaynakta yazar. Masaüstü onları doğrudan kullanır. Web'in CSS'i ile telefonların Kotlin ve Swift dosyaları aynı kaynaktan üretilir, elle değiştirilmez ve depoya girmez.

## Temalar

| Tema | Koddaki adı |
| --- | --- |
| Sade, seçilmemişse kullanılan | `plain` |
| Turevia | `turevia` |
| Bahar | `spring` |
| Yaz | `summer` |
| Güz | `autumn` |
| Kış | `winter` |

- Her temanın açık ve koyu hâli vardır. Görünüm `system`, `light` veya `dark` olur; `system` işletim sisteminin seçimine uyar, seçim okunamıyorsa açık görünüm kullanılır.
- Sade tema işletim sisteminin görünüşünü izler: sistemin yazı tipini ve kullanıcının sistemde seçtiği vurgu rengini kullanır; boyalı çubuğu, manzarası ve deseni yoktur. Masaüstünde rengi `settings` okur, `Theme::with_accent` uygular; web'de tarayıcının `AccentColor` değeri kullanılır. Okunmayan vurgu rengi açık görünümde koyulaştırılır, koyu görünümde açılır.
- Hazır temalar varsayılan değerleri verir, uygulamayı bağlamaz. Uygulama hazır bir temanın istediği rengini ve yazı tipini değiştirebilir veya baştan kendi temasını yazabilir; kendi yazı tipi dosyasını kendisi sunar. `turevia-fonts` bunun için gerekmez. Karşıtlık koşulunu sağlamayan tema kurulmaz; hangi rengin hangi zeminde kaldığı söylenir.

## Renk görevleri

Parça renk değeri değil, görev adı kullanır.

| Görev | Kullanıldığı yer |
| --- | --- |
| `background` | Pencerenin ve sayfanın zemini |
| `surface` | Kart, panel ve açılan pencere |
| `field` | Yazı kutusu |
| `selected` | Seçili satır, tablonun başlık satırı, sekme ve seçim şeridi, sade rozet |
| `line` | İnce ayırma çizgisi, kartın ve yazı kutusunun çerçevesi |
| `text`, `muted` | Ana ve ikincil yazı |
| `control` | Onay kutusunun, seçeneğin ve çerçeveli düğmenin çizgisi |
| `accent`, `on_accent` | Başlıklar, ana düğme, odak, seçili seçenek ve etkin durum; dolgunun üstündeki yazı |
| `success`, `warning`, `info` | Olumlu sonuç, uyarı ve bilgi |
| `danger`, `on_danger` | Hata ve silme; üstündeki yazı |

Yazı renkleri dört zeminin (`background`, `surface`, `field`, `selected`) hepsinde en az 4,5'e 1, `control` ise `selected` dışındaki üçünde en az 3'e 1 karşıtlık verir. `on_accent` ve `on_danger` kendi zeminlerinde 4,5'e 1 verir. Karşıtlık WCAG 2 formülüyle ölçülür.

Fare üstüne gelince ve basınca zemin, `text` rengine biraz yaklaşır; yazının karşıtlığı bu sırada da yeterli kalır.

Grafik serilerinin sekiz rengi bütün temalarda aynıdır ve sırası değişmez; yan yana gelen iki rengi, renkleri ayırt etmekte zorlananlar da ayırır. Açık görünümde bazıları kart zeminine karşı 3'e 1'in altında kalır; bu yüzden grafikte değer yalnız renkle anlatılmaz. Web'deki adları `--tv-series-1` ile `--tv-series-8` arasındadır.

## Cam

Cam pencere zemininde, çerçevesinde ve web'deki gezinme menüsünde kullanılır. Saydamlık azaltıldığında veya cam desteği olmadığında zemin opak çizilir.

Masaüstünde camın örtücülüğü sabit değildir, temanın renklerinden bulunur: ana yazının, camın arkasındaki görüntü simsiyah da bembeyaz da olsa 4,5'e 1 karşıtlıkla okunduğu en düşük değerdir. Uygulamanın yazdığı tema da kendi değerini alır; değeri `Theme::glass_cover` verir.

- Pencerenin zemini camdır. Gezinme panelinin kendi tema zemini ve yuvarlak çerçevesi vardır. Cam açıkken panelin arkasındaki görüntü hafifçe görünür. Durum çubuğu doğrudan pencerenin camında durur. Üst çubuk, çalışma alanı, ayrıntı paneli, alt panel, kartlar, açılan menüler, pencereler ve dar pencerede sayfanın üstüne açılan paneller opaktır.
- Örtücülük yalnız ana yazı rengini güvenceye alır. Doğrudan camın üstünde duran yazıda ikincil yazı rengi kullanılmaz, yerine ana yazı rengi geçer: çerçeve bunu menüde kendisi yapar, uygulama durum çubuğu ve çerçevesiz sayfalar için `Ui::on_glass` kullanır. Okunacak içerik opak zeminde durur.
- Ekran kartı yarı saydam renkleri web'deki ve işlemcinin çizdiği gibi karıştırır; ekrandaki cam, hesaplanan renkle aynıdır.
- Windows arkada kalan pencerenin camını düz renge çevirir. `glass` işlevi pencereden ayrılınca da çağrılır ve camı korur.

## Üst çubuk

Web'de uygulama, giriş ve tanıtım çubukları aynı tema renklerini taşır. Renkleri ve çizimi temanın `bar` alanındadır; hazır temadan türetilen tema onlarla başlar, istediğini değiştirir. Boyalı çubuğun yazısı ve simgeleri iki görünümde de beyazdır; ışığın ve düğme zemininin altında en az 4,5'e 1 karşıtlık verir, `check` bunu da denetler. `bar` alanı boş olan temada çubuk sayfanın veya pencerenin zemininde durur, yazısı ana yazı rengini alır, düğmelerin arkasındaki zemin de daha açık olur; masaüstünde cam açıksa çubuk da camdadır. Geniş ekranda uygulama adının yanında temaya ait çizim görünür; masaüstünde çizimin yarısı sığmıyorsa çizim görünmez, kesik çizim gösterilmez. Turevia'da dalgalar, Bahar'da kiraz dalı, Yaz'da güneş ve deniz, Güz'de yapraklar, Kış'ta kar kristalleri kullanılır. Uygulama çubuğunda komut araması dar ekranda simgeye dönüşür.

## Gölge

Web'de çalışma alanındaki kart, kutu ve panel zeminden hafif bir gölgeyle ayrılır; iş panosundaki kartın gölgesi daha incedir. Ana düğme de hafif gölgelidir; basılamıyorsa gölgesi kalkar. İç içe duran parçada yalnız dıştaki gölgelidir. Açılan pencere ve sürüklenen kutu daha belirgin gölge alır. Yazdırılan sayfada gölge olmaz. Masaüstünde ekranı işlemci çizerken de gölge olmaz, çünkü Iced gölgeyi yalnız yenilenen yerle sınırlamaz.

## Mevsim çizimleri

Mevsim temalarının sayfa zemininde küçük çizimler seyrek durur; Turevia temasının zemini düzdür. Uygulama kendi temasına da çizim verebilir veya hazır temanınkileri kaldırabilir.

| Tema | Çizimler |
| --- | --- |
| Bahar | Çiçek, filiz |
| Yaz | Güneş, yelkenli |
| Güz | Yaprak, meşe palamudu |
| Kış | Kar tanesi, çam |

- Çizim açık görünümde `surface` renginde, koyu görünümde ana renge hafifçe çalan zemin rengindedir. Üstüne gelen yazının karşıtlığı zemin renklerindeki ölçüyü yine karşılar.
- Yalnız zeminde görünür; kart, tablo ve açılan pencere düz kalır.
- Sayfa kayarken yerinde durur. Yazdırılırken ve yüksek karşıtlıklı görünümde çizilmez.

## Zemin fotoğrafı

Web'de menüsüz sayfaların zemininde fotoğraf kullanılabilir. Bahar'ın hazır fotoğrafında pembe çiçekli bir kiraz dalı vardır. Uygulama istediği temaya kendi fotoğrafını verebilir. Gezinme menüsü açıkken menünün altında temanın manzara çizimi görünür. Çizim sabit satırlara yaklaşırken saydamlaşır.

- Fotoğrafın adresini uygulama verir; verilmezse zemin temanın rengi ve çizimleridir. Fotoğraflı temada küçük çizimler görünmez.
- Fotoğraf açık görünümde aydınlatılır, koyu görünümde karartılır. Ne kadar olacağı temanın renklerinden hesaplanır: fotoğrafın her noktasında `text` ve `muted` en az 4,5'e 1, büyük sayfa başlığında kullanılan `accent` en az 3'e 1 karşıtlık verir. Fotoğrafın üstündeki küçük yazı `accent` renginde olmaz.
- Sayfa kayarken yerinde durur. Yazdırılırken ve yüksek karşıtlıklı görünümde çizilmez.
- Hazır fotoğraf kamu malıdır (CC0). Kaynağı Wikimedia Commons'taki “Pink double cherry blossoms in Torp 9” dosyasıdır.

## Yazı tipi

Yazı tipini tema seçer. Dosyalar `turevia-fonts` ile normal ve yarı kalın hâliyle gelir.

| Yazı tipi | Temalar | Latin harflerin kaynağı | Arapça harflerin kaynağı |
| --- | --- | --- | --- |
| Turevia Sans | Turevia, Bahar, Kış | TeX Gyre Heros, Helvetica'ya en yakın açık yazı tipi | Noto Kufi Arabic 1.02 |
| Turevia Serif | Yaz, Güz | Source Serif 4 | Noto Naskh Arabic |

- Sade temanın yazı tipi dosyası yoktur: Windows'ta Segoe UI, macOS'te San Francisco, Linux'ta dağıtımın seçtiği yazı tipi kullanılır.
- Dosyalar `cargo xtask fonts` ile üretilir, elle değiştirilmez. Gereken bir harf eksikse dosya yazılmaz.
- İkisinde de Türkçe, öteki Latin harfli Avrupa dilleri, Arapça ve Farsçanın harfleri ile ₺ bulunur. Bulunmayan harf sistemin yazı tipiyle çizilir.
- Rakamlar eşit genişliktedir; satır yüksekliği ikisinde aynıdır.
- Kaynağın okuma boyuna göre ayrı çizimi varsa 12 puntoluk olan alınır. Büyük yazıya göre çizilenin ince çizgileri arayüz yazısında tırtıklı görünür.
- Turevia Sans'ın lisansı GUST Font License (LPPL 1.3c) ve Apache License 2.0, Turevia Serif'inki SIL Open Font License 1.1'dir. İki lisans aynı dosyada birleşmez; bu yüzden Turevia Sans'a SIL lisanslı harf eklenmez.
- Yazı tipi belirtmeyen tema sistemin yazı tipini kullanır. Linux'ta bu, GNOME ayarında seçili yazı tipidir; ayar yoksa veya yazı tipi kurulu değilse dağıtımın seçtiği kullanılır. Masaüstünde `window_settings` okur; uygulama açıkken değişirse sonraki açılışta görünür.
- O yazı tipinin yarı kalın kesimi yoksa en yakın kesimi kullanılır; kalın yazı başka bir yazı tipine geçmez.

## Simgeler

Simge 24 birimlik kareye 1,75 kalınlıkta, yuvarlak uçlu çizgiyle çizilir ve bulunduğu yazının rengini alır. Betik, dış bağlantı ve sabit renk içermez. Adı yönü değil anlamı söyler: `chevron-start`, `chevron-end`. Sağdan sola dilde yalnız bu ikisi ile `first` ve `last` döner.

## Sistem ayarları

- Sistemin yazı boyutu, hareketi azaltma ve saydamlığı azaltma ayarlarına uyulur. Sistemin ayarı okutmadığı yerde kullanıcı uygulamadan seçer.
- Yazı boyutu çarpanı 1 ile 2,25 arasındadır. Ayar okunamıyorsa çarpan 1'dir ve uygulama olağan açılır.

## Web sözleşmesi

- Sınıf adları `tv-`, değişkenler `--tv-` ile başlar. `on_accent` görevi `--tv-on-accent` olur.
- Temanın yazı tipinin adı `--tv-font` değişkenindedir.
- Ölçüler `rem` ile yazılır; tarayıcıda yazıyı büyüten kullanıcı için parçalar da büyür.
- Tema `data-theme`, görünüm `data-look` özelliğinden okunur. `data-look` yoksa `system` geçerlidir.
- Sunucudan gelen sayfanın ilk çizimi kullanıcının seçtiği tema ve görünümdedir; sonradan renk değiştirmez.
