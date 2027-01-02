use std::cell::RefCell;

use accesskit::Role;
use iced::advanced::Renderer as _;
use iced::advanced::text::{Paragraph as _, Renderer as _, Shaping, Text, Wrapping};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget, layout, overlay, renderer, text};
use iced::alignment::{self, Alignment, Horizontal};
use iced::keyboard::{self, Key, key::Named};
use iced::widget::container;
use iced::widget::text::LineHeight;
use iced::widget::text_input::{self, TextInput, Value};
use iced::{
    Border, Color, Element, Event, Font, Length, Padding, Point, Rectangle, Size, Theme, Vector,
    mouse,
};
use turevia_messages::Words;
use turevia_theme::{Icon, size};
use turevia_validation::Input;

use crate::Button;
use crate::edit_menu::edited;
use crate::frame::{Casing, INSET, LINE, Naming};
use crate::local::{Local, Wish};
use crate::part::{Facts, Talk};
use crate::rtl::{self, Blink, has_rtl};
use crate::ui::{Ui, paint};

type Paragraph = <iced::Renderer as text::Renderer>::Paragraph;
type Inner = text_input::State<Paragraph>;
type OnKey<'a, Message> = Box<dyn Fn(Named) -> Option<Message> + 'a>;

/// Kutunun içinde olan.\
/// What happened inside the box.
#[derive(Debug, Clone)]
enum Typed {
    Text(String),
    Submit,
}

/// Tek satırlık yazı kutusu.\
/// A one-line text box.
///
/// Kutudaki yazı uygulamanındır: `on_edit` yeni yazıyı ve imlecin yerini verir, uygulamanın geri
/// verdiği yazıda imleç söylenen yerde durur.\
/// The text belongs to the app: `on_edit` gives the new text and the place of the caret, and in the
/// text the app gives back the caret stands where it is told.
///
/// ```
/// use turevia_desktop::{Naming, TextBox, Ui};
/// use turevia_messages::Words;
/// use turevia_theme::Theme;
/// use turevia_validation::Input;
///
/// #[derive(Clone)]
/// enum Message {
///     Name(Input),
/// }
///
/// fn name<'a>(ui: &Ui, value: Input) -> iced::Element<'a, Message> {
///     TextBox::new(ui, &Naming::new(Words::of(&ui.locale).full_name), value, Message::Name).into()
/// }
/// ```
pub struct TextBox<'a, Message> {
    ui: Ui,
    naming: Naming,
    value: Input,
    role: Role,
    expanded: Option<bool>,
    placeholder: String,
    secret: bool,
    number: bool,
    sides: Vec<Side<'a, Message>>,
    on_edit: Box<dyn Fn(Input) -> Message + 'a>,
    on_submit: Option<Message>,
    on_click: Option<Message>,
    on_key: Option<OnKey<'a, Message>>,
}

/// Kutunun başında veya sonunda duran öğe.\
/// An item at the start or end of the box.
struct Side<'a, Message> {
    item: Element<'a, Message>,
    start: bool,
    /// Yazının yanında durur ve kutu boşken görünmez.\
    /// It stands next to the text and is not seen while the box is empty.
    beside: bool,
}

