//! Bir işin neden yapılamadığı ve ne zaman yeniden denenebileceği.\
//! Why a piece of work could not be done and when it can be tried again.

use std::time::Duration;
use std::{error, fmt};

use crate::{Code, Error};

/// Türleri, adlarını ve listesini tek satırdan üretir; biri unutulamaz.\
/// Produces the kinds, their names and their list from a single line; none can be forgotten.
macro_rules! kinds {
    ($($(#[$doc:meta])* $name:ident = $id:literal,)*) => {
        /// Bir işin yapılamamasının nedeni. Sunucuda, web'de, masaüstünde ve telefonda aynıdır.\
        /// The reason why a piece of work could not be done. It is the same on the server, on the
        /// web, on the desktop and on the phone.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum Kind {
            $($(#[$doc])* $name,)*
            /// Uygulamanın kendi türü, örneğin `"stock_empty"`. Cümlesini uygulama verir.\
            /// The app's own kind, for example `"stock_empty"`. The app gives its sentence.
            Custom(&'static str),
        }

        impl Kind {
            /// Hazır türler.\
            /// The ready kinds.
            pub const ALL: &'static [Self] = &[$(Self::$name),*];

            /// Yanıtta ve günlükte yazılan, dile göre değişmeyen adı.\
            /// Its name in responses and logs, which does not change with the language.
            #[must_use]
            pub const fn id(self) -> &'static str {
                match self {
                    $(Self::$name => $id,)*
                    Self::Custom(id) => id,
                }
            }
        }
    };
}

kinds! {
    /// Girilen bilgilerin bir bölümü kabul edilmedi.\
    /// Some of the information entered was not accepted.
    InvalidInput = "invalid_input",
    /// Giriş yapılmamış veya oturum kapanmış.\
    /// The user has not signed in or the session has ended.
    SignInRequired = "sign_in_required",
    /// E-posta veya parola yanlış. Hesabın bulunup bulunmadığı ayrıca söylenmez.\
    /// The e-mail or the password is wrong. Whether there is such an account is not told.
    WrongSignIn = "wrong_sign_in",
    /// Kullanıcının bu işe izni yok.\
    /// The user is not allowed to do this.
    NotAllowed = "not_allowed",
    /// Kayıt yok veya kullanıcı onu göremez; ikisi ayrı söylenmez.\
    /// There is no such record or the user cannot see it; the two are not told apart.
    NotFound = "not_found",
    /// Aynı kayıt zaten var.\
    /// The same record already exists.
    AlreadyExists = "already_exists",
    /// Kaydı başka kayıtlar kullanıyor; silinemez.\
    /// Other records use this one; it cannot be deleted.
    InUse = "in_use",
    /// Kaydı bu sırada başkası değiştirdi.\
    /// Someone else changed the record in the meantime.
    ChangedByOther = "changed_by_other",
    /// Kısa sürede çok istek geldi.\
    /// Too many requests came in a short time.
    TooManyRequests = "too_many_requests",
    /// Bağlantı koptu veya hizmet kısa süre kapalı; yeniden denenebilir.\
    /// The connection was lost or the service is closed for a short time; it can be tried again.
    Temporary = "temporary",
    /// Beklenmeyen hata; ayrıntısı yalnız günlüktedir.\
    /// An unexpected error; its details are only in the log.
    Unexpected = "unexpected",
}

/// Yapılamayan bir iş: nedeni, kabul edilmeyen alanlar ve kullanıcının söyleyebileceği hata kodu.\
/// A piece of work that could not be done: the reason, the fields that were not accepted and the
/// error code the user can tell.
///
/// Sorgu, tablo adı ve iç adres gibi ayrıntı için yeri yoktur; böyle bir bilgi kullanıcıya gidemez.\
/// It has no place for details such as a query, a table name or an inner address; such information
/// cannot reach the user.
///
/// ```
/// use turevia_validation::{Code, Error, Fault, Kind};
///
/// let fault = Fault::new(Kind::InvalidInput)
///     .field("email", Error::new(Code::Custom("email_taken")))
///     .code("7K3M9QX2V0AB");
/// assert_eq!(fault.kind.id(), "invalid_input");
/// assert_eq!(fault.fields[0].0, "email");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Fault {
    /// Nedeni.\
    /// The reason.
    pub kind: Kind,
    /// Kullanıcıya gösterilen hata kodu; günlükte aynı numarayla aranır.\
    /// The error code shown to the user; the log is searched with the same number.
    pub code: Option<String>,
    /// Kabul edilmeyen alanlar, adlarıyla.\
    /// The fields that were not accepted, by name.
    pub fields: Vec<(String, Error)>,
    /// Yeniden denemeden önce beklenecek süre, sunucu söylediyse.\
    /// The time to wait before trying again, if the server told it.
    pub wait: Option<Duration>,
}

impl Fault {
    /// Yalnız nedeni olan hata.\
    /// A fault with only a reason.
    #[must_use]
    pub const fn new(kind: Kind) -> Self {
        Self {
            kind,
            code: None,
            fields: Vec::new(),
            wait: None,
        }
    }

    /// Kabul edilmeyen bir alan ekler.\
    /// Adds a field that was not accepted.
    #[must_use]
    pub fn field(mut self, name: impl Into<String>, error: Error) -> Self {
        self.fields.push((name.into(), error));
        self
    }

    /// Hata kodunu yazar; isteğin numarası verilir.\
    /// Writes the error code; the number of the request is given.
    #[must_use]
    pub fn code(mut self, code: impl Into<String>) -> Self {
        self.code = Some(code.into());
        self
    }

    /// Yeniden denemeden önce beklenecek süre.\
    /// The time to wait before trying again.
    #[must_use]
    pub const fn wait(mut self, time: Duration) -> Self {
        self.wait = Some(time);
        self
    }
}

/// Türün kısa adı ve varsa hata kodu. Kullanıcıya gösterilmez.\
/// The short name of the kind and the error code if there is one. It is not shown to the user.
impl fmt::Display for Fault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.kind.id())?;
        match &self.code {
            Some(code) => write!(f, " {code}"),
            None => Ok(()),
        }
    }
}

