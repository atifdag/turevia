//! `turevia-db` için PostgreSQL bağlantısı.\
//! The PostgreSQL connection for `turevia-db`.
//!
//! # Örnek / Example
//! ```no_run
//! use turevia_db::{Address, Options};
//!
//! # async fn start(text: &str) -> Result<(), Box<dyn std::error::Error>> {
//! // `text`, kurulum ayarındaki gizli değerdir: `postgres://shop:parola@db.example.com/shop`.
//! // `text` is the secret value in the setup settings: `postgres://shop:password@db.example.com/shop`.
//! let address = Address::parse(text, turevia_postgres::PORT)?;
//! let db = turevia_postgres::open(&address, Options::default())?;
//! db.check().await?;
//! # Ok(())
//! # }
//! ```

mod value;

use std::collections::HashMap;

use tokio_postgres::config::SslMode;
use tokio_postgres::error::SqlState;
use tokio_postgres::types::ToSql;
use tokio_postgres::{Client, Config, NoTls, Statement};
use turevia_db::{
    Address, Bind, Connection, Db, Dialect, Driver, Error, Options, Result, Type, Value, Wait,
};
use turevia_validation::Kind;

use crate::value::{Raw, Sent, read};

/// PostgreSQL'in alışılmış bağlantı noktası.\
/// The usual port of PostgreSQL.
pub const PORT: u16 = 5432;

/// Veritabanını açar. Bağlantı ilk işte kurulur.\
/// Opens the database. The connection is made with the first work.
///
/// # Errors
///
/// Sertifika dosyası okunamazsa veya `tls` özelliği kapalıyken şifreli bağlantı istenirse.\
/// If the certificate file cannot be read, or an encrypted connection is asked for while the `tls`
/// feature is off.
pub fn open(address: &Address, options: Options) -> Result<Db> {
    let mut config = Config::new();
    config
        .host(&address.host)
        .port(address.port)
        .user(&address.user)
        .password(&address.password)
        .dbname(&address.name)
        .application_name("turevia");
    config.ssl_mode(if address.encrypted {
        SslMode::Require
    } else {
        SslMode::Disable
    });
    let secure = address.encrypted.then(|| secure(address)).transpose()?;
    Ok(Db::new(Postgres { config, secure }, options))
}

#[cfg(feature = "tls")]
type Secure = tokio_postgres_rustls::MakeRustlsConnect;
#[cfg(not(feature = "tls"))]
type Secure = std::convert::Infallible;

#[cfg(feature = "tls")]
fn secure(address: &Address) -> Result<Secure> {
    use rustls::pki_types::CertificateDer;
    use rustls::pki_types::pem::PemObject;

    let failed =
        |error: Box<dyn std::error::Error + Send + Sync>| Error::new(Kind::Unexpected, error);
    let mut roots = rustls::RootCertStore::empty();
    if let Some(file) = &address.certificate {
        let all = CertificateDer::pem_file_iter(file).map_err(|error| failed(error.into()))?;
        for one in all {
            let one = one.map_err(|error| failed(error.into()))?;
            roots.add(one).map_err(|error| failed(error.into()))?;
        }
    } else {
        roots.add_parsable_certificates(rustls_native_certs::load_native_certs().certs);
    }
    let provider = rustls::crypto::aws_lc_rs::default_provider();
    let config = rustls::ClientConfig::builder_with_provider(provider.into())
        .with_safe_default_protocol_versions()
        .map_err(|error| failed(error.into()))?
        .with_root_certificates(roots)
        .with_no_client_auth();
    Ok(Secure::new(config))
}

#[cfg(not(feature = "tls"))]
fn secure(_address: &Address) -> Result<Secure> {
    Err(Error::new(
        Kind::Unexpected,
        "an encrypted connection needs the `tls` feature of turevia-postgres",
    ))
}

struct Postgres {
    config: Config,
    secure: Option<Secure>,
}

impl Driver for Postgres {
    fn dialect(&self) -> &dyn Dialect {
        &Language
    }

