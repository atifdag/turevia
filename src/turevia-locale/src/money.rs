//! Para hesabı. Her tutar tam sayıdır; yuvarlama yalnız sonucun sonunda, bir kez yapılır.\
//! Arithmetic with money. Every amount is a whole number; rounding is done once, at the very end of
//! the result.

use std::fmt;

use crate::{Currency, NumberStyle};

/// Para birimiyle birlikte bir tutar. Değer para biriminin en küçük birimindedir: lirada kuruş,
/// kuruşu olmayan yende yen.\
/// An amount together with its currency. The value is in the smallest unit of the currency: kuruş
/// for the lira, and the yen itself for the yen, which has no smaller unit.
///
/// Hesap hatasız sürer ya da hata döner; sonuç sessizce kesilmez.\
/// A calculation is exact or returns an error; a result is never cut off silently.
///
/// ```
/// use turevia_locale::{Currency, Factor, Money};
///
/// // Üç kalem, tanesi 33,33 lira; yüzde 20 KDV.
/// // Three items at 33.33 lira each, with 20 percent VAT.
/// let price = Money::new(3_333, Currency::LIRA);
/// let net = price.times(3)?;
/// let tax = net.times(Factor::percent(20))?;
/// assert_eq!(net.plus(tax)?.value, 11_999);
///
/// // 100 lira üçe bölününce kuruş kaybolmaz.
/// // No kuruş is lost when 100 lira is split in three.
/// let parts = Money::new(10_000, Currency::LIRA).split(3)?;
/// let parts: Vec<i64> = parts.iter().map(|part| part.value).collect();
/// assert_eq!(parts, [3_334, 3_333, 3_333]);
/// # Ok::<(), turevia_locale::MoneyError>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Money {
    /// En küçük birimdeki tutar.\
    /// The amount in the smallest unit.
    pub value: i64,
    /// Para birimi.\
    /// The currency.
    pub currency: Currency,
}

/// Tutarın çarpıldığı sayı: adet, miktar, yüzde veya kur. Kesirli sayı da tam sayı olarak durur:
/// 1,5 için değer `15`, kesir basamağı `1` olur.\
/// The number an amount is multiplied by: a count, a quantity, a percentage or an exchange rate. A
/// fraction is a whole number too: for 1.5 the value is `15` with `1` decimal place.
///
/// ```
/// use turevia_locale::{Currency, Factor, Money};
///
/// // Kilosu 80 liradan 1,250 kilo.
/// // 1.250 kilos at 80 lira a kilo.
/// let weight = Factor::new(1_250, 3);
/// assert_eq!(Money::new(8_000, Currency::LIRA).times(weight)?.value, 10_000);
/// # Ok::<(), turevia_locale::MoneyError>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Factor {
    value: i64,
    decimals: u8,
}

impl Factor {
    /// Tam sayı olarak saklanan kesirli sayı; sayı kuralının verdiği değerle aynı biçimdedir.\
    /// A fraction stored as a whole number, in the same form as the value a number rule gives.
    #[must_use]
    pub const fn new(value: i64, decimals: u8) -> Self {
        Self { value, decimals }
    }

    /// Yüzde: `percent(20)` yüzde 20'dir. Yüzde 18,5 için `new(185, 3)` yazın.\
    /// A percentage: `percent(20)` is 20 percent. For 18.5 percent write `new(185, 3)`.
    #[must_use]
    pub const fn percent(whole: i64) -> Self {
        Self::new(whole, 2)
    }
}

impl From<i32> for Factor {
    fn from(count: i32) -> Self {
        Self::new(count.into(), 0)
    }
}

impl From<i64> for Factor {
    fn from(count: i64) -> Self {
        Self::new(count, 0)
    }
}

