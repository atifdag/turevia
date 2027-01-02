use std::io::{self, Write};

use crate::{Format, Line, Place};

/// Uygulamanın çalıştığı ekran: satırlar olağan çıkışa yazılır. Sunucuda çoğu çalıştırma ortamı
/// bu çıkışı toplar.\
/// The screen the app runs on: the lines are written to the standard output. On a server most
/// environments that run apps collect this output.
#[derive(Debug, Clone, Copy, Default)]
pub struct Screen(Format);

impl Screen {
    /// Verilen biçimde yazar.\
    /// Writes in the given format.
    #[must_use]
    pub const fn new(format: Format) -> Self {
        Self(format)
    }
}

impl Place for Screen {
    fn write(&mut self, lines: &[Line]) -> io::Result<()> {
        let mut out = io::stdout().lock();
        for line in lines {
            writeln!(out, "{}", line.text(self.0))?;
        }
        out.flush()
    }
}
