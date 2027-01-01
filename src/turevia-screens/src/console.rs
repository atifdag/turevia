//! Konsolun satırları ve yazılan komutlar.\
//! The lines of a console and the commands typed.

use std::collections::VecDeque;

/// Saklanan satırların ve komutların en çok sayısı.\
/// The greatest number of lines and commands kept.
const LINES: usize = 5000;
const COMMANDS: usize = 200;

/// Sınır aşılınca birden silinen satırlar. Tek tek silinseydi ekran her yeni satırda baştan
/// kurulurdu.\
/// The lines removed at once when the limit is passed. If they were removed one by one, the screen
/// would be set up again at every new line.
const DROP: usize = LINES / 10;

/// Satırın ne olduğu.\
/// What a line is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ConsoleKind {
    /// Kullanıcının çalıştırdığı komut.\
    /// A command the user ran.
    Command,
    /// Komutun çıktısı.\
    /// The output of a command.
    Output,
    /// Hata.\
    /// An error.
    Error,
}

/// Konsolda yazanlar. Uygulama saklar; komutu [`Console::run`] ile ekler, çıktısını
/// [`Console::write`] ile yazar.\
/// What is written in a console. The app stores it; it adds a command with [`Console::run`] and
/// writes its output with [`Console::write`].
///
/// ```
/// use turevia_screens::{Console, ConsoleKind};
///
/// let mut console = Console::default();
/// assert!(console.run(" date "));
/// console.write(ConsoleKind::Output, "2026-12-25\n14:30");
/// let lines: Vec<_> = console.lines().map(|(_, text)| text).collect();
/// assert_eq!(lines, ["› date", "2026-12-25", "14:30"]);
/// ```
#[derive(Debug, Clone, Default)]
pub struct Console {
    lines: VecDeque<(ConsoleKind, String)>,
    removed: u64,
    commands: Vec<String>,
}

impl Console {
    /// Satırlar, baştan sona.\
    /// The lines from the start to the end.
    pub fn lines(&self) -> impl ExactSizeIterator<Item = (ConsoleKind, &str)> {
        self.lines.iter().map(|(kind, text)| (*kind, &**text))
    }

    /// Şimdiye kadar baştan silinen satırların sayısı.\
    /// How many lines have been removed from the start so far.
    #[must_use]
    pub const fn removed(&self) -> u64 {
        self.removed
    }

    /// Daha önce çalıştırılan komutlar; sonuncusu en yenisidir.\
    /// The commands run before; the last one is the newest.
    #[must_use]
    pub fn commands(&self) -> &[String] {
        &self.commands
    }

    /// Komutu yazar ve hatırlar; boşsa bir şey yapmaz ve `false` döner.\
    /// Writes and remembers the command; if it is empty it does nothing and returns `false`.
    pub fn run(&mut self, command: &str) -> bool {
        let command = command.trim();
        if command.is_empty() {
            return false;
        }
        self.write(ConsoleKind::Command, command);
        if self.commands.last().is_none_or(|last| last != command) {
            self.commands.push(command.to_owned());
            let extra = self.commands.len().saturating_sub(COMMANDS);
            self.commands.drain(..extra);
        }
        true
    }

    /// Sona satır satır yazar. Sekme boşluk olur; renk kodu gibi görünmeyen işaretler atılır.\
    /// Writes at the end line by line. A tab becomes a space; marks that are not seen, such as
    /// color codes, are left out.
    pub fn write(&mut self, kind: ConsoleKind, text: &str) {
        for line in text.lines() {
            let mark = if kind == ConsoleKind::Command {
                "› "
            } else {
                ""
            };
            let letters = line.chars().map(|one| if one == '\t' { ' ' } else { one });
            let letters = letters.filter(|one| !one.is_control());
            let line = mark.chars().chain(letters).collect();
            self.lines.push_back((kind, line));
        }
        if self.lines.len() > LINES {
            self.drop_first(self.lines.len() - LINES + DROP);
        }
    }

