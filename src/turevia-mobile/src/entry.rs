//! Girişi telefona açar: formlar, sunucunun yanıtları, karekod ve açık oturumlar.
//! Opens signing in to the phone: the forms, the responses of the server, the QR code and the open sessions.

use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use turevia_api::{Fields, SessionKeys, SignInStep, read_sessions, read_step};
use turevia_locale::DateTime;
use turevia_screens::{self as screens, QrCode, SignedDevice, device_name, is_phone};

use crate::{Language, PhoneForm};

fn form(form: turevia_form::Form) -> Arc<PhoneForm> {
    Arc::new(PhoneForm::new(form))
}

/// Giriş formu: `email`, `password` ve oturumun açık kalıp kalmayacağını soran `stay`.
/// The sign-in form: `email`, `password` and `stay`, which asks if the session should stay open.
#[must_use]
#[uniffi::export]
pub fn sign_in_form(language: &Language) -> Arc<PhoneForm> {
    form(screens::sign_in_form(language.locale()))
}

/// Doğrulama kodunun formu: `code`.
/// The form of the verification code: `code`.
#[must_use]
#[uniffi::export]
pub fn code_form(language: &Language) -> Arc<PhoneForm> {
    form(screens::code_form(language.locale()))
}

/// Parola yenileme bağlantısı isteyen form: `email`.
/// The form that asks for a link to reset the password: `email`.
#[must_use]
#[uniffi::export]
pub fn reset_form(language: &Language) -> Arc<PhoneForm> {
    form(screens::reset_form(language.locale()))
}

/// Yeni parolanın formu: `password`.
/// The form of the new password: `password`.
#[must_use]
#[uniffi::export]
pub fn new_password_form(language: &Language) -> Arc<PhoneForm> {
    form(screens::new_password_form(language.locale()))
}

/// Davetin formu: `name` ve `password`. Hesabı olan kişi için boştur.
/// The form of an invitation: `name` and `password`. It is empty for a person who has an account.
#[must_use]
#[uniffi::export]
pub fn invitation_form(language: &Language, has_account: bool) -> Arc<PhoneForm> {
    form(screens::invitation_form(language.locale(), has_account))
}

/// Parolanın en az uzunluğunu söyleyen yazı.
/// The text that tells the least length of the password.
#[must_use]
#[uniffi::export]
pub fn password_help(language: &Language) -> String {
    screens::password_help(&language.locale())
}

/// Davet kartının açıklaması.
/// The explanation of the invitation card.
#[must_use]
#[uniffi::export]
pub fn invitation_detail(language: &Language, tenant: Option<String>, has_account: bool) -> String {
    screens::invitation_detail(tenant.as_deref(), has_account, &language.locale())
}

/// Kurulum anahtarını dörderli kümelere ayırır.
/// Splits the setup key into groups of four.
#[must_use]
#[uniffi::export]
pub fn spaced_key(key: &str) -> String {
    screens::spaced_key(key)
}

/// İkinci adımın kodu nasıl gelir?
/// How does the code of the second step come?
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum CodeWay {
    /// Doğrulama uygulamasında görünür.
    /// It is seen in the authenticator app.
    App,
    /// Telefona ileti olarak gelir.
    /// It comes to the phone as a message.
    Sms,
    /// E-postayla gelir.
    /// It comes by email.
    Email,
}

impl CodeWay {
    const fn own(self) -> screens::CodeWay {
        match self {
            Self::App => screens::CodeWay::App,
            Self::Sms => screens::CodeWay::Sms,
            Self::Email => screens::CodeWay::Email,
        }
    }

    fn of(id: &str) -> Option<Self> {
        let all = [Self::App, Self::Sms, Self::Email];
        all.into_iter().find(|way| way.own().id() == id)
    }
}

/// Bir yolun sunucudaki kısa adı ve karttaki yazıları.
/// The short name of a way on the server and its texts on the card.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct CodeWayFacts {
    /// Sunucuya `way` adıyla gönderilen kısa ad.
    /// The short name sent to the server as `way`.
    pub id: String,
    /// Kodun nerede olduğunu söyleyen cümle.
    /// The sentence that tells where the code is.
    pub detail: String,
    /// Bu yola geçiren düğmenin yazısı.
    /// The text of the button that goes to this way.
    pub switch: String,
    /// Kod gönderilerek mi gelir?
    /// Is the code sent?
    pub is_sent: bool,
}

/// Yolun kısa adı ve yazıları.
/// The short name and the texts of a way.
#[must_use]
#[uniffi::export]
pub fn code_way_facts(language: &Language, way: CodeWay) -> CodeWayFacts {
    let (way, locale) = (way.own(), language.locale());
    CodeWayFacts {
        id: way.id().to_owned(),
        detail: way.detail(&locale).to_owned(),
        switch: way.switch(&locale).to_owned(),
        is_sent: way.is_sent(),
    }
}

