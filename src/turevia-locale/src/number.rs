//! Sayı yazımı. Hesap rakamlarla yapılır; kesirli sayı türü yuvarlama hatası getirirdi.\
//! How numbers are written. The arithmetic is done with digits; a floating-point type would bring
//! rounding errors.

use crate::letters::{is_invisible, plain_digit, trim};

/// Dilin sayı işaretleri.\
/// The number marks of the language.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NumberStyle {
    /// Kesri ayıran işaret.\
    /// The mark that separates the fraction.
    pub decimal: char,
    /// Binlikleri ayıran işaret.\
    /// The mark that separates the thousands.
    pub group: char,
}

/// Para birimi.\
/// Currency.
///
/// ```
/// use turevia_locale::{Currency, Locale};
///
/// assert_eq!(Currency::LIRA.format(123_450, Locale::TURKISH.numbers), "₺1.234,50");
/// assert_eq!(Currency::DOLLAR.format(-500, Locale::ENGLISH.numbers), "-$5.00");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Currency {
    /// Üç harfli kodu, örneğin `TRY`.\
    /// Its three-letter code, for example `TRY`.
    pub code: &'static str,
    /// İşareti, örneğin `₺`.\
    /// Its sign, for example `₺`.
    pub symbol: &'static str,
    /// Kesir basamaklarının sayısı.\
    /// The number of decimal places.
    pub decimals: u8,
}

impl Currency {
    /// Türk lirası.\
    /// Turkish lira.
    pub const LIRA: Self = Self::new("TRY", "₺");
    /// Amerikan doları.\
    /// United States dollar.
    pub const DOLLAR: Self = Self::new("USD", "$");
    /// Avro.\
    /// Euro.
    pub const EURO: Self = Self::new("EUR", "€");

    const fn new(code: &'static str, symbol: &'static str) -> Self {
        Self {
            code,
            symbol,
            decimals: 2,
        }
    }

    /// Tutarın yazımı: `123450` kuruş, Türkçede `₺1.234,50` olur.\
    /// The amount as written: `123450` becomes `₺1.234,50` in Turkish.
    #[must_use]
    pub fn format(self, value: i64, style: NumberStyle) -> String {
        let number = style.format(value, self.decimals);
        match number.strip_prefix('-') {
            Some(number) => format!("-{}{number}", self.symbol),
            None => format!("{}{number}", self.symbol),
        }
    }
}

impl NumberStyle {
    /// Dosya boyutunun yazımı: `1,5 MB`.\
    /// The size of a file as written: `1,5 MB`.
    #[must_use]
    pub fn format_bytes(self, bytes: u64) -> String {
        let units = ["B", "KB", "MB", "GB", "TB"];
        let (mut unit, mut size) = (0, 1_u128);
        while unit + 1 < units.len() && u128::from(bytes) >= size * 1024 {
            size *= 1024;
            unit += 1;
        }
        let tenths = (u128::from(bytes) * 10 + size / 2) / size;
        let tenths = i64::try_from(tenths).unwrap_or(i64::MAX);
        let number = if tenths % 10 == 0 {
            self.format(tenths / 10, 0)
        } else {
            self.format(tenths, 1)
        };
        format!("{number} {}", units[unit])
    }

    /// Tam sayı olarak saklanan değerin yazımı: iki basamakta `123450`, Türkçede `1.234,50` olur.\
    /// The written form of a value stored as a whole number: with two decimals `123450` becomes
    /// `1.234,50` in Turkish.
    #[must_use]
    pub fn format(self, value: i64, decimals: u8) -> String {
        Amount::new(value < 0, &value.unsigned_abs().to_string()).format(self, decimals)
    }

    /// Rakamları ve işaretleri dilin yazımına getirir, görünmeyen karakterleri atar.\
    /// Brings digits and marks to the form of the language and removes invisible characters.
    #[must_use]
    pub fn clean(self, text: &str) -> String {
        text.chars()
            .filter(|letter| !is_invisible(*letter))
            .map(|letter| match letter {
                '\u{66b}' => self.decimal,
                '\u{66c}' => self.group,
                '\u{2212}' => '-',
                _ if letter.is_whitespace() && self.group.is_whitespace() => self.group,
                _ => plain_digit(letter),
            })
            .collect()
    }

