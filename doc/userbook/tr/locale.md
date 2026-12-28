# Dil, sayı ve tarih

`locale` özelliği Türkçe, İngilizce ve Arapçanın sayı ve tarih yazımını, yazı yönünü ve aramayı verir.

```rust
use turevia::locale::{Date, Direction, Locale, search};

let locale = Locale::TURKISH;
let day = Date::new(2026, 12, 25).unwrap();

assert_eq!(locale.dates.format(day), "25.12.2026");
assert_eq!(locale.numbers.format(123_450, 2), "1.234,50");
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

## Diller

| Dil | Kısa adı | Sayı | Tarih |
| --- | --- | --- | --- |
| Türkçe | `tr` | `1.234,50` | `25.12.2026` |
| İngilizce | `en` | `1,234.50` | `12/25/2026` |
| Arapça | `ar` | `1,234.50` | `25/12/2026` |

Başka bir dil için kendi `Locale` değerinizi yazın: kısa adı, yönü, sayı işaretleri ve tarih sırası yeter.
