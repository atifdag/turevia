//! Yana kayan kartlar.
//! Cards that slide sideways.

/// Kayan kartların görüneni.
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

impl Slides {
    /// Verilen sayıda kartla, ilkinde başlar.
    /// Starts on the first of the given number of cards.
    #[must_use]
    pub const fn new(count: usize) -> Self {
        Self { count, at: 0 }
    }

    /// Görünen kartın sırası.
    /// The place of the seen card.
    #[must_use]
    pub const fn at(self) -> usize {
        self.at
    }

    /// Kart sayısı.
    /// The number of cards.
    #[must_use]
    pub const fn count(self) -> usize {
        self.count
    }

    /// Karta gider; sayıdan büyükse sonuncuya.
    /// Goes to the card, or to the last one if there are fewer.
    pub fn go(&mut self, at: usize) {
        self.at = at.min(self.count.saturating_sub(1));
    }

    /// İleri, eksi sayıda geri gider; uçlarda durur.
    /// Goes forward, or back for a negative number, and stops at the ends.
    pub fn step(&mut self, step: isize) {
        self.go(self.at.saturating_add_signed(step));
    }

    /// O yönde kart var mı? Yoksa düğmesi pasiftir.
    /// Is there a card in that direction? If not, its button is disabled.
    #[must_use]
    pub fn can_step(self, step: isize) -> bool {
        let mut there = self;
        there.step(step);
        there.at != self.at
    }
}
