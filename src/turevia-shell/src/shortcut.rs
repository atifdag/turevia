/// Klavye kısayolu. Komut tuşu Windows ve Linux'ta Ctrl, Apple'da Cmd olur.\
/// A keyboard shortcut. The command key is Ctrl on Windows and Linux and Cmd on Apple.
///
/// ```
/// use turevia_shell::Shortcut;
///
/// const FIND: Shortcut = Shortcut::command("K");
/// assert_eq!(FIND.label(false), "Ctrl+K");
/// assert_eq!(FIND.shift().label(true), "⇧⌘K");
/// assert!(FIND.is("k", true, false, false));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Shortcut {
    key: &'static str,
    command: bool,
    shift: bool,
    alt: bool,
}

impl Shortcut {
    /// Tek tuş: `F2`, `Delete`, `?`.\
    /// A single key: `F2`, `Delete`, `?`.
    #[must_use]
    pub const fn new(key: &'static str) -> Self {
        Self {
            key,
            command: false,
            shift: false,
            alt: false,
        }
    }

    /// Komut tuşuyla birlikte basılan tuş.\
    /// A key pressed together with the command key.
    #[must_use]
    pub const fn command(key: &'static str) -> Self {
        Self {
            command: true,
            ..Self::new(key)
        }
    }

    /// Shift de basılır.\
    /// Shift is pressed too.
    #[must_use]
    pub const fn shift(self) -> Self {
        Self {
            shift: true,
            ..self
        }
    }

    /// Alt de basılır; Apple'da Option.\
    /// Alt is pressed too; Option on Apple.
    #[must_use]
    pub const fn alt(self) -> Self {
        Self { alt: true, ..self }
    }

    /// Yazı yazılırken de çalışır mı? Tek başına harf, yazı kutusunundur.\
    /// Does it also work while typing? A letter alone belongs to the text box.
    #[must_use]
    pub fn works_in_text(&self) -> bool {
        self.command || self.alt || self.key.starts_with('F') && self.key.len() > 1
    }

    /// Basılan tuşlar bu kısayol mu?\
    /// Are the pressed keys this shortcut?
    #[must_use]
    pub fn is(&self, key: &str, command: bool, shift: bool, alt: bool) -> bool {
        // İşaretler bazı klavyelerde Shift ile yazılır; onlarda Shift aranmaz.
        // Signs are typed with Shift on some keyboards; Shift is not looked for in them.
        let sign = self.key.len() == 1 && !self.key.as_bytes()[0].is_ascii_alphanumeric();
        self.key.eq_ignore_ascii_case(key)
            && self.command == command
            && self.alt == alt
            && (sign || self.shift == shift)
    }

    /// Menüde ve ipucunda görünen yazısı.\
    /// Its text in the menu and in the tooltip.
    #[must_use]
    pub fn label(&self, apple: bool) -> String {
        let key = match (self.key, apple) {
            ("ArrowUp", _) => "↑",
            ("ArrowDown", _) => "↓",
            ("ArrowLeft", _) => "←",
            ("ArrowRight", _) => "→",
            ("Delete", true) => "⌦",
            ("Enter", true) => "↩",
            ("Escape", _) => "Esc",
            (key, _) => key,
        };
        let marks = if apple {
            [(self.alt, "⌥"), (self.shift, "⇧"), (self.command, "⌘")]
        } else {
            [
                (self.command, "Ctrl+"),
                (self.alt, "Alt+"),
                (self.shift, "Shift+"),
            ]
        };
        let marks = marks.iter().filter(|mark| mark.0).map(|mark| mark.1);
        marks.collect::<String>() + &key.to_uppercase_key()
    }
}

/// Tek harfli tuşun büyük yazılışı.\
/// The capital form of a key with a single letter.
trait UppercaseKey {
    fn to_uppercase_key(&self) -> String;
}

impl UppercaseKey for str {
    fn to_uppercase_key(&self) -> String {
        if self.len() == 1 {
            self.to_ascii_uppercase()
        } else {
            self.to_owned()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ctrl+Shift+S, Ctrl+S'nin işini yapmamalı; tek harfli kısayol da yazı yazarken çalışmamalı.
    /// Tuşlar değiştiricileriyle eşlenir, yazı kutusunda çalışma ve görünen adlar denetlenir.
    /// Ctrl+Shift+S must not do the work of Ctrl+S, and a one-letter shortcut must not run while
    /// typing. Keys are matched with their modifiers, and working in text boxes and the shown names
    /// are checked.
    #[test]
    fn keys_match_exactly() {
        let save = Shortcut::command("s");
        assert!(save.is("S", true, false, false));
        assert!(!save.is("s", true, true, false));
        assert!(!save.is("s", false, false, false));
        assert!(Shortcut::new("?").is("?", false, true, false));
        assert!(save.works_in_text() && Shortcut::new("F2").works_in_text());
        assert!(!Shortcut::new("?").works_in_text());
        assert_eq!(save.alt().shift().label(false), "Ctrl+Alt+Shift+S");
        assert_eq!(Shortcut::new("Escape").label(true), "Esc");
    }
}