    fn connect(&self) -> Wait<'_, Box<dyn Connection>> {
        Box::pin(async move {
            let client = match &self.secure {
                None => {
                    let (client, connection) = self
                        .config
                        .connect(NoTls)
                        .await
                        .map_err(|error| turned(&error, ""))?;
                    tokio::spawn(connection);
                    client
                }
                #[cfg(feature = "tls")]
                Some(secure) => {
                    let (client, connection) = self
                        .config
                        .connect(secure.clone())
                        .await
                        .map_err(|error| turned(&error, ""))?;
                    tokio::spawn(connection);
                    client
                }
                #[cfg(not(feature = "tls"))]
                Some(none) => match *none {},
            };
            // Veritabanının kendi ayarı ne olursa olsun yazı UTF-8'dir ve an dünya saatidir.
            // Whatever the database's own setting is, text is UTF-8 and a moment is in world time.
            let start = "SET client_encoding = 'UTF8'; SET TIME ZONE 'UTC'";
            let started = client.batch_execute(start).await;
            started.map_err(|error| turned(&error, start))?;
            Ok(Box::new(Open {
                client,
                ready: HashMap::new(),
            }) as Box<dyn Connection>)
        })
    }
}

/// Bir bağlantıda hazır tutulan komutların sınırı.\
/// The limit of commands kept ready on one connection.
const READY: usize = 200;

struct Open {
    client: Client,
    /// Sunucunun bir kez okuduğu komutlar; yeniden kullanılınca sorgu hızlanır.\
    /// Commands the server has read once; using them again speeds a query up.
    ready: HashMap<String, Statement>,
}

impl Open {
    async fn ready(&mut self, text: &str) -> Result<Statement> {
        if let Some(ready) = self.ready.get(text) {
            return Ok(ready.clone());
        }
        let made = self.client.prepare(text).await;
        let made = made.map_err(|error| turned(&error, text))?;
        if self.ready.len() >= READY {
            self.ready.clear();
        }
        self.ready.insert(text.to_owned(), made.clone());
        Ok(made)
    }

    async fn say(&mut self, text: &str) -> Result<()> {
        let said = self.client.batch_execute(text).await;
        said.map_err(|error| turned(&error, text))
    }

    async fn ask(&mut self, text: &str, name: &str) -> Result<bool> {
        let row = self.client.query_one(text, &[&key(name)]).await;
        let row = row.map_err(|error| turned(&error, text))?;
        Ok(row.get(0))
    }
}

/// Tek başına çalışma hakkının sayısı (FNV-1a).\
/// The number of the right to work alone (FNV-1a).
fn key(name: &str) -> i64 {
    let start = 0xCBF2_9CE4_8422_2325_u64;
    let all = name.bytes().fold(start, |all, byte| {
        (all ^ u64::from(byte)).wrapping_mul(0x0100_0000_01B3)
    });
    all.cast_signed()
}

fn sent(binds: &[Bind]) -> Vec<Sent<'_>> {
    binds.iter().map(Sent).collect()
}

impl Connection for Open {
    fn run<'a>(&'a mut self, text: &'a str, binds: &'a [Bind]) -> Wait<'a, u64> {
        Box::pin(async move {
            let command = self.ready(text).await?;
            let sent = sent(binds);
            let sent: Vec<&(dyn ToSql + Sync)> = sent.iter().map(|one| one as _).collect();
            let done = self.client.execute(&command, &sent).await;
            done.map_err(|error| turned(&error, text))
        })
    }

    fn read<'a>(
        &'a mut self,
        text: &'a str,
        binds: &'a [Bind],
        kinds: &'a [Type],
    ) -> Wait<'a, Vec<Vec<Value>>> {
        Box::pin(async move {
            let command = self.ready(text).await?;
            let sent = sent(binds);
            let sent: Vec<&(dyn ToSql + Sync)> = sent.iter().map(|one| one as _).collect();
            let rows = self.client.query(&command, &sent).await;
            let rows = rows.map_err(|error| turned(&error, text))?;
            let mut all = Vec::with_capacity(rows.len());
            for row in &rows {
                let mut values = Vec::with_capacity(kinds.len());
                for (at, kind) in kinds.iter().enumerate() {
                    let raw: Option<Raw<'_>> =
                        row.try_get(at).map_err(|error| turned(&error, text))?;
                    let value = raw.map_or(Some(Value::Empty), |raw| read(&raw, *kind));
                    values.push(value.ok_or_else(|| {
                        let text = format!("column {at} does not hold {kind:?}");
                        Error::new(Kind::Unexpected, text)
                    })?);
                }
                all.push(values);
            }
            Ok(all)
        })
    }

    fn begin(&mut self) -> Wait<'_, ()> {
        Box::pin(self.say("BEGIN"))
    }

    fn commit(&mut self) -> Wait<'_, ()> {
        Box::pin(self.say("COMMIT"))
    }

    fn rollback(&mut self) -> Wait<'_, ()> {
        Box::pin(self.say("ROLLBACK"))
    }

    fn lock<'a>(&'a mut self, name: &'a str) -> Wait<'a, bool> {
        Box::pin(self.ask("SELECT pg_try_advisory_lock($1)", name))
    }

    fn unlock<'a>(&'a mut self, name: &'a str) -> Wait<'a, ()> {
        Box::pin(async move {
            let free = self.ask("SELECT pg_advisory_unlock($1)", name).await;
            free.map(|_| ())
        })
    }

    fn is_broken(&self) -> bool {
        self.client.is_closed()
    }
}