    /// Yazılan sayı; bu dilin yazımına uymuyorsa `None`.\
    /// The number written; `None` if it does not follow the form of this language.
    #[must_use]
    pub fn parse(self, text: &str, decimals: u8) -> Option<Amount> {
        let text = self.clean(trim(text));
        let (negative, text) = match text.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, text.as_str()),
        };
        let (whole, fraction) = text.split_once(self.decimal).unwrap_or((text, ""));
        let missing = usize::from(decimals).checked_sub(fraction.len())?;
        let has_mark = whole.len() < text.len();
        if (has_mark && decimals == 0) || (whole.is_empty() && fraction.is_empty()) {
            return None;
        }

        let groups: Vec<&str> = whole.split(self.group).collect();
        // Binliklere ayrılan sayı sıfırla başlamaz; `0.500` başka bir dilin kesirli sayısıdır.
        // A number split into thousands does not start with zero; `0.500` is another language's
        // fraction.
        let grouped = groups.len() == 1
            || (1..=3).contains(&groups[0].len())
                && !groups[0].starts_with('0')
                && groups[1..].iter().all(|group| group.len() == 3);
        let digits = format!("{}{fraction}{}", groups.concat(), "0".repeat(missing));
        (grouped && digits.chars().all(|letter| letter.is_ascii_digit()))
            .then(|| Amount::new(negative, &digits))
    }
}

/// Okunan sayı. `i64` içine sığmayan sayı da burada durur; böylece okunamadı sayılmaz.\
/// The number read. One that does not fit in `i64` lives here too, so it does not count as
/// unreadable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Amount {
    negative: bool,
    /// Kesir basamakları dahil, başında sıfır olmayan rakamlar. Sıfır için boştur.\
    /// The digits, including the decimals, without leading zeros. Empty for zero.
    digits: String,
}

impl Amount {
    fn new(negative: bool, digits: &str) -> Self {
        let digits = digits.trim_start_matches('0').to_owned();
        Self {
            negative: negative && !digits.is_empty(),
            digits,
        }
    }

    /// Saklanacak tam sayı; sığmıyorsa `None`.\
    /// The whole number to store; `None` if it does not fit.
    #[must_use]
    pub fn value(&self) -> Option<i64> {
        let sign = if self.negative { "-" } else { "" };
        format!("{sign}0{}", self.digits).parse().ok()
    }

    /// Sıfırdan küçük mü? Saklanamayacak kadar uzun sayıda da bilinir.\
    /// Is it below zero? This is known even for a number too long to store.
    #[must_use]
    pub fn is_negative(&self) -> bool {
        self.negative
    }

    /// Sayının verilen dildeki yazımı.\
    /// The number as the given language writes it.
    #[must_use]
    pub fn format(&self, style: NumberStyle, decimals: u8) -> String {
        let decimals = usize::from(decimals);
        let digits = format!("{:0>1$}", self.digits, decimals + 1);
        let (whole, fraction) = digits.split_at(digits.len() - decimals);

        let mut text = String::from(if self.negative { "-" } else { "" });
        for (index, digit) in whole.chars().enumerate() {
            if index > 0 && (whole.len() - index).is_multiple_of(3) {
                text.push(style.group);
            }
            text.push(digit);
        }
        if decimals > 0 {
            text.push(style.decimal);
            text.push_str(fraction);
        }
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Locale;

    /// Tutar ve dosya boyutu dilin yazımıyla görünmeli, büyük değerde taşmamalı. Kuruşlu ve eksi
    /// tutar ile sıfırdan en büyük boyuta kadar değerler yazılır.
    /// Amounts and file sizes must be shown in the style of the language and must not overflow. An
    /// amount with cents, a negative one and sizes from zero to the largest are written.
    #[test]
    fn money_and_file_sizes_follow_the_locale() {
        let (turkish, english) = (Locale::TURKISH.numbers, Locale::ENGLISH.numbers);
        assert_eq!(Currency::LIRA.format(123_450, turkish), "₺1.234,50");
        assert_eq!(Currency::DOLLAR.format(-5, english), "-$0.05");
        for (bytes, text) in [
            (0, "0 B"),
            (1_023, "1.023 B"),
            (1_024, "1 KB"),
            (1_572_864, "1,5 MB"),
            (u64::MAX, "16.777.216 TB"),
        ] {
            assert_eq!(turkish.format_bytes(bytes), text);
        }
    }
}