/// En küçük birime sığmayan kısmın nasıl yuvarlanacağı.\
/// How the part that does not fit in the smallest unit is rounded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Rounding {
    /// En yakına; tam ortadaki sıfırdan uzağa gider. Faturalardaki alışılmış yoldur.\
    /// To the nearest; the exact half goes away from zero. This is the usual way on invoices.
    #[default]
    HalfUp,
    /// En yakına; tam ortadaki çift sayıya gider. Çok sayıda satırda fark bir yöne birikmez.\
    /// To the nearest; the exact half goes to the even number. Over many lines the difference does
    /// not pile up in one direction.
    HalfEven,
    /// Sıfıra doğru; fazlası atılır.\
    /// Towards zero; the rest is dropped.
    Down,
    /// Sıfırdan uzağa.\
    /// Away from zero.
    Up,
}

/// Para hesabının yapılamama nedeni.\
/// Why a calculation with money could not be done.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum MoneyError {
    /// Sonuç veya ara hesap saklanamayacak kadar büyük.\
    /// The result or a step on the way is too large to store.
    TooLarge,
    /// İki tutarın para birimi farklı; önce birini ötekine çevirin.\
    /// The two amounts have different currencies; convert one of them first.
    DifferentCurrency,
    /// Sıfıra bölme veya kimseye paylaştırma istendi.\
    /// A division by zero or a split among nobody was asked for.
    DividedByZero,
}

impl fmt::Display for MoneyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::TooLarge => "too_large",
            Self::DifferentCurrency => "different_currency",
            Self::DividedByZero => "divided_by_zero",
        })
    }
}

impl std::error::Error for MoneyError {}

impl Money {
    /// En küçük birimdeki değerle bir tutar.\
    /// An amount from a value in the smallest unit.
    #[must_use]
    pub const fn new(value: i64, currency: Currency) -> Self {
        Self { value, currency }
    }

    /// Tutarın dildeki yazımı: `₺1.234,50`.\
    /// The amount as the language writes it: `₺1.234,50`.
    #[must_use]
    pub fn format(self, style: NumberStyle) -> String {
        self.currency.format(self.value, style)
    }

    /// İki tutarın toplamı.\
    /// The sum of two amounts.
    ///
    /// # Errors
    ///
    /// Para birimleri farklıysa veya toplam sığmıyorsa hata döner.\
    /// Returns an error if the currencies differ or the sum does not fit.
    pub fn plus(self, other: Self) -> Result<Self, MoneyError> {
        self.same_currency(other)?;
        let value = self.value.checked_add(other.value);
        Ok(self.with(value.ok_or(MoneyError::TooLarge)?))
    }

    /// İki tutarın farkı.\
    /// The difference of two amounts.
    ///
    /// # Errors
    ///
    /// Para birimleri farklıysa veya fark sığmıyorsa hata döner.\
    /// Returns an error if the currencies differ or the difference does not fit.
    pub fn minus(self, other: Self) -> Result<Self, MoneyError> {
        self.same_currency(other)?;
        let value = self.value.checked_sub(other.value);
        Ok(self.with(value.ok_or(MoneyError::TooLarge)?))
    }

    /// Tutarların toplamı; liste boşsa verilen para biriminde sıfır.\
    /// The sum of the amounts; zero in the given currency if the list is empty.
    ///
    /// # Errors
    ///
    /// Tutarlardan biri başka para birimindeyse veya toplam sığmıyorsa hata döner.\
    /// Returns an error if one of the amounts is in another currency or the sum does not fit.
    pub fn sum(
        currency: Currency,
        amounts: impl IntoIterator<Item = Self>,
    ) -> Result<Self, MoneyError> {
        amounts
            .into_iter()
            .try_fold(Self::new(0, currency), Self::plus)
    }

    /// Tutarı bir sayıyla çarpar ve alışılmış yolla yuvarlar: adet, miktar veya yüzde.\
    /// Multiplies the amount and rounds the usual way: a count, a quantity or a percentage.
    ///
    /// # Errors
    ///
    /// Sonuç sığmıyorsa hata döner.\
    /// Returns an error if the result does not fit.
    pub fn times(self, factor: impl Into<Factor>) -> Result<Self, MoneyError> {
        self.times_with(&[factor.into()], Rounding::default())
    }

