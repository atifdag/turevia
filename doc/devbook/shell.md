# Uygulama çerçevesi davranışı

Davranış `turevia-shell` paketindedir ve ekran kütüphanesi bilmez. Uygulama yerleri, işleri ve kısayolları verir; paket neyin açık, seçili ve sırada olduğunu tutar.

## Gezinme

```rust
let texts = ShopTexts::of(&locale);
let items = [
    NavItem::new("/", texts.board_view),
    NavItem::section("sales", texts.sales, [
        NavItem::new("/customers", texts.customers),
        NavItem::new("/orders", texts.order_list),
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
- İnce gezinme panelinde yalnız simgeler durur, bölümün yerleri simgenin yanında açılır.
- Gezinme paneli [bölge kurallarına](#bölgeler) uyar. Sayfanın üstünde açıkken yer seçince de kapanır.

## Üst çubuk

- Çubuktakiler alttaki bölgelere hizalanır, web'de ve masaüstünde aynıdır. Menü düğmesi, logo ve ad gezinme panelinin simgeleri ve yazılarıyla aynı hizadadır. Seçim menüsü sayfa başlığının başladığı yerde başlar. Arama çalışma alanının ortasında durur, yer yetmezse komşularına dayanır.
- Masaüstünde araçlar çalışma alanının içeriği nerede bitiyorsa orada biter, pencere düğmeleri pencerenin sonundadır. Pencere düğmesi olmayan yerde ve dar ekranda araçlar sona dayanır.
- Panel kayarken, sürüklenirken ve gizlenirken çubuktakiler de onunla birlikte kayar.
- Yer azaldıkça önce temanın çizimi, uygulamanın adı ve seçim menüsünün yazısı, sonra aramanın yazısı gizlenir; düğmelerin kendisi kalır. Masaüstünde buna kalan yer, web'de ekranın genişliği karar verir. Kesik ad gösterilmez.
- Telefon kadar dar yerde panel düğmeleri de gizlenir; paneller komut aramasından ve kısayoluyla açılır.

## Menü

- Açılınca odak basılabilen ilk satırdadır. Oklar baştan sona ve sondan başa döner, Home ve End başa ve sona gider, harf o harfle başlayan sıradaki satıra gider.
- Pasif satır görünür, oklar onu atlar.
- Satır seçilince, Esc'e basılınca veya dışına basılınca menü kapanır. Esc ve seçim odağı menüyü açan öğeye döndürür.
- Kaydı silen satır en altta, çizgiyle ayrılmış ve kırmızıdır.
- Biri seçili olan satırlarda işaret satırın sonundadır.
- Dil menüsünün düğmesinde simgeyle birlikte seçili dilin adı yazar; dar ekranda yalnız simge kalır.
- Görünüm ve tema tek menüdedir: üstte Sistem, Açık, Koyu simgeleriyle, çizginin altında temalar renk noktalarıyla durur. İkisi birbirinden bağımsızdır; düğmede seçili görünümün simgesi vardır.

## Bölgeler

Çerçeve altı bölgedir. Kimlikleri bütün platformlarda ve dillerde aynıdır, sürümler arasında değişmez; ekranda görünen adları hazır sözlerden gelir.

| Bölge | Kimliği | Yeri | Paneli |
| --- | --- | --- | --- |
| Üst çubuk | `title-bar` | Üst | Yok |
| Gezinme paneli | `navigation` | Baş | `Panel::NAVIGATION` |
| Çalışma alanı | `workspace` | Orta | Yok |
| Ayrıntı paneli | `details` | Son | `Panel::DETAILS` |
| Alt panel | `bottom` | Çalışma alanının altı | `Panel::BOTTOM` |
| Durum çubuğu | `status-bar` | En alt | Yok |

Kuralları `FrameLayout` tutar; web ve masaüstü aynı kuralı çizer. Üç panel aynı hareketleri tanır:

| Hareket | Nasıl yapılır |
| --- | --- |
| Gösterme ve gizleme | Üst çubuktaki düğme, kısayol veya komut araması. Düğmenin yeri panel gizliyken de değişmez |
| İnceltme ve genişletme | Panelin kendi düğmesi veya kenardayken Enter. İnce panel şerit olarak kalır |
| Boyutlama | Kenarı sürüklemek veya kenardayken oklar. İçeri çekilen panel önce incelir, sonra kapanır; fare bırakılmadan geri çekilirse açılır |
| İlk boyuta dönme | Kenara çift tıklamak |

- Gizlenen panelin boyutu ve inceliği hatırlanır; panel aynı hâliyle geri gelir.
- Gizlenen panelde kalan odak, panelin üst çubuktaki düğmesine geçer.
- Pencere dar değilken bütün paneller çalışma alanının yanındadır. 1120 pikselden, web'de 70 rem'den dar yerde ayrıntı paneli açıkken gezinme paneli ince durur; genişletilirse sayfanın üstünde açılır.
- 896 pikselden, web'de 56 rem'den dar yerde yan paneller gizlidir ve sayfanın üstünde birer birer açılır. Esc, dışına basmak veya düğmesi kapatır; arkadaki sayfa o sırada kullanılamaz.
- Alt panel her genişlikte yerinde durur ve yüksekliğin yarısını geçmez.
- Yer daraldığı için olan değişiklik kullanıcının seçimine yazılmaz; pencere büyüyünce seçim geri gelir.
- Panel kısa bir kaymayla açılıp kapanır. Sistemde hareket azaltılmışsa ve kenar sürüklenirken kayma olmaz.
- Web'de paneller sayfaya bitişiktir ve sayfa tarayıcının kendi çubuğuyla kayar. Masaüstünde bölgeler pencerenin zemininde aralıklı durur ve her biri kendi içinde kayar.

## Kısayollar

`Shortcut::command("K")` Windows ve Linux'ta Ctrl, Apple'da Cmd ile çalışır ve ekranda öyle yazılır.

| Kısayol | İşi |
| --- | --- |
| Ctrl+K | Komut paletini açar |
| Ctrl+B | Gezinme panelini gösterir veya gizler |
| Ctrl+Alt+B | Ayrıntı panelini gösterir veya gizler |
| Ctrl+J | Alt paneli gösterir veya gizler |

- Çerçevenin kendi kısayolları bunlardır; ötekileri uygulama verir. Olmayan panelin kısayolu tutulmaz.
- Yalnız harften oluşan kısayol, yazı kutusundayken çalışmaz.
- Pencere açıkken arkasındaki sayfanın kısayolları çalışmaz.

## Komut paleti

- Menüdeki bütün yerleri ve uygulamanın verdiği işleri arar. Yazılan her sözcük işin adında veya bölümünün adında geçmelidir.
- Arama boşken son kullanılan beş iş başta durur. Yazınca adı aranana daha erken uyan öne geçer.

## Paneller

- Panelin ilk, en küçük ve en büyük boyutu vardır. Kenarı bu sınırlar içinde yürür; en küçük boyutun yarısından aza çekilince panel kapanır ve sonraki açılışta son boyutunu alır.
- Şeridi olan panel, şeritle en küçük boyutunun ortasından aza çekilince incelir, şeridin yarısından aza çekilince kapanır.
- Kenara çift tıklamak ilk boyutu geri getirir. `layout` boyutu, inceliği ve açık olduğunu tek satır yazıya çevirir, `set_layout` geri okur.

## Pencere

- Bilgisayarda pencerenin başlığı çerçevenin üst çubuğudur; ayrı bir başlık çizilmez. macOS'te pencere düğmelerini ve kenarı sistem çizer, öteki sistemlerde çerçeve.
- Çubuğun boş yerinden pencere taşınır, çift tıklayınca ekranı kaplar veya eski boyuna döner. Kenar ve köşeden boyutlanır; ekranı kaplayan pencerenin kenarı tutulmaz.
- Sayfanın üstünde bir pencere açıkken de uygulama taşınır ve boyutlanır.
- Kapatma düğmesi uygulamaya sorar; kaydedilmemiş iş varsa kararı uygulama verir.

## Telefon

Uygulama Android'de Android, iPhone'da iPhone uygulaması gibi görünür ve davranır. Web ve masaüstüyle ortak olan, sistemin izin verdiği yerlerdedir:

- Sistemden gelir: basma, kaydırma ve geri hareketi, basınca verilen tepki, sekmelerin biçimi, seçim pencereleri, takvim, saat, klavye ve saydamlık.
- Ortaktır: renkler, yazı tipi, simgeler, hizalar, bölgelerin ve işlerin adları, hazır sözler, kurallar ve işlerin sırası.
- İkisi çatışırsa sistemin alışkanlığı geçerlidir.

Çerçevenin telefondaki düzeni:

- İki ile beş arası yer, bölüm yoksa, ekranın altındaki çubukta durur ve menü düğmesi çıkmaz. Daha çok yer veya bölüm varsa menü, üst çubuktaki düğmeyle yandan açılır. Ayarlar gibi sabit yerler de sayılır.
- Eni 840 birimi bulan ekranda menü başta hep durur; alt çubuk ve menü düğmesi çıkmaz.
- Android'in geri hareketi önce açık menüyü kapatır, sonra ilk yere döner, oradan uygulamadan çıkar.
- Açılan menü odağı alır, arama kutusu almaz; klavye kendiliğinden açılmaz. Menü dışına basınca ve kenarına doğru kaydırınca da kapanır.
- Yer değişince önceki sayfanın kaydırılan yeri ve içinde yazılanlar korunur.
- Sağ tık menüsü basılı tutunca açılır; ekran okuyucu aynı işleri öğenin kendi işleri olarak sunar.

## Bildirimlerin sırası

`NoticeQueue` görünen ve bekleyen bildirimleri tutar. Sayısı, süresi ve kapanma kuralı [bildirim parçasındadır](components.md#geri-bildirim).

## Saklama

- `Store` kısa adla yazı saklar; okuma ve yazma hemen döner. Hazır yerler web'de `BrowserStore`, masaüstünde `FileStore`, telefonda `TureviaPhoneStore`'dur. Uygulama kendi yerini verebilir.
- Saklama başarısız olursa hata gösterilmez; seçim program kapanana kadar geçerli kalır.
- Düzenin adını uygulama verir; adı verilmeyen düzen saklanmaz. `turevia-` ile başlayan adlar Turevia'nındır: `turevia-language`, `turevia-theme`, `turevia-look`, `turevia-reports`, `turevia-last-crash` ve `turevia-draft-…`.
- Kullanıcının seçmediği dil yazılmaz; o kullanıcı cihazının dilini izler. Artık sunulmayan dil, tema ve görünüm yok sayılır.
- `FileStore` her kaydı ayrı dosyaya yazar: önce yanına, sonra yerine. Klasörü ve dosyayı bilgisayarın öteki kullanıcıları okuyamaz. Windows'ta bu korumayı kullanıcının klasörü sağlar.
