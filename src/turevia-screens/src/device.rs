//! Açık oturumların cihazları.\
//! The devices of open sessions.

use turevia_locale::DateTime;

/// Kişinin girdiği bir cihaz; açık oturumlar listesinin satırıdır.\
/// A device the person is signed in on; it is a row of the list of open sessions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignedDevice {
    /// Oturumun numarası.\
    /// The number of the session.
    pub id: String,
    /// Cihazın adı; [`device_name`] hazırlar. Boşsa “tanınmayan cihaz” yazar.\
    /// The name of the device; [`device_name`] prepares it. If it is empty “unknown device” is written.
    pub name: String,
    /// Telefon veya tablet mi?\
    /// Is it a phone or a tablet?
    pub is_phone: bool,
    /// Bağlandığı adres.\
    /// The address it connects from.
    pub address: String,
    /// Son kullanıldığı an, kişinin saatiyle.\
    /// When it was last used, in the time of the person.
    pub seen: Option<DateTime>,
    /// Listeye bakılan cihaz mı?\
    /// Is it the device the list is seen on?
    pub is_own: bool,
}

/// Tarayıcının gönderdiği uzun yazıdan okunur bir ad çıkarır. Uygulamanın kendi yazdığı kısa ad olduğu gibi
/// kalır, tanınmayan yazı boş döner.\
/// Makes a readable name out of the long text a browser sends. A short name written by the app itself stays as
/// it is and a text that is not recognized gives an empty one.
///
/// ```
/// use turevia_screens::device_name;
///
/// let text = "Mozilla/5.0 (X11; Linux x86_64; rv:140.0) Gecko/20100101 Firefox/140.0";
/// assert_eq!(device_name(text), "Firefox, Linux");
/// assert_eq!(device_name("Kiosk 7"), "Kiosk 7");
/// assert_eq!(device_name("Mozilla/5.0 (compatible)"), "");
/// ```
#[must_use]
pub fn device_name(text: &str) -> String {
    let text = text.trim();
    if !text.starts_with("Mozilla/") {
        return text.chars().take(60).collect();
    }
    // Sıra önemlidir: Edge ve Opera kendini Chrome, Chrome kendini Safari diye de tanıtır.
    // The order matters: Edge and Opera also call themselves Chrome, and Chrome calls itself Safari.
    let browser = [
        ("Edg", "Edge"),
        ("OPR/", "Opera"),
        ("SamsungBrowser/", "Samsung Internet"),
        ("FxiOS/", "Firefox"),
        ("Firefox/", "Firefox"),
        ("CriOS/", "Chrome"),
        ("Chrome/", "Chrome"),
        ("Safari/", "Safari"),
    ];
    let system = [
        ("iPhone", "iPhone"),
        ("iPad", "iPad"),
        ("Android", "Android"),
        ("Windows", "Windows"),
        ("Mac OS X", "macOS"),
        ("CrOS", "ChromeOS"),
        ("Linux", "Linux"),
    ];
    let find = |all: &[(&str, &'static str)]| {
        let found = all.iter().find(|(sign, _)| text.contains(sign));
        found.map(|(_, name)| *name)
    };
    let parts = [find(&browser), find(&system)];
    parts.into_iter().flatten().collect::<Vec<_>>().join(", ")
}

/// Yazı bir telefonu veya tableti mi anlatıyor?\
/// Does the text describe a phone or a tablet?
///
/// ```
/// use turevia_screens::is_phone;
///
/// assert!(is_phone("Mozilla/5.0 (iPhone; CPU iPhone OS 26_0 like Mac OS X)"));
/// assert!(!is_phone("Mozilla/5.0 (Windows NT 10.0; Win64; x64)"));
/// ```
#[must_use]
pub fn is_phone(text: &str) -> bool {
    ["iPhone", "iPad", "Android"]
        .iter()
        .any(|sign| text.contains(sign))
}

/// İkinci adımın kodu nasıl gelir?\
/// How does the code of the second step come?
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CodeWay {
    /// Doğrulama uygulamasında görünür.\
    /// It is seen in the authenticator app.
    App,
    /// Telefona ileti olarak gelir.\
    /// It comes to the phone as a message.
    Sms,
    /// E-postayla gelir.\
    /// It comes by email.
    Email,
}

impl CodeWay {
    /// Sunucuyla konuşurken kullanılan kısa ad.\
    /// The short name used while speaking with the server.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::App => "authenticator",
            Self::Sms => "sms",
            Self::Email => "email",
        }
    }

    /// Kısa adın yolu.\
    /// The way of a short name.
    ///
    /// ```
    /// use turevia_screens::CodeWay;
    ///
    /// assert_eq!(CodeWay::from_id("sms"), Some(CodeWay::Sms));
    /// assert_eq!(CodeWay::from_id("letter"), None);
    /// ```
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        let all = [Self::App, Self::Sms, Self::Email];
        all.into_iter().find(|way| way.id() == id)
    }

    /// Kod gönderilerek mi gelir? Öyleyse ekran kodu istetir ve yeniden gönderme düğmesini gösterir.\
    /// Is the code sent? If so the screen has it asked for and shows the button to send it again.
    #[must_use]
    pub const fn is_sent(self) -> bool {
        !matches!(self, Self::App)
    }
}
