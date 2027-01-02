//! `turevia-db` için SQL Server bağlantısı.\
//! The SQL Server connection for `turevia-db`.
//!
//! # Örnek / Example
//! ```no_run
//! use turevia_db::{Address, Options};
//!
//! # async fn start(text: &str) -> Result<(), Box<dyn std::error::Error>> {
//! // `text`, kurulum ayarındaki gizli değerdir: `sqlserver://shop:parola@db.example.com/shop`.
//! // `text` is the secret value in the setup settings: `sqlserver://shop:password@db.example.com/shop`.
//! let address = Address::parse(text, turevia_sqlserver::PORT)?;
//! let db = turevia_sqlserver::open(&address, Options::default())?;
//! db.check().await?;
//! # Ok(())
//! # }
//! ```
//!
//! SQL Server metnin sonundaki boşlukları karşılaştırırken saymaz: `"Ada"` ile `"Ada "` aynı sayılır.\
//! SQL Server does not count spaces at the end of a text while comparing: `"Ada"` and `"Ada "` are the
//! same.

mod value;

use tiberius::error::{Error as Failure, TokenError};
use tiberius::{AuthMethod, Client, Config, EncryptionLevel, ToSql};
use tokio::net::TcpStream;
use tokio_util::compat::{Compat, TokioAsyncWriteCompatExt};
use turevia_db::{
    Address, Bind, Connection, Db, Dialect, Driver, Error, Options, Result, Type, Value, Wait,
};
use turevia_validation::Kind;

use crate::value::{Sent, read};

/// SQL Server'ın alışılmış bağlantı noktası.\
/// The usual port of SQL Server.
pub const PORT: u16 = 1433;

/// Veritabanını açar. Bağlantı ilk işte kurulur.\
/// Opens the database. The connection is made with the first work.
///
/// # Errors
///
/// `tls` özelliği kapalıyken şifreli bağlantı istenirse.\
/// If an encrypted connection is asked for while the `tls` feature is off.
pub fn open(address: &Address, options: Options) -> Result<Db> {
    if address.encrypted && !cfg!(feature = "tls") {
        return Err(Error::new(
            Kind::Unexpected,
            "an encrypted connection needs the `tls` feature of turevia-sqlserver",
        ));
    }
    let mut config = Config::new();
    config.host(&address.host);
    config.port(address.port);
    config.database(&address.name);
    config.application_name("turevia");
    config.authentication(AuthMethod::sql_server(&address.user, &address.password));
    config.encryption(if address.encrypted {
        EncryptionLevel::Required
    } else {
        EncryptionLevel::NotSupported
    });
    if let Some(file) = &address.certificate {
        config.trust_cert_ca(file.display());
    }
    Ok(Db::new(SqlServer(config), options))
}

struct SqlServer(Config);

impl SqlServer {
    async fn client(config: Config) -> Result<Client<Compat<TcpStream>>, Failure> {
        let stream = TcpStream::connect(config.get_addr()).await?;
        stream.set_nodelay(true)?;
        Client::connect(config, stream.compat_write()).await
    }
}

/// Bağlantının ayarı sunucunun varsayılanına bırakılmaz: yarıda kalan iş bütünüyle geri alınır, boş
/// değerler ve adlar standarttaki gibi yorumlanır, hata yazıları İngilizce gelir.\
/// The setting of the connection is not left to the default of the server: work that stops halfway is
/// undone as a whole, empty values and names are read as in the standard, error texts come in English.
const START: &str = "SET ANSI_NULLS, ANSI_PADDING, ANSI_WARNINGS, ARITHABORT, \
     CONCAT_NULL_YIELDS_NULL, QUOTED_IDENTIFIER, XACT_ABORT ON; \
     SET NUMERIC_ROUNDABORT, NOCOUNT, IMPLICIT_TRANSACTIONS OFF; SET LANGUAGE us_english";

