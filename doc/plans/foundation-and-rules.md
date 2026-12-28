# Temel ve kurallar

**Amaç:** Turevia deposunun temelini kurmak; doğrulama kurallarını ve üç dilde hazır hata cümlelerini çalışan, belgelenmiş paketler olarak tamamlamak.

**Yapı:** Tek Cargo çalışma alanı. `turevia-validation` her kuralı ortak bir `Rule` arayüzüyle verir ve hiçbir pakete bağlı değildir. `turevia-messages` hata kodunu cümleye çevirir. `turevia` ikisini özellik adıyla açar.

**Araçlar:** Rust 2024, yalnız standart kütüphane; POSIX kabuk betiği; GitHub Actions.

**Kurallar:** [Geliştirme belgeleri](../devbook/README.md). Bu planda “tasarım” denince o belgeler anlaşılır.

[İş listesindeki](../PLAN.md) ilk iki aşama bu plandadır.

## Ortak koşullar

- Kod yorumları, README ve `doc/devbook` sade Türkçeyle ve Türkçe karakterlerle yazılır. Koddaki adlar, dosya ve klasör adları İngilizcedir. Emoji kullanılmaz.
- `doc/userbook` Türkçe, İngilizce ve Arapçadır; üçü aynı işte yazılır.
- `turevia-validation` ve `turevia-messages` başka üreticinin paketine bağlı değildir. `unsafe` kod yoktur.
- Sürüm `0.1.0`, `edition = "2024"`, `resolver = "3"`, `rust-version = "1.90"`, `license = "MIT OR Apache-2.0"`, `repository = "https://github.com/atifdag/turevia"`. Telif: `Copyright (c) 2026 Atıf DAĞ`.
- Hata, kullanıcının yazdığı bilgiyi taşımaz.
- Commit mesajı Türkçedir. crates.io yayını bu planda yoktur.
- Her görev, davranışı değiştirdiyse CHANGELOG'u da günceller.

## Kolay gözden kaçacak durumlar

Her satırın testi, yanında yazan görevdedir.

1. Yalnız görünmeyen karakterlerden oluşan metin (`\u{200b}`, `\u{a0}`) boş sayılır, `required` alır. (Görev 3)
2. `i64` sınırını aşan uzun sayı “okunamadı” değil, `too_large` veya `too_small` alır. (Görev 5)
3. Rehberden yapıştırılan, görünmeyen yön işareti taşıyan telefon okunur. (Görev 4)
4. İngilizce yazılmış sayı Türkçe alanda sessizce başka değere dönüşmez: `1,234.50` ve `12.5` reddedilir. (Görev 5)
5. En küçük değeri en büyüğünden büyük verilen kural sessizce her şeyi reddetmez, açık iletiyle durur. (Görev 3, 5, 6)

## Dosyalar

```text
Cargo.toml, Cargo.lock               çalışma alanı ve ortak bilgiler
.gitattributes, .editorconfig        satır sonu ve yazım ayarı
LICENSE-MIT, LICENSE-APACHE          lisansların aslı
README.md, CONTRIBUTING.md, SECURITY.md, CHANGELOG.md
.github/workflows/check.yml          yalnız tools/check.sh çalıştırır
tools/check.sh                       denetimlerin tek kaynağı
tools/book/                          kitaptaki örnekleri derleyen, yayımlanmayan paket
crates/turevia-validation/
  src/lib.rs        modüller ve dışa açılan adlar
  src/error.rs      Code, Limit, Error
  src/locale.rs     Locale, Direction
  src/rule.rs       Rule arayüzü, require
  src/letters.rs    rakam çevirme, görünmeyen karakterler, imleç (pakete özel)
  src/text.rs src/email.rs src/phone.rs src/identity.rs src/number.rs src/date.rs
  tests/cases.tsv   bütün platformların okuduğu ortak örnekler
  tests/cases.rs    ortak örnekleri çalıştıran test
crates/turevia-messages/src/lib.rs   cümleler ve seçilmesi
crates/turevia/src/lib.rs            giriş paketi
doc/userbook/{tr,en,ar}/README.md, validation.md
```

---

### Görev 1: En riskli iki konuyu sınamak

- [ ] **Adım 1: Ekran okuyucu bağı.** Iced'in yayımlanmış sürümüyle çizilen bir metin kutusunun adı, türü ve değeri AccessKit üzerinden Windows'a verilebiliyor mu?
- [ ] **Adım 2: Android bağı.** Uygulamanın kendi Rust paketi, başka bir Rust paketindeki UniFFI türlerini kullanıp Kotlin'den çağrılabiliyor mu? Sonuç çalışan bir `.apk` dosyasıdır.
- [ ] **Adım 3: Sonuç.** Bir deneme düşerse Windows veya Android'in tasarımı yeniden konuşulur. Kurallar bu sonuca bağlı değildir, sonraki görevler sürer.

Deneme kodu depoya girmez, bu görev commit üretmez.

---

### Görev 2: Çalışma alanı, lisanslar ve denetim betiği

