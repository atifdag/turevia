use std::collections::VecDeque;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use std::{fmt, io};

use tokio::runtime::{Builder, Runtime};
use tracing::Level;
use tracing::subscriber::{NoSubscriber, with_default};
use turevia_db::{
    Column, Db, Filter, Id, Index, Options, Result, Row, Schema, Select, Stamp, Table, Write,
};
use turevia_validation::Kind;

use crate::{Context, Line, Place};

const ID: Column<Id> = Column::new("id");
const TIME: Column<Stamp> = Column::new("time");
const LEVEL: Column<i64> = Column::new("level");
const PATH: Column<String> = Column::text("path", 200);
const REQUEST: Column<Option<String>> = Column::text("request", 64);
const USER: Column<Option<String>> = Column::text("user_id", 100);
const TENANT: Column<Option<String>> = Column::text("tenant", 100);
const MODULE: Column<Option<String>> = Column::text("module", 100);
const TEXT: Column<String> = Column::long_text("text");
const FIELDS: Column<String> = Column::long_text("fields");
const LINES: Table = Table::new(
    "turevia_log",
    &[
        &ID, &TIME, &LEVEL, &PATH, &REQUEST, &USER, &TENANT, &MODULE, &TEXT, &FIELDS,
    ],
)
.indexes(&[
    Index::on(&["time"]),
    Index::on(&["request"]),
    Index::on(&["user_id", "time"]),
]);

/// Günlük tablosu. Uygulamanın kendi tablolarından ayrı sürümlenir; yöneticinin güncelleme komutunda
/// ikisi de çağrılır.\
/// The table of the log. Its version is separate from the app's own tables; both are called in the
/// update command of the administrator.
///
/// ```
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() {
/// let db = turevia_sqlite::memory();
/// turevia_log::schema().upgrade(&db).await.expect("the table is made");
/// # }
/// ```
#[must_use]
pub fn schema() -> Schema {
    Schema::new("turevia_log", &[&LINES])
}

/// Veritabanına ulaşılamazken bekletilen en çok satır; fazlasında en eskiler bırakılır.\
/// The largest number of lines kept while the database cannot be reached; beyond it the oldest ones
/// are dropped.
const WAITING: usize = 4 * 1024;
/// Eskiyen satırların ne sıklıkla silindiği.\
/// How often old lines are deleted.
const CLEAN: Duration = Duration::from_secs(60 * 60);

/// Günlüğü veritabanına yazar ve eskiyen satırları siler. Tablo [`schema`] ile kurulur. Ulaşılamazsa
/// satırlar bekletilir ve sonraki yazmada yeniden denenir.\
/// Writes the log to the database and deletes old lines. The table is made with [`schema`]. If the
/// database cannot be reached the lines wait and are tried again with the next write.
///
/// Uygulamanın bağlantılarını kullanmaz, kendine bir bağlantı açar; yoğun günlük istekleri
/// bekletmez.\
/// It does not use the connections of the app but opens one of its own; a busy log does not keep
/// requests waiting.
pub struct Database {
    db: Db,
    keep: Duration,
    waiting: VecDeque<Write>,
    /// Yazan işin içinde, ilk yazmada kurulur.\
    /// It is set up with the first write, inside the thread that writes.
    runtime: Option<Runtime>,
    cleaned: Option<Instant>,
}

impl fmt::Debug for Database {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Database")
            .field("keep", &self.keep)
            .field("waiting", &self.waiting.len())
            .finish_non_exhaustive()
    }
}

impl Database {
    /// `keep`, satırların ne kadar saklanacağıdır; kurulum ayarından verilir.\
    /// `keep` is how long the lines are kept; it is given from a setup setting.
    #[must_use]
    pub fn new(db: &Db, keep: Duration) -> Self {
        Self {
            db: db.separate(Options::default().connections(1)),
            keep,
            waiting: VecDeque::new(),
            runtime: None,
            cleaned: None,
        }
    }

    async fn send(&mut self) -> Result<()> {
        let rows: Vec<Write> = self.waiting.iter().cloned().collect();
        let sent = self.db.insert_all(&rows).await;
        // Beklemekle düzelmeyen hatada satırlar tutulmaz; yoksa sonrakiler de yazılamazdı.
        // Lines are not kept after an error that waiting does not put right; otherwise the later ones
        // could not be written either.
        if !matches!(&sent, Err(error) if error.kind() == Kind::Temporary) {
            self.waiting.clear();
        }
        sent?;
        if self.cleaned.is_none_or(|last| last.elapsed() > CLEAN) {
            let old = TIME.less(Stamp::now().before(self.keep));
            self.db.run(&LINES.delete_all(old)).await?;
            self.cleaned = Some(Instant::now());
        }
        Ok(())
    }
}

impl Place for Database {
    fn write(&mut self, lines: &[Line]) -> io::Result<()> {
        self.waiting.extend(lines.iter().map(record));
        let extra = self.waiting.len().saturating_sub(WAITING);
        self.waiting.drain(..extra);
        let runtime = match self.runtime.take() {
            Some(runtime) => runtime,
            None => Builder::new_current_thread().enable_all().build()?,
        };
        // Satırı yazarken çalışan komutun kendisi günlüğe satır eklemez; yoksa yazma hiç bitmezdi.
        // The command that runs while a line is written does not add a line to the log itself;
        // otherwise the writing would never end.
        let sent = with_default(NoSubscriber::new(), || runtime.block_on(self.send()));
        self.runtime = Some(runtime);
        sent.map_err(io::Error::other)
    }
}