impl Driver for SqlServer {
    fn dialect(&self) -> &dyn Dialect {
        &Language
    }

    fn connect(&self) -> Wait<'_, Box<dyn Connection>> {
        Box::pin(async move {
            let mut client = Self::client(self.0.clone()).await;
            // Buluttaki sunucu, bağlantıyı asıl makineye yönlendirebilir.
            // A server in the cloud can send the connection on to the real machine.
            if let Err(Failure::Routing { host, port }) = &client {
                let mut config = self.0.clone();
                config.host(host);
                config.port(*port);
                client = Self::client(config).await;
            }
            let client = client.map_err(|error| turned(&error, ""))?;
            let mut open = Open {
                client,
                broken: false,
            };
            open.say(START).await?;
            Ok(Box::new(open) as Box<dyn Connection>)
        })
    }
}

struct Open {
    client: Client<Compat<TcpStream>>,
    broken: bool,
}

impl Open {
    fn failed(&mut self, error: &Failure, command: &str) -> Error {
        // 20 ve üstü düzeydeki hatadan sonra sunucu bağlantıyı kapatır.
        // After an error of level 20 and above the server closes the connection.
        self.broken |= match error {
            Failure::Server(found) => found.class() >= 20,
            _ => true,
        };
        turned(error, command)
    }

    async fn say(&mut self, text: &str) -> Result<()> {
        let said = match self.client.simple_query(text).await {
            Ok(answer) => answer.into_results().await.map(|_| ()),
            Err(error) => Err(error),
        };
        said.map_err(|error| self.failed(&error, text))
    }

    async fn rows(&mut self, text: &str, binds: &[Bind]) -> Result<Vec<tiberius::Row>, Failure> {
        let sent: Vec<Sent<'_>> = binds.iter().map(Sent).collect();
        let sent: Vec<&dyn ToSql> = sent.iter().map(|one| one as _).collect();
        let answer = self.client.query(text, &sent).await?;
        answer.into_first_result().await
    }
}

impl Connection for Open {
    fn run<'a>(&'a mut self, text: &'a str, binds: &'a [Bind]) -> Wait<'a, u64> {
        Box::pin(async move {
            let done = {
                let sent: Vec<Sent<'_>> = binds.iter().map(Sent).collect();
                let sent: Vec<&dyn ToSql> = sent.iter().map(|one| one as _).collect();
                self.client.execute(text, &sent).await
            };
            let done = done.map_err(|error| self.failed(&error, text))?;
            Ok(done.total())
        })
    }

    fn read<'a>(
        &'a mut self,
        text: &'a str,
        binds: &'a [Bind],
        kinds: &'a [Type],
    ) -> Wait<'a, Vec<Vec<Value>>> {
        Box::pin(async move {
            let rows = self.rows(text, binds).await;
            let rows = rows.map_err(|error| self.failed(&error, text))?;
            let mut all = Vec::with_capacity(rows.len());
            for row in &rows {
                let mut values = Vec::with_capacity(kinds.len());
                for (at, kind) in kinds.iter().enumerate() {
                    let found = row.get_column_data(at);
                    let value = found.ok().and_then(|found| read(found, *kind));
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
        Box::pin(self.say("BEGIN TRANSACTION"))
    }

    fn commit(&mut self) -> Wait<'_, ()> {
        Box::pin(self.say("COMMIT TRANSACTION"))
    }

    fn rollback(&mut self) -> Wait<'_, ()> {
        // Hatadan sonra sunucu işi kendisi geri almış olabilir.
        // After an error the server may have undone the work itself.
        Box::pin(self.say("IF @@TRANCOUNT > 0 ROLLBACK TRANSACTION"))
    }

    fn lock<'a>(&'a mut self, name: &'a str) -> Wait<'a, bool> {
        Box::pin(async move {
            let text = "DECLARE @got int; EXEC @got = sp_getapplock @Resource = @P1, \
                 @LockMode = 'Exclusive', @LockOwner = 'Session', @LockTimeout = 0; SELECT @got";
            let name = Bind {
                value: Value::Text(name.to_owned()),
                kind: Type::Text(200),
            };
            let rows = self.read(text, std::slice::from_ref(&name), &[Type::Number(0)]);
            match rows.await?.first().and_then(|row| row.first()) {
                Some(Value::Number(0 | 1)) => Ok(true),
                Some(Value::Number(-1)) => Ok(false),
                _ => Err(Error::new(
                    Kind::Temporary,
                    "the lock could not be asked for",
                )),
            }
        })
    }

    fn unlock<'a>(&'a mut self, name: &'a str) -> Wait<'a, ()> {
        Box::pin(async move {
            let name = Bind {
                value: Value::Text(name.to_owned()),
                kind: Type::Text(200),
            };
            let text = "EXEC sp_releaseapplock @Resource = @P1, @LockOwner = 'Session'";
            self.run(text, std::slice::from_ref(&name))
                .await
                .map(|_| ())
        })
    }

    fn is_broken(&self) -> bool {
        self.broken
    }
}

