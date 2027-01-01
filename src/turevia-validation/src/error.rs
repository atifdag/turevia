//! Hata kodları ve taşıdıkları sınır.\
//! Error codes and the limit they carry.

use std::fmt;

use turevia_locale::{Date, DateTime, Time};

/// Kodları, adlarını ve bütün kodların listesini tek satırdan üretir; biri unutulamaz.\
/// Produces the codes, their names and the list of all codes from a single line; none can be
/// forgotten.
macro_rules! codes {
    ($($(#[$doc:meta])* $name:ident = $id:literal,)*) => {
        /// Yazılanın neden kabul edilmediği.\
        /// Why the text was not accepted.
        ///
        /// Adları ve [`id`](Code::id) değerleri değişmez. Yeni kod eklenebildiği için `match`
        /// ifadesinde `_` kolu bulunur.\
        /// The names and [`id`](Code::id) values do not change. Since new codes can be added, a
        /// `match` expression has a `_` arm.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum Code {
            $($(#[$doc])* $name,)*
            /// Uygulamanın kendi kuralının kodu, örneğin `"name_taken"`.\
            /// The code of the app's own rule, for example `"name_taken"`.
            Custom(&'static str),
        }

        impl Code {
            /// Hazır kodların hepsi; uygulamanın kendi kodları içinde değildir.\
            /// All ready codes; the app's own codes are not among them.
            pub const ALL: &'static [Self] = &[$(Self::$name),*];

            /// Kayda ve sunucuya yazılabilen kısa ad.\
            /// A short name that can be written to logs and sent to the server.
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
    /// Metin en az uzunluktan kısa.\
    /// The text is shorter than the smallest length.
    TooShort = "too_short",
    /// Metin en çok uzunluktan uzun.\
    /// The text is longer than the largest length.
    TooLong = "too_long",
    /// E-posta adresi doğru yazılmamış.\
    /// The email address is not written correctly.
    InvalidEmail = "invalid_email",
    /// Telefon numarası doğru yazılmamış.\
    /// The phone number is not written correctly.
    InvalidPhone = "invalid_phone",
    /// T.C. kimlik numarasının rakamları birbirini tutmuyor.\
    /// The digits of the Turkish identity number do not agree with each other.
    InvalidIdentityNumber = "invalid_identity_number",
    /// Yazılan, dilin yazımına uyan bir sayı değil.\
    /// What was written is not a number in the form of the language.
    InvalidNumber = "invalid_number",
    /// Sayı en küçük değerin altında.\
    /// The number is below the smallest value.
    TooSmall = "too_small",
    /// Sayı en büyük değerin üstünde.\
    /// The number is above the largest value.
    TooLarge = "too_large",
    /// Yazılan, takvimde bulunan bir gün değil.\
    /// What was written is not a day in the calendar.
    InvalidDate = "invalid_date",
    /// Yazılan, günün bir saati değil.\
    /// What was written is not a time of the day.
    InvalidTime = "invalid_time",
    /// Yazılan, bir tarih ve saat değil.\
    /// What was written is not a date with a time.
    InvalidDateTime = "invalid_date_time",
    /// Tarih veya saat ilk sınırdan önce.\
    /// The date or time is before the first limit.
    TooEarly = "too_early",
    /// Tarih veya saat son sınırdan sonra.\
    /// The date or time is after the last limit.
    TooLate = "too_late",
    /// Yazılan bir renk değil.\
    /// What was written is not a color.
    InvalidColor = "invalid_color",
    /// Gerekenden az seçim yapıldı.\
    /// Fewer were chosen than needed.
    TooFew = "too_few",
    /// İzin verilenden çok seçim yapıldı.\
    /// More were chosen than allowed.
    TooMany = "too_many",
    /// Dosya en büyük boyuttan büyük.\
    /// The file is larger than the largest size.
    FileTooLarge = "file_too_large",
    /// Dosyanın türü kabul edilmiyor.\
    /// The kind of the file is not accepted.
    WrongFileType = "wrong_file_type",
}

/// Aşılan sınır. Hata cümlesi bu değeri gösterir.\
/// The limit that was crossed. The error message shows this value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Limit {
    /// Karakter, seçenek veya dosya sayısı.\
    /// Number of characters, options or files.
    Length(usize),
    /// Yazılabilen kesir basamaklarının sayısı; okunamayan sayının cümlesi buna göre örnek verir.\
    /// The number of decimal places that can be written; the message for an unreadable number gives
    /// its example accordingly.
    Decimals(u8),
    /// Tam sayı olarak saklanan sayı ve kesir basamaklarının sayısı.\
    /// A number stored as a whole number, and its number of decimal places.
    Number {
        /// Basamaklar dahil tam sayı: iki basamakta `10,00` için `1000`.\
        /// The whole number including the decimals: `1000` for `10,00` with two decimals.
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

/// Kod ve varsa aşılan sınır.\
/// The code and the limit that was crossed, if any.
///
/// Kullanıcının yazdığını taşımaz; bu yüzden hata kaydına kişisel bilgi girmez.\
/// It does not carry what the user wrote, so no personal information enters the error log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Error {
    /// Neden kabul edilmediği.\
    /// Why it was not accepted.
    pub code: Code,
    /// Aşılan sınır; sınırı olmayan hatada `None`.\
    /// The limit that was crossed; `None` for an error without a limit.
    pub limit: Option<Limit>,
}

impl Error {
    /// Sınırı olmayan hata.\
    /// An error without a limit.
    #[must_use]
    pub const fn new(code: Code) -> Self {
        Self { code, limit: None }
    }

    /// Bir sınırı aşan değerin hatası.\
    /// The error of a value that crosses a limit.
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