**Dosyalar:**
- Yeni: `Cargo.toml`, `.gitattributes`, `.editorconfig`, `LICENSE-MIT`, `LICENSE-APACHE`, `tools/check.sh`, `.github/workflows/check.yml`
- Yeni: `crates/turevia-validation/{Cargo.toml,LICENSE-MIT,LICENSE-APACHE,src/lib.rs}`, aynı dörtlü `crates/turevia-messages/` ve `crates/turevia/` için
- Değişen: `.gitignore` (`/target/` satırı; var olan satırlar kalır)

**Arayüz:**
- Verdiği: `sh tools/check.sh [lint|test|features|licenses|msrv]`. Seçeneksiz çağrı `msrv` dışındakilerin hepsini çalıştırır. Başarı `0`, ihlal `1`, yanlış kullanım veya eksik araç `2`.
- Verdiği: `turevia` özellikleri `validation` ve `messages` (`messages`, `validation` özelliğini de açar); `default = []`. Dışa açılan adlar `turevia::validation` ve `turevia::messages`.

- [ ] **Adım 1: Kök `Cargo.toml` dosyasını yaz.** Ortak koşullardaki değerler `[workspace.package]` altındadır. `members = ["crates/*"]`. Paketler birbirini `[workspace.dependencies]` üzerinden `{ path = "...", version = "0.1.0" }` ile alır. `[workspace.lints.rust]`: `unsafe_code = "forbid"`, `missing_docs = "warn"`. `[workspace.lints.clippy]`: `all = { level = "warn", priority = -1 }`. Her pakette Türkçe `description`, `readme = "../../README.md"`, `keywords`, `categories` ve `[lints] workspace = true` bulunur.
- [ ] **Adım 2: Lisansları koy.** Apache metni `https://www.apache.org/licenses/LICENSE-2.0.txt` ile aynı olmalı. Paketlerdeki kopyalar kökteki dosyanın aynısıdır; Cargo paket klasörünün dışındaki dosyayı pakete almadığı için kopya gerekir.
- [ ] **Adım 3: `tools/check.sh` dosyasını yaz:**
  - `lint`: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`, `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps --locked`.
  - `test`: `cargo test --workspace --all-features --locked`.
  - `features`: `turevia` paketini özelliksiz, `validation` ile ve `messages` ile ayrı ayrı `cargo check` eder. Sonra `cargo check -p turevia-validation -p turevia-messages --target wasm32-unknown-unknown` çalıştırır. Son olarak `cargo tree -p turevia --no-default-features --features messages -e normal --prefix none` çıktısında `turevia` ile başlamayan satır varsa onu yazar ve `1` döner.
  - `licenses`: her paketteki iki lisansı kökteki dosyayla `cmp` ile karşılaştırır.
  - `msrv`: `Cargo.toml` içindeki `rust-version` değerini okur, `cargo +SÜRÜM check --workspace --all-features --locked` çalıştırır. O sürüm kurulu değilse kurmaz, adını yazıp `2` döner.
- [ ] **Adım 4: Betiğin ihlali yakaladığını gör.** `crates/turevia/LICENSE-MIT` sonuna bir satır ekle → `sh tools/check.sh licenses` `1` döner. Satırı geri al → `0`.
- [ ] **Adım 5: Bağımlılık denetiminin ihlali yakaladığını gör.** `tools/check.sh` içindeki süzmeyi `printf 'turevia v0.1.0\nserde v1.0.0\n'` çıktısıyla dene; `serde` satırını yazmalı ve `1` dönmeli. Süzme bunun için ayrı bir kabuk işlevi olsun.
- [ ] **Adım 6: `.github/workflows/check.yml` dosyasını yaz.** `push` (main) ve `pull_request` ile çalışır; `permissions: contents: read`. `ubuntu-latest` ve `windows-latest` üzerinde `rustup update stable`, `rustup target add wasm32-unknown-unknown`, sonra `shell: bash` ile `sh tools/check.sh`. Ayrı bir Ubuntu işi `rust-version` değerindeki Rust'ı kurup `sh tools/check.sh msrv` çalıştırır. `actions/checkout` için güncel ana sürümü resmî sayfasından doğrula.
- [ ] **Adım 7:** `sh tools/check.sh` → `0`.
- [ ] **Adım 8: Commit.** `Çalışma alanını, lisansları ve denetim betiğini ekle`

---

### Görev 3: Hata, dil, kural arayüzü ve metin kuralı

**Dosyalar:**
- Yeni: `crates/turevia-validation/src/{error,locale,rule,letters,text}.rs`
- Yeni: `number.rs` ve `date.rs` içinde yalnız aşağıdaki yazım türleri
- Değişen: `crates/turevia-validation/src/lib.rs`

**Verdiği arayüz:**

```rust
// error.rs
#[non_exhaustive] #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Code { Required, TooShort, TooLong, InvalidEmail, InvalidPhone, InvalidIdentityNumber,
    InvalidNumber, TooSmall, TooLarge, InvalidDate, TooEarly, TooLate, Custom(&'static str) }
impl Code { pub const ALL: &'static [Code]; /* Custom dışındaki 12 kod */ pub const fn id(self) -> &'static str; }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Limit { Length(usize), Number { value: i64, decimals: u8 }, Date(Date) }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Error { pub code: Code, pub limit: Option<Limit> }
impl Error { pub const fn new(code: Code) -> Self; pub const fn with_limit(code: Code, limit: Limit) -> Self; }
// Error: std::error::Error; Display yalnız kodu yazar.

// locale.rs
pub enum Direction { LeftToRight, RightToLeft }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Locale { pub id: &'static str, pub direction: Direction, pub numbers: NumberStyle, pub dates: DateStyle }
impl Locale { pub const TURKISH: Self; pub const ENGLISH: Self; pub const ARABIC: Self; }

// number.rs, date.rs (bu görevde yalnız türler)
pub struct NumberStyle { pub decimal: char, pub group: char }
pub enum DateOrder { DayMonthYear, MonthDayYear, YearMonthDay }
pub struct DateStyle { pub order: DateOrder, pub separator: char }
pub struct Date { /* özel: year: i32, month: u8, day: u8 */ }

// rule.rs
pub trait Rule {
    type Value;
    /// Bir tuştan veya yapıştırmadan sonra kutuda duracak yazı.
    fn typed(&self, locale: &Locale, before: &str, after: &str) -> String;
    /// Yazı düzeltilince imlecin yeri; yerler bayt değil karakter sayısıdır.
    fn caret(&self, locale: &Locale, typed: &str, at: usize, text: &str) -> usize;
    /// Saklanacak değer; boş kutu `Ok(None)`.
    fn read(&self, locale: &Locale, text: &str) -> Result<Option<Self::Value>, Error>;
    /// Kutudan çıkınca görünen yazı; okunamayan yazı değişmez.
    fn tidy(&self, locale: &Locale, text: &str) -> String;
    /// Dil değişince görünen yazı. Varsayılanı yazıyı değiştirmez.
    fn rewrite(&self, text: &str, from: &Locale, to: &Locale) -> String;
}
/// Zorunlu alan: `None` ise `Code::Required`.
pub fn require<T>(value: Option<T>) -> Result<T, Error>;

// text.rs — Value = String
pub struct TextRule; impl TextRule { pub const fn new() -> Self; pub const fn min(self, n: usize) -> Self; pub const fn max(self, n: usize) -> Self; }

// letters.rs (pub(crate))
fn plain_digits(text: &str) -> String;   // ٠-٩ ve ۰-۹ → 0-9
fn is_blank(c: char) -> bool;            // boşluk, denetim ve görünmeyen biçim karakterleri
fn trim(text: &str) -> &str;             // is_blank ile iki uçtan
```

Kodların listesi, adı ve `ALL` tek bir makro satırından üretilir. `id` değerleri tasarımdaki tabloyla aynıdır. Dil değerleri: Türkçe `,` `.` ve `25.12.2026`; İngilizce `.` `,` ve `12/25/2026`; Arapça `.` `,` ve `25/12/2026`, sağdan sola.

- [ ] **Adım 1: Düşen testleri yaz.**

```rust
#[test] fn codes_have_unique_snake_case_ids() {
    let ids: std::collections::HashSet<_> = Code::ALL.iter().map(|c| c.id()).collect();
    assert_eq!(ids.len(), 12);
    assert_eq!(Code::InvalidIdentityNumber.id(), "invalid_identity_number");
    assert_eq!(Code::Custom("taken").id(), "taken");
    assert_eq!(Error::new(Code::Required).to_string(), "required");
}
#[test] fn text_is_trimmed_and_measured_in_characters() {
    let rule = TextRule::new().min(3).max(5);
    let read = |text| rule.read(&Locale::TURKISH, text);
    assert_eq!(read(" Çağrı "), Ok(Some("Çağrı".into())));
    assert_eq!(read("şu"), Err(Error::with_limit(Code::TooShort, Limit::Length(3))));
    assert_eq!(read("Çağrım"), Err(Error::with_limit(Code::TooLong, Limit::Length(5))));
}
#[test] fn invisible_text_is_empty() {
    for text in ["", "  ", "\u{a0}", "\u{200b}\u{feff}", "\u{202a}\u{202c}"] {
        let value = TextRule::new().read(&Locale::TURKISH, text).unwrap();
        assert_eq!(require(value), Err(Error::new(Code::Required)), "{text:?}");
    }
}
#[test] fn arabic_and_persian_digits_become_plain() { assert_eq!(plain_digits("١٢٣ ۴۵۶ a"), "123 456 a"); }
#[test] #[should_panic(expected = "en az uzunluk en çok uzunluktan büyük olamaz")]
fn crossed_text_limits_stop() { let _ = TextRule::new().max(2).min(3); }
```

- [ ] **Adım 2:** `cargo test -p turevia-validation` → türler bulunamadığı için derlenmez.
- [ ] **Adım 3: Türleri ve metin kuralını yaz.** `TextRule::typed` yazıyı değiştirmez; `caret`, `at` değerini metnin uzunluğuyla sınırlar; `tidy` uçları kırpar. Metnin ortasındaki görünmeyen karakter silinmez, Arapça ve Farsça yazımda anlam taşır.
- [ ] **Adım 4:** Aynı komut → hepsi geçer.
- [ ] **Adım 5: Commit.** `Hata kodlarını, dil yazımlarını, kural arayüzünü ve metin kuralını ekle`

---

### Görev 4: E-posta, telefon ve T.C. kimlik numarası

**Dosyalar:**
- Yeni: `crates/turevia-validation/src/{email,phone,identity}.rs`; imleç hesabı `letters.rs` içinde ortaktır

**Arayüz:**
- Kullandığı: `Rule`, `Error`, `Code`, `plain_digits`, `trim`
- Verdiği: `pub struct EmailRule; pub struct PhoneRule; pub struct IdentityNumberRule;` Üçü de `Copy + Default`, `Rule<Value = String>`.
- Verdiği: `pub(crate) fn caret_by(typed: &str, at: usize, text: &str, own: impl Fn(char) -> bool) -> usize` — imlecin sağındaki `own` karakterlerinin sayısını korur.

Davranış [doğrulama belgesindedir](../devbook/validation.md).

Kimlik hesabı: `d1..d9` için `d10 = ((d1+d3+d5+d7+d9)*7 - (d2+d4+d6+d8)) mod 10`, eksi çıkarsa 10 eklenir; `d11 = (d1+…+d10) mod 10`; `d1` sıfır olamaz.

- [ ] **Adım 1: Düşen testleri yaz.** `type_all(rule, text)` yazıyı `typed` ile karakter karakter girer.

```rust
#[test] fn phones_are_grouped_tidied_and_stored() {
    for (keys, seen, tidy, kept) in [
        ("03120000000", "0312 000 00 00", "+90 312 000 00 00", "+903120000000"),
        ("3120000000", "312 000 00 00", "+90 312 000 00 00", "+903120000000"),
        ("00903120000000", "+90 312 000 00 00", "+90 312 000 00 00", "+903120000000"),
        ("4441000", "444 1 000", "+90 444 1 000", "+904441000"),
        ("+12025550100", "+1 202 555 0100", "+1 202 555 0100", "+12025550100"),
        ("+44 20 79460000", "+44 20 79460000", "+44 20 79460000", "+442079460000"),
    ] { /* type_all == seen; tidy(seen) == tidy; read(seen) == Ok(Some(kept)) */ }
}
#[test] fn a_phone_copied_from_contacts_is_read() {
    assert_eq!(read("\u{202a}+90\u{a0}312 000 00 00\u{202c}"), Ok(Some("+903120000000".into())));
    assert_eq!(typed("", "+44 (0)20 79460000"), "+44 20 79460000");
}
#[test] fn wrong_phones_are_refused_and_left_alone() {
    for text in ["112", "0312 000", "+90 312", "0312 000 00 00 00", "abc 0312 000 00 00", "0312+000 00 00", "+"] {
        /* read == Err(Error::new(Code::InvalidPhone)); tidy(text) == text */
    }
}
#[test] fn a_full_phone_box_keeps_its_digits() {
    assert_eq!(typed("0312 345 67 89", "03192 345 67 89"), "0312 345 67 89");
    assert_eq!(caret("0312 5000", 6, "0312 500 0"), 6);
}
#[test] fn identity_numbers_are_checked() {
    for text in ["12345678950", "10000000146", "١٢٣٤٥٦٧٨٩٥٠"] { /* Ok */ }
    for text in ["12345678951", "12345678940", "1234567895", "02345678950", "123456789500"] { /* InvalidIdentityNumber */ }
    assert_eq!(type_all("123 456x789507"), "12345678950");
}
#[test] fn emails_need_a_name_and_a_dotted_host() {
    for text in ["ada@example.com", "a.b+c@posta.örnek.com.tr", "Ada@Example.com"] { /* aynısı döner */ }
    for text in ["ada", "@example.com", "ada@example", "ada@example..com", "a@b@c.co", "ada.@example.com",
                 "ada@-example.com", "ada@10.0.0.1", "a b@c.co"] { /* InvalidEmail */ }
    assert_eq!(typed("", " ada @example.com"), "ada@example.com");
}
#[test] fn email_length_is_limited() { /* '@' öncesi 64 geçer, 65 düşer; toplam 254 geçer, 255 düşer */ }
#[test] fn empty_boxes_have_no_error() { /* üç kural da "" ve " " için Ok(None) */ }
```

Yorumla gösterilen gövdeler, yanlarında yazan karşılaştırmanın kendisidir.

- [ ] **Adım 2:** `cargo test -p turevia-validation` → yeni türler yok, derlenmez.
- [ ] **Adım 3: Üç kuralı yaz.** E-posta 254 baytı aşan yapıştırmayı keser ama harfi ortadan bölmez. Telefon ve kimlik yazarken `is_blank` olan görünmeyen karakterleri atar.
- [ ] **Adım 4:** Testler geçer.
- [ ] **Adım 5: Commit.** `E-posta, telefon ve T.C. kimlik numarası kurallarını ekle`

---

### Görev 5: Sayı

**Dosyalar:**
- Değişen: `crates/turevia-validation/src/number.rs`
- Para, adım düğmesi ve telefon klavyesi bu görevde yoktur.

**Verdiği arayüz:**

```rust
impl NumberStyle {
    pub fn format(self, value: i64, decimals: u8) -> String;
}
pub struct NumberRule { /* decimals, min, max */ }
impl NumberRule {
    /// Ondalık basamak sayısı; en çok 18.
    pub const fn new(decimals: u8) -> Self;
    /// Sınırlar, saklanan tam sayı biçimindedir: iki basamakta 10,00 için 1000.
    pub const fn min(self, value: i64) -> Self;
    pub const fn max(self, value: i64) -> Self;
}
impl Rule for NumberRule { type Value = i64; }
```

- [ ] **Adım 1: Düşen testleri yaz.** `RULE = NumberRule::new(2).min(0).max(1_000_000)`.

```rust
#[test] fn numbers_follow_the_locale() {
    assert_eq!(Locale::TURKISH.numbers.format(123_450, 2), "1.234,50");
    assert_eq!(Locale::ENGLISH.numbers.format(123_450, 2), "1,234.50");
    assert_eq!(Locale::TURKISH.numbers.format(-5, 2), "-0,05");
    assert_eq!(Locale::TURKISH.numbers.format(i64::MIN, 0), "-9.223.372.036.854.775.808");
    for (text, value) in [("1.234,50", 123_450), ("1234,5", 123_450), (" 12 ", 1_200), ("١٢٣٤٫٥", 123_450)] {
        assert_eq!(RULE.read(&Locale::TURKISH, text), Ok(Some(value)), "{text}");
    }
}
#[test] fn numbers_of_another_locale_are_refused() {
    for text in ["1,234.50", "12.5", "12.34,5", "1,234", "-", "on", "1,234,5"] {
        assert_eq!(RULE.read(&Locale::TURKISH, text), Err(Error::new(Code::InvalidNumber)), "{text}");
    }
}
#[test] fn limits_are_reported_even_for_huge_numbers() {
    let large = Err(Error::with_limit(Code::TooLarge, Limit::Number { value: 1_000_000, decimals: 2 }));
    let small = Err(Error::with_limit(Code::TooSmall, Limit::Number { value: 0, decimals: 2 }));
    assert_eq!(RULE.read(&Locale::TURKISH, "10.000,01"), large);
    assert_eq!(RULE.read(&Locale::TURKISH, "99999999999999999999"), large);
    assert_eq!(RULE.read(&Locale::TURKISH, "-0,01"), small);
    assert_eq!(RULE.read(&Locale::TURKISH, "-99999999999999999999"), small);
}
#[test] fn group_marks_leave_while_typing_and_return_on_leave() {
    assert_eq!(RULE.typed(&Locale::TURKISH, "1.234", "1.2345"), "12345");
    assert_eq!(RULE.typed(&Locale::TURKISH, "12", "12."), "12.");      // elle basılan işaret kalır
    assert_eq!(RULE.typed(&Locale::TURKISH, "", "1.234,5"), "1.234,5"); // yapıştırılan kalır
    assert_eq!(RULE.caret(&Locale::TURKISH, "1.2934.567", 4, "12934567"), 3);
    assert_eq!(RULE.tidy(&Locale::TURKISH, "1234,5"), "1.234,50");
    assert_eq!(RULE.tidy(&Locale::TURKISH, "on"), "on");
}
#[test] fn numbers_are_rewritten_for_another_locale() {
    assert_eq!(RULE.rewrite("1234,5", &Locale::TURKISH, &Locale::ENGLISH), "1,234.50");
    assert_eq!(RULE.rewrite("on", &Locale::TURKISH, &Locale::ENGLISH), "on");
}
#[test] #[should_panic(expected = "en küçük değer en büyük değerden büyük olamaz")]
fn crossed_number_limits_stop() { let _ = NumberRule::new(0).max(1).min(2); }
```

- [ ] **Adım 2:** `cargo test -p turevia-validation` → düşer.
- [ ] **Adım 3: Kuralı yaz.** Biçimi doğru ama `i64` içine sığmayan sayı, işaretine göre sınır hatası alır. Hesap metin üzerinde yapılır, kayan noktalı sayı kullanılmaz. Alan sayıya girmeyecek harfleri yazarken alır; hata alandan çıkınca görünür.
- [ ] **Adım 4:** Testler geçer.
- [ ] **Adım 5: Commit.** `Dile göre yazılan sayı kuralını ekle`

---

### Görev 6: Tarih

**Dosyalar:**
- Değişen: `crates/turevia-validation/src/date.rs`
- Takvim sayfası, ay adları ve gün hesabı bu görevde yoktur.

**Verdiği arayüz:**

```rust
impl Date {
    pub const fn new(year: i32, month: u8, day: u8) -> Option<Self>; // yıl 1..=9999
    pub const fn year(self) -> i32; pub const fn month(self) -> u8; pub const fn day(self) -> u8;
}
// Date: Copy, Ord, Hash; Display ve FromStr `2026-12-25` biçimindedir. FromStr hatası `Error` (InvalidDate).
impl DateStyle { pub fn format(self, date: Date) -> String; }
pub struct DateRule { /* first, last */ }
impl DateRule { pub const fn new() -> Self; pub const fn first(self, date: Date) -> Self; pub const fn last(self, date: Date) -> Self; }
impl Rule for DateRule { type Value = Date; }
```

- [ ] **Adım 1: Düşen testleri yaz.**

```rust
#[test] fn dates_follow_the_locale() {
    let date = Date::new(2026, 12, 25).unwrap();
    for (locale, text) in [(Locale::TURKISH, "25.12.2026"), (Locale::ENGLISH, "12/25/2026"), (Locale::ARABIC, "25/12/2026")] {
        assert_eq!(locale.dates.format(date), text);
        assert_eq!(DateRule::new().read(&locale, text), Ok(Some(date)));
    }
    for text in ["25 12 2026", "25/12/2026", "٢٥.١٢.٢٠٢٦"] {
        assert_eq!(DateRule::new().read(&Locale::TURKISH, text), Ok(Some(date)), "{text}");
    }
    assert_eq!(date.to_string(), "2026-12-25");
    assert_eq!("2026-12-25".parse(), Ok(date));
}
#[test] fn impossible_dates_are_refused() {
    for text in ["31.02.2026", "29.02.2100", "1.1.26", "1.1", "1.1.2026.5", "yarın", "00.01.2026"] {
        assert_eq!(DateRule::new().read(&Locale::TURKISH, text), Err(Error::new(Code::InvalidDate)), "{text}");
    }
    assert!(Date::new(2024, 2, 29).is_some() && Date::new(2000, 2, 29).is_some());
}
#[test] fn date_limits_are_included() {
    // first = 2026-01-10, last = 2026-12-20: iki uç kabul edilir;
    // 09.01.2026 → TooEarly + Limit::Date(first), 21.12.2026 → TooLate + Limit::Date(last)
}
#[test] fn dates_are_cleaned_tidied_and_rewritten() {
    let rule = DateRule::new();
    assert_eq!(rule.typed(&Locale::TURKISH, "", "25a.12"), "25.12");
    assert_eq!(rule.tidy(&Locale::TURKISH, "5/1/2026"), "05.01.2026");
    assert_eq!(rule.rewrite("5.1.2026", &Locale::TURKISH, &Locale::ENGLISH), "01/05/2026");
    assert_eq!(rule.rewrite("yarın", &Locale::TURKISH, &Locale::ENGLISH), "yarın");
}
#[test] #[should_panic(expected = "ilk gün son günden sonra olamaz")]
fn crossed_date_limits_stop() { /* last(2026-01-01).first(2026-01-02) */ }
```

- [ ] **Adım 2:** `cargo test -p turevia-validation` → düşer.
- [ ] **Adım 3: Kuralı yaz.** `typed` rakamı, boşluğu, `.` `/` `-` işaretlerini ve dilin ayırıcısını bırakır. `const fn` içinde karşılaştırma yıl, ay, gün sırasıyla elle yapılır.
- [ ] **Adım 4:** Testler geçer.
- [ ] **Adım 5: Commit.** `Dile göre yazılan tarih kuralını ekle`

---

### Görev 7: Bütün platformların ortak örnekleri

**Dosyalar:**
- Yeni: `crates/turevia-validation/tests/cases.tsv`, `crates/turevia-validation/tests/cases.rs`

**Verdiği arayüz:** Web ve Android testlerinin de okuyacağı dosya. Sütunlar sekmeyle ayrılır: `rule`, `locale`, `options`, `text`, `expected`. `#` ile başlayan ve boş satırlar atlanır.
- `rule`: `text`, `email`, `phone`, `identity_number`, `number`, `date`.
- `options`: boş veya `;` ile ayrılmış `min=`, `max=`, `decimals=`, `first=`, `last=`.
- `text`: çift tırnak içindedir, `\u{...}` çözülür.
- `expected`: `=DEĞER`, `!kod` veya boş kutu için `-`. Sayı tam sayı, tarih `2026-12-25` biçimindedir.