    /// Bütün satırları siler; komutlar kalır.\
    /// Removes all lines; the commands stay.
    pub fn clear(&mut self) {
        self.drop_first(self.lines.len());
    }

    fn drop_first(&mut self, count: usize) {
        self.lines.drain(..count);
        self.removed += count as u64;
    }
}

/// Önceki komutlarda gezinme. Yarım kalan komut kaybolmaz.\
/// Walking through the earlier commands. A half-written command is not lost.
#[derive(Debug, Clone, Default)]
pub struct Recall {
    at: Option<usize>,
    draft: String,
}

impl Recall {
    /// Öncekine veya sonrakine geçer ve kutuda yazacak komutu verir; o yönde komut yoksa `None`.
    /// `typed` kutuda o an yazandır.\
    /// Goes to the one before or after and gives the command to write in the box, or `None` if
    /// there is none in that direction. `typed` is what the box holds at the moment.
    pub fn step(&mut self, commands: &[String], back: bool, typed: &str) -> Option<String> {
        let last = commands.len();
        let at = self.at.unwrap_or(last).min(last);
        let next = if back {
            at.checked_sub(1)?
        } else {
            (at < last).then_some(at + 1)?
        };
        if self.at.is_none() {
            typed.clone_into(&mut self.draft);
        }
        self.at = (next < last).then_some(next);
        Some(match commands.get(next) {
            Some(command) => command.clone(),
            None => std::mem::take(&mut self.draft),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Kullanıcı önceki komutu yeniden yazmadan çağırır ve yarım bıraktığını kaybetmez. Üst üste
    /// yinelenen komutun bir kez geldiğini, başta ve sonda durulduğunu gezerek sınar.
    /// The user recalls an earlier command without typing it again and does not lose the one left
    /// half-written. Walks to try that a repeated command comes once and that it stops at both
    /// ends.
    #[test]
    fn arrows_walk_through_earlier_commands() {
        let mut console = Console::default();
        assert!(!console.run("  "));
        for command in [" ls ", "ls", "ps"] {
            assert!(console.run(command));
        }
        let mut recall = Recall::default();
        let mut step = |back, typed: &str| recall.step(console.commands(), back, typed);
        assert_eq!(step(true, "yarım").as_deref(), Some("ps"));
        assert_eq!(step(true, "ps").as_deref(), Some("ls"));
        assert_eq!(step(true, "ls"), None);
        assert_eq!(step(false, "ls").as_deref(), Some("ps"));
        assert_eq!(step(false, "ps").as_deref(), Some("yarım"));
        assert_eq!(step(false, "yarım"), None);
    }

    /// Çıktı sınırsız büyüyüp belleği doldurmamalı, silinen satırlar sayılmalıdır; ekran okunan
    /// yeri bu sayıyla korur. Sınırı aşacak kadar yazıp ilk satıra bakar.
    /// The output must not grow without a limit and fill the memory, and the removed lines have to
    /// be counted; the screen keeps the place being read with this count. Writes past the limit
    /// and looks at the first line.
    #[test]
    fn old_output_is_dropped_and_counted() {
        let mut console = Console::default();
        for number in 0..=LINES {
            console.write(ConsoleKind::Output, &number.to_string());
        }
        assert_eq!(console.removed(), DROP as u64 + 1);
        let first = console.lines().next().map(|(_, text)| text.to_owned());
        assert_eq!(first, Some((DROP + 1).to_string()));
        console.clear();
        assert_eq!(console.lines().len(), 0);
        assert_eq!(console.removed(), LINES as u64 + 1);
    }

    /// Dış programın çıktısındaki sekme ve renk kodu satırı bozmamalıdır.
    /// A tab or a color code in the output of another program must not break the line.
    #[test]
    fn marks_that_are_not_seen_are_left_out() {
        let mut console = Console::default();
        console.write(ConsoleKind::Error, "iki\tüç\u{1b}");
        assert_eq!(
            console.lines().collect::<Vec<_>>(),
            [(ConsoleKind::Error, "iki üç")]
        );
    }
}
