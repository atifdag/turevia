//! Giriş ekranı ile sunucunun konuştuğu yazılar.\
//! The texts the sign-in screen and the server speak with.

use std::collections::BTreeMap;
use std::fmt;

use serde_json::{Map, Value as Json, json};
use turevia_validation::{Fault, Kind};

use crate::{Own, read_fault, status, write_fault};

/// Oturumun süresi ve tarayıcı dışındaki uygulamaya verilen anahtarları.\
/// The time of a session and the keys given to an app that is not a browser.
#[derive(Clone, PartialEq, Eq)]
pub struct SessionKeys {
    /// Giriş anahtarının kalan süresi, saniyeyle. Cihazın saati yanlış olabildiği için an değil, süre
    /// gönderilir.\
    /// The time left of the access key, in seconds. Not a moment but a length is sent, since the clock of the
    /// device may be wrong.
    pub left: u64,
    /// Giriş ve yenileme anahtarı. Tarayıcıda `None` olur; anahtarları yalnız sunucunun okuduğu çerezler
    /// taşır.\
    /// The access and the renewal key. In a browser it is `None`; the keys are carried by cookies only the
    /// server reads.
    pub keys: Option<(String, String)>,
}

/// Anahtarlar günlüğe düşmesin diye yazılmaz.\
/// The keys are not written, so that they do not fall into the log.
impl fmt::Debug for SessionKeys {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SessionKeys")
            .field("left", &self.left)
            .finish_non_exhaustive()
    }
}

/// Girişte sırada ne olduğu. Sunucu [`write_step`] ile yazar, ekran [`read_step`] ile okur.\
/// What comes next in signing in. The server writes it with [`write_step`] and the screen reads it with
/// [`read_step`].
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SignInStep {
    /// Oturum açıldı.\
    /// The session is open.
    Open(SessionKeys),
    /// Kişi kurumunu seçer.\
    /// The person chooses the tenant.
    Choose {
        /// Yarım girişin anahtarı.\
        /// The key of the unfinished sign-in.
        key: String,
        /// Kurumların numarası ve adı.\
        /// The numbers and the names of the tenants.
        tenants: Vec<(String, String)>,
    },
    /// İkinci adımın kodu sorulur.\
    /// The code of the second step is asked for.
    Second {
        /// Yarım girişin anahtarı.\
        /// The key of the unfinished sign-in.
        key: String,
        /// Yolların kısa adları: `authenticator`, `sms`, `email`.\
        /// The short names of the ways: `authenticator`, `sms`, `email`.
        ways: Vec<String>,
    },
    /// Kişi önce ikinci adımını kurar.\
    /// The person first sets up the second step.
    SetUp {
        /// Yarım girişin anahtarı.\
        /// The key of the unfinished sign-in.
        key: String,
    },
}

impl fmt::Debug for SignInStep {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Open(keys) => f.debug_tuple("Open").field(keys).finish(),
            Self::Choose { tenants, .. } => f
                .debug_struct("Choose")
                .field("tenants", tenants)
                .finish_non_exhaustive(),
            Self::Second { ways, .. } => f
                .debug_struct("Second")
                .field("ways", ways)
                .finish_non_exhaustive(),
            Self::SetUp { .. } => f.debug_struct("SetUp").finish_non_exhaustive(),
        }
    }
}

/// Girişin adımını yazar.\
/// Writes a step of signing in.
///
/// ```
/// use turevia_api::{SignInStep, read_step, write_step};
///
/// let step = SignInStep::Second {
///     key: "4f1c".to_owned(),
///     ways: vec!["authenticator".to_owned()],
/// };
/// assert_eq!(read_step(&write_step(&step)).unwrap(), step);
/// ```
#[must_use]
pub fn write_step(step: &SignInStep) -> String {
    match step {
        SignInStep::Open(SessionKeys { left, keys: None }) => {
            json!({ "step": "open", "left": left })
        }
        SignInStep::Open(SessionKeys {
            left,
            keys: Some((access, renewal)),
        }) => json!({ "step": "open", "left": left, "access": access, "renewal": renewal }),
        SignInStep::Choose { key, tenants } => {
            let one = |(id, name): &(String, String)| json!({ "id": id, "name": name });
            let tenants: Vec<_> = tenants.iter().map(one).collect();
            json!({ "step": "choose", "key": key, "tenants": tenants })
        }
        SignInStep::Second { key, ways } => json!({ "step": "second", "key": key, "ways": ways }),
        SignInStep::SetUp { key } => json!({ "step": "set_up", "key": key }),
    }
    .to_string()
}