/// Karekod: bir kenarındaki kare sayısı ve satır satır hangilerinin koyu olduğu.
/// A QR code: the number of squares on a side and, row by row, which of them are dark.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct QrSquares {
    /// Bir kenarındaki kare sayısı. Çevresinde dört kare boşluk bırakılır.
    /// The number of squares on a side. A space of four squares is left around it.
    pub size: u32,
    /// Koyu kareler.
    /// The dark squares.
    pub dark: Vec<bool>,
}

/// Yazının karekodu; yazı sığmayacak kadar uzunsa boş.
/// The QR code of a text; none if the text is too long to fit.
#[must_use]
#[uniffi::export]
pub fn qr_squares(text: &str) -> Option<QrSquares> {
    let code = QrCode::new(text)?;
    let side = code.size();
    let dark = (0..side).flat_map(|y| (0..side).map(move |x| (x, y)));
    let dark = dark.map(|(x, y)| code.is_dark(x, y)).collect();
    let size = u32::try_from(side).ok()?;
    Some(QrSquares { size, dark })
}

/// Oturumun anahtarları. Şifreli kasada durur; tercihlerin saklandığı yere yazılmaz.
/// The keys of a session. They are kept in the encrypted vault and not written where the preferences are.
#[derive(Clone, PartialEq, Eq, uniffi::Record)]
pub struct PhoneKeys {
    /// Her istekte gönderilen giriş anahtarı.
    /// The access key sent with every request.
    pub access: String,
    /// Oturumu yenileyen anahtar; bir kez geçer.
    /// The key that renews the session; it is accepted once.
    pub renewal: String,
    /// Giriş anahtarının kalan süresi, saniyeyle.
    /// The time left of the access key, in seconds.
    pub left: u64,
}

impl fmt::Debug for PhoneKeys {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PhoneKeys")
            .field("left", &self.left)
            .finish_non_exhaustive()
    }
}

/// Seçilebilen bir kurum.
/// An organization that can be chosen.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PhoneTenant {
    /// Numarası.
    /// Its number.
    pub id: String,
    /// Adı.
    /// Its name.
    pub name: String,
}

/// Girişte sırada ne olduğu.
/// What comes next in signing in.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum PhoneStep {
    /// Oturum açıldı.
    /// The session is open.
    Open {
        /// Anahtarları.
        /// Its keys.
        keys: PhoneKeys,
    },
    /// Kişi kurumunu seçer.
    /// The person chooses the organization.
    Choose {
        /// Yarım girişin anahtarı.
        /// The key of the unfinished sign-in.
        key: String,
        /// Kurumlar.
        /// The organizations.
        tenants: Vec<PhoneTenant>,
    },
    /// İkinci adımın kodu sorulur.
    /// The code of the second step is asked for.
    Second {
        /// Yarım girişin anahtarı.
        /// The key of the unfinished sign-in.
        key: String,
        /// Kişinin kullanabileceği yollar.
        /// The ways the person can use.
        ways: Vec<CodeWay>,
    },
    /// Kurum ikinci adım istiyor ama kişi kurmamış; önce kurar.
    /// The organization asks for a second step but the person has none; it is set up first.
    SetUp {
        /// Yarım girişin anahtarı.
        /// The key of the unfinished sign-in.
        key: String,
    },
}

/// Sunucunun girişe verdiği başarılı yanıtı okur. İsteğe `x-turevia-keys` başlığı konmadıysa anahtarlar yanıtta
/// olmaz; o zaman ve tanınmayan yanıtta boş verir. Başarısız yanıt `PhoneFault.read` ile okunur.
/// Reads the successful response of the server to a sign-in. If the request did not have the `x-turevia-keys`
/// header the keys are not in the response; then, and for a response that is not known, it gives none. A response
/// that failed is read with `PhoneFault.read`.
#[must_use]
#[uniffi::export]
pub fn read_sign_in(text: &str) -> Option<PhoneStep> {
    Some(match read_step(text).ok()? {
        SignInStep::Open(SessionKeys { left, keys }) => {
            let (access, renewal) = keys?;
            let keys = PhoneKeys {
                access,
                renewal,
                left,
            };
            PhoneStep::Open { keys }
        }
        SignInStep::Choose { key, tenants } => {
            let tenants = tenants.into_iter();
            let tenants = tenants.map(|(id, name)| PhoneTenant { id, name }).collect();
            PhoneStep::Choose { key, tenants }
        }
        SignInStep::Second { key, ways } => {
            let ways = ways.iter().filter_map(|way| CodeWay::of(way)).collect();
            PhoneStep::Second { key, ways }
        }
        SignInStep::SetUp { key } => PhoneStep::SetUp { key },
        _ => return None,
    })
}

