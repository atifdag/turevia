//! Para kuralı.\
//! The money rule.

use turevia_locale::letters::trim;
use turevia_locale::{Currency, Locale};

use crate::{Error, Input, NumberRule, Rule};

/// Birimi ve sınırları belli tutar. Değer en küçük birimle, tam sayı olarak saklanır.\
/// An amount with a known currency and limits. It is stored as a whole number of the smallest unit.
///
/// Liranın en küçük birimi kuruştur: `₺1.234,50` değeri `123450` olarak saklanır.\
/// The smallest unit of the lira is one hundredth of it: 1,234.50 lira is stored as `123450`.
///
/// ```
/// use turevia_locale::{Currency, Locale};
/// use turevia_validation::{MoneyRule, Rule};
///
/// let price = MoneyRule::new(Currency::LIRA).min(0);
/// assert_eq!(price.read(&Locale::TURKISH, "₺1.234,50"), Ok(Some(123_450)));
/// assert_eq!(price.tidy(&Locale::TURKISH, "1234,5"), "1.234,50");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MoneyRule {
    currency: Currency,
    number: NumberRule,
}

impl MoneyRule {
    /// Sınırı olmayan tutar.\
    /// An amount without limits.
    #[must_use]
    pub const fn new(currency: Currency) -> Self {
        Self {
            currency,
            number: NumberRule::new(currency.decimals),
        }
    }

    /// Kabul edilen en küçük tutar: 10 lira için `1000`.\
    /// The smallest amount accepted: `1000` for 10 lira.
    ///
    /// # Panics
    ///
    /// En büyük tutardan büyükse durur.\
    /// Stops if it is larger than the largest amount.
    #[must_use]
    pub const fn min(self, min: i64) -> Self {
        Self {
            number: self.number.min(min),
            ..self
        }
    }

    /// Kabul edilen en büyük tutar.\
    /// The largest amount accepted.
    ///
    /// # Panics
    ///
    /// En küçük tutardan küçükse durur.\
    /// Stops if it is smaller than the smallest amount.
    #[must_use]
    pub const fn max(self, max: i64) -> Self {
        Self {
            number: self.number.max(max),
            ..self
        }
    }

    /// Para birimi.\
    /// The currency.
    #[must_use]
    pub const fn currency(&self) -> Currency {
        self.currency
    }

    /// Eksi tutar kabul ediliyor mu?\
    /// Are negative amounts accepted?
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
