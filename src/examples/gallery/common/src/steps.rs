//! Giriş adımlarının örnek verisi. Gerçek uygulamada hepsi sunucudan gelir.
//! The sample data of the steps of signing in. In a real app all of it comes from the server.

use turevia_locale::{DateTime, Time};
use turevia_screens::{SignedDevice, device_name, is_phone};

use crate::TODAY;

/// Doğrulama uygulamasının kurulum anahtarı.
/// The setup key of the authenticator app.
pub const SETUP_KEY: &str = "JBSWY3DPEHPK3PXPJBSWY3DPEHPK3PXP";

/// Karekoda konan bağlantı.
/// The link put in the QR code.
#[must_use]
pub fn setup_link() -> String {
    format!("otpauth://totp/Turevia:ada@example.com?secret={SETUP_KEY}&issuer=Turevia")
}

/// Kişinin girebildiği kurumlar: numarası ve adı.
/// The organizations the person can enter: the number and the name.
#[must_use]
pub fn tenants() -> Vec<(String, String)> {
    let all = [("1", "North Ltd."), ("2", "Brook & Co.")];
    all.map(|(id, name)| (id.to_owned(), name.to_owned()))
        .to_vec()
}

/// Kişinin girdiği cihazlar: gönderdikleri ad, adres ve bugünkü son kullanım saati. İlki bu cihazdır.
/// The devices the person is signed in on: the name they send, the address and the hour of today they were last
/// used. The first one is this device.
pub const SESSIONS: [(&str, &str, u8); 3] = [
    (
        "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1 Version/26.0 Safari/605.1",
        "203.0.113.7",
        9,
    ),
    (
        "Mozilla/5.0 (Linux; Android 16) AppleWebKit/537.36 Chrome/150.0 Mobile Safari/537.36",
        "203.0.113.24",
        8,
    ),
    ("", "198.51.100.3", 2),
];

/// Cihazların listedeki satırları.
/// The rows of the devices in the list.
#[must_use]
pub fn devices() -> Vec<SignedDevice> {
    let all = SESSIONS.into_iter().enumerate();
    all.map(|(at, (agent, address, hour))| SignedDevice {
        id: at.to_string(),
        name: device_name(agent),
        is_phone: is_phone(agent),
        address: address.to_owned(),
        seen: Time::new(hour, 30).map(|time| DateTime::new(TODAY, time)),
        is_own: at == 0,
    })
    .collect()
}
