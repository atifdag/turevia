//! Eş genişlikli yazının alanı: kod düzenleyicisinin ve konsol çıktısının ortak yanı.\
//! The area of monospaced text: what the code editor and the console output share.

use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;

use accesskit::Role;
use iced::advanced::text::Wrapping;
use iced::advanced::text::highlighter::{Format, Highlighter};
use iced::advanced::widget::{Id, Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, renderer};
use iced::widget::text_editor::{self, Action, Binding, Content, KeyPress, TextEditor};
use iced::{Border, Color, Element, Event, Font, Length, Pixels, Rectangle, Size, Theme, mouse};
use turevia_screens::{CodeLines, CodePart, ConsoleKind, Language};
use turevia_theme::Colors;

use crate::long_text::rewrite;
use crate::part::{Facts, Talk};
use crate::short::write;
use crate::typed::caret;
use crate::ui::paint;

/// Yazının ve satırın boyu, alanın kenar boşluğu.\
/// The size of the text and of a line, and the padding of the area.
pub(crate) const TEXT: f32 = 13.0;
pub(crate) const ROW: f32 = 20.0;
pub(crate) const EDGE: f32 = 10.0;

/// Her sistemde bulunan eş genişlikli yazı tipi.\
/// The monospaced typeface that is there on each system.
pub(crate) const MONO: Font = if cfg!(target_os = "windows") {
    Font::with_name("Consolas")
} else if cfg!(target_os = "macos") {
    Font::with_name("Menlo")
} else {
    Font::MONOSPACE
};

/// Yazının eni.\
/// The width of the text.
pub(crate) fn measure(words: &str) -> f32 {
    use iced::advanced::text::Paragraph;
    write(words, MONO, TEXT).min_width()
}

/// Bir harfin eni. Tek harfin yuvarlaması büyümesin diye ortalaması alınır.\
/// The width of a letter. The average is taken so that the rounding of one letter does not grow.
pub(crate) fn advance() -> f32 {
    measure("0000000000") / 10.0
}

/// Satırların renkleri nereden gelir?\
/// Where do the colors of the lines come from?
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Paints {
    Code(Language, Palette),
    Console(Rc<Vec<ConsoleKind>>, Palette),
}

/// Renklerin yazıda kullanılan kadarı.\
/// As much of the colors as the text uses.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Palette {
    accent: Color,
    text: Color,
    success: Color,
    warning: Color,
    danger: Color,
    muted: Color,
}

impl Palette {
    pub(crate) fn new(colors: &Colors) -> Self {
        Self {
            accent: paint(colors.accent),
            text: paint(colors.text),
            success: paint(colors.success),
            warning: paint(colors.warning),
            danger: paint(colors.danger),
            muted: paint(colors.muted),
        }
    }

    const fn code(self, part: CodePart) -> Color {
        match part {
            CodePart::Keyword => self.accent,
            CodePart::Text => self.success,
            CodePart::Number => self.warning,
            CodePart::Comment => self.muted,
        }
    }

    const fn console(self, kind: ConsoleKind) -> Color {
        match kind {
            ConsoleKind::Command => self.accent,
            ConsoleKind::Output => self.text,
            ConsoleKind::Error => self.danger,
        }
    }
}

/// Satırları sırayla renklendirir.\
/// Colors the lines one after another.
pub(crate) struct Painter {
    paints: Paints,
    lines: CodeLines,
}

impl Highlighter for Painter {
    type Settings = Paints;
    type Highlight = Color;
    type Iterator<'a> = std::vec::IntoIter<(Range<usize>, Color)>;

    fn new(paints: &Paints) -> Self {
        let language = match paints {
            Paints::Code(language, _) => *language,
            Paints::Console(..) => Language::Plain,
        };
        Self {
            paints: paints.clone(),
            lines: CodeLines::new(language),
        }
    }

    fn update(&mut self, paints: &Paints) {
        *self = Self::new(paints);
    }

    fn change_line(&mut self, line: usize) {
        self.lines.back_to(line);
    }

    fn highlight_line(&mut self, line: &str) -> Self::Iterator<'_> {
        let at = self.lines.at();
        let parts = self.lines.next(line);
        let parts: Vec<_> = match &self.paints {
            Paints::Code(_, palette) => {
                let parts = parts.into_iter();
                parts.map(|(at, part)| (at, palette.code(part))).collect()
            }
            Paints::Console(kinds, palette) => {
                let color = kinds.get(at).map(|kind| palette.console(*kind));
                color
                    .map(|color| (0..line.len(), color))
                    .into_iter()
                    .collect()
            }
        };
        parts.into_iter()
    }

    fn current_line(&self) -> usize {
        self.lines.at()
    }
}

/// Tuşun işini verir.\
/// Gives what a key does.
type Bind<Message> = fn(KeyPress) -> Option<Binding<Message>>;

