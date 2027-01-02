//! Oturumun ne zaman yenileneceği.\
//! When a session is renewed.

use std::time::{Duration, SystemTime};

/// Giriş anahtarının kalan süresine bakıp ne kadar sonra yenileneceğini söyler. Anahtar bitmeden biraz önce
/// yenilenir; istek yolda iken süresi dolmaz.\
/// Looks at the time left of the access key and tells after how long to renew it. The key is renewed a little
/// before it ends, so its time does not run out while a request is on the way.
///
/// ```
/// use std::time::Duration;
/// use turevia_shell::renew_after;
///
/// let minutes = |count: u64| Duration::from_secs(count * 60);
/// assert_eq!(renew_after(minutes(15)), minutes(14));
/// assert_eq!(renew_after(Duration::from_secs(40)), Duration::from_secs(30));
/// ```
#[must_use]
pub fn renew_after(left: Duration) -> Duration {
    left - (left / 4).min(Duration::from_secs(60))
}

/// Sunucuya ulaşılamadığı için yenilenemeyen oturumun ne kadar sonra yeniden deneneceği; `tries`, üst üste
/// kaçıncı denemenin başarısız olduğudur.\
/// After how long a session that could not be renewed because the server was not reached is tried again; `tries`
/// is how many tries in a row have failed.
///
/// ```
/// use std::time::Duration;
/// use turevia_shell::renew_again_after;
///
/// assert_eq!(renew_again_after(1), Duration::from_secs(5));
/// assert_eq!(renew_again_after(3), Duration::from_secs(20));
/// assert_eq!(renew_again_after(50), Duration::from_secs(60));
/// ```
#[must_use]
pub fn renew_again_after(tries: u32) -> Duration {
    let wait = 5_u64.saturating_mul(1 << tries.saturating_sub(1).min(5));
    Duration::from_secs(wait.min(60))
}

/// Oturumun ne zaman yenileneceğini tutan kayıt. Masaüstü uygulaması saati birkaç saniyede bir
/// [`begin`](Self::begin) ile sorar; web'de ve telefonlarda hazır parçası vardır.\
/// Keeps when the session is to be renewed. A desktop app asks it with [`begin`](Self::begin) every few seconds;
/// the web and the phones have a ready part of their own.
///
/// Bilgisayar uyurken sayaç durduğu için süre değil, saat tutulur: uyanınca süresi geçen yenileme hemen yapılır.
/// Aynı anda iki yenileme başlamaz, çünkü yenileme anahtarı bir kez geçer.\
/// A timer stops while the computer sleeps, so the clock is kept and not a length of time: on waking up, a renewal
/// that is overdue is done at once. Two renewals never start together, since a renewal key is accepted once.
///
/// ```
/// use std::time::{Duration, SystemTime};
/// use turevia_shell::Renewal;
///
/// let seconds = Duration::from_secs;
/// let start = SystemTime::UNIX_EPOCH;
/// let mut renewal = Renewal::default();
/// renewal.opened(start, seconds(900));
/// assert!(!renewal.begin(start + seconds(600)));
///
/// // Süresi gelince bir kez başlar; yanıt gelene kadar ikincisi başlamaz.
/// // It begins once when it is due; a second one does not begin until the answer comes.
/// assert!(renewal.begin(start + seconds(850)));
/// assert!(!renewal.begin(start + seconds(851)));
///
/// // Sunucuya ulaşılamadı; biraz sonra yeniden denenir.
/// // The server was not reached; it is tried again a little later.
/// renewal.failed(start + seconds(852));
/// assert!(!renewal.begin(start + seconds(853)));
/// assert!(renewal.begin(start + seconds(858)));
///
/// renewal.closed();
/// assert!(!renewal.begin(start + seconds(5000)));
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Renewal {
    due: Option<SystemTime>,
    tries: u32,
}

impl Renewal {
    /// Giriş yapıldı veya oturum yenilendi; `left`, yeni giriş anahtarının kalan süresidir.\
    /// The person signed in or the session was renewed; `left` is the time left of the new access key.
    pub fn opened(&mut self, now: SystemTime, left: Duration) {
        self.tries = 0;
        self.due = now.checked_add(renew_after(left));
    }

    /// Yenilenemedi, çünkü sunucuya ulaşılamadı. Sunucu “giriş gerekli” derse bu değil,
    /// [`closed`](Self::closed) çağrılır.\
    /// It could not be renewed because the server was not reached. If the server says “sign-in required”, not this
    /// but [`closed`](Self::closed) is called.
    pub fn failed(&mut self, now: SystemTime) {
        self.tries = self.tries.saturating_add(1);
        self.due = now.checked_add(renew_again_after(self.tries));
    }

    /// Çıkış yapıldı veya oturum kapandı.\
    /// The person signed out or the session was closed.
    pub fn closed(&mut self) {
        *self = Self::default();
    }

    /// Yenilemenin sırası geldiyse `true` verir; uygulama isteği o zaman gönderir.\
    /// Gives `true` if the renewal is due; the app sends the request then.
    #[must_use]
    pub fn begin(&mut self, now: SystemTime) -> bool {
        let due = self.due.is_some_and(|due| due <= now);
        if due {
            self.due = None;
        }
        due
    }
}
