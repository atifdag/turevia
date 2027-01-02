//! Alan çerçevesi: etiketi, açıklamayı ve hatayı kutuya bağlar.\
//! The field frame: it ties the label, the explanation and the error to the box.

use std::cell::RefCell;

use accesskit::Role;
use iced::advanced::text::{self, Paragraph as _, Renderer as _, Shaping, Wrapping};
use iced::advanced::widget::{Id, Operation, Tree};
use iced::advanced::{
    Clipboard, Layout, Renderer as _, Shell, Text, Widget, layout, overlay, renderer,
};
use iced::alignment::Vertical;
use iced::widget::text::{Alignment, LineHeight};
use iced::{Border, Element, Event, Font, Length, Point, Rectangle, Size, Theme, Vector, mouse};
use turevia_messages::Words;
use turevia_theme::{Color, Colors, size};

use crate::part::{Facts, Part};
use crate::ui::{Ui, paint};

type Paragraph = <iced::Renderer as text::Renderer>::Paragraph;

/// Satır yüksekliğinin yazı boyutuna oranı.\
/// The share of the line height to the text size.
pub(crate) const LINE: f32 = 1.3;
/// Kutunun içinde, yazının başındaki ve sonundaki boşluk.\
/// The space at the start and end of the text inside a box.
pub(crate) const INSET: f32 = size::GAP * 1.5 + 1.0;
/// Etiket yukarıdayken yazının kutudaki yeri.\
/// The place of the text in the box while the label is at the top.
pub(crate) const UNDER_LABEL: f32 = size::GAP / 2.0 + 1.0 + size::SMALL_TEXT * LINE;

/// Alanın adı, açıklaması, hatası ve durumu. Kutuların hepsi bunu alır; çerçeveyi kendileri çizer.\
/// The name, explanation, error and state of a field. Every box takes it and draws the frame
/// itself.
///
/// ```
/// use turevia_desktop::Naming;
/// use turevia_locale::Locale;
/// use turevia_messages::Words;
///
/// let words = Words::of(&Locale::TURKISH);
/// let email = Naming::new(words.email).help(words.reset_detail).required(true);
/// ```
#[derive(Debug, Clone, Default)]
pub struct Naming {
    pub(crate) id: Option<Id>,
    label: String,
    help: Option<String>,
    error: Option<String>,
    required: Option<bool>,
    bare: bool,
    /// Açıklamayı ve hatayı dıştaki çerçeve yazar.\
    /// The explanation and the error are written by the frame outside.
    outside: bool,
    /// Kutu tablo hücresini doldurur; köşeleri düzdür.\
    /// The box fills a table cell; its corners are straight.
    snug: bool,
    compact: bool,
    pub(crate) locked: bool,
}

