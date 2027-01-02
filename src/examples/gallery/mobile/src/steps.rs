//! Giriş adımlarının örnek verisi.
//! The sample data of the steps of signing in.

use gallery_common::{SESSIONS, SETUP_KEY, TODAY, setup_link, tenants};
use turevia_locale::Date;
use turevia_mobile::{PhoneSession, PhoneTenant};

/// Doğrulama uygulamasının kurulum bağlantısı ve anahtarı.
/// The setup link and the key of the authenticator app.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SampleSetup {
    /// Karekoda konan bağlantı.
    /// The link put in the QR code.
    pub link: String,
    /// Kopyalanan anahtar.
    /// The key that is copied.
    pub key: String,
}

/// Örnek kurulum.
/// The sample setup.
#[must_use]
#[uniffi::export]
pub fn sample_setup() -> SampleSetup {
    SampleSetup {
        link: setup_link(),
        key: SETUP_KEY.to_owned(),
    }
}

/// Kişinin girebildiği kurumlar.
/// The organizations the person can enter.
#[must_use]
#[uniffi::export]
pub fn sample_tenants() -> Vec<PhoneTenant> {
    let all = tenants().into_iter();
    all.map(|(id, name)| PhoneTenant { id, name }).collect()
}

/// Kişinin girdiği cihazlar. Gerçek uygulamada sunucunun yanıtından okunur.
/// The devices the person is signed in on. In a real app they are read from the response of the server.
#[must_use]
#[uniffi::export]
pub fn sample_sessions() -> Vec<PhoneSession> {
    let first = Date::new(1970, 1, 1).map_or(0, Date::number);
    let today = i64::from(TODAY.number() - first) * 24 * 60;
    let all = SESSIONS.into_iter().enumerate();
    all.map(|(at, (device, address, hour))| PhoneSession {
        id: at.to_string(),
        device: device.to_owned(),
        address: address.to_owned(),
        seen: (today + i64::from(hour) * 60 + 30) * 60_000,
        is_own: at == 0,
    })
    .collect()
}
