# Doğrulama

Bir form alanına yazılanı okur, saklanacak değere çevirir ve yanlışsa nedenini söyler. Ekran çizmez; sunucuda, masaüstünde, telefonda ve tarayıcıda aynı kod çalışır.

## Kurma

```toml
[dependencies]
turevia = { version = "0.1", features = ["messages"] }
```

Yalnız kurallar gerekiyorsa `messages` yerine `validation` yazın. İkisi de başka üreticinin paketini kurmaz.

## Bir değeri okumak

Metin alanlarında `read`, geçerli bir değer için `Ok(Some(değer))`, boş alan için `Ok(None)` ve hatalı giriş için `Err(hata)` döndürür. Seçim sayısını `CountRule::check` ile, dosya adını ve boyutunu `FileRule::check` ile denetleyin.

```rust
use turevia::locale::Locale;
use turevia::validation::{Code, PhoneRule, Rule};

let locale = Locale::TURKISH;
assert_eq!(PhoneRule.read(&locale, "0312 000 00 00"), Ok(Some("+903120000000".to_owned())));

let error = PhoneRule.read(&locale, "0312").unwrap_err();
assert_eq!(error.code, Code::InvalidPhone);
assert_eq!(error.code.id(), "invalid_phone");
```

Sayı tam sayı olarak saklanır: iki basamaklı kuralda `1.234,50`, `123450` olur. Sınırlar da böyle verilir. Bugünün tarihini uygulama verir.

```rust
use turevia::locale::{Date, Locale};
use turevia::validation::{Code, DateRule, Limit, NumberRule, Rule};

let price = NumberRule::new(2).min(0).max(1_000_000);
assert_eq!(price.read(&Locale::TURKISH, "1.234,50"), Ok(Some(123_450)));
assert_eq!(price.read(&Locale::ENGLISH, "1,234.50"), Ok(Some(123_450)));

let today = Date::new(2026, 12, 25).unwrap();
let birthday = DateRule::new().last(today);
let error = birthday.read(&Locale::TURKISH, "26.12.2026").unwrap_err();
assert_eq!(error.code, Code::TooLate);
assert_eq!(error.limit, Some(Limit::Date(today)));
```

## Zorunlu alan

```rust
use turevia::locale::Locale;
use turevia::validation::{Code, EmailRule, Error, Rule, require};

fn email(text: &str) -> Result<String, Error> {
    require(EmailRule.read(&Locale::TURKISH, text)?)
}

assert_eq!(email("ada@example.com"), Ok("ada@example.com".to_owned()));
assert_eq!(email("").unwrap_err().code, Code::Required);
```

## Yazarken düzeltme

Kullanıcı alana girince `focus` sayının binlik işaretlerini kaldırır. Her değişiklikte `edit`, kutunun önceki ve yeni durumunu alır; kutuda duracak yazıyı ve imlecin yerini verir. Alandan çıkınca `tidy` doğru yazıyı alışılmış biçime getirir; okunamayan yazıya dokunmaz. Tarih ve saat yazarken ayırıcı kendiliğinden konur; sayı ve para kutusunda tuşla basılan harf yazılmaz. İmlecin yerini bilmiyorsanız `Input::at_end` kullanın.

```rust
use turevia::locale::Locale;
use turevia::validation::{Input, NumberRule, PhoneRule, Rule};

let locale = Locale::TURKISH;
let input = PhoneRule.edit(&locale, &Input::new("0312", 4), Input::new("03125", 5));
assert_eq!(input.text, "0312 5");
assert_eq!(input.caret, 6);
assert_eq!(PhoneRule.tidy(&locale, "0312 500 00 00"), "+90 312 500 00 00");

let price = NumberRule::new(2);
assert_eq!(price.focus(&locale, "1.234,50"), "1234,50");
assert_eq!(price.tidy(&locale, "1234,5"), "1.234,50");
```

Kullanıcı dili değiştirince `rewrite`, sayıyı ve tarihi yeni dilin yazımına çevirir.

```rust
use turevia::locale::Locale;
use turevia::validation::{NumberRule, Rule};

let price = NumberRule::new(2);
assert_eq!(price.rewrite("1.234,50", &Locale::TURKISH, &Locale::ENGLISH), "1,234.50");
```

## Hata cümlesi

`turevia::messages` her hata için Türkçe, İngilizce ve Arapça hazır cümle verir. Hata, kullanıcının yazdığı bilgiyi taşımaz.

```rust
use turevia::messages::Messages;
use turevia::locale::Locale;
use turevia::validation::{PhoneRule, Rule};

for locale in [Locale::TURKISH, Locale::ENGLISH, Locale::ARABIC] {
    let error = PhoneRule.read(&locale, "0312").unwrap_err();
    let message = Messages::of(&locale).text(&error, &locale).unwrap();
    assert!(message.contains("+90 312 000 00 00"));
}
```

