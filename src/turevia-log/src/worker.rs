use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, SyncSender};
use std::time::{Duration, SystemTime};

use tracing::Level;

use crate::{Context, Line};

/// Günlüğün yazıldığı yer. Satırlar ayrı bir işte, sırayla ve topluca gelir; uygulama yazmanın
/// bitmesini beklemez.\
/// A place the log is written to. The lines come in order and together, in a separate thread; the
/// app does not wait for the writing to finish.
///
/// Kendi yeriniz için bu özelliği yazın:\
/// Implement this trait for your own place:
///
/// ```
/// use std::io;
/// use turevia_log::{Line, Place};
///
/// struct Count(usize);
///
/// impl Place for Count {
///     fn write(&mut self, lines: &[Line]) -> io::Result<()> {
///         self.0 += lines.len();
///         Ok(())
///     }
/// }
/// ```
pub trait Place: Send + 'static {
    /// Satırları yazar.\
    /// Writes the lines.
    ///
    /// # Errors
    ///
    /// Yazılamazsa neden döner; uygulama durmaz, neden hata çıkışına bir kez yazılır.\
    /// Returns the reason if they cannot be written; the app does not stop and the reason is written
    /// once to the error output.
    fn write(&mut self, lines: &[Line]) -> io::Result<()>;
}

/// Topluca verilen en çok satır.\
/// The largest number of lines given together.
const MOST: usize = 512;

pub(crate) enum Message {
    Line(Line),
    /// Öncekilerin hepsi yazılınca haber verilir.\
    /// It is told when all the earlier ones are written.
    Flush(SyncSender<()>),
}

/// Satırları yazan iş; gönderenlerin hepsi kapanınca biter.\
/// The thread that writes the lines; it ends when all senders are closed.
pub(crate) fn run(
    messages: &Receiver<Message>,
    places: Vec<Box<dyn Place>>,
    lost: &Arc<AtomicU64>,
) {
    let mut places: Vec<_> = places.into_iter().map(|place| (place, true)).collect();
    while let Ok(first) = messages.recv() {
        let mut lines = Vec::new();
        let mut waiting = Vec::new();
        for message in std::iter::once(first).chain(messages.try_iter()) {
            match message {
                Message::Line(line) => lines.push(line),
                Message::Flush(done) => waiting.push(done),
            }
            if lines.len() == MOST || !waiting.is_empty() {
                break;
            }
        }
        let count = lost.swap(0, Ordering::Relaxed);
        if count > 0 {
            lines.push(own_line(count));
        }
        if !lines.is_empty() {
            for (place, works) in &mut places {
                match place.write(&lines) {
                    Ok(()) => *works = true,
                    Err(error) => {
                        // Aynı arıza her satırda yinelenmez, düzelip yeniden bozulursa söylenir.
                        // The same fault is not repeated on every line; it is told again if it gets
                        // better and breaks once more.
                        if std::mem::take(works) {
                            eprintln!("turevia-log: log_not_written: {error}");
                        }
                    }
                }
            }
        }
        for done in waiting {
            let _ = done.send(());
        }
    }
}

fn own_line(count: u64) -> Line {
    Line {
        time: SystemTime::now(),
        level: Level::WARN,
        path: "turevia_log".to_owned(),
        context: Context::default(),
        text: "lines_lost".to_owned(),
        fields: vec![("count".to_owned(), count.to_string())],
    }
}

/// Uygulama kapanırken yazmanın bitmesi için beklenen en uzun süre.\
/// The longest time to wait for the writing to finish while the app closes.
pub(crate) const PATIENCE: Duration = Duration::from_secs(5);