- [ ] **Adım 1: Dosyayı yaz.** Tasarımdaki her kural ve 12 kodun her biri en az bir satırda bulunur. `required`, `options` içinde `required` yazınca beklenir. Sayı ve tarihte üç dil de geçer. Kolay gözden kaçacak durumların ilk dördü birer satırdır. İlk satırlar:

```text
# rule	locale	options	text	expected
text	tr	required	"\u{200b} "	!required
text	tr	min=3	"Çağrı"	=Çağrı
phone	ar		"٠٣١٢ ٠٠٠ ٠٠ ٠٠"	=+903120000000
number	tr	decimals=2	"1.234,50"	=123450
number	en	decimals=2	"1,234.50"	=123450
date	ar		"25/12/2026"	=2026-12-25
```

- [ ] **Adım 2: `cases.rs` içinde iki test yaz.** `every_case_gives_the_expected_result` bütün satırları koşar ve düşenlerin hepsini satır numarasıyla yazar. `every_code_has_a_case` `Code::ALL` içindeki her kodun dosyada beklendiğini doğrular. Bozuk satır atlanmaz, testi düşürür.
- [ ] **Adım 3: Testin gerçekten düştüğünü gör.** Bir satırın beklenen değerini boz → test o satırın numarasını yazar. Geri al.
- [ ] **Adım 4:** `cargo test -p turevia-validation --test cases` → 2 test geçer.
- [ ] **Adım 5: Commit.** `Platformların ortak doğrulama örneklerini ekle`