    /// Tutarı bütün sayılarla çarpar ve sonucu bir kez yuvarlar. Ayrı ayrı çarpmak her adımda
    /// yuvarlar; kuruş farkı buradan çıkar.\
    /// Multiplies the amount by all the numbers and rounds the result once. Multiplying one by one
    /// rounds at every step, which is where a difference of one kuruş comes from.
    ///
    /// ```
    /// use turevia_locale::{Currency, Factor, Money, Rounding};
    ///
    /// // 1,5 kilo, yüzde 10 indirim: önce tartı, sonra indirim ayrı ayrı yuvarlanmaz.
    /// // 1.5 kilos with 10 percent off: the weight and the discount are not rounded separately.
    /// let price = Money::new(1_235, Currency::LIRA);
    /// let factors = [Factor::new(15, 1), Factor::percent(90)];
    /// assert_eq!(price.times_with(&factors, Rounding::HalfUp)?.value, 1_667);
    /// # Ok::<(), turevia_locale::MoneyError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Sonuç veya ara hesap sığmıyorsa hata döner.\
    /// Returns an error if the result or a step on the way does not fit.
    pub fn times_with(self, factors: &[Factor], rounding: Rounding) -> Result<Self, MoneyError> {
        let (mut top, mut bottom) = (i128::from(self.value), 1_i128);
        for factor in factors {
            top = product(top, factor.value.into())?;
            bottom = product(bottom, power(factor.decimals)?)?;
        }
        Ok(self.with(divided(top, bottom, rounding)?))
    }

    /// Tutarı bir sayıya böler. Vergi dahil tutardan vergisiz tutarı bulmak için de kullanılır.\
    /// Divides the amount by a number. It also finds the amount without tax from one with tax.
    ///
    /// ```
    /// use turevia_locale::{Currency, Factor, Money, Rounding};
    ///
    /// // Yüzde 20 KDV dahil 120 liranın vergisiz tutarı.
    /// // The amount without tax of 120 lira that includes 20 percent VAT.
    /// let total = Money::new(12_000, Currency::LIRA);
    /// let net = total.divided_by(Factor::percent(120), Rounding::HalfUp)?;
    /// assert_eq!((net.value, total.minus(net)?.value), (10_000, 2_000));
    /// # Ok::<(), turevia_locale::MoneyError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Sayı sıfırsa veya sonuç sığmıyorsa hata döner.\
    /// Returns an error if the number is zero or the result does not fit.
    pub fn divided_by(
        self,
        factor: impl Into<Factor>,
        rounding: Rounding,
    ) -> Result<Self, MoneyError> {
        let factor = factor.into();
        let top = product(self.value.into(), power(factor.decimals)?)?;
        Ok(self.with(divided(top, factor.value.into(), rounding)?))
    }

    /// Tutarı eşit paylara böler. Artan birimler ilk paylara birer birer eklenir; payların toplamı
    /// her zaman tutarın kendisidir.\
    /// Splits the amount into equal parts. The units left over are added to the first parts one by
    /// one; the parts always add up to the amount.
    ///
    /// # Errors
    ///
    /// Pay sayısı sıfırsa hata döner.\
    /// Returns an error if the number of parts is zero.
    pub fn split(self, parts: u32) -> Result<Vec<Self>, MoneyError> {
        if parts == 0 {
            return Err(MoneyError::DividedByZero);
        }
        let count = i64::from(parts);
        let (each, left) = (self.value / count, self.value % count);
        let extra = |index| left.signum() * i64::from(index < left.abs());
        Ok((0..count)
            .map(|index| Self::new(each + extra(index), self.currency))
            .collect())
    }

