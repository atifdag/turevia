/// Kenarı sürüklenen ve kapatılan panel. Boyutun birimi ekranındır.
/// A panel whose edge is dragged and which is closed. The unit of the size is the screen's.
///
/// ```
/// use turevia_shell::Panel;
///
/// let mut panel = Panel::new(280, 200, 480);
/// panel.resize(9_000);
/// assert_eq!(panel.size(), 480);
/// panel.toggle();
/// assert!(!panel.is_open());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Panel {
    size: u32,
    first: u32,
    least: u32,
    most: u32,
    open: bool,
}

impl Panel {
    /// Açık panel: ilk, en küçük ve en büyük boyutu.
    /// An open panel: its first, smallest and largest size.
    #[must_use]
    pub const fn new(size: u32, least: u32, most: u32) -> Self {
        Self {
            size,
            first: size,
            least,
            most,
            open: true,
        }
    }

    /// Kapalı başlar.
    /// It starts closed.
    #[must_use]
    pub const fn closed(mut self) -> Self {
        self.open = false;
        self
    }

    /// Açık mı?
    /// Is it open?
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    /// Boyutu; kapalıyken de hatırlanır.
    /// Its size; it is remembered while closed too.
    #[must_use]
    pub const fn size(&self) -> u32 {
        self.size
    }

    /// En küçük ve en büyük boyutu.
    /// Its smallest and largest size.
    #[must_use]
    pub const fn limits(&self) -> (u32, u32) {
        (self.least, self.most)
    }

    /// Açar veya kapatır.
    /// Opens or closes it.
    pub const fn toggle(&mut self) {
        self.open = !self.open;
    }

    /// Boyutunu değiştirir. En küçüğünün yarısından dar olursa kapanır.
    /// Changes its size. If it gets narrower than half of the smallest, it closes.
    pub fn resize(&mut self, size: u32) {
        self.open = size >= self.least / 2;
        if self.open {
            self.size = size.clamp(self.least, self.most);
        }
    }

    /// İlk boyutuna döner.
    /// Goes back to its first size.
    pub const fn reset(&mut self) {
        self.size = self.first;
        self.open = true;
    }

    /// Saklanacak yazı.
    /// The text to keep.
    #[must_use]
    pub fn layout(&self) -> String {
        let closed = if self.open { "" } else { "-" };
        format!("{closed}{}", self.size)
    }

    /// `layout` ile alınan yazıyı geri okur; okunamayan yazı yok sayılır.
    /// Reads back the text taken with `layout`; a text that cannot be read is ignored.
    pub fn set_layout(&mut self, text: &str) {
        let closed = text.strip_prefix('-');
        if let Ok(size) = closed.unwrap_or(text).parse::<u32>() {
            self.size = size.clamp(self.least, self.most);
            self.open = closed.is_none();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Kapanan panel yeniden açılınca kullanılabilir genişlikte gelmeli. Panel sınırların dışına
    /// çekilir, düzeni saklanıp yenisine verilir, bozuk düzen de denenir.
    /// A closed panel must come back at a usable width when opened again. The panel is dragged past
    /// its limits, its layout is saved and given to a new one, and a broken layout is tried too.
    #[test]
    fn a_very_narrow_panel_closes_and_remembers_its_size() {
        let mut panel = Panel::new(280, 200, 480);
        panel.resize(320);
        panel.resize(150);
        assert_eq!((panel.size(), panel.is_open()), (200, true));
        panel.resize(90);
        assert_eq!((panel.size(), panel.is_open()), (200, false));
        let mut fresh = Panel::new(280, 200, 480);
        fresh.set_layout(&panel.layout());
        assert_eq!(fresh, panel);
        fresh.set_layout("?");
        assert_eq!(fresh, panel);
        fresh.reset();
        assert_eq!((fresh.size(), fresh.is_open()), (280, true));
    }
}