`Messages::of(&locale)` dilin cümlelerini verir; o dilde cümle yoksa İngilizcesini kullanır.

## Kendi cümleniz, diliniz ve kodunuz

İstediğiniz cümleyi değiştirebilir, başka bir dilin yazımını verebilir ve kendi hata kodunuzu ekleyebilirsiniz. Kendi kodunuzun cümlesini siz yazarsınız.

```rust
use turevia::messages::Messages;
use turevia::locale::{DateOrder, DateStyle, Direction, Locale, NumberStyle, Plurals};
use turevia::locale::{TimeStyle, Weekday};
use turevia::validation::{Code, Error};

const GERMAN: Locale = Locale {
    id: "de",
    direction: Direction::LeftToRight,
    numbers: NumberStyle { decimal: ',', group: '.' },
    dates: DateStyle { order: DateOrder::DayMonthYear, separator: '.' },
    times: TimeStyle { separator: ':', halves: None },
    week_start: Weekday::Monday,
    plurals: Plurals::One,
    alphabet: Locale::ENGLISH.alphabet,
};
const MESSAGES: Messages = Messages {
    required: "Bitte ausfüllen.",
    ..Messages::ENGLISH
};

assert_eq!(MESSAGES.text(&Error::new(Code::Required), &GERMAN).unwrap(), "Bitte ausfüllen.");

let taken = Error::new(Code::Custom("name_taken"));
assert_eq!(taken.code.id(), "name_taken");
assert_eq!(MESSAGES.text(&taken, &GERMAN), None);
```

## Kurallar

| Kural | Kabul ettiği | Verdiği değer |
| --- | --- | --- |
| `TextRule` | En az ve en çok karakter sayısı arasındaki metin | Baştaki ve sondaki boşlukları atılmış metin |
| `EmailRule` | Alan adında nokta bulunan, en çok 254 karakterlik adres | Yazıldığı gibi adres |
| `PhoneRule` | Ülke kodlu numara; kod yazılmazsa Türkiye sayılır | `+903120000000` |
| `IdentityNumberRule` | Son iki rakamı ötekilerle tutan 11 rakamlı T.C. kimlik numarası | 11 rakam |
| `NumberRule` | Dilin işaretleriyle yazılmış sayı | Kesir basamakları dahil tam sayı |
| `MoneyRule` | Birimin işaretiyle veya işaretsiz yazılmış tutar | En küçük birimle tam sayı; lirada kuruş |
| `DateRule` | Takvimde bulunan gün; yıl dört rakamdır | Yıl, ay ve gün |
| `TimeRule` | 24 saatlik yazım; 12 saatlik dilde `2:30 PM` de okunur | Saat ve dakika |
| `DateTimeRule` | Aralarında boşluk bulunan tarih ve saat | İkisi birlikte |
| `ColorRule` | `#1A2B3C`, `1a2b3c` veya `#abc` | `#1A2B3C` |

`CountRule` seçilenlerin sayısını, `FileRule` dosyanın boyutunu ve uzantısını `check` ile denetler.

Arap ve Fars rakamları sayı, tarih, telefon ve kimlik numarasında okunur.

## Hata kodları

| Kod | Nedeni |
| --- | --- |
| `required` | Zorunlu alan boş |
| `too_short`, `too_long` | Metin kısa veya uzun |
| `invalid_email`, `invalid_phone`, `invalid_identity_number` | Adres veya numara yanlış yazılmış |
| `invalid_number` | Sayı bu dilin yazımına uymuyor |
| `too_small`, `too_large` | Sayı sınırın dışında |
| `invalid_date` | Böyle bir gün yok veya yazım yanlış |
| `invalid_time`, `invalid_date_time` | Saat veya tarih ile saat okunamadı |
| `too_early`, `too_late` | Tarih veya saat sınırın dışında |
| `invalid_color` | Renk okunamadı |
| `too_few`, `too_many` | Az veya çok seçenek ya da dosya seçildi |
| `file_too_large`, `wrong_file_type` | Dosya büyük veya türü uygun değil |

Yeni sürümler kod ekleyebilir. `match` yazarken `_` kolu bırakın.

## Sınırlar

- Yalnız yazım denetlenir. Adresin, numaranın veya kişinin gerçekten var olduğu bilinmez.
- Sunucu, gelen değeri kendisi de denetlemelidir.
- Türkiye ve Kuzey Amerika dışındaki telefonlarda yalnız uzunluğa bakılır. 112 gibi kısa numaralar kabul edilmez.
- Başka dilin işaretleriyle yazılan sayı çevrilmez, reddedilir. Türkçede `1.234` bin iki yüz otuz dörttür.