/// Girişin adımını okur.\
/// Reads a step of signing in.
///
/// # Errors
///
/// Yazı bir adım değilse “beklenmeyen” hata.\
/// An “unexpected” fault if the text is not a step.
pub fn read_step(text: &str) -> Result<SignInStep, Fault> {
    step(text).ok_or_else(|| Fault::new(Kind::Unexpected))
}

fn step(body: &str) -> Option<SignInStep> {
    let json: Json = serde_json::from_str(body).ok()?;
    let key = || text(&json, "key");
    Some(match json.get("step")?.as_str()? {
        "open" => SignInStep::Open(SessionKeys {
            left: json.get("left")?.as_u64()?,
            keys: text(&json, "access").zip(text(&json, "renewal")),
        }),
        "choose" => {
            let all = json.get("tenants")?.as_array()?.iter();
            let all = all.map(|one| text(one, "id").zip(text(one, "name")));
            let tenants = all.collect::<Option<_>>()?;
            SignInStep::Choose {
                key: key()?,
                tenants,
            }
        }
        "second" => {
            let all = json.get("ways")?.as_array()?.iter();
            let all = all.filter_map(|one| one.as_str().map(str::to_owned));
            SignInStep::Second {
                key: key()?,
                ways: all.collect(),
            }
        }
        "set_up" => SignInStep::SetUp { key: key()? },
        _ => return None,
    })
}

fn text(json: &Json, name: &str) -> Option<String> {
    json.get(name)?.as_str().map(str::to_owned)
}

/// Kişinin açık bir oturumu.\
/// An open session of the person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionInfo {
    /// Numarası; kapatırken gönderilir.\
    /// Its number; it is sent to close it.
    pub id: String,
    /// Cihazın yazısı.\
    /// The text of the device.
    pub device: String,
    /// Geldiği adres.\
    /// The address it came from.
    pub address: String,
    /// Son kullanıldığı an; 1970'ten bu yana geçen milisaniye.\
    /// When it was last used; the milliseconds since 1970.
    pub seen: i64,
    /// Listeyi isteyen oturumun kendisi mi?\
    /// Is it the session that asks for the list?
    pub is_own: bool,
}

/// Açık oturumları yazar.\
/// Writes the open sessions.
#[must_use]
pub fn write_sessions(all: &[SessionInfo]) -> String {
    let one = |one: &SessionInfo| {
        json!({
            "id": one.id, "device": one.device, "address": one.address, "seen": one.seen,
            "own": one.is_own,
        })
    };
    Json::from(all.iter().map(one).collect::<Vec<_>>()).to_string()
}

/// Açık oturumları okur.\
/// Reads the open sessions.
///
/// # Errors
///
/// Yazı bir liste değilse “beklenmeyen” hata.\
/// An “unexpected” fault if the text is not a list.
pub fn read_sessions(body: &str) -> Result<Vec<SessionInfo>, Fault> {
    let read = || {
        let json: Json = serde_json::from_str(body).ok()?;
        let all = json.as_array()?.iter().map(|one| {
            Some(SessionInfo {
                id: text(one, "id")?,
                device: text(one, "device")?,
                address: text(one, "address")?,
                seen: one.get("seen")?.as_i64()?,
                is_own: one.get("own")?.as_bool()?,
            })
        });
        all.collect::<Option<Vec<_>>>()
    };
    read().ok_or_else(|| Fault::new(Kind::Unexpected))
}

