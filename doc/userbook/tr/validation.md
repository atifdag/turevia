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
// Kullanıcının yazdığını okur ve saklanacak tek biçime getirir.
assert_eq!(PhoneRule.read(&locale, "0312 000 00 00"), Ok(Some("+903120000000".to_owned())));

// Eksik numara hata verir.
let error = PhoneRule.read(&locale, "0312").unwrap_err();
assert_eq!(error.code, Code::InvalidPhone);
// Hatanın değişmeyen kısa adı; sunucuya veya günlüğe yazmak içindir.
assert_eq!(error.code.id(), "invalid_phone");
```

Sayı tam sayı olarak saklanır: iki basamaklı kuralda `1.234,50`, `123450` olur. Sınırlar da böyle verilir. Bugünün tarihini uygulama verir.

```rust
use turevia::locale::{Date, Locale};
use turevia::validation::{Code, DateRule, Limit, NumberRule, Rule};

// İki ondalıklı, 0 ile 10.000 arası sayı. Sınırlar da en küçük birimle yazılır.
let price = NumberRule::new(2).min(0).max(1_000_000);
// Aynı sayı her dilin kendi yazımıyla okunur.
assert_eq!(price.read(&Locale::TURKISH, "1.234,50"), Ok(Some(123_450)));
assert_eq!(price.read(&Locale::ENGLISH, "1,234.50"), Ok(Some(123_450)));

let today = Date::new(2026, 12, 25).unwrap();
// Bugünden sonraki tarih kabul edilmez.
let birthday = DateRule::new().last(today);
let error = birthday.read(&Locale::TURKISH, "26.12.2026").unwrap_err();
assert_eq!(error.code, Code::TooLate);
// Hata, aşılan sınırı da taşır; cümlede gösterilir.
assert_eq!(error.limit, Some(Limit::Date(today)));
```

## Zorunlu alan

```rust
use turevia::locale::Locale;
use turevia::validation::{Code, EmailRule, Error, Rule, require};

fn email(text: &str) -> Result<String, Error> {
    // Kurallar boş yazıyı kabul eder; `require` onu hataya çevirir.
    require(EmailRule.read(&Locale::TURKISH, text)?)
}

assert_eq!(email("ada@example.com"), Ok("ada@example.com".to_owned()));
// Boş bırakılan zorunlu alan.
assert_eq!(email("").unwrap_err().code, Code::Required);
```

## Yazarken düzeltme

Kullanıcı alana girince `focus` sayının binlik işaretlerini kaldırır. Her değişiklikte `edit`, kutunun önceki ve yeni durumunu alır; kutuda duracak yazıyı ve imlecin yerini verir. Alandan çıkınca `tidy` doğru yazıyı alışılmış biçime getirir; okunamayan yazıya dokunmaz. Tarih ve saat yazarken ayırıcı kendiliğinden konur; sayı ve para kutusunda tuşla basılan harf yazılmaz. İmlecin yerini bilmiyorsanız `Input::at_end` kullanın.

```rust
use turevia::locale::Locale;
use turevia::validation::{Input, NumberRule, PhoneRule, Rule};

let locale = Locale::TURKISH;
// Önceki yazı ve imlecin yeri, sonra kullanıcının yeni yazdığı.
let input = PhoneRule.edit(&locale, &Input::new("0312", 4), Input::new("03125", 5));
// Boşluk kendiliğinden girer, imleç de onunla kayar.
assert_eq!(input.text, "0312 5");
assert_eq!(input.caret, 6);
// Kullanıcı alandan çıkınca numara düzgün biçimde yazılır.
assert_eq!(PhoneRule.tidy(&locale, "0312 500 00 00"), "+90 312 500 00 00");

let price = NumberRule::new(2);
// Alana girince binlik noktaları kalkar; düzeltmek kolaylaşır.
assert_eq!(price.focus(&locale, "1.234,50"), "1234,50");
// Alandan çıkınca geri gelir.
assert_eq!(price.tidy(&locale, "1234,5"), "1.234,50");
```

Kullanıcı dili değiştirince `rewrite`, sayıyı ve tarihi yeni dilin yazımına çevirir.

```rust
use turevia::locale::Locale;
use turevia::validation::{NumberRule, Rule};