impl error::Error for Fault {}

impl From<Kind> for Fault {
    fn from(kind: Kind) -> Self {
        Self::new(kind)
    }
}

impl Code {
    /// Yanıttan okunan adın kodu; uygulamanın kendi kodları `own` listesindedir. Bilinmeyen ad,
    /// daha yeni bir sunucudan gelmiş olabilir ve [`Code::NotAccepted`] sayılır.\
    /// The code of a name read from a response; the app's own codes are in `own`. An unknown name may
    /// come from a newer server and counts as [`Code::NotAccepted`].
    ///
    /// ```
    /// use turevia_validation::Code;
    ///
    /// const TAKEN: Code = Code::Custom("email_taken");
    /// assert_eq!(Code::from_id("too_short", &[]), Code::TooShort);
    /// assert_eq!(Code::from_id("email_taken", &[TAKEN]), TAKEN);
    /// assert_eq!(Code::from_id("new_rule", &[TAKEN]), Code::NotAccepted);
    /// ```
    #[must_use]
    pub fn from_id(id: &str, own: &[Self]) -> Self {
        let mut all = Self::ALL.iter().chain(own);
        *all.find(|code| code.id() == id)
            .unwrap_or(&Self::NotAccepted)
    }
}

impl Kind {
    /// Yanıttan okunan adın türü; uygulamanın kendi türleri `own` listesindedir. Bilinmeyen ad
    /// beklenmeyen hata sayılır.\
    /// The kind of a name read from a response; the app's own kinds are in `own`. An unknown name
    /// counts as an unexpected error.
    #[must_use]
    pub fn from_id(id: &str, own: &[Self]) -> Self {
        let mut all = Self::ALL.iter().chain(own);
        *all.find(|kind| kind.id() == id)
            .unwrap_or(&Self::Unexpected)
    }
}

