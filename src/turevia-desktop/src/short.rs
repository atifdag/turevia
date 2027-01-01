//! Tek satırlık yazı. Sığmayanı üç noktayla kısalır, tamamı ipucunda okunur.\
//! A text of one line. One that does not fit is shortened with an ellipsis and the whole of it is
//! read in the tooltip.

use std::time::Instant;

use iced::advanced::text::{
    Alignment, LineHeight, Paragraph as _, Renderer as _, Shaping, Text, Wrapping,
};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, overlay, renderer};
use iced::alignment::Vertical;
use iced::{
    Element, Event, Font, Length, Pixels, Point, Rectangle, Size, Theme, Vector, mouse, window,
};
use turevia_theme::{Color, size};

use crate::frame::LINE;
use crate::part::{Bubble, DELAY};
use crate::ui::{Ui, paint};

pub(crate) type Paragraph = <iced::Renderer as iced::advanced::text::Renderer>::Paragraph;

/// Satırın kalan yerini kaplayan tek satırlık yazı.\
/// A text of one line that takes the room left in the row.
pub(crate) struct Short<'a, Message> {
    words: String,
    font: Font,
    strong: Font,
    color: iced::Color,
    size: f32,
    /// Yazı sağa mı yaslanır?\
    /// Does the text lean on the right?
    right: bool,
    tip: Element<'a, Message>,
}

impl<'a, Message: 'a> Short<'a, Message> {
    pub(crate) fn new(ui: &Ui, words: impl Into<String>) -> Self {
        let words = words.into();
        Self {
            tip: ui.bubble(words.clone()),
            words,
            font: ui.font(),
            strong: ui.strong(),
            color: paint(ui.colors().text),
            size: size::TEXT,
            right: ui.rtl(),
        }
    }

    pub(crate) fn color(self, color: Color) -> Self {
        self.ink(paint(color))
    }

    pub(crate) fn ink(mut self, color: iced::Color) -> Self {
        self.color = color;
        self
    }

    pub(crate) fn strong(mut self) -> Self {
        self.font = self.strong;
        self
    }

    /// Yazıyı okuma yönünün sonuna yaslar; sayılar içindir.\
    /// Leans the text on the end of the reading direction; it is for numbers.
    pub(crate) fn at_end(mut self) -> Self {
        self.right = !self.right;
        self
    }

    /// Küçük yazı.\
    /// Small text.
    pub(crate) fn small(mut self) -> Self {
        self.size = size::SMALL_TEXT;
        self
    }

    fn write(&self, words: &str) -> Paragraph {
        write(words, self.font, self.size)
    }

    /// Verilen ene sığan en uzun başlangıç.\
    /// The longest beginning that fits into the given width.
    fn cut(&self, room: f32) -> Paragraph {
        cut(&self.words, self.font, self.size, room)
    }
}

/// Tek satıra yazılmış söz.\
/// Words written on one line.
pub(crate) fn write(words: &str, font: Font, size: f32) -> Paragraph {
    Paragraph::with_text(Text {
        content: words,
        bounds: Size::new(f32::INFINITY, size * LINE),
        size: Pixels(size),
        line_height: LineHeight::Relative(LINE),
        font,
        align_x: Alignment::Default,
        align_y: Vertical::Top,
        shaping: Shaping::Advanced,
        wrapping: Wrapping::None,
    })
}

/// Sözün, verilen ene üç noktayla sığan en uzun başlangıcı.\
/// The longest beginning of the words that fits into the given width with an ellipsis.
pub(crate) fn cut(words: &str, font: Font, size: f32, room: f32) -> Paragraph {
    let ends: Vec<usize> = words.char_indices().map(|(at, _)| at).collect();
    let part = |count: usize| {
        let end = ends.get(count).copied().unwrap_or(words.len());
        write(&format!("{}…", words[..end].trim_end()), font, size)
    };
    let (mut fits, mut over) = (0, ends.len());
    while over - fits > 1 {
        let middle = usize::midpoint(fits, over);
        if part(middle).min_width() <= room {
            fits = middle;
        } else {
            over = middle;
        }
    }
    part(fits)
}