impl<'a, Message: Clone + 'a> TextBox<'a, Message> {
    /// Adı ve içindeki yazıyla bir kutu.\
    /// A box with its name and the text inside.
    pub fn new(
        ui: &Ui,
        naming: &Naming,
        value: Input,
        on_edit: impl Fn(Input) -> Message + 'a,
    ) -> Self {
        Self {
            ui: *ui,
            naming: naming.clone(),
            value,
            role: Role::TextInput,
            expanded: None,
            placeholder: String::new(),
            secret: false,
            number: false,
            sides: Vec::new(),
            on_edit: Box::new(on_edit),
            on_submit: None,
            on_click: None,
            on_key: None,
        }
    }

    /// Yazılanı gizler; parola içindir.\
    /// Hides what is typed; for passwords.
    #[must_use]
    pub fn secret(mut self, secret: bool) -> Self {
        self.secret = secret;
        self
    }

    /// Kutu boşken görünen yazı.\
    /// The text shown while the box is empty.
    #[must_use]
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = text.into();
        self
    }

    /// Sayı ve para sona yaslanır.\
    /// Numbers and money lean on the end.
    #[must_use]
    pub fn number(mut self) -> Self {
        self.number = true;
        self
    }

    /// Yazının sonunda duran birim, örneğin `%`.\
    /// The unit at the end of the text, for example `%`.
    #[must_use]
    pub fn unit(self, unit: impl Into<String>) -> Self {
        let words = container(self.ui.muted(unit.into()));
        self.side(
            words.padding(iced::Padding::default().horizontal(size::GAP / 2.0)),
            false,
            true,
        )
    }

    /// Yazının başında duran işaret, örneğin `₺`.\
    /// The sign at the start of the text, for example `₺`.
    #[must_use]
    pub fn sign(self, sign: impl Into<String>) -> Self {
        let words = self.ui.muted(sign.into());
        self.side(words, true, true)
    }

    /// Kutunun başında duran simge.\
    /// The icon at the start of the box.
    #[must_use]
    pub fn icon(self, icon: Icon) -> Self {
        let drawing = self.ui.icon(icon, self.ui.colors().muted);
        self.side(drawing, true, false)
    }

    /// Kutunun sonunda duran düğme.\
    /// The button at the end of the box.
    #[must_use]
    pub fn tail(self, item: impl Into<Element<'a, Message>>) -> Self {
        self.side(item, false, false)
    }

    pub(crate) fn side(
        mut self,
        item: impl Into<Element<'a, Message>>,
        start: bool,
        beside: bool,
    ) -> Self {
        self.sides.push(Side {
            item: item.into(),
            start,
            beside,
        });
        self
    }

    /// Enter basılınca gönderilecek ileti.\
    /// The message to send when Enter is pressed.
    #[must_use]
    pub fn on_submit(mut self, message: Message) -> Self {
        self.on_submit = Some(message);
        self
    }

    /// Kutuya basılınca gönderilecek ileti.\
    /// The message to send when the box is pressed.
    pub(crate) fn on_click(mut self, message: Message) -> Self {
        self.on_click = Some(message);
        self
    }

    /// `on_key` tuşu kutudan önce görür.\
    /// `on_key` sees the key before the box does.
    pub(crate) fn on_key(mut self, on_key: impl Fn(Named) -> Option<Message> + 'a) -> Self {
        self.on_key = Some(Box::new(on_key));
        self
    }

    /// Altında liste açılan kutu.\
    /// A box under which a list opens.
    pub(crate) fn list(mut self, open: bool) -> Self {
        self.role = Role::EditableComboBox;
        self.expanded = Some(open);
        self
    }
}

impl<'a, Message: Clone + 'a> From<TextBox<'a, Message>> for Element<'a, Message> {
    fn from(own: TextBox<'a, Message>) -> Self {
        let ui = own.ui;
        let colors = *ui.colors();
        let mut casing = Casing::new(&ui, &own.naming);
        casing.up = !own.placeholder.is_empty();
        let height = own.naming.height();
        let above = casing.above(height);
        let end = own.number != ui.rtl();
        // Baştaki işaretin yanında yazı içerlemez.
        // Next to a sign at the start the text is not set in.
        let start = if own.sides.iter().any(|side| side.start) {
            size::GAP
        } else {
            INSET
        };
        let (left, right) = if ui.rtl() {
            (INSET, start)
        } else {
            (start, INSET)
        };
        let (ink, ground) = (paint(colors.text), paint(colors.accent).scale_alpha(0.35));
        // Yazıyı kutu çiziyorsa Iced'in çizdiği görünmez.
        // If the box draws the text, what Iced draws is not seen.
        let drawn = (!own.secret && has_rtl(&own.value.text)).then(|| (ui.font(), ink, ground));
        let (shown, lit) = match drawn {
            Some(_) => (Color::TRANSPARENT, Color::TRANSPARENT),
            None => (ink, ground),
        };
        let mut input = TextInput::new(&own.placeholder, &own.value.text)
            .on_input(Typed::Text)
            .on_paste(Typed::Text)
            .secure(own.secret)
            .font(ui.font())
            .size(size::TEXT)
            .line_height(LineHeight::Relative(LINE))
            .padding(Padding {
                top: above,
                right,
                bottom: height - above - size::TEXT * LINE,
                left,
            })
            .align_x(if end {
                Horizontal::Right
            } else {
                Horizontal::Left
            })
            .style(move |_, _| text_input::Style {
                background: iced::Color::TRANSPARENT.into(),
                border: Border::default(),
                icon: paint(colors.muted),
                placeholder: paint(colors.muted),
                value: shown,
                selection: lit,
            });
        if own.on_submit.is_some() {
            input = input.on_submit(Typed::Submit);
        }
        if let Some(id) = &own.naming.id {
            input = input.id(id.clone());
        }
        let mut facts = own.naming.facts(own.role);
        facts.focusable = true;
        facts.read_only = own.naming.locked;
        facts.writable = !own.naming.locked;
        facts.expanded = own.expanded;
        facts.tell_state(&ui);
        if own.secret {
            facts.role = Role::PasswordInput;
        } else {
            facts.value = Some(own.value.text.clone());
        }
        let frame = Frame {
            input: input.into(),
            sides: own.sides,
            value: own.value,
            facts,
            rtl: ui.rtl(),
            end,
            own: drawn,
            drawn: RefCell::new(None),
            height,
            casing,
            on_edit: own.on_edit,
            on_submit: own.on_submit,
            on_click: own.on_click,
            on_key: own.on_key,
        };
        let frame = edited(&ui, own.naming.id.clone(), Element::new(frame), false);
        own.naming.noted(&ui, true, frame)
    }
}