/// Geçici hatada kendiliğinden yeniden deneme: bekleme her seferinde artar, deneme sayısı
/// sınırlıdır.\
/// Trying again by itself after a temporary fault: the wait grows each time and the number of tries
/// is limited.
///
/// Kayıt ekleyen iş, aynı isteğin iki kez işlenmesini önleyen bir istek anahtarı taşımıyorsa
/// kendiliğinden yeniden denenmez; ilk deneme sunucuya ulaşmış olabilir.\
/// Work that adds a record is not tried again by itself unless it carries a request key that keeps
/// the same request from being processed twice; the first try may have reached the server.
///
/// ```
/// use std::time::Duration;
/// use turevia_validation::{Fault, Kind, Retry};
///
/// let retry = Retry::default();
/// let fault = Fault::new(Kind::Temporary);
/// // `7`, cihazdan cihaza değişen bir sayıdır.
/// // `7` is a number that differs from device to device.
/// assert!(retry.wait(1, &fault, 7).unwrap() <= Duration::from_millis(500));
/// assert_eq!(retry.wait(4, &fault, 7), None);
/// assert_eq!(retry.wait(1, &Fault::new(Kind::NotFound), 7), None);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Retry {
    /// İlk yeniden denemeden önceki en uzun bekleme; sonra her seferinde iki katına çıkar.\
    /// The longest wait before the first retry; it doubles each time after that.
    pub first: Duration,
    /// Bir beklemenin en uzun süresi.\
    /// The longest time of a single wait.
    pub longest: Duration,
    /// İlk deneme de içinde, en çok deneme sayısı.\
    /// The largest number of tries, including the first one.
    pub tries: u32,
}

/// Yarım saniyeyle başlar, 30 saniyeyi geçmez, toplam dört kez dener.\
/// Starts with half a second, does not pass 30 seconds and tries four times in all.
impl Default for Retry {
    fn default() -> Self {
        Self {
            first: Duration::from_millis(500),
            longest: Duration::from_secs(30),
            tries: 4,
        }
    }
}

impl Retry {
    /// `tried` denemeden sonra ne kadar bekleneceği; yeniden denenmeyecekse `None`. Hizmet geri
    /// gelince bütün cihazlar aynı anda yüklenmesin diye süre `random` ile dağıtılır.\
    /// How long to wait after `tried` tries; `None` if it is not to be tried again. The time is spread
    /// with `random`, so that all devices do not rush at the same moment when the service is back.
    #[must_use]
    pub fn wait(&self, tried: u32, fault: &Fault, random: u64) -> Option<Duration> {
        if fault.kind != Kind::Temporary || tried >= self.tries {
            return None;
        }
        let double = 2_u32
            .checked_pow(tried.saturating_sub(1))
            .unwrap_or(u32::MAX);
        let full = self.first.saturating_mul(double).min(self.longest);
        // Beklemenin yarısı sabittir, öteki yarısı cihaza göre değişir.
        // Half of the wait is fixed and the other half changes with the device.
        let share = u32::try_from(random.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 32).unwrap_or(0);
        let spread = full.mul_f64(0.5 + f64::from(share) / f64::from(u32::MAX) / 2.0);
        Some(fault.wait.map_or(spread, |asked| spread.max(asked)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neden: bekleme büyümezse kapalı hizmet istek yağmuruna tutulur; sınırsız büyürse kullanıcı
    /// saatlerce bekler. Nasıl: çok denemeli bir kuralın bütün beklemeleri hesaplanır.\
    /// Why: if the wait does not grow a closed service is flooded with requests; if it grows without
    /// a limit the user waits for hours. How: all waits of a rule with many tries are worked out.
    #[test]
    fn the_wait_grows_up_to_the_longest() {
        let retry = Retry {
            tries: 50,
            ..Retry::default()
        };
        let fault = Fault::new(Kind::Temporary);
        for random in [0, 1, u64::MAX] {
            for tried in 1..50 {
                let wait = retry.wait(tried, &fault, random).expect("deneme hakkı var");
                let full = (retry.first * 2_u32.pow((tried - 1).min(6))).min(retry.longest);
                assert!(wait >= full / 2 && wait <= full, "{tried}: {wait:?}");
            }
        }
        let asked = fault.wait(Duration::from_secs(60));
        assert_eq!(retry.wait(1, &asked, 3), Some(Duration::from_secs(60)));
    }
}
