//! Renk ve karşıtlık hesabı.\
//! Color and contrast calculation.

use std::fmt;

/// Saydam olmayan bir renk.\
/// A color that is not see-through.
///
/// ```
/// use turevia_theme::Color;
///
/// let ink = Color::hex("#1A2B3C");
/// assert_eq!((ink.red, ink.green, ink.blue), (26, 43, 60));
/// assert!(ink.contrast(Color::WHITE) > 4.5);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Color {
    /// Kırmızı.\
    /// Red.
    pub red: u8,
    /// Yeşil.\
    /// Green.
    pub green: u8,
    /// Mavi.\
    /// Blue.
    pub blue: u8,
}

impl Color {
    /// Siyah.\
    /// Black.
    pub const BLACK: Self = Self::hex("#000000");
    /// Beyaz.\
    /// White.
    pub const WHITE: Self = Self::hex("#FFFFFF");

    /// `#RRGGBB` biçimindeki renk.\
    /// A color in the form `#RRGGBB`.
    ///
    /// # Panics
    ///
    /// Yazım yanlışsa durur; sabitlerde bu, derlemeyi durdurur:\
    /// Stops if the form is wrong; in constants this stops the build:
    ///
    /// ```compile_fail
    /// const WRONG: turevia_theme::Color = turevia_theme::Color::hex("#12345");
    /// ```
    #[must_use]
    pub const fn hex(code: &str) -> Self {
        let code = code.as_bytes();
        assert!(
            code.len() == 7 && code[0] == b'#',
            "renk #RRGGBB biçiminde yazılır"
        );
        Self {
            red: byte(code[1], code[2]),
            green: byte(code[3], code[4]),
            blue: byte(code[5], code[6]),
        }
    }

    /// İki rengin WCAG 2 karşıtlığı: 1 ile 21 arasında.\
    /// The WCAG 2 contrast of two colors: between 1 and 21.
    #[must_use]
    pub fn contrast(self, other: Self) -> f64 {
        let (one, two) = (self.luminance(), other.luminance());
        (one.max(two) + 0.05) / (one.min(two) + 0.05)
    }

    /// İki rengin karışımı. `amount` 0 ise bu renk, 1 ise `other` olur.\
    /// The mix of two colors. If `amount` is 0 the result is this color, if it is 1 the result is
    /// `other`.
    #[must_use]
    pub fn mix(self, other: Self, amount: f32) -> Self {
        let amount = amount.clamp(0.0, 1.0);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let part = |from: u8, to: u8| {
            (f32::from(from) + (f32::from(to) - f32::from(from)) * amount).round() as u8
        };
        Self {
            red: part(self.red, other.red),
            green: part(self.green, other.green),
            blue: part(self.blue, other.blue),
        }
    }

    pub(crate) const fn gray(value: u8) -> Self {
        Self {
            red: value,
            green: value,
            blue: value,
        }
    }

    fn luminance(self) -> f64 {
        let part = |value: u8| {
            let value = f64::from(value) / 255.0;
            if value <= 0.040_45 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * part(self.red) + 0.7152 * part(self.green) + 0.0722 * part(self.blue)
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:02X}{:02X}{:02X}", self.red, self.green, self.blue)
    }
}

const fn byte(high: u8, low: u8) -> u8 {
    digit(high) * 16 + digit(low)
}

const fn digit(letter: u8) -> u8 {
    match letter {
        b'0'..=b'9' => letter - b'0',
        b'A'..=b'F' => letter - b'A' + 10,
        b'a'..=b'f' => letter - b'a' + 10,
        _ => panic!("renk #RRGGBB biçiminde yazılır"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Bütün renk denetimi bu hesaba dayanır; yanlışsa okunmayan tema geçer. Bilinen uç değerler ve
    /// 4,5 sınırının iki yanındaki griler ölçülür.
    /// All color checks rely on this calculation; if it is wrong, an unreadable theme passes. The
    /// known extremes and the grays on both sides of the 4.5 limit are measured.
    #[test]
    fn contrast_follows_wcag() {
        assert!((Color::BLACK.contrast(Color::WHITE) - 21.0).abs() < 1e-9);
        assert!((Color::WHITE.contrast(Color::WHITE) - 1.0).abs() < 1e-9);
        // Beyaz zeminde 4,5 sınırını geçen en açık gri.
        // The lightest gray that passes the 4.5 limit on a white ground.
        assert!(Color::hex("#767676").contrast(Color::WHITE) >= 4.5);
        assert!(Color::hex("#777777").contrast(Color::WHITE) < 4.5);
    }

    /// Üzerine gelme ve cam renkleri karışımla bulunur, sonra metne yazılır; yazım bozulursa stil
    /// çalışmaz. İki renk karıştırılır ve küçük harfli renk geri yazılır.
    /// Hover and glass colors come from mixing and are then written as text; if that breaks, the
    /// style does not work. Two colors are mixed and a lowercase color is written back.
    #[test]
    fn colors_mix_and_are_written_back() {
        let half = Color::BLACK.mix(Color::WHITE, 0.5);
        assert_eq!(half.to_string(), "#808080");
        assert_eq!(Color::hex("#1aafe9").to_string(), "#1AAFE9");
    }
}
