//! Sürgü.\
//! Slider.

use crate::Key;

/// Sürgünün iki ucu ve adımı.\
/// The two ends of a slider and its step.
///
/// ```
/// use turevia_form::{Key, Slider};
///
/// let slider = Slider::new(0, 100).step(10);
/// assert_eq!(slider.press(50, Key::Up, false), Some(60));
/// assert_eq!(slider.at(0.33), 30);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Slider {
    /// En küçük değer.\
    /// The smallest value.
    pub min: i64,
    /// En büyük değer.\
    /// The largest value.
    pub max: i64,
    /// Bir ok tuşunun değiştirdiği miktar.\
    /// How much one arrow key changes.
    pub step: i64,
}

impl Slider {
    /// Sürgüyü kurar; adımı 1'dir.\
    /// Sets up the slider; its step is 1.
    ///
    /// # Panics
    ///
    /// En küçük değer en büyüğünden küçük değilse durur.\
    /// Stops if the smallest value is not below the largest.
    #[must_use]
    pub const fn new(min: i64, max: i64) -> Self {
        assert!(
            min < max,
            "sürgünün en küçük değeri en büyüğünden küçük olmalı"
        );
        Self { min, max, step: 1 }
    }

    /// Adımı değiştirir.\
    /// Changes the step.
    ///
    /// # Panics
    ///
    /// Adım sıfırdan büyük değilse durur.\
    /// Stops if the step is not above zero.
    #[must_use]
    pub const fn step(self, step: i64) -> Self {
        assert!(step > 0, "sürgünün adımı sıfırdan büyük olmalı");
        Self { step, ..self }
    }

    /// Değerin sürgüdeki yeri, 0 ile 1 arasında.\
    /// The place of the value on the slider, between 0 and 1.
    #[must_use]
    pub fn share(&self, value: i64) -> f64 {
        let value = value.clamp(self.min, self.max);
        (value as f64 - self.min as f64) / (self.max as f64 - self.min as f64)
    }

    /// Sürgünün verilen yerine en yakın değer.\
    /// The value nearest to the given place on the slider.
    #[must_use]
    pub fn at(&self, share: f64) -> i64 {
        let share = share.clamp(0.0, 1.0);
        if share == 1.0 {
            return self.max;
        }
        let steps = share * (self.max as f64 - self.min as f64) / self.step as f64;
        let value = i128::from(self.min) + steps.round() as i128 * i128::from(self.step);
        value.min(self.max.into()) as i64
    }

    /// Tuşun götürdüğü değer; sürgüde işi olmayan tuşta `None`. Sayfa tuşu on adım gider.\
    /// The value a key leads to; `None` for a key with no use on a slider. A page key moves ten
    /// steps.
    #[must_use]
    pub fn press(&self, value: i64, key: Key, rtl: bool) -> Option<i64> {
        let steps = match key {
            Key::Up => 1,
            Key::Down => -1,
            Key::Right if rtl => -1,
            Key::Left if rtl => 1,
            Key::Right => 1,
            Key::Left => -1,
            Key::PageUp => 10,
            Key::PageDown => -10,
            Key::Home => return Some(self.min),
            Key::End => return Some(self.max),
            Key::Enter | Key::Escape => return None,
        };
        let value = value.saturating_add(self.step.saturating_mul(steps));
        Some(value.clamp(self.min, self.max))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neyi: kaydırıcının adım adım gitmesi ve uçlarında durması. Niçin: son değer adıma bölünmezse
    /// kullanıcı en büyüğe ulaşamaz. Nasıl: 95'te biten onluk adımlar fareyle ve tuşlarla, en geniş
    /// aralık taşma için denenir.
    /// What: a slider moves in steps and stops at its ends. Why: if the last value is not on a
    /// step, the user could not reach the largest one. How: steps of ten that end at 95 are tried
    /// by mouse and keys, and the widest range is tried for overflow.
    #[test]
    fn a_slider_moves_in_steps_and_stays_between_its_ends() {
        let slider = Slider::new(0, 95).step(10);
        assert_eq!(
            [0.0, 0.33, 0.99, 1.0].map(|at| slider.at(at)),
            [0, 30, 90, 95]
        );
        assert_eq!(slider.press(90, Key::Up, false), Some(95));
        assert_eq!(slider.press(50, Key::Right, true), Some(40));
        assert_eq!(slider.press(50, Key::PageDown, false), Some(0));
        assert_eq!(slider.press(50, Key::Enter, false), None);
        assert!((slider.share(95) - 1.0).abs() < f64::EPSILON);
        let widest = Slider::new(i64::MIN, i64::MAX);
        assert_eq!(widest.at(1.0), i64::MAX);
    }
}
