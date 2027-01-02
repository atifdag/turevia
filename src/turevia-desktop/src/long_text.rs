use std::sync::Arc;

use accesskit::Role;
use iced::advanced::graphics::text::cosmic_text::LayoutRun;
use iced::advanced::text::highlighter::PlainText;
use iced::advanced::text::{self, Editor as _, Renderer as _, Shaping, Text, Wrapping};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Renderer as _, Shell, Widget, layout, renderer};
use iced::keyboard::{self, Key, key::Named};
use iced::widget::text::LineHeight;
use iced::widget::text_editor::{self, Action, Content, Edit, TextEditor};
use iced::{
    Border, Element, Event, Font, Length, Padding, Point, Rectangle, Size, Theme, Vector,
    alignment, mouse,
};
use turevia_theme::{Colors, size};
use turevia_validation::Input;

use crate::edit_menu::edited;
use crate::frame::{Casing, INSET, LINE, Naming};
use crate::part::{Facts, Talk};
use crate::rtl::{self, Blink, has_rtl};
use crate::typed::caret;
use crate::ui::{Ui, paint};

/// Kutunun gösterdiği satır sayısı; fazlası kutunun içinde kayar.\
/// How many lines the box shows; the rest scrolls inside it.
const LINES: f32 = 4.0;

type OnEdit<'a, Message> = Box<dyn Fn(Input) -> Message + 'a>;
type Editor<'e> = TextEditor<'e, PlainText, Action>;
type Twin = <iced::Renderer as text::Renderer>::Editor;

/// Çok satırlı yazı kutusu. Yazı uygulamanındır; `on_edit` her değişiklikte yeni yazıyı verir.\
/// A text box of several lines. The text belongs to the app; `on_edit` gives the new text at every
/// change.
pub struct LongText<'a, Message> {
    ui: Ui,
    naming: Naming,
    value: String,
    on_edit: OnEdit<'a, Message>,
    lines: f32,
    placeholder: String,
    on_submit: Option<Message>,
}

impl<'a, Message> LongText<'a, Message> {
    /// Adı ve içindeki yazıyla bir kutu.\
    /// A box with its name and the text inside.
    pub fn new(
        ui: &Ui,
        naming: &Naming,
        value: impl Into<String>,
        on_edit: impl Fn(Input) -> Message + 'a,
    ) -> Self {
        Self {
            ui: *ui,
            naming: naming.clone(),
            value: value.into(),
            on_edit: Box::new(on_edit),
            lines: LINES,
            placeholder: String::new(),
            on_submit: None,
        }
    }

    /// Bu kadar satırlık yer kaplar.\
    /// Takes the room of this many lines.
    pub(crate) fn lines(mut self, lines: f32) -> Self {
        self.lines = lines;
        self
    }

    /// Kutu boşken görünen yazı.\
    /// The text seen while the box is empty.
    pub(crate) fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = text.into();
        self
    }

    /// Enter'a basılınca gönderilecek ileti; Shift+Enter alt satıra geçer.\
    /// The message to send when Enter is pressed; Shift+Enter goes to a new line.
    pub(crate) fn on_submit(mut self, message: Message) -> Self {
        self.on_submit = Some(message);
        self
    }
}

impl<'a, Message: Clone + 'a> From<LongText<'a, Message>> for Element<'a, Message> {
    fn from(own: LongText<'a, Message>) -> Self {
        let mut facts = own.naming.facts(Role::MultilineTextInput);
        facts.focusable = true;
        facts.read_only = own.naming.locked;
        facts.writable = !own.naming.locked;
        facts.value = Some(own.value.clone());
        let mut casing = Casing::new(&own.ui, &own.naming);
        casing.up = false;
        let lines = Lines {
            id: own.naming.id.clone(),
            font: own.ui.font(),
            rtl: own.ui.rtl(),
            colors: *own.ui.colors(),
            casing,
            facts,
            value: own.value,
            on_edit: own.on_edit,
            lines: own.lines,
            placeholder: own.placeholder,
            on_submit: own.on_submit,
        };
        let lines = edited(&own.ui, own.naming.id.clone(), Element::new(lines), true);
        own.naming.noted(&own.ui, true, lines)
    }
}