/// SQL Server'ın hatasını ortak türe çevirir.\
/// Turns an error of SQL Server into the common kind.
fn turned(error: &Failure, command: &str) -> Error {
    let found = match error {
        Failure::Server(found) => found,
        Failure::Io { .. } | Failure::Routing { .. } => {
            return Error::new(Kind::Temporary, error.to_string());
        }
        _ => return Error::new(Kind::Unexpected, error.to_string()),
    };
    let text = plain(found);
    match found.code() {
        // Tek olma kuralı ve tek olan dizin.
        // The rule of being unique and a unique index.
        2627 | 2601 => {
            let error = Error::new(Kind::AlreadyExists, text);
            match unique(found.message()) {
                Some(column) => error.column(column),
                None => error,
            }
        }
        547 => Error::new(Error::link(command), text),
        // Kilitlenen iş, meşgul veya yeniden başlayan sunucu.
        // Locked work, a busy server or one that is starting again.
        1204
        | 1205
        | 1222
        | 3960
        | 4221
        | 6005
        | 10928
        | 10929
        | 17142
        | 40143
        | 40197
        | 40501
        | 40613
        | 49918..=49920 => Error::new(Kind::Temporary, text),
        _ if found.class() >= 20 => Error::new(Kind::Temporary, text),
        _ => Error::new(Kind::Unexpected, text),
    }
}

/// Hatanın numarası ve yazısı; kayıttaki değer kişisel bilgi olabildiği için alınmaz.\
/// The number and the text of an error; the value of the record is not taken, because it can be
/// personal information.
fn plain(found: &TokenError) -> String {
    let mut text = found.message();
    for start in [" The duplicate key value", " Truncated value", " value '"] {
        text = text.split_once(start).map_or(text, |(before, _)| before);
    }
    format!("{}: {text}", found.code())
}

/// Hatadaki `uq_customers_email` adından sütunu çıkarır.\
/// Takes the column out of the name `uq_customers_email` in an error.
fn unique(message: &str) -> Option<&str> {
    let names = || message.split('\'').skip(1).step_by(2);
    let rule = names().find_map(|name| name.strip_prefix("uq_"))?;
    let table = names().find_map(|name| name.rsplit_once('.'))?.1;
    rule.strip_prefix(table)?.strip_prefix('_')
}

/// SQL Server'ın dili.\
/// The language of SQL Server.
struct Language;

impl Dialect for Language {
    fn quote(&self, name: &str) -> String {
        format!("[{name}]")
    }

    fn place(&self, number: usize) -> String {
        format!("@P{number}")
    }

