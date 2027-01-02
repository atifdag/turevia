//! Oturumun ne zaman yenileneceği.\
//! When a session is renewed.

use std::time::Duration;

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