    /// Tutarı ağırlıklara göre paylaştırır. Artan birimler, kesirde en çok kaybeden paylara
    /// gider; payların toplamı her zaman tutarın kendisidir.\
    /// Shares the amount by weights. The units left over go to the parts that lose the most to
    /// rounding; the parts always add up to the amount.
    ///
    /// ```
    /// use turevia_locale::{Currency, Money};
    ///
    /// // 100 liralık kargo, 50, 30 ve 20 liralık üç ürüne dağıtılır.
    /// // 100 lira of shipping is shared among three products of 50, 30 and 20 lira.
    /// let parts = Money::new(10_000, Currency::LIRA).share(&[50, 30, 20])?;
    /// let parts: Vec<i64> = parts.iter().map(|part| part.value).collect();
    /// assert_eq!(parts, [5_000, 3_000, 2_000]);
    /// # Ok::<(), turevia_locale::MoneyError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Ağırlıkların toplamı sıfırsa hata döner.\
    /// Returns an error if the weights add up to zero.
    pub fn share(self, weights: &[u32]) -> Result<Vec<Self>, MoneyError> {
        let total: i128 = weights.iter().map(|weight| i128::from(*weight)).sum();
        if total == 0 {
            return Err(MoneyError::DividedByZero);
        }
        let whole = i128::from(self.value);
        let mut parts = Vec::with_capacity(weights.len());
        let mut lost = Vec::with_capacity(weights.len());
        for (index, weight) in weights.iter().enumerate() {
            let exact = whole * i128::from(*weight);
            parts.push(exact / total);
            lost.push(((exact % total).abs(), index));
        }
        // Eşit kaybeden paylarda önce gelen alır.
        // Among parts that lose the same, the earlier one gets it.
        lost.sort_by_key(|(rest, index)| (-rest, *index));
        let left = whole - parts.iter().sum::<i128>();
        for (_, index) in lost.iter().take(small(left.abs())) {
            parts[*index] += left.signum();
        }
        parts
            .into_iter()
            .map(|part| i64::try_from(part).map(|part| self.with(part)))
            .collect::<Result<_, _>>()
            .map_err(|_| MoneyError::TooLarge)
    }

    /// Tutarı başka para birimine çevirir. `rate`, bu para biriminin bir biriminin öteki para
    /// biriminde kaç birim ettiğidir; kuruş basamakları farklı para birimlerinde de doğru çalışır.\
    /// Converts the amount to another currency. `rate` tells how much one unit of this currency is
    /// in the other one; it also works between currencies with different decimal places.
    ///
    /// ```
    /// use turevia_locale::{Currency, Factor, Money, Rounding};
    ///
    /// // 1 dolar 43,1275 lira iken 250 dolar.
    /// // 250 dollars when 1 dollar is 43.1275 lira.
    /// let price = Money::new(25_000, Currency::DOLLAR);
    /// let rate = Factor::new(431_275, 4);
    /// let lira = price.converted(rate, Currency::LIRA, Rounding::HalfUp)?;
    /// assert_eq!(lira, Money::new(1_078_188, Currency::LIRA));
    /// # Ok::<(), turevia_locale::MoneyError>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Sonuç veya ara hesap sığmıyorsa hata döner.\
    /// Returns an error if the result or a step on the way does not fit.
    pub fn converted(
        self,
        rate: Factor,
        to: Currency,
        rounding: Rounding,
    ) -> Result<Self, MoneyError> {
        let top = product(self.value.into(), rate.value.into())?;
        let top = product(top, power(to.decimals)?)?;
        let bottom = product(power(rate.decimals)?, power(self.currency.decimals)?)?;
        Ok(Self::new(divided(top, bottom, rounding)?, to))
    }

    fn same_currency(self, other: Self) -> Result<(), MoneyError> {
        let (one, two) = (self.currency, other.currency);
        // İşareti farklı yazılmış aynı para birimi de toplanır.
        // The same currency written with another sign can be added too.
        if (one.code, one.decimals) == (two.code, two.decimals) {
            Ok(())
        } else {
            Err(MoneyError::DifferentCurrency)
        }
    }