---

### Görev 8: Hazır cümleler

**Dosyalar:**
- Değişen: `crates/turevia-messages/src/lib.rs`

**Arayüz:**
- Kullandığı: `Code`, `Error`, `Limit`, `Locale`, `Date`
- Verdiği:

```rust
/// Bir dilin cümleleri. Her hata kodunun bir alanı vardır; eksik alan derlenmez.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Messages { pub required: &'static str, pub too_short: &'static str, /* … 12 alan, kodların adıyla */ }
impl Messages {
    pub const TURKISH: Self; pub const ENGLISH: Self; pub const ARABIC: Self;
    /// Hazır dilin cümleleri: `tr`, `en`, `ar`.
    pub fn of(id: &str) -> Option<&'static Self>;
    /// Hatanın cümlesi. Uygulamanın kendi kodunda `None`; onun cümlesini uygulama yazar.
    pub fn text(&self, error: &Error, locale: &Locale) -> Option<String>;
}
```

`{limit}` sınırın dile göre yazılmış hâlidir. `{example}` 25 Aralık 2026'nın dile göre yazılmış hâlidir. Arapçada bu iki değer ile adres ve telefon örnekleri `\u{2066}` ve `\u{2069}` arasına alınır; yoksa rakamların sırası bozuk görünür.