struct Lines<'a, Message> {
    id: Option<iced::advanced::widget::Id>,
    font: Font,
    rtl: bool,
    colors: Colors,
    casing: Casing,
    facts: Facts,
    value: String,
    on_edit: OnEdit<'a, Message>,
    lines: f32,
    placeholder: String,
    on_submit: Option<Message>,
}

struct State {
    content: Content,
    /// Kutudakinin eşi. Iced satırların yerini vermez; sağdan sola yazı buradan çizilir.\
    /// The twin of what is in the box. Iced does not give the places of the lines; right to left text
    /// is drawn from here.
    twin: Twin,
    blink: Blink,
    /// Uygulamanın en son bildiği yazı.\
    /// The text the app knew last.
    given: String,
    /// Ekran okuyucunun yazdığı; sonraki olayda kutuya konur.\
    /// What the screen reader wrote; it is put in the box on the next event.
    text: Option<String>,
}

impl<Message> Lines<'_, Message> {
    /// Yazıyı Iced değil kutu mu çizer?\
    /// Does the box draw the text and not Iced?
    fn draws(&self, state: &State) -> bool {
        self.rtl || has_rtl(&state.given)
    }

    fn padding(&self) -> Padding {
        Padding {
            top: self.casing.above(size::FIELD),
            right: INSET,
            bottom: size::GAP,
            left: INSET,
        }
    }

    fn height(&self) -> f32 {
        let above = self.casing.above(size::FIELD);
        above + self.lines * size::TEXT * LINE + size::GAP
    }

    /// Iced'in kutusu yazıyı ödünç alır; bu yüzden her çağrıda yeniden kurulur.\
    /// The box of Iced borrows the text, so it is built again at every call.
    fn editor<'e>(&'e self, content: &'e Content) -> Editor<'e> {
        let colors = self.colors;
        let mut editor = TextEditor::new(content)
            .on_action(|action| action)
            .placeholder(self.placeholder.as_str())
            .font(self.font)
            .size(size::TEXT)
            .line_height(LineHeight::Relative(LINE))
            .height(self.height())
            .padding(self.padding())
            .style(move |_, _| text_editor::Style {
                background: iced::Color::TRANSPARENT.into(),
                border: Border::default(),
                placeholder: paint(colors.muted),
                value: paint(colors.text),
                selection: paint(colors.accent).scale_alpha(0.35),
            });
        if let Some(id) = &self.id {
            editor = editor.id(id.clone());
        }
        editor
    }
}

/// Satırın sağa kayması. Sağdan sola dilde soldan sağa satır da sağa dayanır.\
/// How far the line moves to the right. In a right to left language a left to right line is aligned
/// to the right too.
fn shift(run: &LayoutRun<'_>, width: f32, rtl: bool) -> f32 {
    if rtl && !run.rtl {
        (width - run.line_w).max(0.0)
    } else {
        0.0
    }
}

/// Basılan yerin, satırı kaydırılmamış yazıdaki karşılığı.\
/// Where a pressed place is in the text whose lines are not moved.
fn unshifted(twin: &Twin, at: Point, rtl: bool) -> Point {
    let width = twin.bounds().width;
    let runs = twin.buffer().layout_runs();
    let run = runs.take_while(|run| run.line_top <= at.y).last();
    let moved = run.map_or(0.0, |run| shift(&run, width, rtl));
    Point::new(at.x - moved, at.y)
}

/// Yazının yerine yenisini koyan işler.\
/// The actions that put a new text in place of the old one.
pub(crate) fn rewrite(text: String) -> Vec<Action> {
    vec![Action::SelectAll, Action::Edit(Edit::Paste(Arc::new(text)))]
}