impl Naming {
    /// Etiketiyle bir alan.\
    /// A field with its label.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            ..Self::default()
        }
    }

    /// Kutunun altındaki açıklama.\
    /// The explanation below the box.
    #[must_use]
    pub fn help(mut self, text: impl Into<String>) -> Self {
        self.help = Some(text.into());
        self
    }

    /// Hata cümlesi; varsa açıklamanın yerini alır.\
    /// The error sentence; if there is one it takes the place of the explanation.
    #[must_use]
    pub fn error(mut self, error: Option<String>) -> Self {
        self.error = error;
        self
    }

    /// Alan zorunlu mu? `false` verilirse etiketin yanında “isteğe bağlı” yazar.\
    /// Is the field required? If `false` is given, “optional” is written next to the label.
    #[must_use]
    pub fn required(mut self, required: bool) -> Self {
        self.required = Some(required);
        self
    }

    /// Etiket yazılmaz, yalnız ekran okuyucuda okunur; arama kutusu ve tablo hücresi içindir.\
    /// The label is not written and only read by the screen reader; it is for a search box and a
    /// table cell.
    #[must_use]
    pub fn bare(mut self) -> Self {
        self.bare = true;
        self
    }

    /// Yazı ve seçim kutusu düğme yüksekliğinde çizilir; araç çubuğu ve süzgeç satırı içindir. Bu
    /// boya etiket sığmadığı için yazılmaz, yalnız ekran okuyucuda okunur.\
    /// The text box and the select box are drawn as tall as a button; it is for a toolbar and a
    /// filter row. The label does not fit this height, so it is not written and only read by the
    /// screen reader.
    #[must_use]
    pub fn compact(mut self) -> Self {
        self.compact = true;
        self.bare()
    }

    /// Okunur ama değiştirilemez mi?\
    /// Can it be read but not changed?
    #[must_use]
    pub fn locked(mut self, locked: bool) -> Self {
        self.locked = locked;
        self
    }

    /// Klavye odağını [`focus`](crate::focus()) ile buraya getirmek için kullanılan kimlik.\
    /// The identity used to bring the keyboard focus here with [`focus`](crate::focus()).
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Açıklama ve hata yalnız ekran okuyucuya verilir; dıştaki çerçeve onları yazar.\
    /// The explanation and the error are only given to the screen reader; the frame outside writes
    /// them.
    pub(crate) fn told_outside(mut self) -> Self {
        self.outside = true;
        self
    }

    /// Kutu tablo hücresini doldurur.\
    /// The box fills a table cell.
    pub(crate) fn snug(mut self) -> Self {
        self.snug = true;
        self
    }

    /// Kutunun yüksekliği.\
    /// The height of the box.
    pub(crate) const fn height(&self) -> f32 {
        if self.compact {
            size::BUTTON
        } else {
            size::FIELD
        }
    }

    /// Etiketi yalnız ekran okuyucuya mı verilir?\
    /// Is its label only given to the screen reader?
    pub(crate) const fn is_bare(&self) -> bool {
        self.bare
    }

    pub(crate) fn name(&self) -> &str {
        &self.label
    }

    pub(crate) fn is_wrong(&self) -> bool {
        self.error.is_some()
    }

    /// Yazılacak etiket.\
    /// The label to write.
    pub(crate) fn written(&self, ui: &Ui) -> String {
        match self.required {
            _ if self.bare => String::new(),
            Some(false) => {
                let optional = Words::of(&ui.locale).optional;
                format!("{} ({optional})", self.label)
            }
            _ => self.label.clone(),
        }
    }

    pub(crate) fn facts(&self, role: Role) -> Facts {
        Facts {
            role,
            name: self.label.clone(),
            description: self.error.clone().or_else(|| self.help.clone()),
            wrong: self.is_wrong(),
            required: self.required == Some(true),
            ..Facts::default()
        }
    }

    /// Kutunun altına açıklamayı veya hatayı koyar. `inset`, yazının kutunun yazısıyla hizalanıp
    /// hizalanmayacağıdır.\
    /// Puts the explanation or the error under the box. `inset` is whether the text lines up with
    /// the text of the box.
    pub(crate) fn noted<'a, Message: Clone + 'a>(
        &self,
        ui: &Ui,
        inset: bool,
        content: impl Into<Element<'a, Message>>,
    ) -> Element<'a, Message> {
        let content = content.into();
        if self.outside {
            return content;
        }
        let Some(note) = self.error.as_ref().or(self.help.as_ref()) else {
            return Element::new(Noted {
                parts: vec![content],
                inset: 0.0,
                rtl: ui.rtl(),
                in_gap: false,
            });
        };
        let colors = ui.colors();
        let ink = if self.is_wrong() {
            colors.danger
        } else {
            colors.muted
        };
        let words = ui.flowing(note, ink);
        let note = Part::new(Role::Status, note.clone(), words).live();
        Element::new(Noted {
            parts: vec![content, note.into()],
            inset: if inset { INSET } else { 0.0 },
            rtl: ui.rtl(),
            in_gap: self.help.is_none(),
        })
    }

    /// Kutusu olmayan parçanın etiketi üstünde durur.\
    /// The label of a part without a box stands above it.
    pub(crate) fn headed<'a, Message: Clone + 'a>(
        &self,
        ui: &Ui,
        content: impl Into<Element<'a, Message>>,
    ) -> Element<'a, Message> {
        let label = self.written(ui);
        if label.is_empty() {
            return self.noted(ui, false, content);
        }
        let words = ui.muted(label).size(size::SMALL_TEXT);
        let words = if self.is_wrong() {
            words.color(paint(ui.colors().danger))
        } else {
            words
        };
        let column = ui.column(vec![words.into(), content.into()]);
        self.noted(ui, false, column.spacing(size::GAP / 2.0))
    }
}