/// PostgreSQL'in hatasını ortak türe çevirir. Ayrıntıdaki değerler kişisel bilgi olabildiği için
/// alınmaz.\
/// Turns an error of PostgreSQL into the common kind. The values in its details are not taken,
/// because they can be personal information.
fn turned(error: &tokio_postgres::Error, command: &str) -> Error {
    let Some(found) = error.as_db_error() else {
        let kind = if error.is_closed() || cut_off(error) {
            Kind::Temporary
        } else {
            Kind::Unexpected
        };
        return Error::new(kind, with_causes(error));
    };
    let (code, text) = (
        found.code(),
        format!("{}: {}", found.code().code(), found.message()),
    );
    if *code == SqlState::UNIQUE_VIOLATION {
        let start = format!("uq_{}_", found.table().unwrap_or_default());
        let column = found
            .constraint()
            .and_then(|name| name.strip_prefix(&start));
        let error = Error::new(Kind::AlreadyExists, text);
        return match column {
            Some(column) => error.column(column),
            None => error,
        };
    }
    if *code == SqlState::FOREIGN_KEY_VIOLATION {
        return Error::new(Error::link(command), text);
    }
    // 08: bağlantı, 40: kilitlenen iş, 53: kaynak yok, 57: sunucu durduruluyor, 55P03: kilit.
    // 08: connection, 40: locked work, 53: no resources, 57: the server is stopping, 55P03: a lock.
    let passing = ["08", "40", "53", "57", "55P03"];
    if passing.iter().any(|start| code.code().starts_with(start)) {
        return Error::new(Kind::Temporary, text);
    }
    Error::new(Kind::Unexpected, text)
}

/// Nedeni ağ mı? Tanınmayan sertifika da ağ hatası gibi gelir ama beklemekle düzelmez.\
/// Is the network the reason? An unknown certificate comes like a network error too, but waiting does
/// not put it right.
fn cut_off(error: &dyn std::error::Error) -> bool {
    let causes = std::iter::successors(error.source(), |one| one.source());
    let mut found = causes.filter_map(|one| one.downcast_ref::<std::io::Error>());
    found.any(|one| one.kind() != std::io::ErrorKind::InvalidData)
}

fn with_causes(error: &dyn std::error::Error) -> String {
    let mut text = error.to_string();
    let mut cause = error.source();
    while let Some(one) = cause {
        text = format!("{text}: {one}");
        cause = one.source();
    }
    text
}

/// PostgreSQL'in dili.\
/// The language of PostgreSQL.
struct Language;

impl Dialect for Language {
    fn place(&self, number: usize) -> String {
        format!("${number}")
    }

    fn column(&self, kind: Type) -> String {
        match kind {
            Type::Flag => "boolean".to_owned(),
            Type::Number(0) => "bigint".to_owned(),
            Type::Number(decimals) => format!("numeric(19, {decimals})"),
            // Sıra, veritabanının dil ayarına bağlı kalmaz.
            // The order does not depend on the language setting of the database.
            Type::Text(most) => format!("varchar({most}) COLLATE \"C\""),
            Type::Date => "date".to_owned(),
            Type::Time => "time(0)".to_owned(),
            Type::DateTime => "timestamp(0)".to_owned(),
            Type::Stamp => "timestamptz(3)".to_owned(),
            Type::Id => "uuid".to_owned(),
            Type::Bytes => "bytea".to_owned(),
            _ => "text COLLATE \"C\"".to_owned(),
        }
    }

    fn flag(&self, yes: bool) -> &'static str {
        if yes { "TRUE" } else { "FALSE" }
    }

    fn find(&self, text: &str, sought: &str) -> String {
        format!("strpos({text}, {sought})")
    }

    fn tables(&self, place: &str) -> String {
        format!(
            "SELECT COUNT(*) FROM information_schema.tables \
             WHERE table_schema = current_schema() AND table_name = {place}"
        )
    }

    fn most_binds(&self) -> usize {
        65_535
    }
}