/// Parola kutusu; sonundaki düğme yazılanı gösterir ve gizler.\
/// Password box; the button at its end shows and hides what is written.
pub struct PasswordBox<'a, Message> {
    ui: Ui,
    naming: Naming,
    value: Input,
    on_edit: Box<dyn Fn(Input) -> Message + 'a>,
    on_submit: Option<Message>,
}

impl<'a, Message: Clone + 'a> PasswordBox<'a, Message> {
    /// Adı ve içindeki yazıyla bir kutu.\
    /// A box with its name and the text inside.
    pub fn new(
        ui: &Ui,
        naming: &Naming,
        value: Input,
        on_edit: impl Fn(Input) -> Message + 'a,
    ) -> Self {
        Self {
            ui: *ui,
            naming: naming.clone(),
            value,
            on_edit: Box::new(on_edit),
            on_submit: None,
        }
    }

    /// Enter basılınca gönderilecek ileti.\
    /// The message to send when Enter is pressed.
    #[must_use]
    pub fn on_submit(mut self, message: Message) -> Self {
        self.on_submit = Some(message);
        self
    }
}

#[derive(Clone)]
enum Secret {
    Typed(Input),
    Submit,
    Turn,
}

impl<'a, Message: Clone + 'a> From<PasswordBox<'a, Message>> for Element<'a, Message> {
    fn from(own: PasswordBox<'a, Message>) -> Self {
        let (ui, naming, value) = (own.ui, own.naming, own.value);
        let (on_edit, on_submit) = (own.on_edit, own.on_submit);
        Local::new(
            naming.id.clone(),
            || false,
            move |shown: &bool| {
                let words = Words::of(&ui.locale);
                let (icon, label) = if *shown {
                    (Icon::Hide, words.hide_password)
                } else {
                    (Icon::Show, words.show_password)
                };
                let turn = Button::only_icon(&ui, icon, label).on_press(Secret::Turn);
                TextBox::new(&ui, &naming, value.clone(), Secret::Typed)
                    .secret(!shown)
                    .tail(turn)
                    .on_submit(Secret::Submit)
                    .into()
            },
            move |shown, event, out| {
                match event {
                    Secret::Typed(input) => out.push(on_edit(input)),
                    Secret::Submit => out.extend(on_submit.clone()),
                    Secret::Turn => *shown = !*shown,
                }
                Wish::NONE
            },
        )
        .into()
    }
}