/// Yazının kendisi `text` içindedir; yapılan her iş `on_action` ile çağırana gider ve onu çağıran
/// uygular.\
/// The text itself is in `text`; everything done goes to the caller through `on_action`, and the
/// caller applies it.
pub(crate) struct Pad<Message> {
    pub id: Id,
    pub label: String,
    /// Ekran okuyucunun okuduğu yazı.\
    /// The text read by the screen reader.
    pub told: String,
    pub text: Rc<RefCell<Content>>,
    pub paints: Paints,
    pub selection: Color,
    /// Verilen en; yoksa alanın eni kullanılır ve satırlar bölünür.\
    /// The given width; if there is none, the width of the area is used and the lines are broken.
    pub width: Option<f32>,
    pub least: f32,
    pub read_only: bool,
    pub on_action: fn(Action) -> Message,
    pub bind: Bind<Message>,
}

/// Ekran okuyucunun yazdığı; sonraki olayda yazının yerine konur.\
/// What the screen reader wrote; it takes the place of the text on the next event.
#[derive(Default)]
struct Written(Option<String>);

type Editor<'e, Message> = TextEditor<'e, Painter, Message>;

impl<Message: Clone + 'static> Pad<Message> {
    /// Iced'in kutusu yazıyı ödünç alır; bu yüzden her çağrıda yeniden kurulur.\
    /// The box of Iced borrows the text, so it is built again at every call.
    fn editor<'e>(&self, text: &'e Content) -> Editor<'e, Message> {
        let Palette { text: ink, .. } = match &self.paints {
            Paints::Code(_, palette) | Paints::Console(_, palette) => *palette,
        };
        let selection = self.selection;
        let color = |color: &Color, _: &Theme| Format {
            color: Some(*color),
            font: None,
        };
        let editor = TextEditor::new(text)
            .id(self.id.clone())
            .on_action(self.on_action)
            .key_binding(self.bind)
            // En az boya iç boşluk sonradan eklenir.
            // The padding is added to the least height afterwards.
            .min_height((self.least - 2.0 * EDGE).max(0.0))
            .padding(EDGE)
            .font(MONO)
            .size(TEXT)
            .line_height(Pixels(ROW))
            .style(move |_, _| text_editor::Style {
                background: Color::TRANSPARENT.into(),
                border: Border::default(),
                placeholder: ink,
                value: ink,
                selection,
            });
        let editor = match self.width {
            Some(width) => editor.width(width).wrapping(Wrapping::None),
            None => editor.wrapping(Wrapping::WordOrGlyph),
        };
        editor.highlight_with::<Painter>(self.paints.clone(), color)
    }
}

fn widget<'w, 'e, Message: Clone + 'static>(
    editor: &'w Editor<'e, Message>,
) -> &'w dyn Widget<Message, Theme, iced::Renderer> {
    editor
}

fn widget_mut<'w, 'e, Message: Clone + 'static>(
    editor: &'w mut Editor<'e, Message>,
) -> &'w mut dyn Widget<Message, Theme, iced::Renderer> {
    editor
}

impl<Message: Clone + 'static> Widget<Message, Theme, iced::Renderer> for Pad<Message> {
    fn children(&self) -> Vec<Tree> {
        let text = self.text.borrow();
        let editor = self.editor(&text);
        vec![Tree {
            tag: widget(&editor).tag(),
            state: widget(&editor).state(),
            children: Vec::new(),
        }]
    }

    fn diff(&self, tree: &mut Tree) {
        let text = self.text.borrow();
        let editor = self.editor(&text);
        if tree.children.is_empty() {
            tree.children = self.children();
        }
        widget(&editor).diff(&mut tree.children[0]);
    }

    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Written>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Written::default())
    }

    fn size(&self) -> Size<Length> {
        let width = self.width.map_or(Length::Fill, Length::Fixed);
        Size::new(width, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let text = self.text.borrow();
        let mut editor = self.editor(&text);
        // Kayan alan en az kendi boyunu ister; kısa yazı ondan uzun olup kaymamalıdır.
        // The scrolling area asks for at least its own height; a short text must not become taller
        // than that and scroll.
        let limits = layout::Limits::new(Size::ZERO, limits.max());
        widget_mut(&mut editor).layout(&mut tree.children[0], renderer, &limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let text = self.text.borrow();
        let mut talk = Talk {
            facts: Facts {
                role: Role::MultilineTextInput,
                name: self.label.clone(),
                value: Some(self.told.clone()),
                caret: Some(caret(&self.told, text.cursor())),
                read_only: self.read_only,
                writable: !self.read_only,
                focusable: true,
                ..Facts::default()
            },
            ..Talk::default()
        };
        operation.custom(None, layout.bounds(), &mut talk);
        let written: &mut Written = tree.state.downcast_mut();
        written.0 = talk.text.or(written.0.take());
        let mut editor = self.editor(&text);
        operation.traverse(&mut |operation| {
            let editor = widget_mut(&mut editor);
            editor.operate(&mut tree.children[0], layout, renderer, operation);
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let written: &mut Written = tree.state.downcast_mut();
        for action in written.0.take().map_or_else(Vec::new, rewrite) {
            shell.publish((self.on_action)(action));
        }
        let text = self.text.borrow();
        let mut editor = self.editor(&text);
        widget_mut(&mut editor).update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let text = self.text.borrow();
        let editor = self.editor(&text);
        widget(&editor).mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let text = self.text.borrow();
        let editor = self.editor(&text);
        widget(&editor).draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }
}

impl<'a, Message: Clone + 'static> From<Pad<Message>> for Element<'a, Message> {
    fn from(own: Pad<Message>) -> Self {
        Element::new(own)
    }
}