    const fn with(self, value: i64) -> Self {
        Self::new(value, self.currency)
    }
}

fn product(one: i128, two: i128) -> Result<i128, MoneyError> {
    one.checked_mul(two).ok_or(MoneyError::TooLarge)
}

fn power(decimals: u8) -> Result<i128, MoneyError> {
    let power = 10_i128.checked_pow(decimals.into());
    power.ok_or(MoneyError::TooLarge)
}

fn divided(top: i128, bottom: i128, rounding: Rounding) -> Result<i64, MoneyError> {
    if bottom == 0 {
        return Err(MoneyError::DividedByZero);
    }
    let whole = top.checked_div(bottom).ok_or(MoneyError::TooLarge)?;
    let (rest, size) = ((top % bottom).unsigned_abs(), bottom.unsigned_abs());
    // Kalanın iki katı taşabilir; kalan, kendisiyle bölen arasındaki farkla karşılaştırılır.
    // Twice the rest could overflow; it is compared with what is left up to the divisor instead.
    let half = rest.cmp(&(size - rest));
    let further = rest != 0
        && match rounding {
            Rounding::HalfUp => half.is_ge(),
            Rounding::HalfEven => half.is_gt() || half.is_eq() && whole % 2 != 0,
            Rounding::Down => false,
            Rounding::Up => true,
        };
    let sign = if (top < 0) == (bottom < 0) { 1 } else { -1 };
    let value = whole + if further { sign } else { 0 };
    i64::try_from(value).map_err(|_| MoneyError::TooLarge)
}