/// Kutu ve altındaki yazı. Tek satırlık hata satır arasındaki boşluğa sığar, alttaki kutu kaymaz.\
/// The box and the text under it. An error of one line fits in the space between the rows, so the
/// box below does not move.
struct Noted<'a, Message> {
    parts: Vec<Element<'a, Message>>,
    inset: f32,
    rtl: bool,
    in_gap: bool,
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Noted<'_, Message> {
    fn children(&self) -> Vec<Tree> {
        self.parts.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.parts);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let limits = layout::Limits::new(Size::ZERO, limits.max());
        let content = self.parts[0].as_widget_mut();
        let content = content.layout(&mut tree.children[0], renderer, &limits);
        let mut size = Size::new(limits.max().width, content.size().height);
        // Satırı doldurmayan parça okuma yönünün başında durur.
        // A part that does not fill the row stands at the start of the reading direction.
        let start = if self.rtl {
            size.width - content.size().width
        } else {
            0.0
        };
        let mut nodes = vec![content.move_to(Point::new(start, 0.0))];
        if let Some(note) = self.parts.get_mut(1) {
            const SPACE: f32 = size::GAP / 2.0;
            let room = limits.shrink(Size::new(self.inset * 2.0, 0.0));
            let note = note.as_widget_mut();
            let node = note.layout(&mut tree.children[1], renderer, &room);
            let own = node.size();
            let x = if self.rtl {
                size.width - self.inset - own.width
            } else {
                self.inset
            };
            nodes.push(node.move_to(Point::new(x, size.height + SPACE)));
            size.height += if self.in_gap {
                (own.height - size::SMALL_TEXT * LINE).max(0.0)
            } else {
                own.height + SPACE
            };
        }
        layout::Node::with_children(size, nodes)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let places = tree.children.iter_mut().zip(layout.children());
        for (part, (tree, layout)) in self.parts.iter_mut().zip(places) {
            let part = part.as_widget_mut();
            part.operate(tree, layout, renderer, operation);
        }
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
        let places = tree.children.iter_mut().zip(layout.children());
        for (part, (tree, layout)) in self.parts.iter_mut().zip(places) {
            part.as_widget_mut().update(
                tree, event, layout, cursor, renderer, clipboard, shell, viewport,
            );
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let place = layout.children().next().expect("kutunun yeri");
        let content = self.parts[0].as_widget();
        content.mouse_interaction(&tree.children[0], place, cursor, viewport, renderer)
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
        let places = tree.children.iter().zip(layout.children());
        for (part, (tree, layout)) in self.parts.iter().zip(places) {
            let part = part.as_widget();
            part.draw(tree, renderer, theme, style, layout, cursor, viewport);
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        overlay::from_children(
            &mut self.parts,
            tree,
            layout,
            renderer,
            viewport,
            translation,
        )
    }
}

/// Kutunun zemini, kenarı ve içindeki etiket.\
/// The ground and edge of a box, and the label inside it.
pub(crate) struct Casing {
    label: String,
    /// Kutu boşken de etiket yukarıda mı?\
    /// Is the label at the top even while the box is empty?
    pub up: bool,
    font: Font,
    colors: Colors,
    rtl: bool,
    wrong: bool,
    locked: bool,
    radius: f32,
    /// Çizilen etiket; çizici ona ekran gösterilene kadar bakar.\
    /// The drawn label; the renderer looks at it until the screen is shown.
    drawn: RefCell<Option<Paragraph>>,
}

