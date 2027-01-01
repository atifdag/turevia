//! Para kuralı.\
//! The money rule.

use turevia_locale::letters::trim;
use turevia_locale::{Currency, Locale};

use crate::{Error, Input, NumberRule, Rule};

/// Para tutarını seçilen para biriminin en küçük birimine çevirir.\
/// Reads a monetary amount in the smallest unit of the chosen currency.
///
/// Lira için sonuç kuruştur. Tutarın başında veya sonunda `₺` ya da `TRY` bulunabilir.
/// Para birimini siz seçersiniz. Dil ayarı yalnızca sayının nasıl yazıldığını belirler.
/// Kur dönüşümü yapılmaz.\
/// For Turkish lira the result is in kuruş. The amount may start or end with `₺` or `TRY`.
/// You choose the currency. The language determines the number format. Changing the language
/// never converts the amount to another currency.
///
/// ```
/// use turevia_locale::{Currency, Locale};
/// use turevia_validation::{Code, MoneyRule, Rule};
///
/// let fare = MoneyRule::new(Currency::LIRA).min(0);
/// let tr = &Locale::TURKISH;
/// assert_eq!(fare.read(tr, "₺12,50"), Ok(Some(1_250)));
/// assert_eq!(fare.read(tr, "12,50 TRY"), Ok(Some(1_250)));
/// assert_eq!(fare.tidy(tr, "1234,5"), "1.234,50");
/// assert_eq!(fare.read(tr, "$12,50").unwrap_err().code, Code::InvalidNumber);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MoneyRule {
    currency: Currency,
    number: NumberRule,
}

impl MoneyRule {
    /// Ondalık basamak sayısını para biriminden alır.\
    /// Uses the number of decimal places defined by the currency.
    ///
    /// # Panics
    ///
    /// Para biriminde 18’den fazla ondalık basamak varsa kural oluşturulamaz.\
    /// Panics if the number of decimal places exceeds 18.
    ///
    /// # Örnek / Example
    /// ```
    /// use turevia_locale::{Currency, Locale};
    /// use turevia_validation::{MoneyRule, Rule};
    ///
    /// let price = MoneyRule::new(Currency::DOLLAR);
    /// assert_eq!(price.read(&Locale::ENGLISH, "$2.50"), Ok(Some(250)));
    /// ```
    #[must_use]
    pub const fn new(currency: Currency) -> Self {
        Self {
            currency,
            number: NumberRule::new(currency.decimals),
        }
    }

    /// En düşük tutarı en küçük para birimiyle belirler. Örneğin 10 lira için `1000` verin.\
    /// Sets the minimum in the smallest currency unit. For 10 lira, pass `1000`.
    ///
    /// # Panics
    ///
    /// `min` değeri `max` değerini aşarsa kural oluşturulamaz.\
    /// Panics if `min` exceeds `max`.
    ///
    /// # Örnek / Example
    /// ```
    /// use turevia_locale::{Currency, Locale};
    /// use turevia_validation::{MoneyRule, Rule};
    ///
    /// let fare = MoneyRule::new(Currency::LIRA).min(1_000);
    /// assert!(fare.read(&Locale::TURKISH, "9,99").is_err());
    /// ```
    #[must_use]
    pub const fn min(self, min: i64) -> Self {
        Self {
            number: self.number.min(min),
            ..self
        }
    }

    /// En yüksek tutarı en küçük para birimiyle belirler.\
    /// Sets the maximum in the smallest currency unit.
    ///
    /// # Panics
    ///
    /// `min` değeri `max` değerini aşarsa kural oluşturulamaz.\
    /// Panics if `min` exceeds `max`.
    ///
    /// # Örnek / Example
    /// ```
    /// use turevia_locale::{Currency, Locale};
    /// use turevia_validation::{MoneyRule, Rule};
    ///
    /// let price = MoneyRule::new(Currency::DOLLAR).max(250);
    /// assert_eq!(price.read(&Locale::ENGLISH, "$2.50"), Ok(Some(250)));
    /// ```
    #[must_use]
    pub const fn max(self, max: i64) -> Self {
        Self {
            number: self.number.max(max),
            ..self
        }
    }

