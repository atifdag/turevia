use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use tokio::time::timeout;
use tracing::{debug, warn};
use turevia_validation::Kind;

use crate::sql::Script;
use crate::{Connection, Driver, Error, Result, Type, Value, Wait};

/// Bağlantıların sayısı ve süreleri.\
/// The number of connections and their time limits.
///
/// ```
/// use std::time::Duration;
/// use turevia_db::Options;
///
/// let options = Options::default().connections(20).answer_within(Duration::from_secs(10));
/// # let _ = options;
/// ```
#[derive(Debug, Clone, Copy)]
#[must_use]
pub struct Options {
    connections: usize,
    connect: Duration,
    answer: Duration,
    slow: Duration,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            connections: 10,
            connect: Duration::from_secs(5),
            answer: Duration::from_secs(30),
            slow: Duration::from_secs(1),
        }
    }
}

impl Options {
    /// Aynı anda en çok kaç bağlantı açılacağı; varsayılan 10.\
    /// The largest number of connections open at the same time; 10 by default.
    pub const fn connections(mut self, count: usize) -> Self {
        self.connections = if count == 0 { 1 } else { count };
        self
    }

    /// Boş bağlantı için en çok ne kadar bekleneceği; varsayılan 5 saniye.\
    /// How long a free connection is waited for at most; 5 seconds by default.
    pub const fn connect_within(mut self, wait: Duration) -> Self {
        self.connect = wait;
        self
    }

    /// Bir komutun yanıtı için en çok ne kadar bekleneceği; varsayılan 30 saniye.\
    /// How long the answer of a command is waited for at most; 30 seconds by default.
    pub const fn answer_within(mut self, wait: Duration) -> Self {
        self.answer = wait;
        self
    }

    /// Bundan uzun süren komut günlüğe uyarı olarak yazılır; varsayılan 1 saniye.\
    /// A command that takes longer than this is written to the log as a warning; 1 second by default.
    pub const fn slow_after(mut self, time: Duration) -> Self {
        self.slow = time;
        self
    }
}

/// Bu kadar boş duran bağlantı, verilmeden önce yoklanır; ağ onu sessizce kesmiş olabilir.\
/// A connection idle for this long is checked before it is given out; the network may have cut it
/// silently.
const STALE: Duration = Duration::from_secs(30);

struct Idle {
    connection: Box<dyn Connection>,
    since: Instant,
}

pub(crate) struct Pool {
    pub driver: Box<dyn Driver>,
    options: Options,
    gate: Arc<Semaphore>,
    idle: Mutex<Vec<Idle>>,
}