| Kod | Türkçe | İngilizce | Arapça |
| --- | --- | --- | --- |
| `required` | Bu alanı doldurun. | Fill in this field. | املأ هذا الحقل. |
| `too_short` | En az {limit} karakter yazın. | Use {limit} or more characters. | الحد الأدنى لعدد الأحرف: {limit} |
| `too_long` | En çok {limit} karakter yazın. | Use {limit} or fewer characters. | الحد الأقصى لعدد الأحرف: {limit} |
| `invalid_email` | E-posta adresini ad@ornek.com biçiminde yazın. | Enter an email address like name@example.com. | اكتب البريد الإلكتروني بهذا الشكل: name@example.com |
| `invalid_phone` | Numarayı ülke ve alan koduyla yazın: +90 312 000 00 00 | Enter the number with its country and area code: +90 312 000 00 00 | اكتب الرقم مع رمز البلد ورمز المنطقة: +90 312 000 00 00 |
| `invalid_identity_number` | Kimlik numarasının 11 rakamını kontrol edin. | Check the 11 digits of the ID number. | تحقّق من أرقام الهوية الأحد عشر. |
| `invalid_number` | Geçerli bir sayı yazın. | Enter a valid number. | اكتب رقمًا صالحًا. |
| `too_small` | {limit} veya daha büyük bir sayı yazın. | Enter {limit} or a larger number. | اكتب رقمًا لا يقل عن {limit}. |
| `too_large` | {limit} veya daha küçük bir sayı yazın. | Enter {limit} or a smaller number. | اكتب رقمًا لا يزيد على {limit}. |
| `invalid_date` | Tarihi {example} biçiminde yazın. | Enter the date like {example}. | اكتب التاريخ بهذا الشكل: {example} |
| `too_early` | {limit} veya daha sonraki bir tarih yazın. | Enter {limit} or a later date. | اكتب تاريخًا لا يسبق {limit}. |
| `too_late` | {limit} veya daha önceki bir tarih yazın. | Enter {limit} or an earlier date. | اكتب تاريخًا لا يتجاوز {limit}. |