/// Yazı kutusunun çerçevesi: imleci yerinde tutar ve kutuyu ekran okuyucuya tanıtır.\
/// The frame of the text box: it keeps the caret in place and introduces the box to the screen
/// reader.
struct Frame<'a, Message> {
    input: Element<'a, Typed>,
    sides: Vec<Side<'a, Message>>,
    value: Input,
    facts: Facts,
    rtl: bool,
    /// Yazı sağa mı dayalı?\
    /// Is the text aligned to the right?
    end: bool,
    /// Sağdan sola yazıyı kutu kendisi çizer; yazı tipi, yazının ve seçimin rengi.\
    /// The box draws right to left text itself; the font, the color of the text and of the selection.
    own: Option<(Font, Color, Color)>,
    drawn: RefCell<Option<Paragraph>>,
    height: f32,
    casing: Casing,
    on_edit: Box<dyn Fn(Input) -> Message + 'a>,
    on_submit: Option<Message>,
    on_click: Option<Message>,
    on_key: Option<OnKey<'a, Message>>,
}

struct State {
    given: Input,
    /// Uygulamaya yeni yazı gönderildi; geri verdiği yazıda imleç yeniden konur.\
    /// A new text was sent to the app; the caret is put again in the text it gives back.
    sent: bool,
    /// Yazı değişti; süren fareyle seçim bırakılır. Iced, seçimin başını eski yazıya göre tutar ve
    /// yeni yazı kısaysa program durur.\
    /// The text changed; a selection going on with the mouse is let go. Iced keeps the start of the
    /// selection by the old text, and the program stops if the new one is shorter.
    changed: bool,
    /// Ekran okuyucunun yazdığı; sonraki olayda uygulamaya gönderilir.\
    /// What the screen reader wrote; it is sent to the app on the next event.
    text: Option<String>,
    blink: Blink,
}

