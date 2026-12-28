//! Türkçe, İngilizce ve Arapça hazır hata cümleleri ve ortak sözler.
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

use turevia_locale::{Date, Locale, Texts, Value, fill};
use turevia_validation::{Code, Error, Limit};

turevia_locale::texts! {
    /// Bir dilin hata cümleleri. Uygulama istediği cümleyi değiştirebilir.
    ///
    /// Cümledeki `{ $limit }` aşılan sınırla, `{ $example }` doğru yazılmış bir örnekle doldurulur; ikisi
    /// de dilin yazımıyla görünür.
    pub struct Messages {
        /// Zorunlu alan boş.
        required,
        /// Metin kısa; `{ $limit }` en az karakter sayısıdır.
        too_short,
        /// Metin uzun; `{ $limit }` en çok karakter sayısıdır.
        too_long,
        /// E-posta adresi yanlış; `{ $example }` örnek adrestir.
        invalid_email,
        /// Telefon numarası yanlış; `{ $example }` örnek numaradır.
        invalid_phone,
        /// T.C. kimlik numarası yanlış.
        invalid_identity_number,
        /// Sayı okunamadı; `{ $example }` dilin yazımıyla örnek bir sayıdır.
        invalid_number,
        /// Sayı küçük; `{ $limit }` en küçük değerdir.
        too_small,
        /// Sayı büyük; `{ $limit }` en büyük değerdir.
        too_large,
        /// Tarih okunamadı; `{ $example }` dilin yazımıyla örnek bir gündür.
        invalid_date,
        /// Tarih erken; `{ $limit }` ilk gündür.
        too_early,
        /// Tarih geç; `{ $limit }` son gündür.
        too_late,
        /// Örnek e-posta adresi.
        email_example,
    }
    "tr" = "texts/messages/tr.ftl",
    "en" = "texts/messages/en.ftl",
    "ar" = "texts/messages/ar.ftl",
}

turevia_locale::texts! {
    /// Düğmelerde, menülerde ve ayarlarda geçen ortak sözler.
    ///
    /// ```
    /// use turevia_locale::Locale;
    /// use turevia_messages::Words;
    ///
    /// assert_eq!(Words::of(&Locale::TURKISH).save, "Kaydet");
    /// assert_eq!(Words::of(&Locale::ENGLISH).save, "Save");
    /// ```
    pub struct Words {
        /// Kaydet.
        save,
        /// Vazgeç.
        cancel,
        /// Sil.
        delete,
        /// Düzenle.
        edit,
        /// Ekle.
        add,
        /// Kaldır.
        remove,
        /// Uygula.
        apply,
        /// Geri al.
        undo,
        /// Tamam.
        ok,
        /// Evet.
        yes,
        /// Hayır.
        no,
        /// Aç.
        open,
        /// Kapat.
        close,
        /// Geri.
        back,
        /// İleri.
        next,
        /// Önceki.
        previous,
        /// Bitir.
        finish,
        /// Yeniden dene.
        retry,
        /// Yenile.
        refresh,
        /// Yükleniyor.
        loading,
        /// Ara.
        search,
        /// Filtrele.
        filter,
        /// Sırala.
        sort,
        /// Temizle.
        clear,
        /// Tümünü seç.
        select_all,
        /// Kopyala.
        copy,
        /// İndir.
        download,
        /// Yükle.
        upload,
        /// Yazdır.
        print,
        /// Daha fazla.
        more,
        /// Ayrıntılar.
        details,
        /// Yardım.
        help,
        /// Ayarlar.
        settings,
        /// Giriş yap.
        sign_in,
        /// Çıkış yap.
        sign_out,
        /// Bugün.
        today,
        /// Dil.
        language,
        /// Tema.
        theme,
        /// Bahar.
        spring,
        /// Yaz.
        summer,
        /// Güz.
        autumn,
        /// Kış.
        winter,
        /// Görünüm.
        look,
        /// Sistem.
        system,
        /// Açık.
        light,
        /// Koyu.
        dark,
    }
    "tr" = "texts/words/tr.ftl",
    "en" = "texts/words/en.ftl",
    "ar" = "texts/words/ar.ftl",
}

impl Words {
    /// Türkçe sözler.
    pub const TURKISH: Self = <Self as Texts>::ALL[0].1;
    /// İngilizce sözler.
    pub const ENGLISH: Self = <Self as Texts>::ALL[1].1;
    /// Arapça sözler.
    pub const ARABIC: Self = <Self as Texts>::ALL[2].1;
}

impl Messages {
    /// Türkçe cümleler.
    pub const TURKISH: Self = <Self as Texts>::ALL[0].1;
    /// İngilizce cümleler.
    pub const ENGLISH: Self = <Self as Texts>::ALL[1].1;
    /// Arapça cümleler.
    pub const ARABIC: Self = <Self as Texts>::ALL[2].1;

    const fn sentence(&self, code: Code) -> Option<&'static str> {
        Some(match code {
            Code::Required => self.required,
            Code::TooShort => self.too_short,
            Code::TooLong => self.too_long,
            Code::InvalidEmail => self.invalid_email,
            Code::InvalidPhone => self.invalid_phone,
            Code::InvalidIdentityNumber => self.invalid_identity_number,
            Code::InvalidNumber => self.invalid_number,
            Code::TooSmall => self.too_small,
            Code::TooLarge => self.too_large,
            Code::InvalidDate => self.invalid_date,
            Code::TooEarly => self.too_early,
            Code::TooLate => self.too_late,
            _ => return None,
        })
    }

    /// Hatanın cümlesi. Uygulamanın kendi kodunda `None` döner; onun cümlesini uygulama yazar.
    #[must_use]
    pub fn text(&self, error: &Error, locale: &Locale) -> Option<String> {
        let sentence = self.sentence(error.code)?;
        let limit = match error.limit {
            Some(Limit::Length(length)) => i64::try_from(length).unwrap_or(i64::MAX).into(),
            Some(Limit::Number { value, decimals }) => {
                Value::Text(locale.numbers.format(value, decimals))
            }
            Some(Limit::Date(date)) => Value::Text(locale.dates.format(date)),
            _ => Value::Text(String::new()),
        };
        let example = match (error.code, error.limit) {
            (Code::InvalidNumber, Some(Limit::Decimals(decimals))) => {
                example_number(locale, decimals)
            }
            (Code::InvalidNumber, _) => example_number(locale, 0),
            (Code::InvalidEmail, _) => self.email_example.to_owned(),
            (Code::InvalidPhone, _) => "+90 312 000 00 00".to_owned(),
            _ => Date::new(2026, 12, 25)
                .map(|date| locale.dates.format(date))
                .unwrap_or_default(),
        };
        let values = [("limit", limit), ("example", Value::Text(example))];
        Some(fill(sentence, locale, &values))
    }
}

/// İki işareti de gösteren örnek sayı: `1.234,50`, basamaksız sayıda `1.234`.
fn example_number(locale: &Locale, decimals: u8) -> String {
    // On beşten çok basamak `i64` içine sığmaz; örnek için o kadarı yeter.
    let decimals = decimals.min(15);
    let unit = 10_i64.pow(decimals.into());
    locale.numbers.format(1_234 * unit + unit / 2, decimals)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_code_has_a_sentence_in_every_language() {
        let day = Date::new(2026, 12, 25).unwrap();
        for (id, messages) in Messages::ALL {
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
        let german = Locale {
            id: "de",
            ..Locale::TURKISH
        };
        assert_eq!(Messages::of(&german), &Messages::ENGLISH);
    }
}
