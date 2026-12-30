# Dil, sayı ve tarih

`locale` özelliği Türkçe, İngilizce ve Arapçanın sayı ve tarih yazımını, yazı yönünü ve aramayı verir.

```rust
use turevia::locale::{Currency, Date, Direction, Locale, Time, search};

let locale = Locale::TURKISH;
let day = Date::new(2026, 12, 25).unwrap();

assert_eq!(locale.dates.format(day), "25.12.2026");
assert_eq!(locale.times.format(Time::new(14, 30).unwrap()), "14:30");
assert_eq!(locale.numbers.format(123_450, 2), "1.234,50");
assert_eq!(Currency::LIRA.format(123_450, locale.numbers), "₺1.234,50");
assert_eq!(Direction::of("مرحبا"), Some(Direction::RightToLeft));

let name = "Işık Yılmaz";
assert_eq!(search::find(name, "yilmaz").map(|at| &name[at]), Some("Yılmaz"));
```

- Sayı, kesir basamaklarıyla birlikte tam sayı olarak verilir: iki basamakta `123450`, `1.234,50` demektir. Böylece yuvarlama hatası oluşmaz.
- Arama büyük ve küçük harfi ayırmaz; I, ı, İ ve i aynı sayılır. Boş arama hiçbir şey bulmaz.
- Metnin yönünü ilk harfi belirler. Harfi olmayan metin için `None` döner.
- Bugünün tarihini siz verirsiniz; paket bilgisayarın saatini okumaz.

## Dilin seçilmesi

Dil vermezseniz ekran parçaları ortamın dilini kullanır: masaüstünde işletim sisteminin, web'de tarayıcının dili. Hazır olmayan dillerde İngilizce kullanılır. Kullanıcıya dil seçtiriyorsanız seçilen dili parçalara siz verin; o zaman ortamın dili kullanılmaz.

```rust
use turevia::locale::Locale;

assert_eq!(Locale::choose("tr-TR,tr;q=0.9,en;q=0.8"), Locale::TURKISH);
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
turevia::locale::texts! {
    pub struct ShopTexts { basket, price, tax_included, items }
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
assert_eq!(Words::of(&locale).save, "Save");

let texts = ShopTexts::of(&locale);
assert_eq!(texts.basket, "Basket");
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

const GERMAN: Locale = Locale {
    id: "de",
    numbers: NumberStyle { decimal: ',', group: '.' },
    plurals: Plurals::One,
    alphabet: Locale::ENGLISH.alphabet,
    ..Locale::TURKISH
};

static WORDS: [(&str, Words); 2] = [
    ("tr", Words::TURKISH.with(
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/texts/words.tr.ftl")),
    )),
    ("de", Words::ENGLISH.with(
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/texts/words.de.ftl")),
    )),
];

fn main() {
    Locale::offer(&[Locale::TURKISH, Locale::ENGLISH, GERMAN]);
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