impl<Message: Clone> Widget<Message, Theme, iced::Renderer> for Frame<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            given: self.value.clone(),
            sent: false,
            changed: false,
            text: None,
            blink: Blink::new(),
        })
    }

    fn children(&self) -> Vec<Tree> {
        let mut all = vec![Tree::new(&self.input)];
        all.extend(self.sides.iter().map(|side| Tree::new(&side.item)));
        all
    }

    fn diff(&self, tree: &mut Tree) {
        tree.children[0].diff(&self.input);
        tree.children.truncate(self.sides.len() + 1);
        for (index, side) in self.sides.iter().enumerate() {
            match tree.children.get_mut(index + 1) {
                Some(tree) => tree.diff(&side.item),
                None => tree.children.push(Tree::new(&side.item)),
            }
        }
        let state: &mut State = tree.state.downcast_mut();
        if std::mem::take(&mut state.sent) || state.given != self.value {
            state.changed |= state.given.text != self.value.text;
            state.given = self.value.clone();
            let before: String = self.value.text.chars().take(self.value.caret).collect();
            let input: &mut Inner = tree.children[0].state.downcast_mut();
            input.move_cursor_to(Value::new(&before).len());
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
        let width = limits.max().width;
        let loose = layout::Limits::new(Size::ZERO, limits.max());
        let (first, rest) = tree.children.split_at_mut(1);
        let edge = size::GAP / 2.0 + 1.0;
        let (mut start, mut end) = (0.0_f32, 0.0_f32);
        // Yazının yanındaki işaret, etiketin altındaki yazıyla aynı hizada durur.
        // A sign next to the text lines up with the text under the label.
        let lift = self.casing.above(self.height) - (self.height - size::TEXT * LINE) / 2.0;
        let mut nodes = Vec::new();
        for (side, tree) in self.sides.iter_mut().zip(rest) {
            let node = side.item.as_widget_mut().layout(tree, renderer, &loose);
            let own = node.size();
            let taken = if side.start { &mut start } else { &mut end };
            if *taken == 0.0 {
                *taken = if side.start { INSET } else { edge };
            }
            let at = if side.start == self.rtl {
                width - *taken - own.width
            } else {
                *taken
            };
            *taken += own.width;
            let down = if side.beside { lift } else { 0.0 };
            let y = (self.height - own.height) / 2.0 + down;
            nodes.push(node.move_to(Point::new(at, y)));
        }
        let room = (width - start - end).max(0.0);
        let room = layout::Limits::new(Size::ZERO, Size::new(room, limits.max().height));
        let input = self
            .input
            .as_widget_mut()
            .layout(&mut first[0], renderer, &room);
        let place = Point::new(if self.rtl { end } else { start }, 0.0);
        nodes.insert(0, input.move_to(place));
        layout::Node::with_children(Size::new(width, self.height), nodes)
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
        let input: &Inner = tree.children[0].state.downcast_ref();
        if let Some(text) = &talk.facts.value {
            let value = Value::new(text);
            let [start, end] = match input.cursor().state(&value) {
                text_input::cursor::State::Index(place) => [place, place],
                text_input::cursor::State::Selection { start, end } => [start, end],
            };
            let count = |at| value.until(at).to_string().chars().count();
            talk.facts.caret = Some([count(start), count(end)]);
        }
        operation.custom(None, layout.bounds(), &mut talk);
        let state: &mut State = tree.state.downcast_mut();
        state.text = talk.text.or(state.text.take());
        let (first, rest) = tree.children.split_at_mut(1);
        let mut places = layout.children();
        let place = places.next().expect("kutunun yeri");
        operation.traverse(&mut |operation| {
            let input = self.input.as_widget_mut();
            input.operate(&mut first[0], place, renderer, operation);
        });
        let trees = rest.iter_mut().zip(places);
        for (side, (tree, place)) in self.sides.iter_mut().zip(trees) {
            let item = side.item.as_widget_mut();
            item.operate(tree, place, renderer, operation);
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
        let state: &mut State = tree.state.downcast_mut();
        state.blink.heed(event);
        if let Some(text) = state.text.take() {
            // Tek satırlık kutu, yapıştırılan yazıdaki gibi satır sonlarını almaz.
            // A box of one line does not take line ends, as with a pasted text.
            let text = text.chars().filter(|letter| !letter.is_control());
            state.sent = true;
            shell.publish((self.on_edit)(Input::at_end(text.collect::<String>())));
        }
        let (first, rest) = tree.children.split_at_mut(1);
        let mut places = layout.children();
        let place = places.next().expect("kutunun yeri");
        let trees = rest.iter_mut().zip(places);
        for (side, (tree, place)) in self.sides.iter_mut().zip(trees) {
            side.item.as_widget_mut().update(
                tree, event, place, cursor, renderer, clipboard, shell, viewport,
            );
        }
        if let Some(message) = &self.on_click
            && let Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) = event
            && cursor.is_over(place.bounds())
            && !shell.is_event_captured()
        {
            shell.publish(message.clone());
        }
        let focused = first[0].state.downcast_ref::<Inner>().is_focused();
        if let Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(key),
            modifiers,
            ..
        }) = event
            && focused
            && modifiers.is_empty()
        {
            if let Some(message) = self.on_key.as_ref().and_then(|on_key| on_key(*key)) {
                shell.publish(message);
                shell.capture_event();
                return;
            }
            // Esc odağı bırakmaz; açık bir pencereyi kapatmak için uygulamaya kalır.
            // Esc does not let go of the focus; it is left to the app for closing an open window.
            if *key == Named::Escape {
                return;
            }
        }

        let state: &mut State = tree.state.downcast_mut();
        if std::mem::take(&mut state.changed) {
            self.input.as_widget_mut().update(
                &mut first[0],
                &Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)),
                place,
                cursor,
                renderer,
                clipboard,
                &mut Shell::new(&mut Vec::new()),
                viewport,
            );
        }

        let mut typed = Vec::new();
        let mut own = Shell::new(&mut typed);
        if shell.is_event_captured() {
            own.capture_event();
        }
        let turned = self.own.and_then(|_| rtl::turned(event, &self.value.text));
        self.input.as_widget_mut().update(
            &mut first[0],
            turned.as_ref().unwrap_or(event),
            place,
            cursor,
            renderer,
            clipboard,
            &mut own,
            viewport,
        );
        if own.is_empty() && !own.is_event_captured() && !shell.is_event_captured() {
            shell.merge(own, |_| unreachable!("ileti yok"));
            return;
        }
        let input: &Inner = first[0].state.downcast_ref();
        let caret = input.cursor();
        let state: &mut State = tree.state.downcast_mut();
        state.sent |= !own.is_empty();
        let submit = self.on_submit.clone();
        shell.merge(own, |typed| match typed {
            // Kilitli kutu yazılanı almaz; eski yazı gönderilir ki ekranda o kalsın.
            // A locked box does not take what is typed; the old text is sent so that it stays on
            // the screen.
            Typed::Text(_) if self.facts.read_only => (self.on_edit)(self.value.clone()),
            Typed::Text(text) => (self.on_edit)(written(text, caret)),
            Typed::Submit => submit.clone().expect("Enter yalnız iletisi varsa dinlenir"),
        });
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let mut places = layout.children();
        let place = places.next().expect("kutunun yeri");
        let input = self.input.as_widget();
        let own = input.mouse_interaction(&tree.children[0], place, cursor, viewport, renderer);
        let trees = tree.children[1..].iter().zip(places);
        let sides = self.sides.iter().zip(trees).map(|(side, (tree, place))| {
            let item = side.item.as_widget();
            item.mouse_interaction(tree, place, cursor, viewport, renderer)
        });
        sides.fold(own, Ord::max)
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
        let focused = tree.children[0].state.downcast_ref::<Inner>().is_focused();
        let empty = self.value.text.is_empty();
        self.casing
            .draw(renderer, layout.bounds(), viewport, focused, empty);
        let mut places = layout.children();
        let place = places.next().expect("kutunun yeri");
        if let Some((font, color, ground)) = self.own {
            let state: &State = tree.state.downcast_ref();
            let room = place.children().next().expect("yazının yeri").bounds();
            let input: &Inner = tree.children[0].state.downcast_ref();
            let value = Value::new(&self.value.text);
            let caret = focused.then(|| input.cursor().state(&value));
            let caret = caret.filter(|_| state.blink.front());
            let chosen = matches!(caret, Some(text_input::cursor::State::Selection { .. }));
            let placed = placed(&value, caret, font, room, self.end);
            renderer.with_layer(room, |renderer| {
                if let Some(bounds) = placed.mark.filter(|_| chosen || state.blink.is_on()) {
                    let mark = renderer::Quad {
                        bounds,
                        ..renderer::Quad::default()
                    };
                    renderer.fill_quad(mark, if chosen { ground } else { color });
                }
                renderer.fill_paragraph(&placed.text, placed.at, color, room);
            });
            // Çizici yazıyı yalnız ödünç alır; yazı, ekran çizilene kadar burada durur.
            // The renderer only borrows the text; it stays here until the screen is drawn.
            *self.drawn.borrow_mut() = Some(placed.text);
        }
        self.input.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            place,
            cursor,
            viewport,
        );
        let hidden = empty && !focused && self.casing.has_label() && !self.casing.up;
        let trees = tree.children[1..].iter().zip(places);
        for (side, (tree, place)) in self.sides.iter().zip(trees) {
            if side.beside && hidden {
                continue;
            }
            let item = side.item.as_widget();
            item.draw(tree, renderer, theme, style, place, cursor, viewport);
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
        let trees = tree.children[1..].iter_mut().zip(layout.children().skip(1));
        let open = self.sides.iter_mut().zip(trees).filter_map(|(side, one)| {
            let (tree, place) = one;
            let item = side.item.as_widget_mut();
            item.overlay(tree, place, renderer, viewport, translation)
        });
        let open: Vec<_> = open.collect();
        (!open.is_empty()).then(|| overlay::Group::with_children(open).overlay())
    }
}

