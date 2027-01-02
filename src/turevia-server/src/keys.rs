use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::fmt;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use turevia_db::{Clock, Column, Db, Filter, Index, Result, Schema, Stamp, Table, Work};
use turevia_validation::{Code, Error, Fault, Kind};

const KEY: Column<String> = Column::text("request_key", 200);
const CONTENT: Column<i64> = Column::new("content");
const STARTED: Column<Stamp> = Column::new("started");
const ENDS: Column<Stamp> = Column::new("ends");
const STATUS: Column<Option<i64>> = Column::new("status");
const BODY: Column<Option<String>> = Column::long_text("body");
const KEYS: Table = Table::new(
    "turevia_request_keys",
    &[&KEY, &CONTENT, &STARTED, &ENDS, &STATUS, &BODY],
)
.indexes(&[Index::on(&["ends"])]);

/// İstek anahtarlarının tablosu. Uygulamanın kendi tablolarından ayrı sürümlenir; güncelleme
/// komutunda ikisi de çağrılır. Yalnız [`Keys::database`] kullanılıyorsa gerekir.\
/// The table of the request keys. Its version is separate from the app's own tables; both are called
/// in the update command. It is needed only if [`Keys::database`] is used.
#[must_use]
pub fn schema() -> Schema {
    Schema::new("turevia_request_keys", &[&KEYS])
}

/// İşin bitmeden kaldığına karar vermek için beklenen süre: sunucu iş sırasında kapanmış olabilir.\
/// The time waited before deciding that the work was left unfinished: the server may have closed
/// during it.
const LEFT: Duration = Duration::from_secs(2 * 60);
/// Süresi dolan anahtarların kaç istekte bir silindiği.\
/// After how many requests the keys whose time is over are deleted.
const CLEAN: u32 = 100;

/// İlk isteğe verilen ve saklanan yanıt.\
/// The response given to the first request and kept.
#[derive(Clone, PartialEq, Eq)]
pub struct Reply {
    /// Durum sayısı.\
    /// The status number.
    pub status: u16,
    /// Yanıtın yazısı.\
    /// The text of the response.
    pub body: String,
}

/// Yanıtta kişisel bilgi olabilir; hata ayıklama çıktısına yalnız durum sayısı girer.\
/// The response may hold personal information; only the status number is in the debug output.
impl fmt::Debug for Reply {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Reply")
            .field("status", &self.status)
            .finish_non_exhaustive()
    }
}

/// Aynı anahtarla gelen isteğe ne yapılacağı.\
/// What to do with a request that carries the same key.
#[derive(Debug)]
pub enum Turn {
    /// İlk kez geldi: iş yapılır, yanıtı [`Slot::finish`] ile saklanır.\
    /// It came for the first time: the work is done and its response is kept with [`Slot::finish`].
    New(Slot),
    /// Daha önce yapıldı: bu yanıt verilir, iş yinelenmez.\
    /// It was done before: this response is given and the work is not repeated.
    Done(Reply),
    /// Yapılamaz: ilk istek sürüyor veya anahtar başka bir istekte kullanıldı.\
    /// It cannot be done: the first request is still running, or the key was used in another request.
    Refused(Fault),
}

