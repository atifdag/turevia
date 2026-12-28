//! Doğrulama hataları için hazır cümleler: Türkçe, İngilizce ve Arapça.
//!
//! ```
//! use turevia_messages::Messages;
//! use turevia_locale::Locale;
//! use turevia_validation::{PhoneRule, Rule};
//!
//! let error = PhoneRule.read(&Locale::TURKISH, "0312").unwrap_err();
//! assert_eq!(
//!     Messages::TURKISH.text(&error, &Locale::TURKISH).unwrap(),
//!     "Numarayı ülke ve alan koduyla yazın: +90 312 000 00 00",
//! );
//! ```

use turevia_locale::{Date, Direction, Locale};
use turevia_validation::{Code, Error, Limit};

/// Soldan sağa okunan bir parçayı sağdan sola yazının içinde ayırır; yoksa rakamların sırası
/// bozuk görünür.
const LEFT_TO_RIGHT: &str = "\u{2066}";
const END: &str = "\u{2069}";

/// Üç dilin aynı koddaki cümlesini yan yana tutar; biri eksikse derlenmez.
macro_rules! messages {
    ($($(#[$doc:meta])* $field:ident, $code:ident: $tr:literal, $en:literal, $ar:literal;)*) => {
        /// Bir dilin cümleleri. Uygulama istediği cümleyi değiştirebilir.
        ///
        /// Cümledeki `{limit}` aşılan sınırla, `{example}` örnek bir günle veya sayıyla doldurulur; ikisi de
        /// dilin yazımıyla görünür.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct Messages {
            $($(#[$doc])* pub $field: &'static str,)*
        }

        impl Messages {
            /// Türkçe cümleler.
            pub const TURKISH: Self = Self { $($field: $tr,)* };
            /// İngilizce cümleler.
            pub const ENGLISH: Self = Self { $($field: $en,)* };
            /// Arapça cümleler.
            pub const ARABIC: Self = Self { $($field: $ar,)* };

            const fn sentence(&self, code: Code) -> Option<&'static str> {
                match code {
                    $(Code::$code => Some(self.$field),)*
                    _ => None,
                }
            }
        }
    };
}

messages! {
    /// Zorunlu alan boş.
    required, Required:
        "Bu alanı doldurun.",
        "Fill in this field.",
        "املأ هذا الحقل.";
    /// Metin kısa; `{limit}` en az karakter sayısıdır.
    too_short, TooShort:
        "En az {limit} karakter yazın.",
        "Use {limit} or more characters.",
        "الحد الأدنى لعدد الأحرف: {limit}";
    /// Metin uzun; `{limit}` en çok karakter sayısıdır.
    too_long, TooLong:
        "En çok {limit} karakter yazın.",
        "Use {limit} or fewer characters.",
        "الحد الأقصى لعدد الأحرف: {limit}";
    /// E-posta adresi yanlış.
    invalid_email, InvalidEmail:
        "E-posta adresini ad@ornek.com biçiminde yazın.",
        "Enter an email address like name@example.com.",
        "اكتب البريد الإلكتروني بهذا الشكل: \u{2066}name@example.com\u{2069}";
    /// Telefon numarası yanlış.
    invalid_phone, InvalidPhone:
        "Numarayı ülke ve alan koduyla yazın: +90 312 000 00 00",
        "Enter the number with its country and area code: +90 312 000 00 00",
        "اكتب الرقم مع رمز البلد ورمز المنطقة: \u{2066}+90 312 000 00 00\u{2069}";
    /// T.C. kimlik numarası yanlış.
    invalid_identity_number, InvalidIdentityNumber:
        "Kimlik numarasının 11 rakamını kontrol edin.",
        "Check the 11 digits of the ID number.",
        "تحقّق من أرقام الهوية الأحد عشر.";
    /// Sayı okunamadı; `{example}` dilin yazımıyla örnek bir sayıdır.
    invalid_number, InvalidNumber:
        "Sayıyı {example} biçiminde yazın.",
        "Enter the number like {example}.",
        "اكتب الرقم بهذا الشكل: {example}";
    /// Sayı küçük; `{limit}` en küçük değerdir.
    too_small, TooSmall:
        "{limit} veya daha büyük bir sayı yazın.",
        "Enter {limit} or a larger number.",
        "اكتب رقمًا لا يقل عن {limit}.";
    /// Sayı büyük; `{limit}` en büyük değerdir.
    too_large, TooLarge:
        "{limit} veya daha küçük bir sayı yazın.",
        "Enter {limit} or a smaller number.",
        "اكتب رقمًا لا يزيد على {limit}.";
    /// Tarih okunamadı; `{example}` dilin yazımıyla örnek bir gündür.
    invalid_date, InvalidDate:
        "Tarihi {example} biçiminde yazın.",
        "Enter the date like {example}.",
        "اكتب التاريخ بهذا الشكل: {example}";
    /// Tarih erken; `{limit}` ilk gündür.
    too_early, TooEarly:
        "{limit} veya daha sonraki bir tarih yazın.",
        "Enter {limit} or a later date.",
        "اكتب تاريخًا لا يسبق {limit}.";
    /// Tarih geç; `{limit}` son gündür.
    too_late, TooLate:
        "{limit} veya daha önceki bir tarih yazın.",
        "Enter {limit} or an earlier date.",
        "اكتب تاريخًا لا يتجاوز {limit}.";
}

impl Messages {
    /// Hazır dilin cümleleri: `tr`, `en` veya `ar`.
    #[must_use]
    pub fn of(id: &str) -> Option<&'static Self> {
        match id {
            "tr" => Some(&Self::TURKISH),
            "en" => Some(&Self::ENGLISH),
            "ar" => Some(&Self::ARABIC),
            _ => None,
        }
    }

    /// Hatanın cümlesi. Uygulamanın kendi kodunda `None` döner; onun cümlesini uygulama yazar.
    #[must_use]
    pub fn text(&self, error: &Error, locale: &Locale) -> Option<String> {
        let sentence = self.sentence(error.code)?;
        let written = |text: String| isolate(text, locale);
        let limit = match error.limit {
            Some(Limit::Length(length)) => written(length.to_string()),
            Some(Limit::Number { value, decimals }) => {
                written(locale.numbers.format(value, decimals))
            }
            Some(Limit::Date(date)) => written(locale.dates.format(date)),
            _ => String::new(),
        };
        let example = match (error.code, error.limit) {
            (Code::InvalidNumber, Some(Limit::Decimals(decimals))) => {
                written(example_number(locale, decimals))
            }
            (Code::InvalidNumber, _) => written(example_number(locale, 0)),
            _ => Date::new(2026, 12, 25)
                .map(|date| written(locale.dates.format(date)))
                .unwrap_or_default(),
        };
        Some(
            sentence
                .replace("{limit}", &limit)
                .replace("{example}", &example),
        )
    }
}

/// İki işareti de gösteren örnek sayı: `1.234,50`, basamaksız sayıda `1.234`.
fn example_number(locale: &Locale, decimals: u8) -> String {
    // On beşten çok basamak `i64` içine sığmaz; örnek için o kadarı yeter.
    let decimals = decimals.min(15);
    let unit = 10_i64.pow(decimals.into());
    locale.numbers.format(1_234 * unit + unit / 2, decimals)
}

fn isolate(value: String, locale: &Locale) -> String {
    match locale.direction {
        Direction::LeftToRight => value,
        Direction::RightToLeft => format!("{LEFT_TO_RIGHT}{value}{END}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_code_has_a_sentence_in_every_language() {
        let day = Date::new(2026, 12, 25).unwrap();
        for id in ["tr", "en", "ar"] {
            let messages = Messages::of(id).unwrap();
            for code in Code::ALL {
                let limit = match code {
                    Code::TooShort | Code::TooLong => Some(Limit::Length(3)),
                    Code::TooSmall | Code::TooLarge => Some(Limit::Number {
                        value: 3,
                        decimals: 0,
                    }),
                    Code::TooEarly | Code::TooLate => Some(Limit::Date(day)),
                    _ => None,
                };
                let error =
                    limit.map_or(Error::new(*code), |limit| Error::with_limit(*code, limit));
                let text = messages.text(&error, &Locale::ENGLISH).unwrap();
                assert!(
                    !text.is_empty() && !text.contains('{'),
                    "{id} {code:?}: {text}"
                );
                if limit.is_some() {
                    assert!(text.contains(['3', '5']), "{id} {code:?}: {text}");
                }
            }
        }
    }

    #[test]
    fn limits_are_written_for_the_locale() {
        let error = Error::with_limit(
            Code::TooLarge,
            Limit::Number {
                value: 123_450,
                decimals: 2,
            },
        );
        for (messages, locale, sentence) in [
            (
                Messages::TURKISH,
                Locale::TURKISH,
                "1.234,50 veya daha küçük bir sayı yazın.",
            ),
            (
                Messages::ENGLISH,
                Locale::ENGLISH,
                "Enter 1,234.50 or a smaller number.",
            ),
            (
                Messages::ARABIC,
                Locale::ARABIC,
                "اكتب رقمًا لا يزيد على \u{2066}1,234.50\u{2069}.",
            ),
        ] {
            assert_eq!(messages.text(&error, &locale).unwrap(), sentence);
        }
        assert_eq!(
            Messages::TURKISH
                .text(&Error::new(Code::InvalidDate), &Locale::TURKISH)
                .unwrap(),
            "Tarihi 25.12.2026 biçiminde yazın."
        );
    }

    #[test]
    fn an_unreadable_number_shows_how_to_write_it() {
        let text = |decimals, messages: Messages, locale| {
            let error = Error::with_limit(Code::InvalidNumber, Limit::Decimals(decimals));
            messages.text(&error, &locale).unwrap()
        };
        assert_eq!(
            text(2, Messages::TURKISH, Locale::TURKISH),
            "Sayıyı 1.234,50 biçiminde yazın."
        );
        assert_eq!(
            text(0, Messages::TURKISH, Locale::TURKISH),
            "Sayıyı 1.234 biçiminde yazın."
        );
        assert_eq!(
            text(1, Messages::ENGLISH, Locale::ENGLISH),
            "Enter the number like 1,234.5."
        );
        assert!(text(18, Messages::ARABIC, Locale::ARABIC).contains("1,234.5"));
    }

    #[test]
    fn an_app_changes_a_sentence_and_keeps_its_own_codes() {
        let own = Messages {
            required: "Boş bırakmayın.",
            ..Messages::TURKISH
        };
        let text = |code| own.text(&Error::new(code), &Locale::TURKISH);
        assert_eq!(text(Code::Required).unwrap(), "Boş bırakmayın.");
        assert_eq!(text(Code::Custom("taken")), None);
        assert_eq!(Messages::of("de"), None);
    }
}