/// Pay sayısından küçük olan artan birim sayısı.\
/// The number of units left over, which is below the number of parts.
fn small(left: i128) -> usize {
    usize::try_from(left).unwrap_or(usize::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Locale;

    const YEN: Currency = Currency {
        code: "JPY",
        symbol: "¥",
        decimals: 0,
    };
    const DINAR: Currency = Currency {
        code: "KWD",
        symbol: "KD",
        decimals: 3,
    };

    fn lira(value: i64) -> Money {
        Money::new(value, Currency::LIRA)
    }

    /// Toplam kuruşuna kadar doğru olmalı, başka para birimiyle karışmamalı ve taşmamalı. 0,10 ile
    /// 0,20 toplanır, dolar eklenir, sınırdaki tutar büyütülür.
    /// A sum must be right to the kuruş, must not mix currencies and must not overflow. 0.10 and
    /// 0.20 are added, a dollar is added and the amount at the limit is made larger.
    #[test]
    fn sums_are_exact_and_stay_in_one_currency() {
        assert_eq!(lira(10).plus(lira(20)), Ok(lira(30)));
        assert_eq!(lira(10).minus(lira(20)), Ok(lira(-10)));
        assert_eq!(Money::sum(Currency::LIRA, []), Ok(lira(0)));
        assert_eq!(Money::sum(Currency::LIRA, [lira(1), lira(2)]), Ok(lira(3)));
        let dollar = Money::new(1, Currency::DOLLAR);
        assert_eq!(lira(1).plus(dollar), Err(MoneyError::DifferentCurrency));
        assert_eq!(lira(i64::MAX).plus(lira(1)), Err(MoneyError::TooLarge));
        assert_eq!(lira(i64::MIN).minus(lira(1)), Err(MoneyError::TooLarge));
        assert_eq!(lira(i64::MAX).times(2), Err(MoneyError::TooLarge));
        assert_eq!(lira(5).format(Locale::TURKISH.numbers), "₺0,05");
    }

    /// Aynı hesap her yerde aynı kuruşa yuvarlanmalı. Artı ve eksi tutarların tam ortası, altı ve
    /// üstü dört yolla yuvarlanır.
    /// The same calculation must round to the same kuruş everywhere. Exact halves, values below
    /// and above them, positive and negative, are rounded in the four ways.
    #[test]
    fn every_rounding_follows_its_rule() {
        let tenth = [Factor::new(1, 1)];
        for (value, up, even, down, away) in [
            (24, 2, 2, 2, 3),
            (25, 3, 2, 2, 3),
            (26, 3, 3, 2, 3),
            (35, 4, 4, 3, 4),
            (-25, -3, -2, -2, -3),
            (-35, -4, -4, -3, -4),
            (30, 3, 3, 3, 3),
        ] {
            for (rounding, result) in [
                (Rounding::HalfUp, up),
                (Rounding::HalfEven, even),
                (Rounding::Down, down),
                (Rounding::Up, away),
            ] {
                let rounded = lira(value).times_with(&tenth, rounding);
                assert_eq!(rounded, Ok(lira(result)), "{value} {rounding:?}");
                let divided = lira(-value).divided_by(-10, rounding);
                assert_eq!(divided, Ok(lira(result)), "{value} {rounding:?}");
            }
        }
        assert_eq!(
            lira(1).divided_by(0, Rounding::Down),
            Err(MoneyError::DividedByZero)
        );
    }

    /// Bölünen tutardan kuruş kaybolmamalı. Artan ve eksilen tutarlar eşit ve ağırlıklı paylara
    /// ayrılır, payların toplamına bakılır.
    /// No kuruş may be lost from a split amount. Positive and negative amounts are split into equal
    /// and weighted parts and the parts are added up.
    #[test]
    fn parts_add_up_to_the_whole() {
        let values = |parts: Vec<Money>| parts.iter().map(|part| part.value).collect::<Vec<_>>();
        assert_eq!(values(lira(-10).split(3).unwrap()), [-4, -3, -3]);
        assert_eq!(values(lira(2).split(3).unwrap()), [1, 1, 0]);
        assert_eq!(lira(1).split(0), Err(MoneyError::DividedByZero));

        assert_eq!(values(lira(10).share(&[1, 1, 1]).unwrap()), [4, 3, 3]);
        assert_eq!(values(lira(-10).share(&[1, 0, 2]).unwrap()), [-3, 0, -7]);
        assert_eq!(lira(1).share(&[0, 0]), Err(MoneyError::DividedByZero));
        assert_eq!(lira(1).share(&[]), Err(MoneyError::DividedByZero));
        for value in [i64::MAX, i64::MIN, 99_999] {
            let parts = lira(value).share(&[7, u32::MAX, 13, 1]).unwrap();
            assert_eq!(Money::sum(Currency::LIRA, parts), Ok(lira(value)));
        }
    }

    /// Kuruşsuz ve üç haneli para birimlerine çevrilen tutar yüz kat yanlış olmamalı. Dolar yene ve
    /// dinara, yen dolara çevrilir.
    /// An amount converted to a currency with no or three decimal places must not be a hundred
    /// times off. Dollars are converted to yen and dinar, and yen to dollars.
    #[test]
    fn conversion_respects_decimal_places() {
        let ten = Money::new(1_000, Currency::DOLLAR);
        let to = |money: Money, rate, currency| money.converted(rate, currency, Rounding::HalfUp);
        assert_eq!(
            to(ten, Factor::new(1_505, 1), YEN),
            Ok(Money::new(1_505, YEN))
        );
        assert_eq!(
            to(ten, Factor::new(307, 3), DINAR),
            Ok(Money::new(3_070, DINAR))
        );
        let yen = Money::new(1_000, YEN);
        let dollars = to(yen, Factor::new(66_445, 7), Currency::DOLLAR);
        assert_eq!(dollars, Ok(Money::new(664, Currency::DOLLAR)));
        let huge = Money::new(i64::MAX, YEN);
        assert_eq!(
            to(huge, Factor::new(i64::MAX, 0), DINAR),
            Err(MoneyError::TooLarge)
        );
    }
}
