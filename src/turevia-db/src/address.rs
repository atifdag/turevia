use std::fmt;
use std::path::PathBuf;

/// Veritabanının adresi: `postgres://kullanıcı:parola@sunucu:5432/shop`. Parola, adresin yazımında
/// görünmez.\
/// The address of a database: `postgres://user:password@host:5432/shop`. The password is not seen
/// when the address is written.
///
/// Parolada `@`, `/`, `?`, `#` veya `%` varsa `%40` gibi yazılır. Sondaki `?tls=off` şifreli bağlantıyı
/// kapatır; verilmezse yalnız aynı bilgisayardaki sunucuya şifresiz bağlanılır. `?ca=/yol/kok.pem`,
/// kurumun kendi sertifikasını tanıtır.\
/// If the password has `@`, `/`, `?`, `#` or `%` in it they are written like `%40`. `?tls=off` at the
/// end turns the encrypted connection off; if it is not given, only a server on the same computer is
/// connected to without encryption. `?ca=/path/root.pem` introduces the organization's own
/// certificate.
///
/// ```
/// use turevia_db::Address;
///
/// let address = Address::parse("postgres://shop:p%40ss@db.example.com/shop", 5432).unwrap();
/// assert_eq!((address.host.as_str(), address.port), ("db.example.com", 5432));
/// assert_eq!(address.password, "p@ss");
/// assert!(address.encrypted);
/// assert!(!format!("{address:?}").contains("p@ss"));
/// ```
#[derive(Clone, PartialEq, Eq)]
pub struct Address {
    /// Sunucu.\
    /// The server.
    pub host: String,
    /// Bağlantı noktası.\
    /// The port.
    pub port: u16,
    /// Veritabanının adı.\
    /// The name of the database.
    pub name: String,
    /// Kullanıcı.\
    /// The user.
    pub user: String,
    /// Parola.\
    /// The password.
    pub password: String,
    /// Bağlantı şifreli mi?\
    /// Is the connection encrypted?
    pub encrypted: bool,
    /// Kurumun kendi kök sertifikasının dosyası.\
    /// The file of the organization's own root certificate.
    pub certificate: Option<PathBuf>,
}

impl fmt::Debug for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            host,
            port,
            name,
            user,
            ..
        } = self;
        write!(f, "{user}:***@{host}:{port}/{name}")
    }
}

/// Adres okunamadı. Adresin kendisini taşımaz, çünkü içinde parola bulunabilir.\
/// The address could not be read. It does not carry the address itself, because it may hold a
/// password.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParseAddressError;

impl fmt::Display for ParseAddressError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("the database address must look like type://user:password@host:port/name")
    }
}

impl std::error::Error for ParseAddressError {}

impl Address {
    /// Adresi okur; bağlantı noktası yazılmadıysa `port` kullanılır.\
    /// Reads an address; `port` is used if the port is not written.
    ///
    /// # Errors
    ///
    /// Adres bu biçimde değilse.\
    /// If the address is not in this form.
    pub fn parse(text: &str, port: u16) -> Result<Self, ParseAddressError> {
        Self::split(text, port).ok_or(ParseAddressError)
    }

    fn split(text: &str, port: u16) -> Option<Self> {
        let (_, rest) = text.trim().split_once("://")?;
        let (rest, query) = rest.split_once('?').unwrap_or((rest, ""));
        let (rest, name) = rest.split_once('/')?;
        let (account, server) = rest.rsplit_once('@')?;
        let (user, password) = account.split_once(':').unwrap_or((account, ""));
        // Köşeli ayraç içindeki `[::1]` adresinin kendi iki noktaları vardır.
        // An address such as `[::1]` in square brackets has colons of its own.
        let end = server.rfind(']').map_or(0, |at| at + 1);
        let (host, port) = match server[end..].split_once(':') {
            Some((before, port)) => (&server[..end + before.len()], port.parse().ok()?),
            None => (server, port),
        };
        let host = host
            .trim_start_matches('[')
            .trim_end_matches(']')
            .to_owned();
        let mut all = Self {
            encrypted: !matches!(host.as_str(), "localhost" | "127.0.0.1" | "::1"),
            host,
            port,
            name: plain(name)?,
            user: plain(user)?,
            password: plain(password)?,
            certificate: None,
        };
        for pair in query.split('&').filter(|pair| !pair.is_empty()) {
            match pair.split_once('=')? {
                ("tls", "on") => all.encrypted = true,
                ("tls", "off") => all.encrypted = false,
                ("ca", file) => all.certificate = Some(plain(file)?.into()),
                _ => return None,
            }
        }
        let whole = !(all.host.is_empty() || all.name.is_empty() || all.user.is_empty());
        whole.then_some(all)
    }
}

/// `%40` gibi yazılan işaretleri açar.\
/// Opens signs written like `%40`.
fn plain(text: &str) -> Option<String> {
    let mut all = Vec::with_capacity(text.len());
    let mut signs = text.bytes();
    while let Some(sign) = signs.next() {
        if sign == b'%' {
            let pair = [signs.next()?, signs.next()?];
            let pair = std::str::from_utf8(&pair).ok()?;
            all.push(u8::from_str_radix(pair, 16).ok()?);
        } else {
            all.push(sign);
        }
    }
    String::from_utf8(all).ok()
}
