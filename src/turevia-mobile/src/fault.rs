//! Sunucudan gelen hata ve telefonda oluşan hatanın bildirimi.
//! A fault that came from the server and the report of an error on the phone.

use turevia_api::{Own, Report, add_report, drop_reports, new_code, new_request_key, read_fault};
use turevia_messages::Words;
use turevia_shell::Crash;
use turevia_validation::{Fault, Retry};

use crate::Language;

/// Yapılamayan bir iş: nedeni, kabul edilmeyen alanlar ve hata kodu.
/// A piece of work that could not be done: the reason, the fields that were not accepted and the
/// error code.
#[derive(Debug, Clone, uniffi::Object)]
pub struct PhoneFault(Fault);

impl PhoneFault {
    /// Rust'ta okunmuş hata. Kendi hata türleri olan uygulama yanıtı kendi Rust paketinde okur.
    /// A fault read in Rust. An app with its own fault kinds reads the response in its own Rust
    /// package.
    #[must_use]
    pub const fn new(fault: Fault) -> Self {
        Self(fault)
    }

    /// Hatanın kendisi.
    /// The fault itself.
    #[must_use]
    pub const fn fault(&self) -> &Fault {
        &self.0
    }
}

#[uniffi::export]
impl PhoneFault {
    /// Sunucunun yanıtından okur. Yanıt hiç gelmediyse durum 0 ve boş yazı verilir; bu geçici
    /// hatadır.
    /// Reads from the response of the server. If no response came at all, status 0 and an empty text
    /// are given; this is a temporary fault.
    #[must_use]
    #[uniffi::constructor]
    pub fn read(status: u16, text: &str) -> Self {
        Self(read_fault(status, text, Own::default()))
    }

    /// Nedenin kısa adı, örneğin `sign_in_required`.
    /// The short name of the reason, for example `sign_in_required`.
    pub fn kind(&self) -> String {
        self.0.kind.id().to_owned()
    }

    /// Hata kodu, varsa.
    /// The error code, if there is one.
    pub fn code(&self) -> Option<String> {
        self.0.code.clone()
    }

    /// Kullanıcıya gösterilecek cümle.
    /// The sentence to show the user.
    pub fn text(&self, language: &Language) -> String {
        let words = Words::of(&language.locale());
        let ready = words.fault(self.0.kind);
        ready.unwrap_or(words.fault_unexpected).to_owned()
    }

    /// Hata kodunun satırı, varsa.
    /// The line of the error code, if there is one.
    pub fn code_line(&self, language: &Language) -> Option<String> {
        let locale = language.locale();
        Words::of(&locale).fault_line(&self.0, &locale)
    }

    /// Bu kadar denemeden sonra kendiliğinden yeniden denemek için beklenecek milisaniye; yeniden
    /// denenmeyecekse boş. Kayıt ekleyen iş ancak bir istek anahtarı taşıyorsa yeniden denenir.
    /// The milliseconds to wait before trying again by itself after this many tries; none if it is not
    /// to be tried again. Work that adds a record is tried again only if it carries a request key.
    pub fn retry_wait(&self, tried: u32) -> Option<i64> {
        let random = new_code().bytes().fold(0_u64, |all, sign| {
            all.wrapping_mul(31).wrapping_add(u64::from(sign))
        });
        let wait = Retry::default().wait(tried, &self.0, random)?;
        i64::try_from(wait.as_millis()).ok()
    }
}

/// Kayıt ekleyen isteğin anahtarı; aynı istek yeniden denenirken aynı anahtarla gider.
/// The key of a request that adds a record; the same request goes with the same key when it is tried
/// again.
#[must_use]
#[uniffi::export]
pub fn request_key() -> String {
    new_request_key()
}

/// Saklanacak hata bildirimleri ve eklenenin kodu.
/// The error reports to keep and the code of the one that was added.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct KeptCrash {
    /// Saklanacak ve sunucuya gönderilecek yazı.
    /// The text to keep and to send to the server.
    pub text: String,
    /// Kullanıcıya gösterilecek hata kodu.
    /// The error code to show the user.
    pub code: String,
}

/// Telefonda oluşan hatayı bekleyen bildirimlere ekler. `app` uygulamanın adı ve sürümüdür.
/// Adds an error on the phone to the waiting reports. `app` is the name and version of the app.
#[must_use]
#[uniffi::export]
pub fn keep_crash(kept: Option<String>, app: &str, text: &str, place: &str) -> KeptCrash {
    let crash = Crash {
        text: text.to_owned(),
        place: place.to_owned(),
    };
    let report = Report::new(app, &crash);
    KeptCrash {
        text: add_report(kept.as_deref(), &report),
        code: report.code,
    }
}

/// Gönderilen bildirimleri çıkarır; bekleyen kalmadıysa boş.
/// Takes out the reports that were sent; none if nothing is waiting.
#[must_use]
#[uniffi::export]
pub fn drop_crashes(kept: &str, sent: &str) -> Option<String> {
    drop_reports(kept, sent)
}

#[cfg(test)]
mod tests {
    use super::*;
    use turevia_locale::Locale;

    /// Ne: telefonun okuduğu yanıtın cümlesi, kodu ve bekleme süresi. Neden: telefon ekranı yanıtı
    /// kendisi okumaz. Nasıl: bir hata yanıtı ve gelmeyen yanıt okunur.
    /// What: the sentence, the code and the wait of a response read by the phone. Why: the phone
    /// screen does not read the response itself. How: an error response and a missing response are
    /// read.
    #[test]
    fn a_response_is_told_in_the_language_of_the_phone() {
        let turkish = Language::from(Locale::TURKISH);
        let answer = r#"{"kind":"not_found","code":"7K3M9QX2V0AB"}"#;
        let fault = PhoneFault::read(404, answer);
        assert_eq!(fault.text(&turkish), "Kayıt bulunamadı.");
        assert_eq!(
            fault.code_line(&turkish).as_deref(),
            Some("Hata kodu: 7K3M9QX2V0AB")
        );
        assert_eq!(fault.retry_wait(1), None);
        let lost = PhoneFault::read(0, "");
        assert_eq!(
            (lost.kind().as_str(), lost.code_line(&turkish)),
            ("temporary", None)
        );
        assert!(
            lost.retry_wait(1)
                .is_some_and(|wait| (250..=500).contains(&wait))
        );
    }
}
