# Uygulama çerçevesi davranışı

Davranış `turevia-shell` paketindedir ve ekran kütüphanesi bilmez. Uygulama yerleri, işleri ve kısayolları verir; paket neyin açık, seçili ve sırada olduğunu tutar.

## Gezinme

```rust
let items = [
    NavItem::new("/", "Pano"),
    NavItem::section("records", "Kayıtlar", [
        NavItem::new("/customers", "Müşteriler"),
        NavItem::new("/orders", "Siparişler"),
    ]),
];
// Bulunulan yerin bölümü açık gelir.
// The section of the current place comes open.
let mut navigation = Navigation::at(&items, "/orders");
// Kullanıcı menüde aradı.
// The user searched the menu.
navigation.search("müş");
let rows = navigation.rows(&items);
```

- Yerin kısa adı sayfanın adresidir. Bölümün kendi sayfası yoktur; basınca açılır veya kapanır.
- Başka yere geçilince yalnız o yeri içeren bölümler açık kalır, ötekiler kapanır; bölümü olmayan bir yere geçilince hepsi kapanır. Geçişin menüden, komut paletinden veya uygulamadan yapılması bunu değiştirmez.
- Bölümü açıp kapatmak öteki bölümlere dokunmaz. Elle açılan bölüm, kapatılana veya başka yere geçilene kadar açık kalır.
- Kapanan bölümler yüzünden bulunulan yerin satırı görünen alanın dışında kalırsa menü ona kayar.
- Arama büyük küçük harf ayırmaz. Adı uyan bölümün bütün yerleri, yeri uyan bölümün yalnız o yerleri görünür. Arama silinince açık bölümler eski hâline döner.
- Menü düğmesi sırayla geniş, ince ve gizli hâle geçirir; seçim saklanır. İnce menüde yalnız simgeler durur, bölümün yerleri simgenin yanında açılır.
- Dar ekranda menü sayfanın üstünde açılır; yer seçince, Esc ile veya dışına basınca kapanır.
- Dar ekranda üst çubukta logo varsa uygulamanın adı görünmez, ekran okuyucu yine okur; kesik ad gösterilmez.

## Menü

- Açılınca odak basılabilen ilk satırdadır. Oklar baştan sona ve sondan başa döner, Home ve End başa ve sona gider, harf o harfle başlayan sıradaki satıra gider.
- Pasif satır görünür, oklar onu atlar.
- Satır seçilince, Esc'e basılınca veya dışına basılınca menü kapanır. Esc ve seçim odağı menüyü açan öğeye döndürür.
- Kaydı silen satır en altta, çizgiyle ayrılmış ve kırmızıdır.
- Biri seçili olan satırlarda işaret satırın sonundadır.
- Dil menüsünün düğmesinde simgeyle birlikte seçili dilin adı yazar; dar ekranda yalnız simge kalır.
- Görünüm ve tema tek menüdedir: üstte Sistem, Açık, Koyu simgeleriyle, çizginin altında temalar renk noktalarıyla durur. İkisi birbirinden bağımsızdır; düğmede seçili görünümün simgesi vardır.

## Kısayollar

`Shortcut::command("K")` Windows ve Linux'ta Ctrl, Apple'da Cmd ile çalışır ve ekranda öyle yazılır.

| Kısayol | İşi |
| --- | --- |
| Ctrl+K | Komut paletini açar |
| Ctrl+B | Gezinme menüsünü değiştirir |

- Çerçevenin kendi kısayolları bunlardır; ötekileri uygulama verir.
- Yalnız harften oluşan kısayol, yazı kutusundayken çalışmaz.
- Pencere açıkken arkasındaki sayfanın kısayolları çalışmaz.

## Komut paleti

- Menüdeki bütün yerleri ve uygulamanın verdiği işleri arar. Yazılan her sözcük işin adında veya bölümünün adında geçmelidir.
- Arama boşken son kullanılan beş iş başta durur. Yazınca adı aranana daha erken uyan öne geçer.

## Paneller

- Panelin ilk, en küçük ve en büyük boyutu vardır. Kenarı bu sınırlar içinde yürür; en küçük boyutun yarısından aza çekilince panel kapanır ve sonraki açılışta son boyutunu alır.
- Kenara çift tıklamak ilk boyutu geri getirir. `layout` boyutu ve açık olduğunu tek satır yazıya çevirir, `set_layout` geri okur.

## Pencere

- Bilgisayarda pencerenin başlığı çerçevenin üst çubuğudur; ayrı bir başlık çizilmez. macOS'te pencere düğmelerini ve kenarı sistem çizer, öteki sistemlerde çerçeve.
- Çubuğun boş yerinden pencere taşınır, çift tıklayınca ekranı kaplar veya eski boyuna döner. Kenar ve köşeden boyutlanır; ekranı kaplayan pencerenin kenarı tutulmaz.
- Sayfanın üstünde bir pencere açıkken de uygulama taşınır ve boyutlanır.
- Kapatma düğmesi uygulamaya sorar; kaydedilmemiş iş varsa kararı uygulama verir.

## Telefon

- İki ile beş arası yer, bölüm yoksa, ekranın altındaki çubukta durur ve menü düğmesi çıkmaz. Daha çok yer veya bölüm varsa menü, üst çubuktaki düğmeyle yandan açılır. Ayarlar gibi sabit yerler de sayılır.
- Eni 840 birimi bulan ekranda menü başta hep durur; alt çubuk ve menü düğmesi çıkmaz.
- Android'in geri hareketi önce açık menüyü kapatır, sonra ilk yere döner, oradan uygulamadan çıkar.
- Açılan menü odağı alır, arama kutusu almaz; klavye kendiliğinden açılmaz. Menü dışına basınca ve kenarına doğru kaydırınca da kapanır.
- Yer değişince önceki sayfanın kaydırılan yeri ve içinde yazılanlar korunur.
- Sağ tık menüsü basılı tutunca açılır; ekran okuyucu aynı işleri öğenin kendi işleri olarak sunar.

## Bildirimlerin sırası

`NoticeQueue` görünen ve bekleyen bildirimleri tutar. Sayısı, süresi ve kapanma kuralı [bildirim parçasındadır](components.md#geri-bildirim).