impl<Message> Lines<'_, Message> {
    /// Yazıyı, imleci ve seçimi yazının yönüne göre çizer.\
    /// Draws the text, the caret and the selection by the direction of the text.
    fn draw_rtl(
        &self,
        state: &State,
        focused: bool,
        renderer: &mut iced::Renderer,
        room: Rectangle,
    ) {
        let ink = paint(self.colors.text);
        if state.content.is_empty() && !self.placeholder.is_empty() {
            let (align_x, x) = if self.rtl {
                (text::Alignment::Right, room.x + room.width)
            } else {
                (text::Alignment::Default, room.x)
            };
            let hint = Text {
                content: self.placeholder.clone(),
                bounds: room.size(),
                size: size::TEXT.into(),
                line_height: LineHeight::Relative(LINE),
                font: self.font,
                align_x,
                align_y: alignment::Vertical::Top,
                shaping: Shaping::Advanced,
                wrapping: Wrapping::default(),
            };
            renderer.fill_text(hint, Point::new(x, room.y), paint(self.colors.muted), room);
        }

        let at = state.twin.cursor();
        let caret = (at.position.line, at.position.column);
        let chosen = at.selection.map(|other| (other.line, other.column));
        let chosen = chosen.filter(|other| *other != caret);
        let range = chosen.map(|other| [caret.min(other), caret.max(other)]);
        let mut place = None;
        let mut grounds = Vec::new();
        for run in state.twin.buffer().layout_runs() {
            let moved = shift(&run, room.width, self.rtl);
            let line = Rectangle {
                y: room.y + run.line_top,
                height: run.line_height,
                ..room
            };
            if let Some(clip) = line.intersection(&room) {
                let at = room.position() + Vector::new(moved, 0.0);
                renderer.fill_editor(&state.twin, at, ink, clip);
            }
            let mark = |x: f32, width: f32| Rectangle {
                x: (room.x + moved + x).min(room.x + room.width - width),
                width,
                ..line
            };
            let ground = range.and_then(|range| rtl::chosen(&run, range));
            grounds.extend(ground.map(|[x, width]| mark(x, width)));
            if run.line_i == caret.0 {
                // Satırın sonundaki boşluk kayarken yitebilir; imleç o zaman satırın ucunda kalır.
                // The space at the end of a line may be lost in wrapping; the caret then stays at
                // the end of the line.
                let tip = if run.rtl { 0.0 } else { run.line_w };
                let first = run.glyphs.iter().map(|one| one.start).min();
                let x = rtl::caret(&run, caret.1).map(|x| (x, true));
                let x = x.or_else(|| (first.unwrap_or(0) <= caret.1).then_some((tip, false)));
                let found = matches!(place, Some((_, true)));
                if let Some((x, sure)) = x.filter(|(_, sure)| *sure || !found) {
                    place = Some((mark(x, rtl::CARET), sure));
                }
            }
        }
        if !focused || !state.blink.front() {
            return;
        }
        let color = paint(self.colors.accent).scale_alpha(0.35);
        let caret = place.filter(|_| range.is_none() && state.blink.is_on());
        let caret = caret.map(|(caret, _)| (caret, ink));
        let grounds = grounds.into_iter().map(|ground| (ground, color));
        for (mark, color) in grounds.chain(caret) {
            if let Some(bounds) = mark.intersection(&room) {
                let mark = renderer::Quad {
                    bounds,
                    ..renderer::Quad::default()
                };
                renderer.fill_quad(mark, color);
            }
        }
    }
}

/// Shift'siz Enter mi?\
/// Is it Enter without Shift?
fn sends(event: &Event) -> bool {
    matches!(event, Event::Keyboard(keyboard::Event::KeyPressed {
        key: Key::Named(Named::Enter),
        modifiers,
        ..
    }) if modifiers.is_empty())
}

fn widget<'w, 'e>(editor: &'w Editor<'e>) -> &'w dyn Widget<Action, Theme, iced::Renderer> {
    editor
}

fn widget_mut<'w, 'e>(
    editor: &'w mut Editor<'e>,
) -> &'w mut dyn Widget<Action, Theme, iced::Renderer> {
    editor
}