- [ ] **Adım 1: Düşen testleri yaz.**

```rust
#[test] fn every_code_has_a_sentence_in_every_language() {
    // Code::ALL × (tr, en, ar): text(...) Some, boş değil, içinde '{' kalmamış.
}
#[test] fn limits_are_written_for_the_locale() {
    let error = Error::with_limit(Code::TooLarge, Limit::Number { value: 123_450, decimals: 2 });
    assert_eq!(Messages::TURKISH.text(&error, &Locale::TURKISH).unwrap(), "1.234,50 veya daha küçük bir sayı yazın.");
    assert_eq!(Messages::ENGLISH.text(&error, &Locale::ENGLISH).unwrap(), "Enter 1,234.50 or a smaller number.");
    assert_eq!(Messages::ARABIC.text(&error, &Locale::ARABIC).unwrap(), "اكتب رقمًا لا يزيد على \u{2066}1,234.50\u{2069}.");
    let date = Error::new(Code::InvalidDate);
    assert_eq!(Messages::TURKISH.text(&date, &Locale::TURKISH).unwrap(), "Tarihi 25.12.2026 biçiminde yazın.");
}
#[test] fn an_app_changes_a_sentence_and_keeps_its_own_codes() {
    let own = Messages { required: "Boş bırakmayın.", ..Messages::TURKISH };
    assert_eq!(own.text(&Error::new(Code::Required), &Locale::TURKISH).unwrap(), "Boş bırakmayın.");
    assert_eq!(own.text(&Error::new(Code::Custom("taken")), &Locale::TURKISH), None);
    assert_eq!(Messages::of("de"), None);
}
```