impl Casing {
    pub(crate) fn new(ui: &Ui, naming: &Naming) -> Self {
        Self {
            label: naming.written(ui),
            up: false,
            font: ui.font(),
            colors: *ui.colors(),
            rtl: ui.rtl(),
            wrong: naming.is_wrong(),
            locked: naming.locked,
            radius: if naming.snug {
                0.0
            } else {
                size::CONTROL_RADIUS
            },
            drawn: RefCell::new(None),
        }
    }

    pub(crate) fn is_locked(&self) -> bool {
        self.locked
    }

    pub(crate) fn has_label(&self) -> bool {
        !self.label.is_empty()
    }

    /// Yazının üstündeki boşluk; altındaki, kutuyu `height` yüksekliğine tamamlar.\
    /// The space above the text; the one below completes the box to the given `height`.
    pub(crate) fn above(&self, height: f32) -> f32 {
        let line = size::TEXT * LINE;
        if self.has_label() {
            let room = height - UNDER_LABEL - line - 1.0;
            UNDER_LABEL + (room / 2.0).max(0.0)
        } else {
            (height - line) / 2.0
        }
    }

    pub(crate) fn draw(
        &self,
        renderer: &mut iced::Renderer,
        bounds: Rectangle,
        viewport: &Rectangle,
        focused: bool,
        empty: bool,
    ) {
        let colors = &self.colors;
        let edge = match (self.wrong, focused) {
            (true, _) => colors.danger,
            (_, true) => colors.accent,
            _ => colors.line,
        };
        let frame = renderer::Quad {
            bounds,
            border: Border {
                color: paint(edge),
                width: if focused { size::FOCUS } else { 1.0 },
                radius: self.radius.into(),
            },
            ..renderer::Quad::default()
        };
        let ground = paint(colors.field).scale_alpha(if self.locked { 0.0 } else { 1.0 });
        renderer.fill_quad(frame, ground);
        let room = Rectangle {
            x: bounds.x + INSET,
            width: bounds.width - INSET * 2.0,
            ..bounds
        };
        if !self.has_label() {
            return;
        }
        let up = self.up || focused || !empty;
        let ink: Color = match (self.wrong, focused) {
            (true, _) => colors.danger,
            (_, true) => colors.accent,
            _ => colors.muted,
        };
        let (size, middle) = if up {
            let line = size::SMALL_TEXT * LINE;
            (size::SMALL_TEXT, size::GAP / 2.0 + 1.0 + line / 2.0)
        } else {
            (size::TEXT, size::FIELD.min(bounds.height) / 2.0)
        };
        // Etiket tek satırdır; sığmayan sözler çizilmez.
        // The label is one line; the words that do not fit are not drawn.
        let line = Rectangle {
            y: bounds.y + middle - size * LINE / 2.0,
            height: size * LINE,
            ..room
        };
        // Arapça harflerin noktaları satırdan taşar.
        // The dots of Arabic letters go beyond the line.
        let Some(clip) = line.expand(size / 2.0).intersection(viewport) else {
            return;
        };
        let label = Paragraph::with_text(Text {
            content: &self.label,
            bounds: line.size(),
            size: size.into(),
            line_height: LineHeight::Relative(LINE),
            font: self.font,
            align_x: Alignment::Default,
            align_y: Vertical::Top,
            shaping: Shaping::Advanced,
            wrapping: Wrapping::WordOrGlyph,
        });
        let x = if self.rtl {
            line.x + line.width - label.min_width()
        } else {
            line.x
        };
        renderer.fill_paragraph(&label, Point::new(x, line.y), paint(ink), clip);
        *self.drawn.borrow_mut() = Some(label);
    }
}
