//! Günlük listesi. Yalnız görünen satırlar çizilir; satır sayısı ekranı yavaşlatmaz.\
//! The log. Only the lines that are seen are drawn; the number of lines does not slow the screen.

use std::ops::Range;

use accesskit::Role;
use iced::advanced::text::{Alignment, LineHeight, Renderer as _, Shaping, Text, Wrapping};
use iced::advanced::widget::Tree;
use iced::advanced::{Layout, Widget, layout, renderer};
use iced::alignment::Vertical;
use iced::{Element, Length, Pixels, Point, Rectangle, Size, Theme, mouse};
use turevia_messages::Words;
use turevia_screens::{Log, LogLevel, LogLine};
use turevia_theme::{Colors, Tone};

use crate::code::{HEIGHT, TOLD};
use crate::pad::{EDGE, MONO, ROW, TEXT, advance};
use crate::part::Part;
use crate::stay::Stay;
use crate::ui::{Ui, paint};

/// Sütunların arasındaki harf boşluğu.\
/// The letters of space between the columns.
const SPACE: usize = 2;

/// Zamanı, düzeyi ve iletisiyle günlüğün satırları. Satırları uygulama [`Log`] içinde saklar.\
/// The lines of a log with their time, level and message. The app stores the lines in a [`Log`].
///
/// ```
/// use turevia_desktop::{LogView, Ui};
/// use turevia_messages::Words;
/// use turevia_screens::Log;
///
/// fn view<'a>(ui: &Ui, log: &'a Log) -> iced::Element<'a, ()> {
///     let words = Words::of(&ui.locale);
///     LogView::new(ui, words.system, log).height(240.0).into()
/// }
/// ```
pub struct LogView<'a> {
    ui: Ui,
    label: String,
    log: &'a Log,
    height: f32,
}

impl<'a> LogView<'a> {
    /// `label` ekran okuyucuda okunan addır.\
    /// `label` is the name read by the screen reader.
    pub fn new(ui: &Ui, label: impl Into<String>, log: &'a Log) -> Self {
        Self {
            ui: *ui,
            label: label.into(),
            log,
            height: HEIGHT,
        }
    }

    /// Alanın boyu.\
    /// The height of the area.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }
}

impl<'a, Message: Clone + 'a> From<LogView<'a>> for Element<'a, Message> {
    fn from(own: LogView<'a>) -> Self {
        let (ui, log) = (own.ui, own.log);
        let words = Words::of(&ui.locale);
        let rows = Rows {
            log,
            words,
            colors: *ui.colors(),
        };
        let area = ui.code_scroll(Element::new(rows));
        #[expect(clippy::cast_precision_loss, reason = "yalnız aradaki fark kullanılır")]
        let removed = log.removed() as f32 * ROW;
        let area = Stay::new(area).removed(removed);
        let last = log.lines().len().saturating_sub(TOLD);
        let told = log.lines().range(last..).map(|line| told(line, words));
        let told = told.collect::<Vec<_>>().join("\n");
        let mut part = Part::new(Role::Log, own.label, area).scrolls(&ui);
        part.facts.value = Some(told);
        ui.code_frame(part, own.height)
    }
}

fn told(line: &LogLine, words: &Words) -> String {
    if line.time.is_empty() {
        line.text.clone()
    } else {
        format!("{} {} {}", line.time, line.level.name(words), line.text)
    }
}

/// Alanın bu bölümünde görünen satırlar.\
/// The lines that are seen in this part of the area.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "değerler sıfırdan küçük olmaz"
)]
fn seen(from: f32, to: f32, count: usize) -> Range<usize> {
    let first = (from / ROW).floor().max(0.0) as usize;
    let last = (to / ROW).ceil().max(0.0) as usize;
    first.min(count)..last.min(count)
}

struct Rows<'a> {
    log: &'a Log,
    words: &'static Words,
    colors: Colors,
}

impl Rows<'_> {
    /// Düzeyin ve iletinin başladığı yer, harf olarak.\
    /// Where the level and the message begin, in letters.
    fn columns(&self) -> (usize, usize) {
        let levels = LogLevel::ALL.map(|level| level.name(self.words).chars().count());
        let level = self.log.widths().0 + SPACE;
        (level, level + levels.into_iter().max().unwrap_or(0) + SPACE)
    }
}

#[expect(clippy::cast_precision_loss, reason = "harf ve satır sayısı küçüktür")]
impl<Message> Widget<Message, Theme, iced::Renderer> for Rows<'_> {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Shrink, Length::Shrink)
    }

    fn layout(
        &mut self,
        _tree: &mut Tree,
        _renderer: &iced::Renderer,
        _limits: &layout::Limits,
    ) -> layout::Node {
        let letters = self.columns().1 + self.log.widths().1;
        let width = letters as f32 * advance() + 2.0 * EDGE;
        let height = self.log.lines().len() as f32 * ROW + EDGE;
        layout::Node::new(Size::new(width, height))
    }

    fn draw(
        &self,
        _tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let Some(shown) = bounds.intersection(viewport) else {
            return;
        };
        let (level_at, text_at) = self.columns();
        let (advance, colors) = (advance(), self.colors);
        let from = shown.y - bounds.y;
        let rows = seen(from, from + shown.height, self.log.lines().len());
        for (at, line) in rows.clone().zip(self.log.lines().range(rows)) {
            let y = bounds.y + at as f32 * ROW + EDGE / 2.0;
            let mut write = |at: usize, words: &str, color| {
                let text = Text {
                    content: words.to_owned(),
                    bounds: Size::new(f32::INFINITY, ROW),
                    size: Pixels(TEXT),
                    line_height: LineHeight::Absolute(Pixels(ROW)),
                    font: MONO,
                    align_x: Alignment::Default,
                    align_y: Vertical::Top,
                    shaping: Shaping::Advanced,
                    wrapping: Wrapping::None,
                };
                let place = Point::new(bounds.x + EDGE + at as f32 * advance, y);
                renderer.fill_text(text, place, paint(color), shown);
            };
            if !line.time.is_empty() {
                write(0, &line.time, colors.muted);
                let color = match line.level.tone() {
                    Tone::Plain => colors.muted,
                    tone => tone.color(&colors),
                };
                write(level_at, line.level.name(self.words), color);
            }
            write(text_at, &line.text, colors.text);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Yüz bin satırlık günlük de akıcı kaymalıdır; bunun için yalnız görünen satırlar çizilir.
    /// Başta, ortada, sonda ve boş listede hangi satırların seçildiğine bakar.
    /// A log of a hundred thousand lines has to scroll smoothly too, so only the lines that are
    /// seen are drawn. Looks at which lines are chosen at the start, in the middle, at the end and
    /// in an empty list.
    #[test]
    fn only_the_seen_lines_are_drawn() {
        assert_eq!(seen(0.0, 100.0, 100_000), 0..5);
        assert_eq!(seen(30.0, 70.0, 100_000), 1..4);
        assert_eq!(seen(1_999_950.0, 2_000_100.0, 100_000), 99_997..100_000);
        assert_eq!(seen(0.0, 100.0, 0), 0..0);
    }
}
