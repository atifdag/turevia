# Dil, sayı ve tarih

`locale` özelliği Türkçe, İngilizce ve Arapçanın sayı ve tarih yazımını, yazı yönünü ve aramayı verir.

```rust
use turevia::locale::{Currency, Date, Direction, Locale, Time, search};

// Dilin sayı, tarih ve saat yazımı bu değerde durur.
let locale = Locale::TURKISH;
// Olmayan bir gün verilirse, örneğin 30 Şubat, `None` döner.
let day = Date::new(2026, 12, 25).unwrap();

assert_eq!(locale.dates.format(day), "25.12.2026");
assert_eq!(locale.times.format(Time::new(14, 30).unwrap()), "14:30");
// İkinci değer ondalık basamak sayısıdır: 123_450, 1.234,50 olur.
assert_eq!(locale.numbers.format(123_450, 2), "1.234,50");
// Para kuruş olarak verilir ve simgesiyle yazılır.
assert_eq!(Currency::LIRA.format(123_450, locale.numbers), "₺1.234,50");
// Yazının yönünü ilk harfinden anlar.
assert_eq!(Direction::of("مرحبا"), Some(Direction::RightToLeft));

let name = "Işık Yılmaz";
// Arama büyük küçük harfe ve Türkçe harflere takılmaz; bulunan yerin aralığını verir.
assert_eq!(search::find(name, "yilmaz").map(|at| &name[at]), Some("Yılmaz"));
```

- Sayı, kesir basamaklarıyla birlikte tam sayı olarak verilir: iki basamakta `123450`, `1.234,50` demektir. Böylece yuvarlama hatası oluşmaz.
- Arama büyük ve küçük harfi ayırmaz; I, ı, İ ve i aynı sayılır. Boş arama hiçbir şey bulmaz.
- Metnin yönünü ilk harfi belirler. Harfi olmayan metin için `None` döner.
- Bugünün tarihini siz verirsiniz; paket bilgisayarın saatini okumaz.

## Para hesabı

`Money` bir tutarı para birimiyle birlikte taşır. Hesap kuruşuna kadar doğrudur; sonuç sığmazsa kesilmez, hata döner.

```rust
use turevia::locale::{Currency, Factor, Locale, Money, MoneyError, Rounding};

# fn main() -> Result<(), MoneyError> {
// Tanesi 33,33 lira; tutar kuruş olarak verilir.
let price = Money::new(3_333, Currency::LIRA);
// Üç tane alınır, yüzde 20 KDV eklenir.
let net = price.times(3)?;
let tax = net.times(Factor::percent(20))?;
assert_eq!(net.plus(tax)?.format(Locale::TURKISH.numbers), "₺119,99");

// 100 lira üçe bölününce kuruş kaybolmaz.
let parts = Money::new(10_000, Currency::LIRA).split(3)?;
assert_eq!(parts.iter().map(|part| part.value).collect::<Vec<_>>(), [3_334, 3_333, 3_333]);

// 1 dolar 43,1275 lira iken 250 dolar.
let rate = Factor::new(431_275, 4);
let lira = Money::new(25_000, Currency::DOLLAR).converted(rate, Currency::LIRA, Rounding::HalfUp)?;
assert_eq!(lira.value, 1_078_188);

// Farklı para birimleri toplanmaz; önce çevirin.
let mixed = price.plus(Money::new(100, Currency::DOLLAR));
assert_eq!(mixed, Err(MoneyError::DifferentCurrency));
# Ok(())
# }
```

- Yüzde 18,5 gibi kesirli yüzde için `Factor::new(185, 3)` yazın.
- `times_with` birkaç çarpanı birlikte uygular ve bir kez yuvarlar. Miktar ve indirim ayrı ayrı yuvarlanınca kuruş farkı çıkar.
- `share` tutarı ağırlıklara göre dağıtır: kargo ücretini ürünlere paylaştırmak gibi. Payların toplamı her zaman tutarın kendisidir.
- Yuvarlama yolunu siz seçersiniz. Varsayılan `HalfUp`, tam ortadaki değeri yukarı alır; `HalfEven`, `Down` ve `Up` da vardır.
- Kuruşu olmayan ve üç haneli para birimlerini `Currency` ile siz tanımlarsınız.

## İş günü ve vade

`WorkDays` bir kurumun hafta sonunu ve tatillerini taşır; teslim, vade ve izin gününü bununla hesaplarsınız.

```rust
use turevia::locale::{Date, WorkDays};

// Günü değişmeyen resmi tatiller hazırdır; bayramı siz eklersiniz.
let days = WorkDays::turkish().holiday(Date::new(2027, 3, 9).unwrap());

// Pazartesi verilen sipariş üç iş gününde gönderilir; salı tatildir.
let order = Date::new(2027, 3, 8).unwrap();
assert_eq!(days.add(order, 3), Date::new(2027, 3, 12));

// 30 gün vadeli fatura 23 Nisan'a denk gelir, sonraki iş gününe kayar.
let invoice = Date::new(2027, 3, 24).unwrap();
assert_eq!(days.due(invoice, 30), Date::new(2027, 4, 26));

// Başlangıç günü sayılmaz, bitiş günü sayılır.
assert_eq!(days.between(order, Date::new(2027, 3, 12).unwrap()), 3);
```

- Hafta sonunu `weekend`, her yıl yinelenen kurum tatilini `yearly` ile belirlersiniz.
- Hiç iş günü yoksa veya takvim biterse `None` döner.

## Dilin seçilmesi

Dil vermezseniz ekran parçaları ortamın dilini kullanır: masaüstünde işletim sisteminin, web'de tarayıcının dili. Hazır olmayan dillerde İngilizce kullanılır. Kullanıcıya dil seçtiriyorsanız seçilen dili parçalara siz verin; o zaman ortamın dili kullanılmaz.