/// Kutunun kendisinin çizdiği yazı.\
/// The text the box draws itself.
struct Drawn {
    text: Paragraph,
    at: Point,
    /// İmlecin veya seçimin yeri.\
    /// The place of the caret or the selection.
    mark: Option<Rectangle>,
}

/// Sağdan sola yazıyı, imlecini ve seçimini yerleştirir. Yazının yeri Iced'in fareyi aradığı yerle
/// aynıdır.\
/// Places a right to left text with its caret and its selection. The place of the text is the same
/// as where Iced looks for the mouse.
fn placed(
    value: &Value,
    caret: Option<text_input::cursor::State>,
    font: Font,
    room: Rectangle,
    right: bool,
) -> Drawn {
    let content = value.to_string();
    let drawn = Paragraph::with_text(Text {
        content: &content,
        bounds: Size::new(f32::INFINITY, room.height),
        size: size::TEXT.into(),
        line_height: LineHeight::Relative(LINE),
        font,
        align_x: text::Alignment::Default,
        align_y: alignment::Vertical::Center,
        shaping: Shaping::Advanced,
        wrapping: Wrapping::default(),
    });
    let free = (room.width - drawn.min_width()).max(0.0);
    let mut shift = if right { free } else { 0.0 };
    let mut mark = None;
    if let Some(caret) = caret {
        let [start, end] = match caret {
            text_input::cursor::State::Index(place) => [place, place],
            text_input::cursor::State::Selection { start, end } => [start, end],
        };
        // Sığmayan yazı, imleç görünecek kadar kayar.
        // A text that does not fit moves until the caret is seen.
        let moved = drawn.grapheme_position(0, end).map_or(0.0, |end| end.x);
        shift -= (moved + 5.0 - room.width).max(0.0);
        let place = |letter: usize| value.until(letter).to_string().len();
        mark = drawn.buffer().layout_runs().next().and_then(|run| {
            let [x, width] = if start == end {
                [rtl::caret(&run, place(end))?, rtl::CARET]
            } else {
                let range = [start.min(end), start.max(end)];
                rtl::chosen(&run, range.map(|letter| (0, place(letter))))?
            };
            let x = (room.x + x + shift).min(room.x + room.width - width);
            Some(Rectangle { x, width, ..room })
        });
    }
    let at = room.anchor(drawn.min_bounds(), Alignment::Start, Alignment::Center);
    Drawn {
        text: drawn,
        at: at + Vector::new(shift, 0.0),
        mark,
    }
}

