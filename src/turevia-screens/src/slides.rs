//! Yana kayan kartlar.\
//! Cards that slide sideways.

/// Kayan kartların görüneni.\
/// The seen one of the sliding cards.
///
/// ```
/// use turevia_screens::Slides;
///
/// let mut slides = Slides::new(3);
/// assert!(!slides.can_step(-1));
/// slides.step(1);
/// slides.step(5);
/// assert_eq!(slides.at(), 2);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Slides {
    count: usize,
    at: usize,
}

/// Yan yana duran kartın en az genişliği.\
/// The least width of a card that stands beside others.
const CARD: f32 = 256.0;

impl Slides {
    /// Verilen genişliğe yan yana sığan kart sayısı; en az bir.\
    /// The number of cards that fit side by side in the given width; at least one.
    ///
    /// ```
    /// use turevia_screens::Slides;
    ///
    /// assert_eq!(Slides::beside(5, 900.0, 16.0), 3);
    /// assert_eq!(Slides::beside(2, 900.0, 16.0), 2);
    /// assert_eq!(Slides::beside(5, 320.0, 16.0), 1);
    /// ```
    #[must_use]
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    pub fn beside(count: usize, room: f32, gap: f32) -> usize {
        let fits = ((room + gap) / (CARD + gap)).max(1.0) as usize;
        fits.min(count.max(1))
    }

    /// Her seferinde `beside` kart gösteren bölümler; `card` sırasındaki kartın bölümünde başlar.\
    /// The parts that show `beside` cards at a time; starts on the part of the card at `card`.
    #[must_use]
    pub fn parts(count: usize, beside: usize, card: usize) -> Self {
        let beside = beside.max(1);
        let mut parts = Self::new(count.div_ceil(beside));
        parts.go(card / beside);
        parts
    }

    /// Kendiliğinden geçişte sıradaki; sondan sonra ilki.\
    /// The next one when they move by themselves; the first one after the last.
    pub fn turn(&mut self) {
        let at = self.at;
        self.step(1);
        if self.at == at {
            self.go(0);
        }
    }

    /// Verilen sayıda kartla, ilkinde başlar.\
    /// Starts on the first of the given number of cards.
    #[must_use]
    pub const fn new(count: usize) -> Self {
        Self { count, at: 0 }
    }

    /// Görünen kartın sırası.\
    /// The place of the seen card.
    #[must_use]
    pub const fn at(self) -> usize {
        self.at
    }

    /// Kart sayısı.\
    /// The number of cards.
    #[must_use]
    pub const fn count(self) -> usize {
        self.count
    }

    /// Karta gider; sayıdan büyükse sonuncuya.\
    /// Goes to the card, or to the last one if there are fewer.
    pub fn go(&mut self, at: usize) {
        self.at = at.min(self.count.saturating_sub(1));
    }

    /// İleri, eksi sayıda geri gider; uçlarda durur.\
    /// Goes forward, or back for a negative number, and stops at the ends.
    pub fn step(&mut self, step: isize) {
        self.go(self.at.saturating_add_signed(step));
    }

    /// O yönde kart var mı? Yoksa düğmesi pasiftir.\
    /// Is there a card in that direction? If not, its button is disabled.
    #[must_use]
    pub fn can_step(self, step: isize) -> bool {
        let mut there = self;
        there.step(step);
        there.at != self.at
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neyi: yan yana duran kartların bölümleri ve kendiliğinden geçiş. Niçin: son bölüm eksik
    /// sayılırsa kartların bir kısmına hiç ulaşılamaz; pencere daralınca da okunan kart kaybolmamalı.
    /// Nasıl: beş kart ikişer ikişer sayılır, sonuna kadar geçirilir, sonra teke düşürülür.
    /// What: the parts of cards that stand side by side, and moving by themselves. Why: if the last
    /// part is not counted some cards can never be reached; and the card being read must not be lost
    /// when the window gets narrow. How: five cards are counted in twos, turned to the end and then
    /// brought down to one.
    #[test]
    fn every_card_is_reached_and_the_read_one_stays() {
        let mut parts = Slides::parts(5, 2, 0);
        let mut seen = vec![parts.at()];
        for _ in 0..3 {
            parts.turn();
            seen.push(parts.at());
        }
        assert_eq!(seen, [0, 1, 2, 0]);
        assert_eq!(Slides::parts(5, 2, 4).at(), 2);
        assert_eq!(Slides::parts(5, 1, 4).at(), 4);
        assert_eq!(Slides::parts(0, 2, 0).count(), 0);
    }
}
