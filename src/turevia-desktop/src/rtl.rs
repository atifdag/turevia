//! Sağdan sola yazının imleci ve seçimi. Iced ikisini de yazı soldan sağa akıyormuş gibi sayar; bu
//! yüzden böyle yazısı olan kutu onları kendisi çizer.\
//! The caret and the selection of right to left text. Iced counts both as if the text ran from left
//! to right, so a box with such a text draws them itself.

use std::time::{Duration, Instant};

use iced::advanced::graphics::text::cosmic_text::{Cursor, LayoutRun};
use iced::keyboard::{self, Key, key::Named};
use iced::{Event, mouse, window};

/// İmlecin yanıp sönme süresi.\
/// How long the caret stays on and off.
const BLINK: Duration = Duration::from_millis(500);

/// İmlecin çizilen genişliği.\
/// The drawn width of the caret.
pub(crate) const CARET: f32 = 1.0;

fn is_rtl(letter: char) -> bool {
    matches!(letter, '\u{590}'..='\u{8ff}' | '\u{fb1d}'..='\u{fdff}' | '\u{fe70}'..='\u{fefe}')
}

/// Yazıda sağdan sola yazılan harf var mı?\
/// Does the text have a letter written from right to left?
pub(crate) fn has_rtl(text: &str) -> bool {
    text.chars().any(is_rtl)
}

/// Sağdan sola yazıda sol ve sağ ok yer değiştirir; Iced ilkini hep geri, ikincisini hep ileri sayar.
/// Değişecek bir şey yoksa `None`.\
/// In right to left text the left and the right arrow change places; Iced always takes the first as
/// back and the second as forward. `None` if there is nothing to change.
pub(crate) fn turned(event: &Event, text: &str) -> Option<Event> {
    let Event::Keyboard(keyboard::Event::KeyPressed { key, .. }) = event else {
        return None;
    };
    let other = match key {
        Key::Named(Named::ArrowLeft) => Named::ArrowRight,
        Key::Named(Named::ArrowRight) => Named::ArrowLeft,
        _ => return None,
    };
    if !text
        .chars()
        .find(|one| one.is_alphabetic())
        .is_some_and(is_rtl)
    {
        return None;
    }
    let mut event = event.clone();
    if let Event::Keyboard(keyboard::Event::KeyPressed {
        key, modified_key, ..
    }) = &mut event
    {
        *key = Key::Named(other);
        modified_key.clone_from(key);
    }
    Some(event)
}

/// Yazının bu yerindeki imlecin, çizilen satırın başından uzaklığı. Yer bu satırda değilse `None`.\
/// How far the caret at this place of the text is from the left of the drawn line. `None` if the
/// place is not on this line.
pub(crate) fn caret(run: &LayoutRun<'_>, index: usize) -> Option<f32> {
    let inside = run
        .glyphs
        .iter()
        .find(|one| (one.start..one.end).contains(&index));
    let glyph = inside.or_else(|| run.glyphs.iter().find(|one| one.end == index))?;
    let passed = (index - glyph.start) as f32 / (glyph.end - glyph.start).max(1) as f32;
    let share = if glyph.level.is_rtl() {
        1.0 - passed
    } else {
        passed
    };
    Some(glyph.x + glyph.w * share)
}

/// Seçimin çizilen satırdaki başı ve genişliği.\
/// The start and the width of the selection on the drawn line.
pub(crate) fn chosen(run: &LayoutRun<'_>, [start, end]: [(usize, usize); 2]) -> Option<[f32; 2]> {
    let place = |(line, index)| Cursor::new(line, index);
    let (x, width) = run.highlight(place(start), place(end))?;
    (width > 0.0).then_some([x, width])
}

/// İmlecin yanıp sönmesi.\
/// The blinking of the caret.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Blink {
    since: Instant,
    /// Pencere önde mi?\
    /// Is the window in front?
    front: bool,
}

impl Blink {
    pub(crate) fn new() -> Self {
        Self {
            since: Instant::now(),
            front: true,
        }
    }

    /// Tuşa veya fareye basılınca imleç yeniden görünür.\
    /// When a key or the mouse is pressed the caret is seen again.
    pub(crate) fn heed(&mut self, event: &Event) {
        match event {
            Event::Window(window::Event::Unfocused) => self.front = false,
            Event::Window(window::Event::Focused) => *self = Self::new(),
            Event::Keyboard(keyboard::Event::KeyPressed { .. })
            | Event::Mouse(mouse::Event::ButtonPressed(_))
            | Event::InputMethod(_) => self.since = Instant::now(),
            _ => {}
        }
    }

    pub(crate) const fn front(&self) -> bool {
        self.front
    }

    pub(crate) fn is_on(&self) -> bool {
        let passed = self.since.elapsed().as_millis() / BLINK.as_millis();
        self.front && passed.is_multiple_of(2)
    }
}
