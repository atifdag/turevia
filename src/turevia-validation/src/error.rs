//! Hata kodları ve taşıdıkları sınır.\
//! Error codes and the limit they carry.

use std::fmt;

use turevia_locale::{Date, DateTime, Time};

/// Kodları, adlarını ve bütün kodların listesini tek satırdan üretir; biri unutulamaz.\
/// Produces the codes, their names and the list of all codes from a single line; none can be
/// forgotten.
macro_rules! codes {
    ($($(#[$doc:meta])* $name:ident = $id:literal,)*) => {
        /// Hatanın nedenini belirtir. Kullanıcıya hangi iletiyi göstereceğinizi bu koda göre seçin.
        /// Yeni kodlar eklenebileceği için `match` içinde diğer durumları da karşılayın.\
        /// Identifies the reason a field failed validation. Use it to choose a message. Include a
        /// fallback in `match` so your code also handles future additions.
        ///
        /// ```
        /// use turevia_locale::Locale;
        /// use turevia_validation::{Code, EmailRule, Rule};
        ///
        /// let error = EmailRule.read(&Locale::ENGLISH, "ada@").unwrap_err();
        /// let field_needs_attention = matches!(error.code, Code::Required | Code::InvalidEmail);
        /// assert!(field_needs_attention);
        /// ```
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum Code {
            $($(#[$doc])* $name,)*
            /// Uygulamanın kendi kuralının kodu, örneğin `"name_taken"`.\
            /// The code of the app's own rule, for example `"name_taken"`.
            Custom(&'static str),
        }

        impl Code {
            /// Hazır hata kodlarını listeler. Uygulamanın eklediği özel kodlar listede yer almaz.\
            /// Lists the built-in codes. Application-specific codes are excluded.
            ///
            /// ```
            /// use turevia_validation::Code;
            ///
            /// assert!(Code::ALL.contains(&Code::Required));
            /// assert!(!Code::ALL.contains(&Code::Custom("name_taken")));
            /// ```
            pub const ALL: &'static [Self] = &[$(Self::$name),*];

            /// Kayıtlarda ve sunucu yanıtlarında kullanabileceğiniz, dile göre değişmeyen kısa adı
            /// verir.\
            /// Returns a language-independent name for use in logs and server responses.
            ///
            /// ```
            /// use turevia_validation::Code;
            ///
            /// assert_eq!(Code::TooShort.id(), "too_short");
            /// assert_eq!(Code::Custom("name_taken").id(), "name_taken");
            /// ```
            #[must_use]
            pub const fn id(self) -> &'static str {
                match self {
                    $(Self::$name => $id,)*
                    Self::Custom(id) => id,
                }
            }
        }
    };
}

codes! {
    /// Zorunlu alan boş.\
    /// A required field is empty.
    Required = "required",
    /// Metin gereken uzunluktan kısa.\
    /// The text is too short.
    TooShort = "too_short",
    /// Metin izin verilen uzunluğu aşıyor.\
    /// The text is too long.
    TooLong = "too_long",
    /// E-posta adresinin biçimi geçersiz.\
    /// The email address has an invalid format.
    InvalidEmail = "invalid_email",
    /// Telefon numarasının biçimi geçersiz.\
    /// The phone number has an invalid format.
    InvalidPhone = "invalid_phone",
    /// T.C. kimlik numarasının uzunluğu veya rakamları hatalı.\
    /// The Turkish identity number has the wrong length or invalid digits.
    InvalidIdentityNumber = "invalid_identity_number",
    /// IBAN'ın uzunluğu veya denetim rakamları hatalı.\
    /// The IBAN has the wrong length or check digits.
    InvalidIban = "invalid_iban",
    /// Vergi numarasının uzunluğu veya rakamları hatalı.\
    /// The tax number has the wrong length or invalid digits.
    InvalidTaxNumber = "invalid_tax_number",
    /// Plakanın yazımı hatalı.\
    /// The number plate is not written correctly.
    InvalidPlate = "invalid_plate",
    /// Posta kodunun uzunluğu veya il kodu hatalı.\
    /// The postal code has the wrong length or province code.
    InvalidPostalCode = "invalid_postal_code",
    /// Kart numarasının uzunluğu veya rakamları hatalı.\
    /// The card number has the wrong length or invalid digits.
    InvalidCardNumber = "invalid_card_number",
    /// Tek kullanımlık kodun hane sayısı eksik veya fazla.\
    /// The one-time code has too few or too many digits.
    InvalidOneTimeCode = "invalid_one_time_code",
    /// Sayı, seçili dilin yazımına veya ondalık basamak sınırına uymuyor.\
    /// The number uses the wrong separators or exceeds the allowed decimal places.
    InvalidNumber = "invalid_number",
    /// Sayı alt sınırın altında.\
    /// The number is below the minimum.
    TooSmall = "too_small",
    /// Sayı üst sınırı aşıyor.\
    /// The number exceeds the maximum.
    TooLarge = "too_large",
    /// Tarih yanlış yazılmış veya takvimde böyle bir gün yok.\
    /// The date is malformed or does not exist.
    InvalidDate = "invalid_date",
    /// Saat geçersiz.\
    /// The time is invalid.
    InvalidTime = "invalid_time",
    /// Tarih ve saat birlikte okunamadı.\
    /// The date and time could not be read together.
    InvalidDateTime = "invalid_date_time",
    /// Tarih veya saat başlangıçtan önce.\
    /// The date or time is earlier than allowed.
    TooEarly = "too_early",
    /// Tarih veya saat bitişten sonra.\
    /// The date or time is later than allowed.
    TooLate = "too_late",
    /// Renk kodu geçersiz.\
    /// The color code is invalid.
    InvalidColor = "invalid_color",
    /// Gerekenden az seçim yapıldı.\
    /// Too few items were selected.
    TooFew = "too_few",
    /// İzin verilenden fazla seçim yapıldı.\
    /// Too many items were selected.
    TooMany = "too_many",
    /// Dosya boyutu izin verilen sınırı aşıyor.\
    /// The file exceeds the size limit.
    FileTooLarge = "file_too_large",
    /// Dosya uzantısına izin verilmiyor.\
    /// The file extension is not allowed.
    WrongFileType = "wrong_file_type",
    /// Sunucu değeri, bu sürümün tanımadığı bir nedenle kabul etmedi.\
    /// The server did not accept the value, for a reason this version does not know.
    NotAccepted = "not_accepted",
    /// Parola çok kullanılan veya başka yerde sızmış bir parola.\
    /// The password is a common one or has leaked elsewhere.
    LeakedPassword = "leaked_password",
    /// Doğrulama kodu yanlış veya süresi dolmuş.\
    /// The verification code is wrong or its time has run out.
    WrongOneTimeCode = "wrong_one_time_code",
}

/// Hata iletisinde gösterebileceğiniz sınırı verir. Örneğin metin fazla uzunsa izin verilen
/// karakter sayısını öğrenirsiniz.\
/// Describes a constraint you can include in a message. For example, when the input is too
/// long, the error tells you how many characters are allowed.
///
/// ```
/// use turevia_locale::Locale;
/// use turevia_validation::{Limit, Rule, TextRule};
///
/// let tag = TextRule::new().max(3);
/// let error = tag.read(&Locale::ENGLISH, "blue").unwrap_err();
/// assert_eq!(error.limit, Some(Limit::Length(3)));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Limit {
    /// Karakter, seçenek veya dosya sayısı.\
    /// Number of characters, options or files.
    Length(usize),
    /// İzin verilen ondalık basamak sayısı. Hata iletisindeki örneği buna göre yazın.\
    /// Use the allowed number of decimal places to format an example in the error message.
    Decimals(u8),
    /// Tam sayı olarak saklanan sayı ve kesir basamaklarının sayısı.\
    /// A number stored as a whole number, and its number of decimal places.
    Number {
        /// İki ondalık basamakla `10,00` sayısı `1000` olarak saklanır.\
        /// With two decimal places, `10.00` is stored as `1000`.
        value: i64,
        /// Kesir basamaklarının sayısı.\
        /// The number of decimal places.
        decimals: u8,
    },
    /// Gün.\
    /// Day.
    Date(Date),
    /// Saat.\
    /// Time.
    Time(Time),
    /// Tarih ve saat.\
    /// Date with time.
    DateTime(DateTime),
    /// Dosya boyutu, bayt olarak.\
    /// File size, in bytes.
    Bytes(u64),
}

/// Hata kodunu ve varsa ilgili sınırı taşır. Kullanıcının yazdığı metni içermez.
/// `to_string()` ile hatanın kısa adını alabilirsiniz.\
/// Contains the error code and any relevant limit. It omits the entered text.
/// Use `to_string()` to get the short name of the error.
///
/// ```
/// use turevia_locale::Locale;
/// use turevia_validation::{Code, Limit, Rule, TextRule};
///
/// let error = TextRule::new().min(3).read(&Locale::ENGLISH, "Al").unwrap_err();
/// assert_eq!(error.code, Code::TooShort);
/// assert_eq!(error.limit, Some(Limit::Length(3)));
/// assert_eq!(error.to_string(), "too_short");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Error {
    /// Neden kabul edilmediği.\
    /// Why it was not accepted.
    pub code: Code,
    /// Hatayla ilgili sınır. Böyle bir sınır yoksa `None` döner.\
    /// The relevant limit, or `None` if no limit applies.
    pub limit: Option<Limit>,
}

impl Error {
    /// Belirli bir sınırla ilgisi olmayan hataları yalnızca kodla bildirir.\
    /// Creates an error for a problem that has no associated limit.
    ///
    /// ```
    /// use turevia_validation::{Code, Error};
    ///
    /// let error = Error::new(Code::Required);
    /// assert_eq!(error.limit, None);
    /// ```
    #[must_use]
    pub const fn new(code: Code) -> Self {
        Self { code, limit: None }
    }

    /// Hataya izin verilen sınırı ekler. Örneğin dosya boyutu sınırını bayt cinsinden verin.\
    /// Attaches the allowed limit to the error. For a file size, specify the maximum in bytes.
    ///
    /// ```
    /// use turevia_validation::{Code, Error, Limit};
    ///
    /// let error = Error::with_limit(Code::FileTooLarge, Limit::Bytes(1024));
    /// assert_eq!(error.limit, Some(Limit::Bytes(1024)));
    /// ```
    #[must_use]
    pub const fn with_limit(code: Code, limit: Limit) -> Self {
        Self {
            code,
            limit: Some(limit),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code.id())
    }
}

impl std::error::Error for Error {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// Uygulamalar hatayı kısa adından tanır; iki hata aynı adı taşırsa yanlış cümle görünür. Bütün
    /// kısa adların tekliği ve birkaçının yazımı denetlenir.
    /// Apps know an error by its short name; if two errors share one, the wrong sentence is shown.
    /// All short names are checked to be unique and a few of them for their spelling.
    #[test]
    fn codes_have_unique_snake_case_ids() {
        let ids: HashSet<_> = Code::ALL.iter().map(|code| code.id()).collect();
        assert_eq!(ids.len(), Code::ALL.len());
        assert_eq!(Code::InvalidIdentityNumber.id(), "invalid_identity_number");
        assert_eq!(Code::Custom("taken").id(), "taken");
        assert_eq!(Error::new(Code::Required).to_string(), "required");
    }
}