/// Adları ve yazıları olan küçük istek veya yanıt; giriş yolları bununla konuşur.\
/// A small request or response of names and texts; the sign-in routes speak with it.
///
/// ```
/// use turevia_api::Fields;
///
/// let sent = Fields::new().with("email", "ada@example.com").with("stay", "true");
/// let read = Fields::read(&sent.write()).unwrap();
/// assert_eq!(read.text("email"), "ada@example.com");
/// assert!(read.flag("stay"));
/// assert_eq!(read.text("password"), "");
/// ```
#[derive(Clone, Default, PartialEq, Eq)]
#[must_use]
pub struct Fields(BTreeMap<String, String>);

/// Yalnız adlar görünür; değerler parola olabilir.\
/// Only the names are shown; the values may be a password.
impl fmt::Debug for Fields {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set().entries(self.0.keys()).finish()
    }
}

impl Fields {
    /// Boş istek.\
    /// An empty request.
    pub const fn new() -> Self {
        Self(BTreeMap::new())
    }

    /// Bir ad ve yazı ekler.\
    /// Adds a name and a text.
    pub fn with(mut self, name: impl Into<String>, text: impl Into<String>) -> Self {
        self.0.insert(name.into(), text.into());
        self
    }

    /// Adın yazısı; gönderilmediyse boştur.\
    /// The text of a name; it is empty if it was not sent.
    #[must_use]
    pub fn text(&self, name: &str) -> &str {
        self.0.get(name).map_or("", String::as_str)
    }

    /// Bütün adlar ve yazılar.\
    /// All the names and the texts.
    pub fn iter(&self) -> impl Iterator<Item = (&str, &str)> {
        self.0
            .iter()
            .map(|(name, text)| (name.as_str(), text.as_str()))
    }

    /// Yazı `true` mu?\
    /// Is the text `true`?
    #[must_use]
    pub fn flag(&self, name: &str) -> bool {
        self.text(name) == "true"
    }

    /// Gönderilecek yazı.\
    /// The text to be sent.
    #[must_use]
    pub fn write(&self) -> String {
        let all = self.0.iter();
        let all = all.map(|(name, text)| (name.clone(), Json::from(text.as_str())));
        Json::Object(all.collect::<Map<_, _>>()).to_string()
    }

    /// Gönderilen yazıyı okur. Boş yazı boş istektir.\
    /// Reads the text that was sent. An empty text is an empty request.
    ///
    /// # Errors
    ///
    /// Yazı bu biçimde değilse “geçersiz bilgi” hatası.\
    /// An “invalid input” fault if the text does not have this form.
    pub fn read(body: &str) -> Result<Self, Fault> {
        if body.trim().is_empty() {
            return Ok(Self::new());
        }
        let strange = || Fault::new(Kind::InvalidInput);
        let Ok(Json::Object(all)) = serde_json::from_str(body) else {
            return Err(strange());
        };
        let all = all.into_iter().map(|(name, value)| match value {
            Json::String(text) => Ok((name, text)),
            Json::Bool(on) => Ok((name, on.to_string())),
            _ => Err(strange()),
        });
        all.collect::<Result<_, _>>().map(Self)
    }
}

/// Dış giriş hizmetinden dönen kişinin sayfada bulduğu sonuç.\
/// The result the page finds when the person comes back from an external sign-in service.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Returned {
    /// Girişin sıradaki adımı.\
    /// The next step of signing in.
    Step(SignInStep),
    /// Kimlik hesaba eklendi.\
    /// The identity was added to the account.
    Added,
    /// Giriş olmadı.\
    /// The sign-in failed.
    Failed(Fault),
}

const RETURNED: &str = "sign-in=";

/// Dönüşün sonucunu, sayfa adresinin `#` işaretinden sonra gelen bölümüne yazar.\
/// Writes the result of coming back into the part of the page address after the `#`.
///
/// ```
/// use turevia_api::{Returned, SignInStep, read_returned, write_returned};
///
/// let result = Returned::Step(SignInStep::SetUp { key: "4f1c".to_owned() });
/// let text = write_returned(&result);
/// assert!(text.starts_with("sign-in="));
/// assert_eq!(read_returned(&format!("#{text}")), Some(result));
/// assert_eq!(read_returned("#customers"), None);
/// ```
#[must_use]
pub fn write_returned(result: &Returned) -> String {
    let body = match result {
        Returned::Step(step) => write_step(step),
        Returned::Added => json!({ "step": "added" }).to_string(),
        Returned::Failed(fault) => {
            json!({ "status": status(fault.kind), "fault": write_fault(fault) }).to_string()
        }
    };
    let mut text = RETURNED.to_owned();
    for byte in body.bytes() {
        if byte.is_ascii_alphanumeric() {
            text.push(char::from(byte));
        } else {
            text.push_str(&format!("%{byte:02X}"));
        }
    }
    text
}