/// Yazı ve imleç. Iced imleci görünen harf sayısıyla verir; birkaç karakterden oluşan harf tek
/// sayılır.\
/// The text and the caret. Iced gives the caret as a number of visible letters; a letter made of
/// several characters counts as one.
fn written(text: String, caret: text_input::Cursor) -> Input {
    let value = Value::new(&text);
    let place = match caret.state(&value) {
        text_input::cursor::State::Index(place) => place,
        text_input::cursor::State::Selection { end, .. } => end,
    };
    let before = value.until(place).to_string().chars().count();
    Input::new(text, before)
}

#[cfg(test)]
mod tests {
    use super::*;
    use text_input::cursor::State as Caret;

    /// Neyi: sağdan sola yazıda imleç ve seçim. Niçin: soldan sağa sayılırsa imleç yanlış harfte
    /// durur, seçim hiç görünmez. Nasıl: yazının önce tümü, sonra ilk ve son sözü seçilir, imleç iki
    /// uca konur; ilk söz ve baştaki imleç sağda, son söz ve sondaki imleç solda durmalıdır.
    /// What: the caret and the selection in right to left text. Why: if they are counted from left
    /// to right the caret stands at a wrong letter and the selection is not seen at all. How: first
    /// the whole text, then its first and last word are selected and the caret is put at both ends;
    /// the first word and the caret at the start must be on the right, the last word and the caret
    /// at the end on the left.
    #[test]
    fn the_caret_and_the_selection_follow_right_to_left_text() {
        let text = "مرحبا بالعالم";
        assert!(has_rtl(text) && !has_rtl("Ada Çelik 12"));
        let value = Value::new(text);
        let room = Rectangle::new(Point::new(10.0, 5.0), Size::new(300.0, 20.0));
        let mark = |caret| {
            let placed = placed(&value, Some(caret), Font::DEFAULT, room, true);
            let mark = placed.mark.expect("işaret");
            [mark.x, mark.x + mark.width]
        };
        let chosen = |start, end| mark(Caret::Selection { start, end });
        let near = |one: f32, other: f32| (one - other).abs() < 1.5;
        let end = value.len();
        let (all, first, last) = (chosen(0, end), chosen(0, 5), chosen(end, 6));
        assert!(near(all[1], 310.0) && all[0] > 150.0 && all[0] < 280.0);
        assert!(near(first[1], all[1]) && near(last[0], all[0]));
        assert!(last[0] < last[1] && last[1] < first[0] + 1.0);
        assert!(near(mark(Caret::Index(0))[1], all[1]));
        assert!(near(mark(Caret::Index(5))[0], first[0]));
        assert!(near(mark(Caret::Index(end))[0], all[0]));
    }
}
