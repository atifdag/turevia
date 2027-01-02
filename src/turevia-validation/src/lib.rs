//! Form alanlarını denetleyin ve girilen değerleri kayda hazırlayın.\
//! Validate form fields and prepare values for storage.
//!
//! Bir sipariş formunda müşteri tutarı `1.234,50` olarak yazar. İngilizce kullanan bir başka
//! müşteri aynı tutarı `1,234.50` olarak girer. Her ikisini de kuruş cinsinden `123450` olarak
//! saklayabilirsiniz. Kuralı bir kez tanımlayın ve her okumada kullanıcının dilini belirtin.
//! Aynı kural web, masaüstü, telefon ve sunucuda aynı sonucu verir.\
//! A customer enters `1.234,50` on a Turkish order form. Another enters `1,234.50` on the
//! English form. You can store both amounts as `123450` kuruş. Define the rule once and pass
//! the customer's language each time you read the field. The same check works on the web, on a
//! desktop, on a phone and on a server.
//!
//! ## Kural seçimi / Choosing a rule
//! | Kural / Rule | Türkçe | English |
//! | --- | --- | --- |
//! | [`TextRule`] | Bir adın uzunluğunu sınırlamak veya paroladaki boşlukları korumak | Limit the length of a name or preserve spaces in a password |
//! | [`EmailRule`] | E-posta adresinin yazımını denetlemek | Check the format of an email address |
//! | [`PhoneRule`] | Telefon numarasını ülke koduyla saklamak | Store a phone number with its country code |
//! | [`IdentityNumberRule`] | T.C. kimlik numarasının son iki rakamını denetlemek | Check the last two digits of a Turkish identity number |
//! | [`IbanRule`] | IBAN'ın uzunluğunu ve denetim rakamlarını denetlemek | Check the length and check digits of an IBAN |
//! | [`TaxNumberRule`], [`PlateRule`], [`PostalCodeRule`] | Türkiye'deki vergi numarasını, plakayı ve posta kodunu denetlemek | Check a Turkish tax number, number plate or postal code |
//! | [`CardNumberRule`] | Kart numarasındaki yazım yanlışını yakalamak | Catch a typing mistake in a card number |
//! | [`OneTimeCodeRule`] | SMS'le veya doğrulama uygulamasından gelen kodu almak | Take the code that comes by SMS or from an authenticator app |
//! | [`NumberRule`], [`MoneyRule`] | Ölçü veya para tutarı için alt ve üst sınır belirlemek | Set lower and upper bounds for measurements or amounts |
//! | [`DateRule`], [`TimeRule`], [`DateTimeRule`] | Randevu günü, saati veya ikisini birlikte denetlemek | Check an appointment date, a time, or both |
//! | [`ColorRule`] | Renkleri aynı biçimde saklamak | Store colors in a consistent format |
//! | [`CountRule`], [`FileRule`] | Seçim sayısını, dosya uzantısını veya boyutunu sınırlamak | Limit selections, file extensions or file sizes |
//!
//! [`AuthenticatorKey`], telefondaki doğrulama uygulamasının ürettiği kodu hesaplar ve sunucuda
//! denetler.\
//! [`AuthenticatorKey`] works out the code an authenticator app produces and checks it on the
//! server.
//!
//! Metin alanları için [`Rule`] kullanın. [`Rule::read`] üç sonuç verir. `Ok(Some(değer))`
//! saklayabileceğiniz değeri, `Ok(None)` boş alanı, `Err(hata)` ise girişin neden kabul
//! edilmediğini bildirir. Boş bırakılamayan alanlarda [`require`] kullanın. Seçenek ve dosya
//! denetiminde [`CountRule::check`] ve [`FileRule::check`] doğrudan sayı, dosya adı ve boyutla
//! çalışır.\
//! Use [`Rule`] for text fields. [`Rule::read`] has three possible outcomes. `Ok(Some(value))`
//! gives you the value to store, `Ok(None)` means the field is empty, and `Err(error)` explains why
//! the input failed. Use [`require`] for fields that must have a value. For selections and files,
//! pass the count to [`CountRule::check`] or the name and size to [`FileRule::check`].
//!
//! ## Örnekler / Examples
//! Her örneği bağımsız olarak çalıştırabilirsiniz.\
//! You can run each example on its own.
//!
//! ### Sipariş tutarı / Order total
//! Üst sınır 2.000 liradır. [`MoneyRule`] sınırı kuruş cinsinden alır ve tutarı da kuruş olarak
//! verir.\
//! The maximum is 2,000 lira. [`MoneyRule`] returns the amount in kuruş and uses the same
//! unit for the limit.
//!
//! ```
//! use turevia_locale::{Currency, Locale};
//! use turevia_validation::{Code, MoneyRule, Rule};
//!
//! let total = MoneyRule::new(Currency::LIRA).min(0).max(200_000);
//! assert_eq!(total.read(&Locale::TURKISH, "1.234,50 ₺"), Ok(Some(123_450)));
//! assert_eq!(total.read(&Locale::ENGLISH, "1,234.50"), Ok(Some(123_450)));
//! let error = total.read(&Locale::TURKISH, "2.000,01").unwrap_err();
//! assert_eq!(error.code, Code::TooLarge);
//! ```
//!
//! ### Zorunlu e-posta adresi / Required email address
//! Boş alanla yanlış yazılmış adres için farklı iletiler gösterebilirsiniz.
//! [`Error::code`] hangi iletinin gerektiğini belirtir.\
//! An empty field and a malformed address need different messages.
//! Use [`Error::code`] to choose which message to show.
//!
//! ```
//! use turevia_locale::Locale;
//! use turevia_validation::{Code, EmailRule, Error, Rule, require};
//!
//! fn contact(text: &str) -> Result<String, Error> {
//!     require(EmailRule.read(&Locale::TURKISH, text)?)
//! }
//!
//! assert_eq!(contact(" ada@example.com ").unwrap(), "ada@example.com");
//! assert_eq!(contact(" ").unwrap_err().code, Code::Required);
//! assert_eq!(contact("ada@").unwrap_err().code, Code::InvalidEmail);
//! ```
//!
//! ### Telefon numarasını gösterme ve kaydetme / Displaying and saving a phone number
//! Yazarken [`Rule::edit`] boşluk ekler ve imleci yeni yerine taşır.
//! [`Rule::tidy`] numarayı okunaklı gruplara ayırır. Kaydetmeden önce [`Rule::read`] ile
//! denetleyin.\
//! As you type, [`Rule::edit`] inserts spaces and adjusts the cursor position.
//! [`Rule::tidy`] groups the digits for display. Call [`Rule::read`] to check the number before
//! saving.
//!
//! ```
//! use turevia_locale::Locale;
//! use turevia_validation::{Input, PhoneRule, Rule};
//!
//! let tr = &Locale::TURKISH;
//! let typed = PhoneRule.edit(tr, &Input::at_end("0312"), Input::at_end("03125"));
//! assert_eq!(typed.text, "0312 5");
//! assert_eq!(typed.caret, 6);
//!
//! let number = "0312 000 00 00";
//! assert_eq!(PhoneRule.tidy(tr, number), "+90 312 000 00 00");
//! assert_eq!(PhoneRule.read(tr, number).unwrap().as_deref(), Some("+903120000000"));
//! ```
//!
//! ### Dosya ekleri / Attachments
//! Önce eklerin sayısını, ardından her dosyanın adını ve boyutunu denetleyin.
//! Dosya içeriğini sunucuda ayrıca inceleyin.\
//! Check the number of attachments first, then each file's name and size.
//! Check the contents separately on the server.
//!
//! ```
//! use turevia_validation::{Code, CountRule, FileRule};
//!
//! let files = [("receipt.PDF", 2048), ("photo.png", 4096)];
//! let file = FileRule::new().kinds(&["pdf", "png"]).max_size(4096);
//! assert_eq!(CountRule::new().max(3).check(files.len()), Ok(()));
//! for (name, bytes) in files {
//!     assert_eq!(file.check(name, bytes), Ok(()));
//! }
//! assert_eq!(file.check("photo.png", 4097).unwrap_err().code, Code::FileTooLarge);
//! ```
//!
//! ### Hata iletisini seçme / Choosing an error message
//! [`Error`] girilen metni saklamaz. [`Code`] ile hatanın nedenini, [`Limit`] ile kullanıcıya
//! göstereceğiniz sınırı öğrenebilirsiniz. Burada adın kaç karakterden oluşması gerektiğini
//! hata bilgisinden alıyoruz.\
//! [`Error`] omits the text the user entered. [`Code`] tells you what went wrong, and
//! [`Limit`] supplies the constraint to show in the message. Here the error tells us the
//! minimum length of a name.
//!
//! ```
//! use turevia_locale::Locale;
//! use turevia_validation::{Code, Limit, Rule, TextRule};
//!
//! let name = TextRule::new().min(3);
//! let error = name.read(&Locale::TURKISH, "Al").unwrap_err();
//! assert_eq!(error.code, Code::TooShort);
//! assert_eq!(error.limit, Some(Limit::Length(3)));
//! assert_eq!(error.code.id(), "too_short");
//! ```

mod authenticator;
mod business;
mod caret;
mod choice;
mod color;
mod date;
mod email;
mod error;
mod fault;
mod iban;
mod identity;
mod money;
mod number;
mod one_time;
mod phone;
mod rule;
mod signs;
mod text;
mod time;

pub use authenticator::AuthenticatorKey;
pub use business::{CardNumberRule, PlateRule, PostalCodeRule, TaxNumberRule};
pub use choice::{CountRule, FileRule};
pub use color::ColorRule;
pub use date::DateRule;
pub use email::EmailRule;
pub use error::{Code, Error, Limit};
pub use fault::{Fault, Kind, Retry};
pub use iban::IbanRule;
pub use identity::IdentityNumberRule;
pub use money::MoneyRule;
pub use number::NumberRule;
pub use one_time::OneTimeCodeRule;
pub use phone::PhoneRule;
pub use rule::{Input, Rule, require};
pub use text::TextRule;
pub use time::{DateTimeRule, TimeRule};