/// Yeniden gönderilen kayıt isteğini ikinci kez işlememek için istek anahtarlarını tutar. Bağlantı
/// yanıt gelmeden koparsa ekran aynı anahtarla yeniden gönderir ve ilk yanıtı alır.\
/// Keeps request keys so that a save request sent again is not done a second time. If the connection
/// drops before the response comes, the screen sends it again with the same key and gets the first
/// response.
///
/// ```
/// use std::time::Duration;
/// use turevia_server::{Keys, Reply, Turn};
///
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() -> turevia_db::Result<()> {
/// let keys = Keys::memory(Duration::from_secs(24 * 60 * 60));
/// let key = "01J8ZK3V9QWX7M2N4P5R6T8Y";
///
/// // İlk istek: kayıt eklenir ve yanıtı saklanır.
/// // The first request: the record is added and its response is kept.
/// let Turn::New(slot) = keys.take("user-7", key, "{\"name\":\"Ada\"}").await? else {
///     unreachable!("ilk kez geldi");
/// };
/// slot.finish(&Reply { status: 201, body: "{\"id\":\"41\"}".to_owned() }).await?;
///
/// // Aynı istek yeniden geldi: kayıt eklenmez, ilk yanıt döner.
/// // The same request came again: no record is added and the first response comes back.
/// let again = keys.take("user-7", key, "{\"name\":\"Ada\"}").await?;
/// assert!(matches!(again, Turn::Done(reply) if reply.body.contains("41")));
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct Keys(Arc<Inner>);

#[derive(Debug)]
struct Inner {
    place: Place,
    keep: Duration,
    clock: Clock,
    taken: AtomicU32,
}

#[derive(Debug)]
enum Place {
    Memory(Mutex<HashMap<String, Kept>>),
    Database(Db),
}

/// Bir anahtarın saklanan kaydı.\
/// The kept record of a key.
#[derive(Debug, Clone)]
struct Kept {
    content: i64,
    started: Stamp,
    ends: Stamp,
    reply: Option<Reply>,
}

impl Keys {
    /// Anahtarları bellekte tutar. Tek sunucu için yeter; sunucu yeniden açılınca unutulurlar.\
    /// Keeps the keys in memory. Enough for a single server; they are forgotten when the server
    /// starts again.
    #[must_use]
    pub fn memory(keep: Duration) -> Self {
        Self::new(Place::Memory(Mutex::default()), keep)
    }

    /// Anahtarları veritabanında tutar; birden çok sunucu aynı anahtarları görür. Tablo
    /// [`schema`] ile kurulur.\
    /// Keeps the keys in the database; several servers see the same keys. The table is made with
    /// [`schema`].
    #[must_use]
    pub fn database(db: &Db, keep: Duration) -> Self {
        Self::new(Place::Database(db.clone()), keep)
    }

    fn new(place: Place, keep: Duration) -> Self {
        Self(Arc::new(Inner {
            place,
            keep,
            clock: Clock::system(),
            taken: AtomicU32::new(0),
        }))
    }

    /// Saati değiştirir; sınamada elle ilerletilen saat verilir.\
    /// Changes the clock; in a test a clock moved by hand is given.
    ///
    /// # Panics
    ///
    /// Anahtarlar kopyalandıktan sonra çağrılırsa durur.\
    /// Stops if it is called after the keys were copied.
    #[must_use]
    pub fn with_clock(mut self, clock: Clock) -> Self {
        let inner = Arc::get_mut(&mut self.0).expect("saat, kopyalamadan önce verilir");
        inner.clock = clock;
        self
    }

    /// Anahtarı alır. `owner` isteği göndereni ayırır, örneğin kullanıcının kısa adıdır: biri ötekinin
    /// anahtarını bilse de yanıtını göremez. `content` isteğin yazısıdır; aynı anahtar başka içerikle
    /// gelirse reddedilir.\
    /// Takes the key. `owner` tells apart who sent the request, for example the short name of the
    /// user: even if someone knows another's key they cannot see the response. `content` is the text
    /// of the request; the same key with other content is refused.
    ///
    /// # Errors
    ///
    /// Veritabanı yanıt vermezse.\
    /// If the database does not answer.
    pub async fn take(&self, owner: &str, key: &str, content: &str) -> Result<Turn> {
        let valid = |sign: u8| sign.is_ascii_alphanumeric() || sign == b'-' || sign == b'_';
        if !(16..=64).contains(&key.len()) || !key.bytes().all(valid) || owner.len() > 120 {
            return Ok(Turn::Refused(refused()));
        }
        let (name, now) = (format!("{key} {owner}"), self.0.clock.now());
        let new = Kept {
            content: mark(content),
            started: now,
            ends: now.after(self.0.keep),
            reply: None,
        };
        let cleans = self.0.taken.fetch_add(1, Ordering::Relaxed) % CLEAN == CLEAN - 1;
        let old = match &self.0.place {
            Place::Memory(all) => memory(&mut lock(all), &name, &new, now, cleans),
            Place::Database(db) => database(db, &name, &new, now, cleans).await?,
        };
        Ok(match old {
            None => Turn::New(Slot {
                keys: self.clone(),
                name,
                started: now,
                open: true,
            }),
            Some(old) if old.content != new.content => Turn::Refused(refused()),
            Some(Kept { reply, .. }) => match reply {
                Some(reply) => Turn::Done(reply),
                None => {
                    let fault = Fault::new(Kind::Temporary);
                    Turn::Refused(fault.wait(Duration::from_secs(1)))
                }
            },
        })
    }
}

fn refused() -> Fault {
    Fault::new(Kind::InvalidInput).field("request_key", Error::new(Code::NotAccepted))
}

fn lock(all: &Mutex<HashMap<String, Kept>>) -> MutexGuard<'_, HashMap<String, Kept>> {
    all.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Kept {
    /// Kayıt artık sayılmaz mı: süresi dolmuş veya işi yarıda kalmış?\
    /// Does the record no longer count: is its time over or was its work left unfinished?
    fn is_over(&self, now: Stamp) -> bool {
        self.ends <= now || (self.reply.is_none() && self.started.after(LEFT) <= now)
    }
}

/// Anahtarı alır; daha önce alınmışsa kaydını verir.\
/// Takes the key; gives its record if it was taken before.
fn memory(
    all: &mut HashMap<String, Kept>,
    name: &str,
    new: &Kept,
    now: Stamp,
    cleans: bool,
) -> Option<Kept> {
    if cleans {
        all.retain(|_, kept| !kept.is_over(now));
    }
    match all.entry(name.to_owned()) {
        Entry::Occupied(old) if !old.get().is_over(now) => Some(old.get().clone()),
        Entry::Occupied(mut old) => {
            old.insert(new.clone());
            None
        }
        Entry::Vacant(place) => {
            place.insert(new.clone());
            None
        }
    }
}

async fn database(
    db: &Db,
    name: &str,
    new: &Kept,
    now: Stamp,
    cleans: bool,
) -> Result<Option<Kept>> {
    if cleans {
        db.run(&KEYS.delete_all(ENDS.at_most(now))).await?;
    }
    // Aynı anda gelen iki istekten yalnız biri ekleyebilir; öteki kaydı okur. Okurken kayıt silinmişse
    // baştan denenir.
    // Of two requests that come at once only one can add; the other reads the record. If the record was
    // deleted meanwhile, it is tried from the start.
    for _ in 0..5 {
        let add = KEYS
            .insert()
            .set(&KEY, name)
            .set(&CONTENT, new.content)
            .set(&STARTED, new.started)
            .set(&ENDS, new.ends);
        match db.run(&add).await {
            Ok(_) => return Ok(None),
            Err(error) if error.kind() == Kind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
        let Some(row) = db.first(&KEYS.select().filter(KEY.is(name))).await? else {
            continue;
        };
        let status = row.get(&STATUS).and_then(|one| u16::try_from(one).ok());
        let old = Kept {
            content: row.get(&CONTENT),
            started: row.get(&STARTED),
            ends: row.get(&ENDS),
            reply: status.map(|status| Reply {
                status,
                body: row.get(&BODY).unwrap_or_default(),
            }),
        };
        if !old.is_over(now) {
            return Ok(Some(old));
        }
        db.run(&KEYS.delete_all(held(name, old.started))).await?;
    }
    let text = "istek anahtarı alınamadı";
    Err(turevia_db::Error::new(Kind::Temporary, text))
}

/// Anahtarın bu istek tarafından alınmış kaydı.\
/// The record of the key that was taken by this request.
fn held(name: &str, started: Stamp) -> Filter {
    KEY.is(name).and(STARTED.is(started))
}

/// İçeriğin kısa işareti (FNV-1a). Yalnız yanlışlıkla başka istekte kullanılan anahtarı bulur;
/// güvenlik için değildir.\
/// A short mark of the content (FNV-1a). It only finds a key used in another request by mistake; it is
/// not for security.
fn mark(content: &str) -> i64 {
    let mark = content
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325_u64, |mark, one| {
            (mark ^ u64::from(one)).wrapping_mul(0x0100_0000_01b3)
        });
    mark.cast_signed()
}

/// İlk isteğin yeri. Yanıt saklanmadan bırakılırsa anahtar boşalır ve istek yeniden denenebilir.\
/// The place of the first request. If it is let go without keeping a response the key becomes free and
/// the request can be tried again.
#[must_use = "iş bitince yanıt saklanır"]
#[derive(Debug)]
pub struct Slot {
    keys: Keys,
    name: String,
    started: Stamp,
    open: bool,
}

impl Slot {
    /// Yanıtı saklar. Geçici hatanın yanıtını saklamayın; `Slot` bırakılınca istek yeniden
    /// denenebilir.\
    /// Keeps the response. Do not keep the response of a temporary fault; when the `Slot` is let go
    /// the request can be tried again.
    ///
    /// # Errors
    ///
    /// Veritabanı yanıt vermezse.\
    /// If the database does not answer.
    pub async fn finish(mut self, reply: &Reply) -> Result<()> {
        match &self.keys.0.place {
            Place::Memory(_) => self.remember(reply),
            Place::Database(db) => drop(db.run(&self.write(reply)).await?),
        }
        self.open = false;
        Ok(())
    }

    /// Yanıtı, kaydın eklendiği işlemin içinde saklar ve işlemi bitirir: ikisi birlikte kalıcı olur.
    /// Sunucu tam o anda kapansa bile kayıt ikinci kez eklenmez. Anahtarlar bellekteyse yanıt, işlem
    /// bittikten sonra saklanır.\
    /// Keeps the response inside the transaction that adds the record and ends the transaction: both
    /// last together. Even if the server closes right then, the record is not added a second time. If
    /// the keys are in memory the response is kept after the transaction ends.
    ///
    /// # Errors
    ///
    /// Veritabanı yanıt vermezse veya iş çok uzun sürdüğü için anahtarı başka istek aldıysa; o zaman
    /// işlem geri alınır.\
    /// If the database does not answer, or if another request took the key because the work lasted
    /// too long; the transaction is then undone.
    pub async fn commit(mut self, mut work: Work, reply: &Reply) -> Result<()> {
        if let Place::Database(_) = &self.keys.0.place
            && work.run(&self.write(reply)).await? == 0
        {
            let text = "istek anahtarını başka istek aldı";
            return Err(turevia_db::Error::new(Kind::Temporary, text));
        }
        work.commit().await?;
        self.remember(reply);
        self.open = false;
        Ok(())
    }

    fn write(&self, reply: &Reply) -> turevia_db::Write {
        KEYS.update_all(held(&self.name, self.started))
            .set(&STATUS, i64::from(reply.status))
            .set(&BODY, reply.body.clone())
    }

    fn remember(&self, reply: &Reply) {
        if let Place::Memory(all) = &self.keys.0.place
            && let Some(kept) = lock(all).get_mut(&self.name)
            && kept.started == self.started
        {
            kept.reply = Some(reply.clone());
        }
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        if !self.open {
            return;
        }
        match &self.keys.0.place {
            Place::Memory(all) => {
                let mut all = lock(all);
                if all
                    .get(&self.name)
                    .is_some_and(|kept| kept.started == self.started)
                {
                    all.remove(&self.name);
                }
            }
            Place::Database(db) => {
                // Silinemezse anahtar kısa süre sonra kendiliğinden boşalır.
                // If it cannot be deleted, the key becomes free by itself a short time later.
                let (db, filter) = (db.clone(), held(&self.name, self.started));
                if let Ok(runtime) = tokio::runtime::Handle::try_current() {
                    let free = KEYS.delete_all(filter.and(STATUS.is_empty()));
                    drop(runtime.spawn(async move { db.run(&free).await }));
                }
            }
        }
    }
}
