/// Kenarı sürüklenen ve kapatılan panel. Boyutun birimi ekranındır.\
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
    /// İnce şeridin boyutu; sıfırsa panel incelmez.\
    /// The size of the thin strip; the panel does not get thin if it is zero.
    strip: u32,
    thin: bool,
}

impl Panel {
    /// Gezinme panelinin olağan ölçüleri.\
    /// The usual measures of the navigation pane.
    pub const NAVIGATION: Self = Self::new(264, 208, 360).with_strip(60);

    /// Ayrıntı panelinin olağan ölçüleri.\
    /// The usual measures of the details pane.
    pub const DETAILS: Self = Self::new(300, 240, 480).with_strip(52);

    /// Alt panelin olağan ölçüleri.\
    /// The usual measures of the bottom pane.
    pub const BOTTOM: Self = Self::new(168, 120, 420).with_strip(52);

    /// Açık panel: ilk, en küçük ve en büyük boyutu.\
    /// An open panel: its first, smallest and largest size.
    #[must_use]
    pub const fn new(size: u32, least: u32, most: u32) -> Self {
        Self {
            size,
            first: size,
            least,
            most,
            open: true,
            strip: 0,
            thin: false,
        }
    }

    /// Verilen boyutta bir şeride inceltilebilir.\
    /// It can be shrunk to a strip of the given size.
    #[must_use]
    pub const fn with_strip(mut self, strip: u32) -> Self {
        self.strip = strip;
        self
    }

    /// Kapalı başlar.\
    /// It starts closed.
    #[must_use]
    pub const fn closed(mut self) -> Self {
        self.open = false;
        self
    }

    /// Açık mı?\
    /// Is it open?
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    /// Açık ve ince şerit hâlinde mi?\
    /// Is it open as a thin strip?
    #[must_use]
    pub const fn is_thin(&self) -> bool {
        self.open && self.thin && self.strip > 0
    }

    /// Şeride inceltir veya eski boyutuna getirir. Şeridi olmayan panel incelmez.\
    /// Shrinks it to its strip or brings it back to its old size. A panel without a strip does not
    /// get thin.
    pub const fn set_thin(&mut self, thin: bool) {
        self.thin = thin && self.strip > 0;
        self.open = true;
    }

    /// Ekranda kapladığı boyut: kapalıyken sıfır, inceyken şeridin boyutu.\
    /// The size it takes on the screen: zero while closed, the size of the strip while thin.
    #[must_use]
    pub const fn extent(&self) -> u32 {
        if !self.open {
            0
        } else if self.is_thin() {
            self.strip
        } else {
            self.size
        }
    }

    /// Şeridin boyutu; incelmeyen panelde sıfırdır.\
    /// The size of the strip; zero in a panel that does not get thin.
    #[must_use]
    pub const fn strip(&self) -> u32 {
        self.strip
    }

    /// Boyutu; kapalıyken ve inceyken de hatırlanır.\
    /// Its size; it is remembered while closed and while thin too.
    #[must_use]
    pub const fn size(&self) -> u32 {
        self.size
    }

    /// En küçük ve en büyük boyutu.\
    /// Its smallest and largest size.
    #[must_use]
    pub const fn limits(&self) -> (u32, u32) {
        (self.least, self.most)
    }

    /// Açar veya kapatır.\
    /// Opens or closes it.
    pub const fn toggle(&mut self) {
        self.open = !self.open;
    }

    /// Boyutunu değiştirir. En küçüğünün yarısından dar olursa kapanır. Şeridi olan panel önce
    /// incelir, şeridin yarısından dar olursa kapanır.\
    /// Changes its size. If it gets narrower than half of the smallest, it closes. A panel with a
    /// strip gets thin first, and closes when it gets narrower than half of the strip.
    pub fn resize(&mut self, size: u32) {
        let (closes, thins) = if self.strip > 0 {
            (self.strip / 2, u32::midpoint(self.strip, self.least))
        } else {
            (self.least / 2, 0)
        };
        self.open = size >= closes;
        self.thin = self.open && size < thins;
        if self.open && !self.thin {
            self.size = size.clamp(self.least, self.most);
        }
    }

    /// Klavyeyle bir adım büyütür. İnce panel en küçük boyutuna gelir.\
    /// Grows it one step by keyboard. A thin panel comes to its smallest size.
    pub fn grow(&mut self, step: u32) {
        let size = if self.is_thin() {
            self.least
        } else {
            self.size.saturating_add(step)
        };
        self.resize(size);
    }

    /// Klavyeyle bir adım küçültür. En küçük boyutundan sonra şeride iner; kapanmaz.\
    /// Makes it one step smaller by keyboard. After its smallest size it goes down to the strip; it
    /// does not close.
    pub fn lessen(&mut self, step: u32) {
        if self.is_thin() {
            return;
        }
        if self.size == self.least && self.strip > 0 {
            self.thin = true;
        } else {
            self.resize(self.size.saturating_sub(step).max(self.least));
        }
    }

    /// İlk boyutuna döner.\
    /// Goes back to its first size.
    pub const fn reset(&mut self) {
        self.size = self.first;
        self.open = true;
        self.thin = false;
    }

    /// Saklanacak yazı.\
    /// The text to keep.
    #[must_use]
    pub fn layout(&self) -> String {
        let closed = if self.open { "" } else { "-" };
        let thin = if self.thin { "~" } else { "" };
        format!("{closed}{thin}{}", self.size)
    }

    /// `layout` ile alınan yazıyı geri okur; okunamayan yazı yok sayılır.\
    /// Reads back the text taken with `layout`; a text that cannot be read is ignored.
    pub fn set_layout(&mut self, text: &str) {
        let closed = text.strip_prefix('-');
        let rest = closed.unwrap_or(text);
        let thin = rest.strip_prefix('~');
        if let Ok(size) = thin.unwrap_or(rest).parse::<u32>() {
            self.size = size.clamp(self.least, self.most);
            self.open = closed.is_none();
            self.thin = thin.is_some() && self.strip > 0;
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

    /// Sürüklenen panel önce incelmeli, sonra kapanmalı; açılınca eski genişliği gelmeli. Kenar
    /// adım adım içeri çekilir, geri çekilir, klavyeyle denenir ve ince düzen saklanıp okunur.
    /// A dragged panel must get thin first and close after that, and its old width must come back.
    /// The edge is pulled in step by step and back again, the keyboard is tried, and a thin layout
    /// is saved and read.
    #[test]
    fn a_panel_gets_thin_before_it_closes() {
        let mut panel = Panel::new(280, 200, 480).with_strip(50);
        panel.resize(110);
        assert_eq!((panel.extent(), panel.size()), (50, 280));
        let kept = panel.layout();
        panel.resize(20);
        assert_eq!((panel.extent(), panel.is_thin()), (0, false));
        panel.toggle();
        assert_eq!(panel.extent(), 280);
        panel.set_layout(&kept);
        assert!(panel.is_thin());
        panel.grow(16);
        assert_eq!(panel.extent(), 200);
        panel.lessen(16);
        panel.lessen(16);
        assert_eq!(panel.extent(), 50);
        let mut plain = Panel::new(280, 200, 480);
        plain.set_thin(true);
        plain.set_layout(&kept);
        assert_eq!(plain.extent(), 280);
    }
}