    /// Kuralın para birimini verir. İşaretini tutarın yanında gösterebilirsiniz.\
    /// Returns the currency so you can display its symbol beside the amount.
    ///
    /// ```
    /// use turevia_locale::Currency;
    /// use turevia_validation::MoneyRule;
    ///
    /// assert_eq!(MoneyRule::new(Currency::LIRA).currency().symbol, "₺");
    /// ```
    #[must_use]
    pub const fn currency(&self) -> Currency {
        self.currency
    }

    /// İade gibi işlemlerde eksi tutara izin verilip verilmediğini bildirir.\
    /// Reports whether negative amounts, such as refunds, are allowed.
    ///
    /// ```
    /// use turevia_locale::Currency;
    /// use turevia_validation::MoneyRule;
    ///
    /// let payment = MoneyRule::new(Currency::EURO).min(0);
    /// assert!(!payment.allows_negative());
    /// ```
    #[must_use]
    pub const fn allows_negative(&self) -> bool {
        self.number.allows_negative()
    }

    /// Yazıdaki bu birime ait işareti atar. Başka birimin işareti kalır ve hata alır.\
    /// Removes this currency's sign from the text. The sign of another currency stays and is an
    /// error.
    fn plain(&self, text: &str) -> String {
        let text = trim(text);
        let (minus, text) = match text.strip_prefix('-') {
            Some(rest) => ("-", rest.trim_start()),
            None => ("", text),
        };
        let signs = [self.currency.symbol, self.currency.code];
        let rest = signs
            .iter()
            .find_map(|sign| text.strip_prefix(sign).or_else(|| text.strip_suffix(sign)));
        format!("{minus}{}", trim(rest.unwrap_or(text)))
    }
}

impl Rule for MoneyRule {
    type Value = i64;

    fn focus(&self, locale: &Locale, text: &str) -> String {
        self.number.focus(locale, text)
    }

    fn edit(&self, locale: &Locale, before: &Input, after: Input) -> Input {
        self.number.edit(locale, before, after)
    }

    fn read(&self, locale: &Locale, text: &str) -> Result<Option<i64>, Error> {
        self.number.read(locale, &self.plain(text))
    }

    fn tidy(&self, locale: &Locale, text: &str) -> String {
        self.rewrite(text, locale, locale)
    }

    /// Kutuda yalnız sayı durur; birimin işaretini ekran kutunun yanında gösterir.\
    /// Only the number stands in the box; the screen shows the currency sign next to it.
    fn rewrite(&self, text: &str, from: &Locale, to: &Locale) -> String {
        let plain = self.plain(text);
        if from.numbers.parse(&plain, self.currency.decimals).is_some() {
            self.number.rewrite(&plain, from, to)
        } else {
            trim(text).to_owned()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Code, Limit};

    /// Kendi para işareti tutarı bozmamalı, başka paranınki sessizce kabul edilmemeli. Aynı tutar
    /// dört yazımla okunur, dolar işaretli yazı reddedilir.
    /// The sign of the own currency must not spoil the amount, and that of another must not be
    /// silently accepted. The same amount is read in four styles, and text with a dollar sign is
    /// refused.
    #[test]
    fn an_amount_is_read_with_or_without_its_own_sign() {
        let (rule, tr) = (MoneyRule::new(Currency::LIRA).min(0), Locale::TURKISH);
        for text in ["1.234,50", "₺1.234,50", "1.234,50 ₺", "1234,5 TRY"] {
            assert_eq!(rule.read(&tr, text), Ok(Some(123_450)), "{text}");
            assert_eq!(rule.tidy(&tr, text), "1.234,50");
        }
        let low = Limit::Number {
            value: 0,
            decimals: 2,
        };
        let low = Error::with_limit(Code::TooSmall, low);
        assert_eq!(rule.read(&tr, "-₺5"), Err(low));
        assert_eq!(rule.read(&tr, "$5").unwrap_err().code, Code::InvalidNumber);
        assert_eq!(rule.tidy(&tr, "$5"), "$5");
    }
}