/// Çalıştırılacak iş.\
/// The work to run.
pub(crate) enum Command<'a> {
    Run(&'a Script<'a>),
    Read(&'a Script<'a>, &'a [Type]),
    Begin,
    Commit,
    Rollback,
    Lock(&'a str),
    Unlock(&'a str),
}

pub(crate) enum Reply {
    Count(u64),
    Rows(Vec<Vec<Value>>),
    Free(bool),
}

/// Havuzdan alınmış bağlantı; bırakılınca geri döner.\
/// A connection taken from the pool; it goes back when it is let go.
pub(crate) struct Lease {
    connection: Option<Box<dyn Connection>>,
    pool: Arc<Pool>,
    /// Yanıtı alınmamış iş varsa bağlantı yeniden kullanılmaz.\
    /// If there is work whose answer was not taken the connection is not used again.
    busy: bool,
    /// Havuzdaki yeri; havuzun dışında açılan bağlantıda yoktur ve o bağlantı geri dönmez.\
    /// Its place in the pool; a connection opened outside the pool has none and does not go back.
    permit: Option<OwnedSemaphorePermit>,
}

impl Pool {
    pub fn new(driver: impl Driver, options: Options) -> Arc<Self> {
        let most = driver.most_connections().unwrap_or(usize::MAX);
        let count = options.connections.min(most);
        Arc::new(Self {
            driver: Box::new(driver),
            options,
            gate: Arc::new(Semaphore::new(count)),
            idle: Mutex::default(),
        })
    }

    fn take_idle(&self) -> Option<Idle> {
        let mut idle = self.idle.lock().unwrap_or_else(PoisonError::into_inner);
        idle.pop()
    }

    pub async fn lease(self: &Arc<Self>) -> Result<Lease> {
        let wait = self.options.connect;
        let late = |what: &'static str| move |_| Error::new(Kind::Temporary, what);
        let permit = timeout(wait, Arc::clone(&self.gate).acquire_owned())
            .await
            .map_err(late("no connection became free in time"))?
            .map_err(|error| Error::new(Kind::Unexpected, error))?;
        let mut lease = Lease {
            connection: None,
            pool: Arc::clone(self),
            busy: false,
            permit: Some(permit),
        };
        while let Some(idle) = self.take_idle() {
            lease.connection = Some(idle.connection);
            if idle.since.elapsed() < STALE || lease.answers().await {
                return Ok(lease);
            }
        }
        lease.connection = Some(self.connect().await?);
        Ok(lease)
    }

    async fn connect(&self) -> Result<Box<dyn Connection>> {
        let connection = timeout(self.options.connect, self.driver.connect()).await;
        connection
            .map_err(|_| Error::new(Kind::Temporary, "the database did not answer in time"))?
    }

    pub async fn apart(self: &Arc<Self>) -> Result<Lease> {
        Ok(Lease {
            connection: Some(self.connect().await?),
            pool: Arc::clone(self),
            busy: false,
            permit: None,
        })
    }
}

impl Lease {
    async fn answers(&mut self) -> bool {
        let pool = Arc::clone(&self.pool);
        let mut script = Script::new(pool.driver.dialect());
        script.push("SELECT 1");
        let kinds = [Type::Number(0)];
        self.call(Command::Read(&script, &kinds)).await.is_ok()
    }

    /// Bağlantıyı havuza döndürmeden kapatır.\
    /// Closes the connection without giving it back to the pool.
    pub fn close(&mut self) {
        self.connection = None;
    }

    pub const fn is_busy(&self) -> bool {
        self.busy || self.connection.is_none()
    }

    pub fn pool(&self) -> Arc<Pool> {
        Arc::clone(&self.pool)
    }

    pub async fn call(&mut self, command: Command<'_>) -> Result<Reply> {
        let Some(connection) = self.connection.as_mut() else {
            return Err(Error::new(Kind::Temporary, "the connection is closed"));
        };
        let text = match &command {
            Command::Run(script) | Command::Read(script, _) => script.text.as_str(),
            Command::Begin => "begin",
            Command::Commit => "commit",
            Command::Rollback => "rollback",
            Command::Lock(_) => "lock",
            Command::Unlock(_) => "unlock",
        };
        let work: Wait<'_, Reply> = match command {
            Command::Run(script) => {
                let run = connection.run(&script.text, &script.binds);
                Box::pin(async move { run.await.map(Reply::Count) })
            }
            Command::Read(script, kinds) => {
                let read = connection.read(&script.text, &script.binds, kinds);
                Box::pin(async move { read.await.map(Reply::Rows) })
            }
            Command::Begin => done(connection.begin()),
            Command::Commit => done(connection.commit()),
            Command::Rollback => done(connection.rollback()),
            Command::Lock(name) => {
                let lock = connection.lock(name);
                Box::pin(async move { lock.await.map(Reply::Free) })
            }
            Command::Unlock(name) => done(connection.unlock(name)),
        };
        // İş yarıda bırakılırsa bayrak açık kalır ve bağlantı kapatılır.
        // If the work is dropped halfway the flag stays up and the connection is closed.
        self.busy = true;
        let start = Instant::now();
        let reply = timeout(self.pool.options.answer, work).await;
        let time = start.elapsed();
        let Ok(reply) = reply else {
            warn!(sql = text, ?time, "the database did not answer in time");
            return Err(Error::new(
                Kind::Temporary,
                "the database did not answer in time",
            ));
        };
        self.busy = false;
        if self.connection.as_ref().is_some_and(|one| one.is_broken()) {
            self.connection = None;
        }
        // Değerler günlüğe yazılmaz; yazıda da bulunmazlar.
        // The values are not written to the log; they are not in the text either.
        if time > self.pool.options.slow {
            warn!(sql = text, ?time, "slow query");
        } else {
            debug!(sql = text, ?time, "query");
        }
        reply
    }
}

fn done(work: Wait<'_, ()>) -> Wait<'_, Reply> {
    Box::pin(async move { work.await.map(|()| Reply::Count(0)) })
}

impl Drop for Lease {
    fn drop(&mut self) {
        if let Some(connection) = self.connection.take()
            && !self.busy
            && self.permit.is_some()
        {
            let idle = self.pool.idle.lock();
            idle.unwrap_or_else(PoisonError::into_inner).push(Idle {
                connection,
                since: Instant::now(),
            });
        }
    }
}
