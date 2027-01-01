/// Bir değerin öncekine göre değişimi.\
/// The change of a value compared with the one before.
///
/// ```
/// use turevia_data::Change;
///
/// let change = Change::between(200, 250, "2025").unwrap();
/// assert_eq!(change.percent, 25);
/// assert!(change.good);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// Yüzdesi; azalışta eksidir.\
    /// Its percentage; negative for a decrease.
    pub percent: i64,
    /// İyi bir değişim mi? Şikâyet sayısı gibi değerlerde azalış iyidir.\
    /// Is it a good change? For values such as the number of complaints a decrease is good.
    pub good: bool,
    /// Neye göre olduğu: “geçen aya göre”.\
    /// What it is compared with: “than last month”.
    pub about: String,
}

impl Change {
    /// İki değerin farkı. Önceki değer sıfırsa veya eksiyse yüzde hesaplanamaz.\
    /// The difference of two values. There is no percentage if the value before is zero or
    /// negative.
    #[must_use]
    pub fn between(before: i64, now: i64, about: impl Into<String>) -> Option<Self> {
        if before <= 0 {
            return None;
        }
        let part = (now as f64 - before as f64) / before as f64;
        let percent = (part * 100.0).round() as i64;
        Some(Self {
            percent,
            good: percent > 0,
            about: about.into(),
        })
    }

    /// Azalışı iyi, artışı kötü sayar.\
    /// Counts a decrease as good and an increase as bad.
    #[must_use]
    pub const fn lower_is_better(mut self) -> Self {
        self.good = self.percent < 0;
        self
    }
}

/// Küçük eğilim çizgisinin noktaları: baştan uzaklığı ve yüksekliği, 0 ile 1 arasında.\
/// The points of a small trend line: the distance from the start and the height, between 0 and 1.
#[must_use]
pub fn trend(values: &[i64]) -> Vec<(f64, f64)> {
    let low = values.iter().copied().min().unwrap_or(0) as f64;
    let high = values.iter().copied().max().unwrap_or(0) as f64;
    let last = values.len().saturating_sub(1).max(1) as f64;
    let point = |(at, value): (usize, &i64)| {
        let height = if high > low {
            (*value as f64 - low) / (high - low)
        } else {
            0.5
        };
        (at as f64 / last, height)
    };
    values.iter().enumerate().map(point).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neyi: değişimin iyi veya kötü sayılması. Niçin: giderin artması iyi değildir; renk yanlış
    /// olursa kullanıcı tersini anlar. Nasıl: artış ve düşüş iki yönde denenir; sıfırdan başlayan
    /// değişimin oranı verilmez.
    /// What: a change counts as good or bad. Why: a rise in costs is not good, and a wrong color
    /// tells the user the opposite. How: a rise and a fall are tried in both senses; a change that
    /// starts from zero has no percentage.
    #[test]
    fn a_change_is_good_or_bad_by_its_direction() {
        let up = Change::between(200, 224, "").unwrap();
        assert_eq!((up.percent, up.good), (12, true));
        assert!(!up.lower_is_better().good);
        let down = Change::between(100, 96, "").unwrap();
        assert_eq!((down.percent, down.good), (-4, false));
        assert!(down.lower_is_better().good);
        assert_eq!(Change::between(0, 5, ""), None);
    }

    /// Neyi: küçük grafiğin yüksekliği doldurması. Niçin: yakın değerler ölçeklenmezse çizgi düz
    /// görünür. Nasıl: üç, bir ve hiç değer verilir; sıfıra bölme böyle yakalanır.
    /// What: the small chart fills its height. Why: without scaling, close values look like a flat
    /// line. How: three values, one value and none are given, which also catches a division by
    /// zero.
    #[test]
    fn a_trend_fills_the_height() {
        assert_eq!(trend(&[10, 30, 20]), [(0.0, 0.0), (0.5, 1.0), (1.0, 0.5)]);
        assert_eq!(trend(&[7]), [(0.0, 0.5)]);
        assert!(trend(&[]).is_empty());
    }
}
