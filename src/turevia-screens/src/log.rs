//! Günlük listesinin satırları.\
//! The lines of a log.

use std::collections::VecDeque;

use turevia_messages::Words;
use turevia_theme::Tone;

/// Satırın önemi.\
/// How important a line is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LogLevel {
    /// Yalnız geliştiriciyi ilgilendiren ayrıntı.\
    /// A detail that concerns only the developer.
    Debug,
    /// Bilgi.\
    /// Information.
    #[default]
    Info,
    /// Uyarı.\
    /// Warning.
    Warning,
    /// Hata.\
    /// Error.
    Error,
}

impl LogLevel {
    /// Bütün düzeyler.\
    /// All levels.
    pub const ALL: [Self; 4] = [Self::Debug, Self::Info, Self::Warning, Self::Error];

    /// Düzeyin ortamın dilindeki adı.\
    /// The name of the level in the language of the environment.
    #[must_use]
    pub const fn name(self, words: &Words) -> &'static str {
        match self {
            Self::Debug => words.level_debug,
            Self::Info => words.info,
            Self::Warning => words.warning,
            Self::Error => words.error,
        }
    }

    /// Düzeyin rengi.\
    /// The color of the level.
    #[must_use]
    pub const fn tone(self) -> Tone {
        match self {
            Self::Debug => Tone::Plain,
            Self::Info => Tone::Info,
            Self::Warning => Tone::Warning,
            Self::Error => Tone::Danger,
        }
    }
}

/// Günlüğün bir satırı.\
/// A line of the log.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct LogLine {
    /// Zaman, uygulamanın yazdığı biçimde; iletinin devam satırında boştur.\
    /// The time as the app writes it; empty on a line that continues a message.
    pub time: String,
    /// Düzey.\
    /// The level.
    pub level: LogLevel,
    /// İleti.\
    /// The message.
    pub text: String,
}

/// Uygulamanın sakladığı günlük. Verilen sayıdan fazlası baştan silinir.\
/// The log that the app stores. What passes the given number is removed from the start.
///
/// ```
/// use turevia_screens::{Log, LogLevel};
///
/// let mut log = Log::new(1000);
/// log.push("10:42:07", LogLevel::Warning, "GET /orders\n200 2.4s");
/// assert_eq!(log.lines().len(), 2);
/// ```
#[derive(Debug, Clone)]
pub struct Log {
    lines: VecDeque<LogLine>,
    most: usize,
    removed: u64,
    time: usize,
    text: usize,
}

impl Log {
    /// En çok `most` satır saklayan boş günlük.\
    /// An empty log that keeps at most `most` lines.
    #[must_use]
    pub fn new(most: usize) -> Self {
        Self {
            lines: VecDeque::new(),
            most: most.max(1),
            removed: 0,
            time: 0,
            text: 0,
        }
    }

    /// Sona bir ileti ekler; satır sonları ayrı satır olur.\
    /// Adds a message at the end; its line ends make separate lines.
    pub fn push(&mut self, time: impl Into<String>, level: LogLevel, text: &str) {
        let mut time = time.into();
        self.time = self.time.max(time.chars().count());
        // Boş ileti de bir satırdır.
        // An empty message is a line too.
        let empty = text.is_empty().then_some("");
        for text in text.lines().chain(empty) {
            self.text = self.text.max(text.chars().count());
            self.lines.push_back(LogLine {
                time: std::mem::take(&mut time),
                level,
                text: text.to_owned(),
            });
        }
        let extra = self.lines.len().saturating_sub(self.most);
        self.lines.drain(..extra);
        self.removed += extra as u64;
    }

    /// Bütün satırları siler.\
    /// Removes all lines.
    pub fn clear(&mut self) {
        self.removed += self.lines.len() as u64;
        self.lines.clear();
        (self.time, self.text) = (0, 0);
    }

    /// Satırlar, baştan sona.\
    /// The lines from the start to the end.
    #[must_use]
    pub const fn lines(&self) -> &VecDeque<LogLine> {
        &self.lines
    }

    /// Şimdiye kadar baştan silinen satırların sayısı.\
    /// How many lines have been removed from the start so far.
    #[must_use]
    pub const fn removed(&self) -> u64 {
        self.removed
    }

    /// Zamanın ve iletinin en uzunu, harf olarak; sütunların enidir.\
    /// The longest time and message in letters; they are the widths of the columns.
    #[must_use]
    pub const fn widths(&self) -> (usize, usize) {
        (self.time, self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Günlük belleği doldurmamalı, birkaç satırlık iletinin zamanı bir kez yazmalı, silinen
    /// satırlar sayılmalıdır. Üç satırlık bir günlüğü taşırarak sınar.
    /// The log must not fill the memory, the time of a message of several lines has to be written
    /// once, and the removed lines have to be counted. Tries by overflowing a log of three lines.
    #[test]
    fn old_lines_are_dropped_and_long_messages_are_split() {
        let mut log = Log::new(3);
        log.push("10:00", LogLevel::Info, "bir\niki");
        assert_eq!(log.lines()[1].time, "");
        log.push("10:01", LogLevel::Error, "");
        log.push("10:02", LogLevel::Info, "son");
        assert_eq!(log.lines().len(), 3);
        assert_eq!(log.lines()[0].text, "iki");
        assert_eq!((log.removed(), log.widths()), (1, (5, 3)));
        log.clear();
        assert!(log.lines().is_empty());
        assert_eq!(log.removed(), 4);
    }
}