impl<Message: Clone> Widget<Message, Theme, iced::Renderer> for Lines<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            content: Content::with_text(&self.value),
            twin: Twin::with_text(&self.value),
            blink: Blink::new(),
            given: self.value.clone(),
            text: None,
        })
    }

    fn children(&self) -> Vec<Tree> {
        let content = Content::new();
        vec![Tree::new(widget(&self.editor(&content)))]
    }

    fn diff(&self, tree: &mut Tree) {
        let state: &mut State = tree.state.downcast_mut();
        if state.given == self.value {
            return;
        }
        state.given.clone_from(&self.value);
        // Yalnız uygulamanın koyduğu yazı kutuyu yeniler; yoksa imleç yerini yitirirdi.
        // Only a text put by the app renews the box; otherwise the caret would lose its place.
        if state.content.text() != self.value {
            state.content = Content::with_text(&self.value);
            state.twin = Twin::with_text(&self.value);
        }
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
        let state: &mut State = tree.state.downcast_mut();
        let mut editor = self.editor(&state.content);
        let limits = layout::Limits::new(Size::ZERO, limits.max());
        let node = widget_mut(&mut editor).layout(&mut tree.children[0], renderer, &limits);
        drop(editor);
        state.twin.update(
            node.bounds().shrink(self.padding()).size(),
            self.font,
            size::TEXT.into(),
            LineHeight::Relative(LINE),
            Wrapping::default(),
            &mut PlainText,
        );
        node
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let mut talk = Talk {
            facts: self.facts.clone(),
            ..Talk::default()
        };
        let state: &mut State = tree.state.downcast_mut();
        talk.facts.caret = Some(caret(&self.value, state.content.cursor()));
        operation.custom(None, layout.bounds(), &mut talk);
        state.text = talk.text.or(state.text.take());
        let mut editor = self.editor(&state.content);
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
        if let (Some(message), true) = (&self.on_submit, sends(event)) {
            let inner: &text_editor::State<PlainText> = tree.children[0].state.downcast_ref();
            if inner.is_focused() {
                shell.publish(message.clone());
                shell.capture_event();
                return;
            }
        }
        let state: &mut State = tree.state.downcast_mut();
        state.blink.heed(event);
        let mut actions = state.text.take().map_or_else(Vec::new, rewrite);
        let mut own = Shell::new(&mut actions);
        if shell.is_event_captured() {
            own.capture_event();
        }
        let mut editor = self.editor(&state.content);
        widget_mut(&mut editor).update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            &mut own,
            viewport,
        );
        drop(editor);
        if own.is_event_captured() {
            shell.capture_event();
        }
        shell.request_redraw_at(own.redraw_request());
        shell.request_input_method(own.input_method());
        if actions.is_empty() {
            return;
        }
        let mut told = false;
        let draws = self.draws(state);
        for action in actions {
            let action = match action {
                Action::Click(at) if draws => Action::Click(unshifted(&state.twin, at, self.rtl)),
                Action::Drag(at) if draws => Action::Drag(unshifted(&state.twin, at, self.rtl)),
                action => action,
            };
            let edits = action.is_edit();
            if !(edits && self.casing.is_locked()) {
                state.twin.perform(action.clone());
                state.content.perform(action);
            }
            if edits {
                let text = state.content.text();
                if text != state.given {
                    state.given.clone_from(&text);
                    shell.publish((self.on_edit)(Input::at_end(text)));
                    told = true;
                }
            }
        }
        // Yazı uygulamaya gittiyse ekran zaten yeniden kurulur. Eldeki ekran bir daha
        // yerleştirilseydi eski yazıyı geri koyar, imleç başa dönerdi.
        // If the text went to the app the screen is built again anyway. Laying out the present one
        // once more would put the old text back and take the caret to the start.
        if !told {
            shell.invalidate_layout();
        }
        shell.request_redraw();
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let state: &State = tree.state.downcast_ref();
        let editor = self.editor(&state.content);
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
        let state: &State = tree.state.downcast_ref();
        let inner: &text_editor::State<PlainText> = tree.children[0].state.downcast_ref();
        let empty = state.content.is_empty();
        self.casing.draw(
            renderer,
            layout.bounds(),
            viewport,
            inner.is_focused(),
            empty,
        );
        if self.draws(state) {
            let bounds = layout.bounds().shrink(self.padding());
            self.draw_rtl(state, inner.is_focused(), renderer, bounds);
            return;
        }
        let editor = self.editor(&state.content);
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