/// Giriş ve hesap isteklerinin gövdesi, örneğin `email` ve `password`.
/// The body of the requests of signing in and of the account, for example `email` and `password`.
#[must_use]
#[uniffi::export]
pub fn write_fields(fields: HashMap<String, String>) -> String {
    let all = fields.into_iter();
    all.fold(Fields::new(), |all, (name, text)| all.with(name, text))
        .write()
}

/// Sunucunun adlarla verdiği yanıt, örneğin kurulum bağlantısı `link`.
/// The response the server gives by names, for example the setup link `link`.
#[must_use]
#[uniffi::export]
pub fn read_fields(text: &str) -> HashMap<String, String> {
    let fields = Fields::read(text).unwrap_or_default();
    let all = fields.iter();
    all.map(|(name, text)| (name.to_owned(), text.to_owned()))
        .collect()
}

/// Sunucudaki açık bir oturum.
/// An open session on the server.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PhoneSession {
    /// Numarası.
    /// Its number.
    pub id: String,
    /// Cihazın gönderdiği ad.
    /// The name sent by the device.
    pub device: String,
    /// Bağlandığı adres.
    /// The address it connects from.
    pub address: String,
    /// Son kullanıldığı an: 1970'ten bu yana geçen milisaniye.
    /// When it was last used: the milliseconds since 1970.
    pub seen: i64,
    /// Bu telefonun oturumu mu?
    /// Is it the session of this phone?
    pub is_own: bool,
}

/// Sunucunun verdiği açık oturumlar.
/// The open sessions given by the server.
#[must_use]
#[uniffi::export]
pub fn read_open_sessions(text: &str) -> Vec<PhoneSession> {
    let all = read_sessions(text).unwrap_or_default().into_iter();
    all.map(|one| PhoneSession {
        id: one.id,
        device: one.device,
        address: one.address,
        seen: one.seen,
        is_own: one.is_own,
    })
    .collect()
}

/// Açık oturumlar listesinin bir satırı.
/// A row of the list of open sessions.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct DeviceRow {
    /// Cihazın adı.
    /// The name of the device.
    pub title: String,
    /// Telefon veya tablet mi?
    /// Is it a phone or a tablet?
    pub is_phone: bool,
    /// Son kullanımın yazısı.
    /// The text of when it was last used.
    pub last_used: Option<String>,
    /// Oturumu kapatan düğmenin adı.
    /// The name of the button that closes the session.
    pub close: String,
}

/// Oturumu listenin satırına çevirir. `offset`, telefonun o andaki saat farkıdır, dakikayla.
/// Turns a session into a row of the list. `offset` is the difference of the phone's clock at that moment, in
/// minutes.
#[must_use]
#[uniffi::export]
pub fn device_row(language: &Language, session: PhoneSession, offset: i32) -> DeviceRow {
    let locale = language.locale();
    let device = SignedDevice {
        id: session.id,
        name: device_name(&session.device),
        is_phone: is_phone(&session.device),
        address: session.address,
        seen: DateTime::from_unix(session.seen, offset),
        is_own: session.is_own,
    };
    DeviceRow {
        title: device.title(&locale),
        is_phone: device.is_phone,
        last_used: device.last_used(&locale),
        close: device.close(&locale),
    }
}

/// Giriş anahtarının kalan saniyesine bakıp kaç saniye sonra yenileneceğini söyler.
/// Looks at the seconds left of the access key and tells after how many seconds to renew it.
#[must_use]
#[uniffi::export]
pub fn renew_after(left: u64) -> u64 {
    turevia_shell::renew_after(Duration::from_secs(left)).as_secs()
}

#[cfg(test)]
mod tests {
    use turevia_api::write_step;

    use super::*;

    /// Neyi: girişin yanıtından anahtarların okunmasını. Niçin: anahtarsız yanıt oturum açılmış gibi görünürse
    /// sonraki her istek reddedilir; anahtar günlüğe yazılırsa sızar. Nasıl: yanıt anahtarla ve anahtarsız yazılır,
    /// okunur ve hata ayıklama çıktısında anahtar aranır.
    /// What: reading the keys from the response to a sign-in. Why: if a response without keys looked like an open
    /// session, every later request would be refused; a key written to a log leaks. How: the response is written
    /// with and without keys and read, and the key is looked for in the debug output.
    #[test]
    fn the_keys_come_with_the_response_and_are_not_logged() {
        let keys = |keys| write_step(&SignInStep::Open(SessionKeys { left: 900, keys }));
        let with = keys(Some((
            "gizli-giriş".to_owned(),
            "gizli-yenileme".to_owned(),
        )));
        let step = read_sign_in(&with).expect("okunan yanıt");
        assert!(!format!("{step:?}").contains("gizli"));
        let PhoneStep::Open { keys: read } = step else {
            panic!("oturum açılmalı");
        };
        assert_eq!((read.access.as_str(), read.left), ("gizli-giriş", 900));
        assert_eq!(read_sign_in(&keys(None)), None);
    }
}