İlk testte sınır isteyen kodlara uygun bir `Limit` verilir. Sınırı olmayan bir sınır hatasında `{limit}` yerine hiçbir şey yazılmaz.

- [ ] **Adım 2:** `cargo test -p turevia-messages` → düşer.
- [ ] **Adım 3: Cümleleri ve `text` işlevini yaz.** Üç dilin aynı koddaki cümlesi yan yana dursun diye tek makro tablosu kullanılır. `Code` yeni değerlere açık olduğundan `match` sonunda `_ => None` bulunur; cümlesi unutulan yeni kodu ilk test yakalar.
- [ ] **Adım 4:** Testler geçer; `sh tools/check.sh` → `0`.
- [ ] **Adım 5: Commit.** `Türkçe, İngilizce ve Arapça hazır hata cümlelerini ekle`

---

### Görev 9: Giriş paketi, README ve kullanım kitabı

**Dosyalar:**
- Değişen: `crates/turevia/src/lib.rs`, kök `Cargo.toml` (`tools/book` üyesi)
- Yeni: `README.md`, `CONTRIBUTING.md`, `SECURITY.md`
- Değişen: `CHANGELOG.md`, `doc/PLAN.md`
- Yeni: `doc/userbook/{tr,en,ar}/README.md`, `doc/userbook/{tr,en,ar}/validation.md`
- Yeni: `tools/book/{Cargo.toml,src/lib.rs}` (`publish = false`)
- Değişen: `tools/check.sh` (`test` içine iki denetim)

