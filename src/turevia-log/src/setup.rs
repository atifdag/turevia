use std::sync::atomic::AtomicU64;
use std::sync::mpsc::{SyncSender, sync_channel};
use std::sync::{Arc, PoisonError, RwLock};
use std::{error, fmt, panic, thread};

use tracing::Subscriber;
use tracing_subscriber::layer::SubscriberExt;

use crate::collect::Collect;
use crate::mask::Masks;
use crate::worker::{self, Message};
use crate::{Levels, Place};

/// Yazılmayı bekleyebilen en çok satır.\
/// The largest number of lines that can wait to be written.
const ROOM: usize = 8 * 1024;

/// Günlüğün kuruluşu: düzey, gizlenecek adlar ve yazılacak yerler.\
/// The setup of the log: the level, the names to hide and the places to write to.
pub struct Setup {
    levels: Levels,
    masks: Masks,
    places: Vec<Box<dyn Place>>,
}

impl fmt::Debug for Setup {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Setup")
            .field("levels", &self.levels)
            .field("places", &self.places.len())
            .finish_non_exhaustive()
    }
}

impl Setup {
    /// Verilen düzeyle başlar.\
    /// Starts with the given level.
    #[must_use]
    pub fn new(levels: Levels) -> Self {
        Self {
            levels,
            masks: Masks::default(),
            places: Vec::new(),
        }
    }

    /// Bir yer ekler; her satır bütün yerlere yazılır.\
    /// Adds a place; every line is written to all places.
    #[must_use]
    pub fn to(mut self, place: impl Place) -> Self {
        self.places.push(Box::new(place));
        self
    }

    /// Değeri günlüğe yazılmayacak adlar ekler. Parola, anahtar, kart ve kimlik numarası gibi
    /// bilinen adlar zaten yıldızlanır; burada uygulamanın kendi gizli alanları verilir.\
    /// Adds names whose values are not to be written to the log. Known names such as password, key,
    /// card and identity number are masked already; the app's own secret fields are given here.
    #[must_use]
    pub fn hide<N: Into<String>>(mut self, names: impl IntoIterator<Item = N>) -> Self {
        self.masks.add(names.into_iter().map(Into::into));
        self
    }

    /// Günlüğü bütün uygulama için başlatır. Beklenmeyen hatayla duran iş de günlüğe yazılır.\
    /// Starts the log for the whole app. Work that stops with an unexpected error is written to the
    /// log too.
    ///
    /// # Errors
    ///
    /// Uygulamada bir günlük zaten başlatılmışsa [`AlreadyStarted`].\
    /// [`AlreadyStarted`] if a log has already been started in the app.
    pub fn start(self) -> Result<Log, AlreadyStarted> {
        let (subscriber, log) = self.build();
        tracing::subscriber::set_global_default(subscriber).map_err(|_| AlreadyStarted)?;
        let before = panic::take_hook();
        panic::set_hook(Box::new(move |info| {
            let text = info.payload_as_str().unwrap_or_default();
            let place = info.location().map(ToString::to_string).unwrap_or_default();
            tracing::error!(place, "panic: {text}");
            before(info);
        }));
        Ok(log)
    }

    /// Günlüğü başlatmadan verir; sınamada `tracing::subscriber::with_default` ile kullanılır.\
    /// Gives the log without starting it; it is used in tests with
    /// `tracing::subscriber::with_default`.
    pub fn build(self) -> (impl Subscriber + Send + Sync + use<>, Log) {
        let (send, messages) = sync_channel(ROOM);
        let levels = Arc::new(RwLock::new(self.levels));
        let lost = Arc::new(AtomicU64::new(0));
        let collect = Collect {
            levels: Arc::clone(&levels),
            masks: self.masks,
            send: send.clone(),
            lost: Arc::clone(&lost),
        };
        let places = self.places;
        thread::spawn(move || worker::run(&messages, places, &lost));
        let log = Log { levels, send };
        (tracing_subscriber::registry().with(collect), log)
    }
}

/// Çalışan günlük. Bırakılınca bekleyen satırlar yazılır; bu yüzden uygulama kapanana kadar
/// tutulur.\
/// The running log. When it is dropped the waiting lines are written; so it is kept until the app
/// closes.
#[derive(Debug)]
#[must_use]
pub struct Log {
    levels: Arc<RwLock<Levels>>,
    send: SyncSender<Message>,
}

impl Log {
    /// Uygulamayı durdurmadan düzeyi değiştirir.\
    /// Changes the level without stopping the app.
    pub fn set_levels(&self, levels: Levels) {
        *self.levels.write().unwrap_or_else(PoisonError::into_inner) = levels;
        // Her satırın yazılıp yazılmayacağı bir kez hesaplanıp saklanır; yeniden hesaplanmalıdır.
        // Whether each line is written is worked out once and kept; it must be worked out again.
        tracing::callsite::rebuild_interest_cache();
    }

    /// Geçerli düzey.\
    /// The current level.
    #[must_use]
    pub fn levels(&self) -> Levels {
        let levels = self.levels.read().unwrap_or_else(PoisonError::into_inner);
        levels.clone()
    }

    /// O ana kadarki satırlar yazılana kadar bekler, en çok beş saniye.\
    /// Waits until the lines so far are written, at most five seconds.
    pub fn flush(&self) {
        let (done, wait) = sync_channel(1);
        if self.send.send(Message::Flush(done)).is_ok() {
            let _ = wait.recv_timeout(worker::PATIENCE);
        }
    }
}

impl Drop for Log {
    fn drop(&mut self) {
        self.flush();
    }
}

/// Uygulamada bir günlük zaten başlatılmış.\
/// A log has already been started in the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AlreadyStarted;

impl fmt::Display for AlreadyStarted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("log_already_started")
    }
}

impl error::Error for AlreadyStarted {}