```rust
use turevia::locale::Locale;

// Tarayıcının dil sıralamasını okur ve ilk uygun dili seçer.
assert_eq!(Locale::choose("tr-TR,tr;q=0.9,en;q=0.8"), Locale::TURKISH);
// Almanca hazır olmadığı için İngilizce gelir.
assert_eq!(Locale::choose("de-DE"), Locale::ENGLISH);
```

`Locale::choose`, tarayıcının `Accept-Language` başlığını ve işletim sisteminin dil yazımını okur.

## Yazılar ve çeviriler

“Kaydet”, “Vazgeç” ve “Bugün” gibi ortak sözler `Words` içinde üç dilde hazırdır. Kendi yazılarınız için her dile bir dosya ekleyin ve yazı takımını uygulamanızın ortak paketinde bir kez tanımlayın. Bir dilde unuttuğunuz yazı derlemeyi durdurur.

```text
# texts/en.ftl
basket = Basket
price = Price
tax_included = Tax included
items = { $count ->
    [0] Your basket is empty
    [one] { $count } item
   *[other] { $count } items
}
```

```rust,ignore
// src/lib.rs
// Çeviri dosyalarını okur ve her yazıyı bir alana çevirir.
turevia::locale::texts! {
    // Her ad, çeviri dosyasındaki bir satırdır. Eksik çeviri derlemeyi durdurur.
    pub struct ShopTexts { basket, price, tax_included, items }
    // Her dilin kısa adı ve dosyası.
    "en" = "texts/en.ftl",
    "tr" = "texts/tr.ftl",
    "ar" = "texts/ar.ftl",
}
```

Masaüstü, web ve telefon bölümleri aynı takımı kullanır; bu kitaptaki örnekler onu uygulamanın `shop` paketinden alır:

```rust
use shop::ShopTexts;
use turevia::locale::{Locale, fill};
use turevia::messages::Words;

let locale = Locale::ENGLISH;
// Turevia ile gelen hazır söz.
assert_eq!(Words::of(&locale).save, "Save");

// Kendi yazılarınız, seçili dilde.
let texts = ShopTexts::of(&locale);
assert_eq!(texts.basket, "Basket");
// Yazının içindeki `count` yerine sayıyı koyar; tekil ve çoğul biçimi dil seçer.
assert_eq!(fill(texts.items, &locale, &[("count", 3.into())]), "3 items");
```

`fill`, `{ $count }` yerine değeri koyar ve sayıya uyan biçimi seçer. Dosyalar Fluent biçimindedir; çeviri araçları onları açar. Yalnız `{ $ad }` ve sayıya göre seçim kullanılır.

- Bir yazı tek dosyada durur. Aynı sözü ikinci bir takıma yazmayın; çevirileri zamanla ayrışır.
- `Words` içinde hazır olan sözü kendi dosyanıza yeniden yazmayın. Hazır sözü başka türlü söylemek istiyorsanız aşağıdaki gibi değiştirin.

## Hazır yazıyı değiştirmek ve dil eklemek

Dosyaya yalnız değiştirdiğiniz sözleri yazın, kalanı temel aldığınız dilden gelir. `Locale::offer` uygulamanızın sunduğu dilleri bildirir; dil otomatik seçilirken yalnız bunlara bakılır. İkisini de program açılırken bir kez çağırın. Hata cümleleri de `Messages::replace` ile aynı biçimde değişir.

```rust
use turevia::locale::{Locale, NumberStyle, Plurals};
use turevia::messages::Words;

// Yeni dil: yalnız farklı olanlar yazılır, kalanı Türkçeden alınır.
const GERMAN: Locale = Locale {
    id: "de",
    // Ondalık işareti virgül, binlik işareti nokta.
    numbers: NumberStyle { decimal: ',', group: '.' },
    // Tekil yalnız bir için kullanılır.
    plurals: Plurals::One,
    alphabet: Locale::ENGLISH.alphabet,
    ..Locale::TURKISH
};

// Değiştirilen ve eklenen hazır sözler. Dosyada yazılmayan söz olduğu gibi kalır.
static WORDS: [(&str, Words); 2] = [
    ("tr", Words::TURKISH.with(
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/texts/words.tr.ftl")),
    )),
    ("de", Words::ENGLISH.with(
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/texts/words.de.ftl")),
    )),
];

fn main() {
    // Uygulamanın sunduğu diller. Program açılırken bir kez çağrılır.
    Locale::offer(&[Locale::TURKISH, Locale::ENGLISH, GERMAN]);
    // Hazır sözlerin yerine sizinkileri koyar.
    Words::replace(&WORDS);

    assert_eq!(Locale::choose("de-DE"), GERMAN);
    assert_eq!(Words::of(&GERMAN).save, "Speichern");
    assert_eq!(Words::of(&Locale::TURKISH).save, "Sakla");
}
```

## Diller

| Dil | Kısa adı | Sayı | Tarih | Saat |
| --- | --- | --- | --- | --- |
| Türkçe | `tr` | `1.234,50` | `25.12.2026` | `14:30` |
| İngilizce | `en` | `1,234.50` | `12/25/2026` | `2:30 PM` |
| Arapça | `ar` | `1,234.50` | `25/12/2026` | `2:30 م` |

Başka bir dil için kendi `Locale` değerinizi yazın: kısa adı, yönü, sayı işaretleri, tarih sırası, saat yazımı, haftanın ilk günü ve sayıya göre değişen biçimleri yeter. Ay ve gün adlarını `CalendarWords` taşır; onu da `CalendarWords::replace` ile ekleyin.
