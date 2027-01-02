use tracing::field::Empty;
use tracing::{Span, error_span};
use tracing_subscriber::Registry;
use tracing_subscriber::registry::LookupSpan;

use crate::collect::{Known, context_of};

/// Bir isteğin günlükteki yeri. Numarası, o isteğin bütün satırlarında, hata yanıtında ve
/// kullanıcıya gösterilen hata kodunda aynıdır.\
/// The place of a request in the log. Its number is the same in all lines of the request, in the
/// error response and in the error code shown to the user.
///
/// ```
/// use turevia_log::Request;
///
/// let request = Request::new();
/// request.span().in_scope(|| {
///     request.user("42");
///     // Bu satır isteğin numarasını ve kullanıcıyı kendiliğinden taşır.
///     // This line carries the number of the request and the user by itself.
///     tracing::info!(order = 7, "order saved");
/// });
/// assert_eq!(request.id().len(), 12);
/// ```
#[derive(Debug, Clone)]
pub struct Request {
    id: String,
    span: Span,
}

impl Default for Request {
    fn default() -> Self {
        Self::new()
    }
}

impl Request {
    /// Yeni bir numarayla başlatır.\
    /// Starts with a new number.
    #[must_use]
    pub fn new() -> Self {
        Self::numbered(new_id())
    }

    /// Öndeki sunucudan veya cihazdan gelen numarayla sürdürür. Numara 8 ile 64 arasında harf,
    /// rakam ve `-` değilse yeni numara verilir; yoksa dışarıdan gelen bir yazı günlüğe
    /// karışabilirdi.\
    /// Goes on with the number that comes from the server in front or from the device. If the number
    /// is not 8 to 64 letters, digits and `-`, a new one is given; otherwise a text from outside
    /// could get into the log.
    #[must_use]
    pub fn from(id: &str) -> Self {
        let valid = |sign: u8| sign.is_ascii_alphanumeric() || sign == b'-';
        if (8..=64).contains(&id.len()) && id.bytes().all(valid) {
            Self::numbered(id.to_owned())
        } else {
            Self::new()
        }
    }

    fn numbered(id: String) -> Self {
        // Hata düzeyinde açılır; yoksa günlük yalnız hataları yazarken numara kaybolurdu.
        // It is opened at the error level; otherwise the number would be lost when the log writes
        // only errors.
        let span = error_span!(
            "request",
            request = id.as_str(),
            user = Empty,
            tenant = Empty,
            module = Empty
        );
        Self { id, span }
    }

    /// Numara.\
    /// The number.
    #[must_use]
    pub fn id(&self) -> &str {
        &self.id
    }

    /// İsteğin işleri bunun içinde çalışır: `span().in_scope(…)` veya bekleyen işte
    /// `.instrument(span().clone())`.\
    /// The work of the request runs inside this: `span().in_scope(…)`, or
    /// `.instrument(span().clone())` for work that waits.
    #[must_use]
    pub const fn span(&self) -> &Span {
        &self.span
    }

    /// Giriş denetlendikten sonra kullanıcıyı yazar. Kişinin adı veya e-postası değil, kaydının
    /// numarası verilir.\
    /// Writes the user once the sign in is checked. The number of the record is given, not the name
    /// or email of the person.
    pub fn user(&self, user: &str) {
        self.span.record("user", user);
    }

    /// Kurumu yazar.\
    /// Writes the organization.
    pub fn tenant(&self, tenant: &str) {
        self.span.record("tenant", tenant);
    }

    /// Uygulamanın bölümünü yazar.\
    /// Writes the part of the app.
    pub fn module(&self, module: &str) {
        self.span.record("module", module);
    }
}

/// Çalışan isteğin numarası. İstek dışında veya günlük [`Setup`](crate::Setup) ile kurulmamışsa
/// `None`.\
/// The number of the request that is running. `None` outside a request or if the log is not set up
/// with [`Setup`](crate::Setup).
#[must_use]
pub fn current_request() -> Option<String> {
    Span::current()
        .with_subscriber(|(id, dispatch)| {
            let registry = dispatch.downcast_ref::<Registry>()?;
            let span = registry.span(id)?;
            context_of(span.scope(), Known::Request)
        })
        .flatten()
}

/// Okunup söylenebilen yeni numara: 12 işaret, karışan I, L, O ve U harfleri yoktur.\
/// A new number that can be read out loud: 12 signs, without the letters I, L, O and U, which are
/// easily mixed up.
fn new_id() -> String {
    const SIGNS: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
    let random = getrandom::u64().unwrap_or_else(|_| {
        // Rastgele sayı alınamıyorsa zaman kullanılır; numara gizli değildir, yalnız ayırt eder.
        // The time is used if there is no random number; the number is not secret, it only tells
        // requests apart.
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        now.map_or(0, |now| u64::from(now.subsec_nanos()) << 32 | now.as_secs())
    });
    let sign = |at: u32| char::from(SIGNS[(random >> (at * 5)) as usize & 31]);
    (0..12).map(sign).collect()
}
