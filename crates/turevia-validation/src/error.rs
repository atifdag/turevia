//! Hata kodları ve taşıdıkları sınır.

use std::fmt;

use turevia_locale::Date;

/// Kodları, adlarını ve bütün kodların listesini tek satırdan üretir; biri unutulamaz.
macro_rules! codes {
    ($($(#[$doc:meta])* $name:ident = $id:literal,)*) => {
        /// Yazılanın neden kabul edilmediği.
        ///
        /// Adları ve [`id`](Code::id) değerleri değişmez. Yeni kod eklenebildiği için `match`
        /// ifadesinde `_` kolu bulunur.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum Code {
            $($(#[$doc])* $name,)*
            /// Uygulamanın kendi kuralının kodu, örneğin `"name_taken"`.
            Custom(&'static str),
        }

        impl Code {
            /// Hazır kodların hepsi; uygulamanın kendi kodları içinde değildir.
            pub const ALL: &'static [Self] = &[$(Self::$name),*];

            /// Kayda ve sunucuya yazılabilen kısa ad.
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
    /// Zorunlu alan boş.
    Required = "required",
    /// Metin en az uzunluktan kısa.
    TooShort = "too_short",
    /// Metin en çok uzunluktan uzun.
    TooLong = "too_long",
    /// E-posta adresi doğru yazılmamış.
    InvalidEmail = "invalid_email",
    /// Telefon numarası doğru yazılmamış.
    InvalidPhone = "invalid_phone",
    /// T.C. kimlik numarasının rakamları birbirini tutmuyor.
    InvalidIdentityNumber = "invalid_identity_number",
    /// Yazılan, dilin yazımına uyan bir sayı değil.
    InvalidNumber = "invalid_number",
    /// Sayı en küçük değerin altında.
    TooSmall = "too_small",
    /// Sayı en büyük değerin üstünde.
    TooLarge = "too_large",
    /// Yazılan, takvimde bulunan bir gün değil.
    InvalidDate = "invalid_date",
    /// Tarih ilk günden önce.
    TooEarly = "too_early",
    /// Tarih son günden sonra.
    TooLate = "too_late",
}

/// Aşılan sınır. Hata cümlesi bu değeri gösterir.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Limit {
    /// Karakter sayısı.
    Length(usize),
    /// Yazılabilen kesir basamaklarının sayısı; okunamayan sayının cümlesi buna göre örnek verir.
    Decimals(u8),
    /// Tam sayı olarak saklanan sayı ve kesir basamaklarının sayısı.
    Number {
        /// Basamaklar dahil tam sayı: iki basamakta `10,00` için `1000`.
        value: i64,
        /// Kesir basamaklarının sayısı.
        decimals: u8,
    },
    /// Gün.
    Date(Date),
}

/// Kod ve varsa aşılan sınır.
///
/// Kullanıcının yazdığını taşımaz; bu yüzden hata kaydına kişisel bilgi girmez.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Error {
    /// Neden kabul edilmediği.
    pub code: Code,
    /// Aşılan sınır; sınırı olmayan hatada `None`.
    pub limit: Option<Limit>,
}

impl Error {
    /// Sınırı olmayan hata.
    #[must_use]
    pub const fn new(code: Code) -> Self {
        Self { code, limit: None }
    }

    /// Bir sınırı aşan değerin hatası.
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

    #[test]
    fn codes_have_unique_snake_case_ids() {
        let ids: HashSet<_> = Code::ALL.iter().map(|code| code.id()).collect();
        assert_eq!(ids.len(), 12);
        assert_eq!(Code::InvalidIdentityNumber.id(), "invalid_identity_number");
        assert_eq!(Code::Custom("taken").id(), "taken");
        assert_eq!(Error::new(Code::Required).to_string(), "required");
    }
}