/// Sayfa adresinin `#` işaretinden sonraki bölümünü okur; dönüşün sonucu değilse `None`. Anahtar içerdiği için
/// okunduktan sonra adresten silinir.\
/// Reads the part of the page address after the `#`; `None` if it is not the result of coming back. It holds a
/// key, so it is deleted from the address after it is read.
#[must_use]
pub fn read_returned(text: &str) -> Option<Returned> {
    let text = text.strip_prefix('#').unwrap_or(text);
    let body = text.strip_prefix(RETURNED).and_then(plain)?;
    if let Some(step) = step(&body) {
        return Some(Returned::Step(step));
    }
    let strange = || Returned::Failed(Fault::new(Kind::Unexpected));
    let Ok(json) = serde_json::from_str::<Json>(&body) else {
        return Some(strange());
    };
    if json.get("step").and_then(Json::as_str) == Some("added") {
        return Some(Returned::Added);
    }
    let status = json.get("status").and_then(Json::as_u64);
    let status = status.and_then(|one| u16::try_from(one).ok());
    let fault = status.zip(self::text(&json, "fault"));
    Some(fault.map_or_else(strange, |(status, body)| {
        Returned::Failed(read_fault(status, &body, Own::default()))
    }))
}

/// `%` ile yazılmış baytları çözer.\
/// Undoes the bytes written with `%`.
fn plain(text: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text.bytes();
    while let Some(byte) = rest.next() {
        if byte != b'%' {
            bytes.push(byte);
            continue;
        }
        let pair = [rest.next()?, rest.next()?];
        let pair = std::str::from_utf8(&pair).ok()?;
        bytes.push(u8::from_str_radix(pair, 16).ok()?);
    }
    String::from_utf8(bytes).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neden: ekran ile sunucu ayrı ayrı yazılır; biri okuyamazsa giriş yarıda kalır. Nasıl: her adım ve
    /// liste yazılıp geri okunur, bozuk yazılar hata vermelidir.\
    /// Why: the screen and the server are written apart; if one cannot read, signing in stops half-way. How:
    /// every step and list is written and read back, and broken texts must give a fault.
    #[test]
    fn what_the_server_writes_the_screen_reads() {
        let own = |one: &str| one.to_owned();
        let open = |keys| SignInStep::Open(SessionKeys { left: 900, keys });
        for step in [
            open(None),
            open(Some((own("a"), own("b")))),
            SignInStep::Choose {
                key: own("k"),
                tenants: vec![(own("1"), own("Kuzey \"A\""))],
            },
            SignInStep::Second {
                key: own("k"),
                ways: vec![own("sms")],
            },
            SignInStep::SetUp { key: own("k") },
        ] {
            assert_eq!(read_step(&write_step(&step)), Ok(step.clone()));
            assert!(!format!("{step:?}").contains("\"k\""));
        }
        for broken in ["", "{}", r#"{"step":"new"}"#, r#"{"step":"set_up"}"#] {
            assert_eq!(read_step(broken), Err(Fault::new(Kind::Unexpected)));
        }
        for result in [
            Returned::Added,
            Returned::Failed(Fault::new(Kind::WrongSignIn)),
        ] {
            assert_eq!(read_returned(&write_returned(&result)), Some(result));
        }
        let all = vec![SessionInfo {
            id: own("1"),
            device: own("Firefox"),
            address: String::new(),
            seen: 5,
            is_own: true,
        }];
        assert_eq!(read_sessions(&write_sessions(&all)), Ok(all));
        assert!(read_sessions("{}").is_err());
        assert!(Fields::read(r#"{"email": 5}"#).is_err());
    }
}
