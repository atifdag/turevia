# Görünüm

Renkler, ölçüler ve simgeler `turevia-theme` içinde bir kez tanımlanır; değerleri yalnız o kaynakta yazar. Masaüstü onları doğrudan kullanır. Web'in CSS'i ile telefonların Kotlin ve Swift dosyaları aynı kaynaktan üretilir, elle değiştirilmez ve depoya girmez.

## Temalar

| Tema | Koddaki adı |
| --- | --- |
| Turevia, seçilmemişse kullanılan | `turevia` |
| Bahar | `spring` |
| Yaz | `summer` |
| Güz | `autumn` |
| Kış | `winter` |

- Her temanın açık ve koyu hâli vardır. Görünüm `system`, `light` veya `dark` olur; `system` işletim sisteminin seçimine uyar, seçim okunamıyorsa açık görünüm kullanılır.
- Hazır temalar varsayılan değerleri verir, uygulamayı bağlamaz. Uygulama hazır bir temanın istediği rengini ve yazı tipini değiştirebilir veya baştan kendi temasını yazabilir; kendi yazı tipi dosyasını kendisi sunar. `turevia-fonts` bunun için gerekmez. Karşıtlık koşulunu sağlamayan tema kurulmaz; hangi rengin hangi zeminde kaldığı söylenir.

## Renk görevleri

Parça renk değeri değil, görev adı kullanır.

| Görev | Kullanıldığı yer |
| --- | --- |
| `background` | Pencerenin ve sayfanın zemini |
| `surface` | Kart, panel ve açılan pencere |
| `field` | Yazı kutusu |
| `selected` | Seçili satır |
| `line` | İnce ayırma çizgisi, kartın ve yazı kutusunun çerçevesi |
| `text`, `muted` | Ana ve ikincil yazı |
| `control` | Onay kutusunun, seçeneğin ve çerçeveli düğmenin çizgisi |
| `accent`, `on_accent` | Ana düğme, odak ve etkin denetim; üstündeki yazı |
| `success`, `warning`, `info` | Olumlu sonuç, uyarı ve bilgi |
| `danger`, `on_danger` | Hata ve silme; üstündeki yazı |

Yazı renkleri dört zeminin (`background`, `surface`, `field`, `selected`) hepsinde en az 4,5'e 1, `control` ise `selected` dışındaki üçünde en az 3'e 1 karşıtlık verir. `on_accent` ve `on_danger` kendi zeminlerinde 4,5'e 1 verir. Karşıtlık WCAG 2 formülüyle ölçülür.

Fare üstüne gelince ve basınca zemin, `text` rengine biraz yaklaşır; yazının karşıtlığı bu sırada da yeterli kalır.

Grafik serilerinin sekiz rengi bütün temalarda aynıdır ve sırası değişmez; yan yana gelen iki rengi, renkleri ayırt etmekte zorlananlar da ayırır. Açık görünümde bazıları kart zeminine karşı 3'e 1'in altında kalır; bu yüzden grafikte değer yalnız renkle anlatılmaz. Web'deki adları `--tv-series-1` ile `--tv-series-8` arasındadır.

## Cam

Cam yalnız pencere zemininde ve çerçevesinde, web'de sayfanın üstünde sabit duran çubukta kullanılır; kart, kutu ve açılan pencere opaktır. Cam üstündeki bütün yazılar `text` rengindedir; arkadaki görüntü ne olursa olsun 4,5'e 1 karşıtlığı korur. Sistemde saydamlık azaltılmışsa veya sistem camı desteklemiyorsa zemin opak çizilir.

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

## Yazı tipi

Yazı tipini tema seçer. Dosyalar `turevia-fonts` ile normal ve yarı kalın hâliyle gelir.

| Yazı tipi | Temalar | Latin harflerin kaynağı | Arapça harflerin kaynağı |
| --- | --- | --- | --- |
| Turevia Sans | Turevia, Bahar, Kış | TeX Gyre Heros, Helvetica'ya en yakın açık yazı tipi | Noto Kufi Arabic 1.02 |
| Turevia Serif | Yaz, Güz | Source Serif 4 | Noto Naskh Arabic |

- Dosyalar `cargo xtask fonts` ile üretilir, elle değiştirilmez. Gereken bir harf eksikse dosya yazılmaz.
- İkisinde de Türkçe, öteki Latin harfli Avrupa dilleri, Arapça ve Farsçanın harfleri ile ₺ bulunur. Bulunmayan harf sistemin yazı tipiyle çizilir.
- Rakamlar eşit genişliktedir; satır yüksekliği ikisinde aynıdır.
- Kaynağın okuma boyuna göre ayrı çizimi varsa 12 puntoluk olan alınır. Büyük yazıya göre çizilenin ince çizgileri arayüz yazısında tırtıklı görünür.
- Turevia Sans'ın lisansı GUST Font License (LPPL 1.3c) ve Apache License 2.0, Turevia Serif'inki SIL Open Font License 1.1'dir. İki lisans aynı dosyada birleşmez; bu yüzden Turevia Sans'a SIL lisanslı harf eklenmez.
- Yazı tipi belirtmeyen tema sistemin yazı tipini kullanır.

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