let price = NumberRule::new(2);
// Arayüzün dili değişince, alandaki yazı yeni dilin yazımına çevrilir.
assert_eq!(price.rewrite("1.234,50", &Locale::TURKISH, &Locale::ENGLISH), "1,234.50");
```

## Hata cümlesi

`turevia::messages` her hata için Türkçe, İngilizce ve Arapça hazır cümle verir. Hata, kullanıcının yazdığı bilgiyi taşımaz.

```rust
use turevia::messages::Messages;
use turevia::locale::Locale;
use turevia::validation::{PhoneRule, Rule};

// Aynı hata her dilde kendi cümlesiyle söylenir.
for locale in [Locale::TURKISH, Locale::ENGLISH, Locale::ARABIC] {
    let error = PhoneRule.read(&locale, "0312").unwrap_err();
    // Cümle hazır gelir; örnek numarayı da içine koyar.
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

// Kendi diliniz: sayı, tarih ve saat yazımıyla birlikte.
const GERMAN: Locale = Locale {
    id: "de",
    // Yazının yönü.
    direction: Direction::LeftToRight,
    // Ondalık işareti virgül, binlik işareti nokta.
    numbers: NumberStyle { decimal: ',', group: '.' },
    // Tarih gün, ay, yıl sırasıyla yazılır.
    dates: DateStyle { order: DateOrder::DayMonthYear, separator: '.' },
    // 24 saatlik yazım; öğleden önce ve sonra ayrılmaz.
    times: TimeStyle { separator: ':', halves: None },
    // Haftanın ilk günü.
    week_start: Weekday::Monday,
    plurals: Plurals::One,
    alphabet: Locale::ENGLISH.alphabet,
};
// Yazmadığınız cümleler İngilizce kalır.
const MESSAGES: Messages = Messages {
    required: "Bitte ausfüllen.",
    ..Messages::ENGLISH
};

assert_eq!(MESSAGES.text(&Error::new(Code::Required), &GERMAN).unwrap(), "Bitte ausfüllen.");

// Kendi hata kodunuz; örneğin sunucu bu adı kabul etmedi.
let taken = Error::new(Code::Custom("name_taken"));
assert_eq!(taken.code.id(), "name_taken");
// Kendi kodunuzun hazır cümlesi yoktur; onu uygulamanız yazar.
assert_eq!(MESSAGES.text(&taken, &GERMAN), None);
```

## Kurallar

| Kural | Kabul ettiği | Verdiği değer |
| --- | --- | --- |
| `TextRule` | En az ve en çok karakter sayısı arasındaki metin | Baştaki ve sondaki boşlukları atılmış metin |
| `EmailRule` | Alan adında nokta bulunan, en çok 254 karakterlik adres | Yazıldığı gibi adres |
| `PhoneRule` | Ülke kodlu numara; kod yazılmazsa Türkiye sayılır | `+903120000000` |
| `IdentityNumberRule` | Son iki rakamı ötekilerle tutan 11 rakamlı T.C. kimlik numarası | 11 rakam |
| `IbanRule` | Uzunluğu ülkesine uyan, denetim rakamları tutan IBAN | Boşluksuz, büyük harfli IBAN |
| `TaxNumberRule` | Türkiye'deki 10 rakamlı vergi numarası; isterseniz T.C. kimlik numarası da | 10 veya 11 rakam |
| `PlateRule` | Türkiye'deki araç plakası | `34ABC123` |
| `PostalCodeRule` | İl koduyla başlayan 5 rakamlı posta kodu | 5 rakam |
| `CardNumberRule` | Son rakamı tutan kart numarası; değeri saklamayın | Boşluksuz rakamlar |
| `OneTimeCodeRule` | SMS'le, e-postayla veya doğrulama uygulamasından gelen kod; siz değiştirmezseniz altı hane | Boşluksuz rakamlar |
| `NumberRule` | Dilin işaretleriyle yazılmış sayı | Kesir basamakları dahil tam sayı |
| `MoneyRule` | Birimin işaretiyle veya işaretsiz yazılmış tutar | En küçük birimle tam sayı; lirada kuruş |
| `DateRule` | Takvimde bulunan gün; yıl dört rakamdır | Yıl, ay ve gün |
| `TimeRule` | 24 saatlik yazım; 12 saatlik dilde `2:30 PM` de okunur | Saat ve dakika |
| `DateTimeRule` | Aralarında boşluk bulunan tarih ve saat | İkisi birlikte |
| `ColorRule` | `#1A2B3C`, `1a2b3c` veya `#abc` | `#1A2B3C` |

`CountRule` seçilenlerin sayısını, `FileRule` dosyanın boyutunu ve uzantısını `check` ile denetler.

Arap ve Fars rakamları sayı, tarih, telefon, kimlik numarası, IBAN ve tek kullanımlık kodda okunur.

## Doğrulama uygulamasının kodu

Kullanıcının telefonundaki doğrulama uygulaması 30 saniyede bir altı haneli kod üretir. `AuthenticatorKey` aynı kodu sunucuda hesaplar ve kullanıcının yazdığını denetler. SMS veya e-postayla gönderdiğiniz kodu ise kendiniz üretir, kendiniz karşılaştırırsınız.

```rust
use turevia::locale::Locale;
use turevia::validation::{AuthenticatorKey, OneTimeCodeRule, Rule};

// Her kullanıcıya güvenli bir kaynaktan rastgele 20 bayt üretin; bu yalnız bir örnektir.
let key = AuthenticatorKey::new(b"12345678901234567890").unwrap();
// Bu bağlantıyı karekod olarak gösterin; kullanıcı telefonundaki uygulamayla okutur.
let link = key.link("Örnek Mağaza", "ada@example.com");
assert!(link.starts_with("otpauth://totp/"));

// Kullanıcının yazdığı kod; aradaki boşluk atılır.
let typed = OneTimeCodeRule::new().read(&Locale::TURKISH, "287 082").unwrap().unwrap();
// Sunucunun saati: 1970'ten bu yana geçen saniye.
let now = 59;
let used = key.check(&typed, now, None);
assert_eq!(used, Some(1));
// Dönen sayıyı saklayın; aynı kod ikinci kez kabul edilmez.
assert_eq!(key.check(&typed, now, used), None);
```

- Anahtarı şifreli saklayın; günlüğe yazmayın.
- Art arda yanlış deneme sayısını siz sınırlayın; paket denemeleri saymaz.
- Telefonun saati biraz kayabilir; bir önceki ve bir sonraki kod da kabul edilir.

## Hata kodları

| Kod | Nedeni |
| --- | --- |
| `required` | Zorunlu alan boş |
| `too_short`, `too_long` | Metin kısa veya uzun |
| `invalid_email`, `invalid_phone`, `invalid_identity_number` | Adres veya numara yanlış yazılmış |
| `invalid_iban` | IBAN eksik veya yanlış yazılmış |
| `invalid_tax_number`, `invalid_plate`, `invalid_postal_code`, `invalid_card_number` | Vergi numarası, plaka, posta kodu veya kart numarası yanlış yazılmış |
| `invalid_one_time_code` | Tek kullanımlık kodun hanesi eksik veya fazla |
| `wrong_one_time_code` | Tek kullanımlık kod yanlış veya süresi dolmuş; sunucu söyler |
| `invalid_number` | Sayı bu dilin yazımına uymuyor |
| `too_small`, `too_large` | Sayı sınırın dışında |
| `invalid_date` | Böyle bir gün yok veya yazım yanlış |
| `invalid_time`, `invalid_date_time` | Saat veya tarih ile saat okunamadı |
| `too_early`, `too_late` | Tarih veya saat sınırın dışında |
| `invalid_color` | Renk okunamadı |
| `too_few`, `too_many` | Az veya çok seçenek ya da dosya seçildi |
| `file_too_large`, `wrong_file_type` | Dosya büyük veya türü uygun değil |
| `not_accepted` | Sunucu kabul etmedi, nedenini bu sürüm tanımıyor |

Yeni sürümler kod ekleyebilir. `match` yazarken `_` kolu bırakın.

## Sınırlar

- Yalnız yazım denetlenir. Adresin, numaranın, hesabın veya kişinin gerçekten var olduğu bilinmez.
- Sunucu, gelen değeri kendisi de denetlemelidir.
- Türkiye ve Kuzey Amerika dışındaki telefonlarda yalnız uzunluğa bakılır. 112 gibi kısa numaralar kabul edilmez.
- Başka dilin işaretleriyle yazılan sayı çevrilmez, reddedilir. Türkçede `1.234` bin iki yüz otuz dörttür.
