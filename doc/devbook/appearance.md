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
- Uygulama kendi temasını ekleyebilir. Karşıtlık koşulunu sağlamayan tema kurulmaz; hangi rengin hangi zeminde kaldığı söylenir.

## Renk görevleri

Parça renk değeri değil, görev adı kullanır.

| Görev | Kullanıldığı yer |
| --- | --- |
| `background` | Pencerenin ve sayfanın zemini |
| `surface` | Kart, panel ve açılan pencere |
| `field` | Yazı kutusu |
| `selected` | Seçili satır |
| `line` | İnce ayırma çizgisi |
| `text`, `muted` | Ana ve ikincil yazı |
| `control` | Yazı kutusunun ve onay kutusunun çerçevesi |
| `accent`, `on_accent` | Ana düğme, odak ve etkin denetim; üstündeki yazı |
| `success`, `warning`, `info` | Olumlu sonuç, uyarı ve bilgi |
| `danger`, `on_danger` | Hata ve silme; üstündeki yazı |

Yazı renkleri dört zeminin (`background`, `surface`, `field`, `selected`) hepsinde en az 4,5'e 1, `control` ise `selected` dışındaki üçünde en az 3'e 1 karşıtlık verir. `on_accent` ve `on_danger` kendi zeminlerinde 4,5'e 1 verir. Karşıtlık WCAG 2 formülüyle ölçülür.

## Cam

Cam yalnız pencere zemininde ve çerçevesinde kullanılır; kart, kutu ve açılan pencere opaktır. Arkadaki görüntü ne olursa olsun `text` rengi 4,5'e 1 karşıtlığı korur. Sistemde saydamlık azaltılmışsa veya sistem camı desteklemiyorsa zemin opak çizilir.

## Yazı tipi

Yazı tipi Vazirmatn'dır ve `turevia-fonts` ile, değiştirilmeden, normal ve yarı kalın hâliyle gelir. Latin ve Arapça harfler tek ailededir, rakamlar eşit genişliktedir. Lisansı SIL Open Font License 1.1'dir. Uygulama isterse sistemin yazı tipini kullanır.

## Simgeler

Simge 24 birimlik kareye 1,75 kalınlıkta, yuvarlak uçlu çizgiyle çizilir ve bulunduğu yazının rengini alır. Betik, dış bağlantı ve sabit renk içermez. Adı yönü değil anlamı söyler: `chevron-start`, `chevron-end`. Sağdan sola dilde yalnız bu iki simge döner.

## Sistem ayarları

- Sistemin yazı boyutu, hareketi azaltma ve saydamlığı azaltma ayarlarına uyulur. Sistemin ayarı okutmadığı yerde kullanıcı uygulamadan seçer.
- Yazı boyutu çarpanı 1 ile 2,25 arasındadır. Ayar okunamıyorsa çarpan 1'dir ve uygulama olağan açılır.

## Web sözleşmesi

- Sınıf adları `tv-`, değişkenler `--tv-` ile başlar. `on_accent` görevi `--tv-on-accent` olur.
- Tema `data-theme`, görünüm `data-look` özelliğinden okunur. `data-look` yoksa `system` geçerlidir.
- Sunucudan gelen sayfanın ilk çizimi kullanıcının seçtiği tema ve görünümdedir; sonradan renk değiştirmez.