/// Uzun değer kesilir, veritabanının kabul etmediği işaret değiştirilir; satır bu yüzden
/// kaybolmaz.\
/// A long value is cut and a sign the database does not accept is replaced; the line is not lost
/// because of them.
fn fit(text: &str, most: usize) -> String {
    let signs = text.chars().take(most);
    signs
        .map(|sign| if sign == '\0' { '\u{FFFD}' } else { sign })
        .collect()
}

fn record(line: &Line) -> Write {
    let context = &line.context;
    let short = |text: &Option<String>, most| text.as_ref().map(|text| fit(text, most));
    let since = line.time.duration_since(UNIX_EPOCH).unwrap_or_default();
    let fields = serde_json::to_string(&line.fields).unwrap_or_default();
    LINES
        .insert()
        .set(&ID, Id::new())
        .set(&TIME, Stamp(i64::try_from(since.as_millis()).unwrap_or(0)))
        .set(&LEVEL, number(line.level))
        .set(&PATH, fit(&line.path, 200))
        .set(&REQUEST, short(&context.request, 64))
        .set(&USER, short(&context.user, 100))
        .set(&TENANT, short(&context.tenant, 100))
        .set(&MODULE, short(&context.module, 100))
        .set(&TEXT, fit(&line.text, usize::MAX))
        .set(&FIELDS, fields)
}

/// Düzeyin saklanan sayısı; önemli olan büyüktür.\
/// The stored number of a level; the more important one is larger.
const fn number(level: Level) -> i64 {
    match level {
        Level::TRACE => 1,
        Level::DEBUG => 2,
        Level::INFO => 3,
        Level::WARN => 4,
        Level::ERROR => 5,
    }
}

fn line(row: &Row) -> Line {
    let level = match row.get(&LEVEL) {
        1 => Level::TRACE,
        2 => Level::DEBUG,
        4 => Level::WARN,
        5 => Level::ERROR,
        _ => Level::INFO,
    };
    let since = Duration::from_millis(row.get(&TIME).0.unsigned_abs());
    Line {
        time: SystemTime::UNIX_EPOCH + since,
        level,
        path: row.get(&PATH),
        context: Context {
            request: row.get(&REQUEST),
            user: row.get(&USER),
            tenant: row.get(&TENANT),
            module: row.get(&MODULE),
        },
        text: row.get(&TEXT),
        fields: serde_json::from_str(&row.get(&FIELDS)).unwrap_or_default(),
    }
}

/// Veritabanındaki günlükte arama. Verilmeyen ölçüte bakılmaz; en yeni satır öndedir.\
/// A search in the log in the database. A measure that is not given is not looked at; the newest line
/// comes first.
///
/// ```no_run
/// # async fn find(db: &turevia_db::Db) -> turevia_db::Result<()> {
/// use turevia_log::{Format, LogSearch};
///
/// // Kullanıcının söylediği hata koduyla bütün satırlar bulunur.
/// // All lines are found with the error code the user tells.
/// let found = LogSearch::new().request("7K3M9QX2V0AB").read(db, 1, 50).await?;
/// for line in found {
///     println!("{}", line.text(Format::Plain));
/// }
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
#[must_use]
pub struct LogSearch(Select);

impl Default for LogSearch {
    fn default() -> Self {
        Self::new()
    }
}

impl LogSearch {
    /// Bütün satırlar.\
    /// All lines.
    pub fn new() -> Self {
        Self(LINES.select().down(&TIME))
    }

    fn and(self, filter: Filter) -> Self {
        Self(self.0.filter(filter))
    }

    /// Bu düzey ve daha önemlileri.\
    /// This level and the more important ones.
    pub fn least(self, level: Level) -> Self {
        self.and(LEVEL.at_least(number(level)))
    }

    /// Bu isteğin satırları; numara küçük harfle yazılsa da bulunur.\
    /// The lines of this request; the number is found even if it is written in small letters.
    pub fn request(self, number: &str) -> Self {
        let number = number.trim();
        self.and(REQUEST.is_one_of([number.to_owned(), number.to_ascii_uppercase()]))
    }

    /// Bu kullanıcının satırları.\
    /// The lines of this user.
    pub fn user(self, user: &str) -> Self {
        self.and(USER.is(user))
    }

    /// Bu kurumun satırları.\
    /// The lines of this organization.
    pub fn tenant(self, tenant: &str) -> Self {
        self.and(TENANT.is(tenant))
    }

    /// Bu bölümün satırları.\
    /// The lines of this part of the app.
    pub fn module(self, module: &str) -> Self {
        self.and(MODULE.is(module))
    }

    /// Bu andan başlayarak.\
    /// Starting from this moment.
    pub fn from(self, time: Stamp) -> Self {
        self.and(TIME.at_least(time))
    }

    /// Bu andan önce.\
    /// Before this moment.
    pub fn until(self, time: Stamp) -> Self {
        self.and(TIME.less(time))
    }

    /// İletisinde bu yazı geçenler; büyük küçük harf ayrılır.\
    /// Those with this text in their message; capitals are told apart.
    pub fn text(self, text: &str) -> Self {
        self.and(TEXT.holds(text))
    }

    /// 1'den başlayan sayfanın satırları.\
    /// The lines of a page, starting from 1.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn read(&self, db: &Db, page: u64, size: u64) -> Result<Vec<Line>> {
        let rows = db.read(&self.0.clone().page(page, size)).await?;
        Ok(rows.iter().map(line).collect())
    }

    /// Bulunan satırların sayısı, en çok `most`.\
    /// The number of lines found, at most `most`.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn count(&self, db: &Db, most: u64) -> Result<u64> {
        db.count_to(&self.0, most).await
    }
}