    fn column(&self, kind: Type) -> String {
        // Sıra ve eşitlik, veritabanının dil ayarına bağlı kalmaz. SQL Server bazı harfleri iki sayar.
        // The order and equality do not depend on the language setting of the database. SQL Server
        // counts some letters as two.
        let text = |size: &str| format!("nvarchar({size}) COLLATE Latin1_General_100_BIN2");
        match kind {
            Type::Flag => "bit".to_owned(),
            Type::Number(0) => "bigint".to_owned(),
            Type::Number(decimals) => format!("numeric(19, {decimals})"),
            Type::Text(most @ 1..=2000) => text(&(2 * most).to_string()),
            Type::Date => "date".to_owned(),
            Type::Time => "time(0)".to_owned(),
            Type::DateTime => "datetime2(0)".to_owned(),
            Type::Stamp => "datetime2(3)".to_owned(),
            Type::Id => "binary(16)".to_owned(),
            Type::Bytes => "varbinary(max)".to_owned(),
            _ => text("max"),
        }
    }

    fn text(&self, text: &str) -> String {
        format!("N'{}'", text.replace('\'', "''"))
    }

    fn find(&self, text: &str, sought: &str) -> String {
        format!("CHARINDEX({sought}, {text})")
    }

    fn order(&self, column: &str, down: bool, optional: bool) -> String {
        let way = if down { " DESC" } else { "" };
        if optional {
            format!("CASE WHEN {column} IS NULL THEN 1 ELSE 0 END, {column}{way}")
        } else {
            format!("{column}{way}")
        }
    }

    fn part(&self, skip: &str, take: &str) -> String {
        format!("OFFSET {skip} ROWS FETCH NEXT {take} ROWS ONLY")
    }

    fn count(&self) -> String {
        "COUNT_BIG(*)".to_owned()
    }

    fn add_column(&self) -> &'static str {
        "ADD"
    }

    fn fill_old(&self) -> &'static str {
        " WITH VALUES"
    }

    fn drop_column(&self, table: &str, column: &str, rules: &[String]) -> Vec<String> {
        let rules = rules.iter();
        let rules = rules.map(|rule| format!("ALTER TABLE {table} DROP CONSTRAINT {rule}"));
        let own = format!("ALTER TABLE {table} DROP COLUMN {column}");
        rules.chain([own]).collect()
    }

    fn drop_index(&self, table: &str, index: &str) -> String {
        format!("DROP INDEX {index} ON {table}")
    }

    fn unique_except(&self, optional: &[String]) -> Option<String> {
        let all: Vec<_> = optional
            .iter()
            .map(|one| format!("{one} IS NOT NULL"))
            .collect();
        Some(all.join(" AND "))
    }

    fn tables(&self, place: &str) -> String {
        format!(
            "SELECT COUNT_BIG(*) FROM sys.tables WHERE schema_id = SCHEMA_ID() AND name = {place}"
        )
    }

    fn most_binds(&self) -> usize {
        // Sınır 2100'dür; ikisini komutun kendisi kullanır.
        // The limit is 2100; the command itself uses two of them.
        2098
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neden: hangi alanın tekrar ettiği yalnız hatanın yazısından öğrenilir; yanlış okunursa form
    /// hatayı alanın altında gösteremez. Nasıl: sunucunun iki ayrı yazısından sütun çıkarılır, anahtar
    /// hatasında sütun verilmediğine bakılır.\
    /// Why: which field is repeated is learned only from the text of the error; if it is read wrong
    /// the form cannot show the error under the field. How: the column is taken out of the two
    /// different texts of the server, and a key error must give none.
    #[test]
    fn repeated_column_is_read_from_the_error() {
        let index = "Cannot insert duplicate key row in object 'dbo.order_lines' with unique \
            index 'uq_order_lines_order_id_line'. The duplicate key value is (o'brien).";
        assert_eq!(unique(index), Some("order_id_line"));
        let rule = "Violation of PRIMARY KEY constraint 'pk_orders'. Cannot insert duplicate key \
            in object 'dbo.orders'. The duplicate key value is (1).";
        assert_eq!(unique(rule), None);
    }
}
