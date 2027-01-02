use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::Duration;

use crate::Stamp;

/// Uygulamanın saati. Kod şu anı buradan sorar; sınamada yerine elle ilerletilen saat verilir. Kopyası
/// aynı saattir.\
/// The clock of an app. Code asks it for the present moment; in a test a clock moved by hand is given in
/// its place. A copy is the same clock.
///
/// ```
/// use std::time::Duration;
/// use turevia_db::{Clock, Stamp};
///
/// fn is_over(clock: &Clock, started: Stamp) -> bool {
///     clock.now() >= started.after(Duration::from_secs(3600))
/// }
///
/// let clock = Clock::stopped(Stamp(0));
/// assert!(!is_over(&clock, Stamp(0)));
/// clock.advance(Duration::from_secs(3600));
/// assert!(is_over(&clock, Stamp(0)));
/// ```
#[derive(Debug, Clone, Default)]
pub struct Clock(Option<Arc<AtomicI64>>);

impl Clock {
    /// Bilgisayarın saati.\
    /// The clock of the computer.
    #[must_use]
    pub const fn system() -> Self {
        Self(None)
    }

    /// Verilen anda duran saat.\
    /// A clock that stands at the given moment.
    #[must_use]
    pub fn stopped(at: Stamp) -> Self {
        Self(Some(Arc::new(AtomicI64::new(at.0))))
    }

    /// Şu an.\
    /// Now.
    #[must_use]
    pub fn now(&self) -> Stamp {
        let stopped = self.0.as_ref();
        stopped.map_or_else(Stamp::now, |at| Stamp(at.load(Ordering::SeqCst)))
    }

    /// Duran saati ilerletir; kopyaları da ilerler.\
    /// Moves a stopped clock forward; its copies move too.
    ///
    /// # Panics
    ///
    /// Bilgisayarın saati ilerletilemez.\
    /// The clock of the computer cannot be moved.
    pub fn advance(&self, time: Duration) {
        let at = self.0.as_ref().expect("bilgisayarın saati ilerletilemez");
        at.store(self.now().after(time).0, Ordering::SeqCst);
    }
}