/// Yazılmış satır. Yazı ve yer değişmedikçe yeniden ölçülmez.\
/// The written line. It is not measured again unless the text or the room changes.
#[derive(Default)]
struct State {
    key: Option<(String, Font, f32, f32)>,
    whole: f32,
    drawn: Option<Paragraph>,
    hovered: Option<Instant>,
}

impl State {
    fn is_cut(&self) -> bool {
        self.key.as_ref().is_some_and(|key| self.whole > key.3)
    }
}

impl<'a, Message: 'a> Widget<Message, Theme, iced::Renderer> for Short<'a, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.tip)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&[&self.tip]);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        _renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let state: &mut State = tree.state.downcast_mut();
        let same = state.key.as_ref().is_some_and(|(words, font, size, _)| {
            *words == self.words && *font == self.font && *size == self.size
        });
        if !same {
            let whole = self.write(&self.words);
            // Kesirli yer yüzünden sığan yazı kesilmesin.
            // A text that fits must not be cut because of a fraction.
            state.whole = whole.min_width().ceil();
            state.key = Some((self.words.clone(), self.font, self.size, f32::INFINITY));
            state.drawn = Some(whole);
        }
        let own = Size::new(state.whole, self.size * LINE);
        if limits.max().width.is_infinite() {
            // Yalnız ölçülüyor; kısalmış hâli yeniden hesaplanmasın diye değişmez.
            // It is only being measured; the shortened form stays so that it is not worked out
            // again.
            return layout::Node::new(own);
        }
        let own = limits.resolve(Length::Fill, Length::Shrink, own);
        if let Some(key) = &mut state.key
            && key.3 != own.width
        {
            let was = state.whole > key.3;
            key.3 = own.width;
            if state.whole > own.width {
                state.drawn = Some(self.cut(own.width));
            } else if was {
                state.drawn = Some(self.write(&self.words));
            }
        }
        layout::Node::new(own)
    }

    fn operate(
        &mut self,
        _tree: &mut Tree,
        layout: Layout<'_>,
        _renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        operation.text(None, layout.bounds(), &self.words);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let state: &mut State = tree.state.downcast_mut();
        match event {
            Event::Mouse(mouse::Event::CursorMoved { .. } | mouse::Event::CursorLeft) => {
                let over =
                    state.is_cut() && cursor.is_over(layout.bounds()) && cursor.is_over(*viewport);
                if over && state.hovered.is_none() {
                    let now = Instant::now();
                    state.hovered = Some(now);
                    shell.request_redraw_at(now + DELAY);
                } else if !over && state.hovered.take().is_some() {
                    shell.invalidate_layout();
                    shell.request_redraw();
                }
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                if let Some(since) = state.hovered
                    && *now < since + DELAY
                {
                    shell.request_redraw_at(since + DELAY);
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(_) | mouse::Event::WheelScrolled { .. }) => {
                state.hovered = None;
            }
            _ => {}
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let state: &State = tree.state.downcast_ref();
        // Arapça harflerin noktaları satırdan taşar.
        // The dots of Arabic letters go beyond the line.
        let clip = bounds.expand(self.size / 2.0).intersection(viewport);
        let Some((words, clip)) = state.drawn.as_ref().zip(clip) else {
            return;
        };
        let x = if self.right {
            bounds.x + bounds.width - words.min_width()
        } else {
            bounds.x
        };
        renderer.fill_paragraph(words, Point::new(x, bounds.y), self.color, clip);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        _renderer: &iced::Renderer,
        _viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        let state: &State = tree.state.downcast_ref();
        let waited = state.hovered.is_some_and(|at| Instant::now() >= at + DELAY);
        (waited && state.is_cut()).then(|| {
            overlay::Element::new(Box::new(Bubble {
                content: &mut self.tip,
                tree: &mut tree.children[0],
                owner: layout.bounds() + translation,
            }))
        })
    }
}

impl<'a, Message: 'a> From<Short<'a, Message>> for Element<'a, Message> {
    fn from(own: Short<'a, Message>) -> Self {
        Element::new(own)
    }
}