**Arayüz:**
- Kullandığı: Görev 2'deki özellikler, Görev 3–8'deki bütün genel adlar

- [ ] **Adım 1: Kitap örneklerini derleyen paketi yaz.** `tools/book/src/lib.rs`, üç dilin `validation.md` dosyasını ve kök README'yi `#[cfg(doctest)]` altında `#[doc = include_str!(...)]` ile alır.
- [ ] **Adım 2: Kitabı yaz.** Üç dilde aynı bölümler ve aynı kod: kurma, bir değeri okumak, zorunlu alan, yazarken düzeltme, hata cümlesi, kendi cümleni ve dilini vermek, kurallar tablosu, hata kodları, sınırlar. Sınırlarda şunlar yazar: yalnız biçim denetlenir; sunucu ayrıca denetler; öteki ülkelerin telefonunda yalnız uzunluğa bakılır. Ortak örnek:

```rust
use turevia::messages::Messages;
use turevia::validation::{Locale, PhoneRule, Rule, require};

let locale = Locale::TURKISH;
assert_eq!(PhoneRule.read(&locale, "0312 000 00 00"), Ok(Some("+903120000000".to_owned())));

let error = PhoneRule.read(&locale, "0312").unwrap_err();
assert_eq!(error.code.id(), "invalid_phone");
assert_eq!(
    Messages::TURKISH.text(&error, &locale).unwrap(),
    "Numarayı ülke ve alan koduyla yazın: +90 312 000 00 00",
);
assert_eq!(require(PhoneRule.read(&locale, "").unwrap()).unwrap_err().code.id(), "required");
```

- [ ] **Adım 3: README'yi yaz.** Sıra: İngilizce ve Arapça kitabın bağlantısı; Turevia nedir; “Geliştirme aşamasındadır, crates.io'da yayımlanmamıştır.”; yukarıdaki örnek; paketler; platform durumu (web, Windows ve Android: ekran parçaları yok); belgeler; lisans ve katkı koşulu. crates.io sayfasında da çalışsın diye bağlantılar `https://github.com/atifdag/turevia/blob/main/...` biçimindedir.
- [ ] **Adım 4: Öteki belgeleri yaz.** CONTRIBUTING: gerekenler, `sh tools/check.sh`, dil kuralı, SOLID, DRY ve SSOT'un kısa karşılığı, çift lisanslı katkı cümlesi. SECURITY: açığı GitHub'ın “Report a vulnerability” düğmesiyle özel bildirme; e-posta adresi yazılmaz. CHANGELOG: “Yayımlanmamış” başlığı altında bu planın sonucu.
- [ ] **Adım 5: `tools/check.sh test` içine ekle:** üç dilin kitabında aynı dosyaların bulunması ve üç `validation.md` içindeki ```` ```rust ```` bloklarının aynı olması. Bir dildeki örneği bozarak `1` döndüğünü gör, geri al.
- [ ] **Adım 6: Paket içeriğini gör.** `cargo package --workspace --exclude turevia-book --list --allow-dirty` → her pakette `LICENSE-MIT`, `LICENSE-APACHE`, `README.md` bulunur; `turevia-validation` içinde `tests/cases.tsv` vardır.
- [ ] **Adım 7:** `sh tools/check.sh` → `0`.
- [ ] **Adım 8: Commit.** `Giriş paketini, README'yi ve üç dilde doğrulama kitabını ekle`

---

## Bu planın sonunda

- Bir Rust uygulaması `turevia` paketini depodan alıp altı kuralı ve üç dildeki cümleleri kullanabilir.
- Kurallar WebAssembly için derlenir; tarayıcıda çalıştırma web planında, Android'de çalıştırma Android planındadır. Belgelerde bu iki platform için “yalnızca derlendi” veya “ekran parçaları yok” yazar, “denendi” yazmaz.
- Biten iki aşama `doc/PLAN.md` listesinden, bu dosya da `doc/plans/` klasöründen silinir.
