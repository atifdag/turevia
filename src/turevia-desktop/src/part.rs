use std::time::{Duration, Instant};

use accesskit::{Role, SortDirection};
use iced::advanced::widget::{Id, Operation, Tree, operation, tree};
use iced::advanced::{Clipboard, Layout, Renderer as _, Shell, Widget, layout, overlay, renderer};
use iced::keyboard::{self, Key, key::Named};
use iced::widget::{container, text};
use iced::{
    Border, Element, Event, Length, Point, Rectangle, Size, Theme, Vector, mouse, touch, window,
};
use turevia_messages::Words;
use turevia_theme::size;

use crate::focus::Push;
use crate::ui::{Ui, paint};

/// Fare bu kadar bekleyince ipucu açılır.\
/// The tooltip opens after the mouse rests this long.
pub(crate) const DELAY: Duration = Duration::from_millis(500);

type OnKey<'a, Message> = Box<dyn Fn(Named) -> Option<Message> + 'a>;
type OnLetter<'a, Message> = Box<dyn Fn(char) -> Option<Message> + 'a>;
type OnWrite<'a, Message> = Box<dyn Fn(String) -> Message + 'a>;
type OnRing<'a, Message> = Box<dyn Fn(bool) -> Message + 'a>;

/// Parçanın ekran okuyucuya söyledikleri.\
/// What the part tells the screen reader.
#[derive(Debug, Clone, Default)]
pub(crate) struct Facts {
    pub role: Role,
    pub name: String,
    pub description: Option<String>,
    /// Seçim düğmesi seçili mi?\
    /// Is the option button selected?
    pub checked: Option<bool>,
    /// Yalnız bir bölümü mü seçili?\
    /// Is only some of it selected?
    pub mixed: bool,
    pub busy: bool,
    pub disabled: bool,
    /// Okunur ama değiştirilemez mi?\
    /// Can it be read but not changed?
    pub read_only: bool,
    pub focusable: bool,
    pub pressable: bool,
    /// Ekran okuyucu yazısını değiştirebilir mi?\
    /// Can the screen reader change its text?
    pub writable: bool,
    /// Kutudaki yazı veya listede seçili olan.\
    /// The text in the box, or what is chosen in the list.
    pub value: Option<String>,
    /// Kutudaki imleç, karakter sayısıyla: seçimin başı ve imlecin yeri.\
    /// The caret in the box, in characters: the start of the selection and the place of the caret.
    pub caret: Option<[usize; 2]>,
    pub wrong: bool,
    pub required: bool,
    /// Açılan listesi veya takvimi açık mı?\
    /// Is its list or calendar open?
    pub expanded: Option<bool>,
    pub selected: Option<bool>,
    /// Odak listedeyken klavyenin durduğu satır.\
    /// The row the keyboard is on while the focus is on the list.
    pub current: bool,
    /// Değer, en azı ve en çoğu.\
    /// The value, the least and the most.
    pub range: Option<[f64; 3]>,
    /// Değişince ekran okuyucu kendiliğinden okur.\
    /// The screen reader reads it by itself when it changes.
    pub live: bool,
    /// Açıkken arkası kullanılamaz mı?\
    /// Can what is behind not be used while it is open?
    pub modal: bool,
    /// Ağaçtaki düzeyi, kardeşleri arasındaki yeri ve sayıları.\
    /// Its level in the tree, its place among its siblings and their count.
    pub place: Option<[usize; 3]>,
    /// Sütunun sıralama yönü.\
    /// The direction the column is sorted in.
    pub sort: Option<SortDirection>,
    /// Durumun sözle söylenişi; durumu ekran okuyucuya iletemeyen sistem bunu okur.\
    /// The state put into words; a system that cannot pass the state to the screen reader reads
    /// this.
    pub state: String,
    /// Durumun Windows'a kendi alanıyla iletilemeyen bölümü.\
    /// The section of the state that cannot be passed to Windows in its own field.
    pub untold: String,
    /// Açık veya kapalı olan hücrenin sözle söylenişi: evet veya hayır.\
    /// A cell that is on or off, put into words: yes or no.
    pub answer: Option<&'static str>,
    /// Bölgenin değişmeyen kimliği; ekranı sınayan araçlar öğeyi dilden bağımsız bununla bulur.\
    /// The identity of the region, which never changes; tools that test the screen find the item by
    /// it in any language.
    pub mark: Option<&'static str>,
}

impl Facts {
    /// Durumu söze çevirir. Açılıp kapanan, sıralanan, seçilen veya hatalı olabilen parça, durumu
    /// belli olunca çağırır.\
    /// Puts the state into words. A part that can open and close, be sorted, be chosen or be wrong
    /// calls it once its state is known.
    pub fn tell_state(&mut self, ui: &Ui) {
        let words = Words::of(&ui.locale);
        let open = self.expanded.map(|open| {
            if open {
                words.expanded
            } else {
                words.collapsed
            }
        });
        let sort = self.sort.map(|sort| match sort {
            SortDirection::Descending => words.descending,
            _ => words.ascending,
        });
        // Listelerin satırları seçili olduğunu her sistemde kendisi iletir.
        // Rows of lists pass on that they are chosen by themselves in every system.
        let own = matches!(self.role, Role::Link | Role::Button | Role::GridCell);
        let chosen = (own && self.selected == Some(true)).then_some(words.selected);
        let wrong = self.wrong.then_some(words.error);
        let states = [wrong, chosen, sort, open].into_iter().flatten();
        self.state = states.collect::<Vec<_>>().join(", ");
        let chosen = chosen.filter(|_| self.role != Role::GridCell);
        let untold = [wrong, chosen].into_iter().flatten();
        self.untold = untold.collect::<Vec<_>>().join(", ");
        let on = self.checked.filter(|_| self.role == Role::GridCell);
        self.answer = on.map(|on| if on { words.yes } else { words.no });
    }
}

/// Parçanın, ekranı gezen işe verdiği bilgi ve aldığı yanıt.\
/// The information the part gives to the operation walking the screen, and the answer it gets.
#[derive(Default)]
pub(crate) struct Talk {
    pub facts: Facts,
    /// Ekran okuyucu bu parçaya basılmasını istedi.\
    /// The screen reader asked for this part to be pressed.
    pub press: bool,
    /// Ekran okuyucunun bu parçaya yazdığı.\
    /// What the screen reader wrote to this part.
    pub text: Option<String>,
}

/// İçeriğini ekran okuyucuya tanıtan ve istenirse klavye odağı alan sarmal.\
/// A wrapper that introduces its content to the screen reader and takes keyboard focus if asked.
///
/// Uygulamanın kendi çizdiği öğeler içindir; hazır parçalar zaten sarılıdır.\
/// It is for items the app draws itself; the ready parts are already wrapped.
///
/// ```
/// use turevia_desktop::{Part, Role, Ui};
///
/// /// Uygulamanın çizdiği hesap tablosunun hücresi.
/// fn cell<'a>(ui: &Ui, name: String, text: String, chosen: bool) -> iced::Element<'a, String> {
///     Part::new(Role::TextInput, name, ui.text(text.clone()))
///         .value(text)
///         .selected(ui, chosen)
///         .on_write(|text| text)
///         .into()
/// }
/// ```
pub struct Part<'a, Message> {
    content: Element<'a, Message>,
    pub(crate) facts: Facts,
    id: Option<Id>,
    on_key: Option<OnKey<'a, Message>>,
    on_command: Option<OnKey<'a, Message>>,
    on_letter: Option<OnLetter<'a, Message>>,
    on_ring: Option<OnRing<'a, Message>>,
    on_press: Option<Message>,
    on_write: Option<OnWrite<'a, Message>>,
    on_hover: Option<Message>,
    ring: Option<(iced::Color, f32)>,
    /// Çerçeve parçanın içinde mi çizilir?\
    /// Is the ring drawn inside the part?
    within: bool,
    tip: Option<Element<'a, Message>>,
    scrolls: bool,
}

impl<'a, Message: Clone + 'a> Part<'a, Message> {
    /// Tab sırasına girmeyen, yalnız tanıtılan öğe.\
    /// An item that does not join the Tab order and is only introduced.
    pub fn new(
        role: Role,
        name: impl Into<String>,
        content: impl Into<Element<'a, Message>>,
    ) -> Self {
        Self {
            content: content.into(),
            facts: Facts {
                role,
                name: name.into(),
                ..Facts::default()
            },
            id: None,
            on_key: None,
            on_command: None,
            on_letter: None,
            on_ring: None,
            on_press: None,
            on_write: None,
            on_hover: None,
            ring: None,
            within: false,
            tip: None,
            scrolls: false,
        }
    }

    /// Klavye odağı alır; odaktayken basılan tuş iletiye çevrilir. `None` dönen tuş uygulamaya
    /// kalır.\
    /// Takes keyboard focus; a key pressed while focused becomes a message. A key that returns
    /// `None` is left to the app.
    #[must_use]
    pub fn keys(mut self, ui: &Ui, on_key: impl Fn(Named) -> Option<Message> + 'a) -> Self {
        self.ring = Some((paint(ui.colors().accent), size::CONTROL_RADIUS));
        self.facts.focusable = true;
        self.on_key = Some(Box::new(on_key));
        self
    }

    /// Ctrl veya Cmd ile birlikte basılan tuşların işi; örneğin oklar kartı taşır.\
    /// What a key pressed together with Ctrl or Cmd does; for example the arrows move a card.
    pub(crate) fn commands(mut self, on_command: impl Fn(Named) -> Option<Message> + 'a) -> Self {
        self.on_command = Some(Box::new(on_command));
        self
    }

    /// Odaktayken yazılan harf iletiye çevrilir; listede o harfle başlayanı bulmak içindir.\
    /// A letter typed while focused becomes a message; it is for finding what starts with that
    /// letter in a list.
    pub(crate) fn letters(mut self, on_letter: impl Fn(char) -> Option<Message> + 'a) -> Self {
        self.on_letter = Some(Box::new(on_letter));
        self
    }

    /// Değişince ekran okuyucu kendiliğinden okur.\
    /// The screen reader reads it by itself when it changes.
    pub(crate) fn live(mut self) -> Self {
        self.facts.live = true;
        self
    }

    /// Odak çerçevesinin rengi.\
    /// The color of the focus ring.
    pub(crate) fn ring(mut self, color: turevia_theme::Color) -> Self {
        self.ring = self.ring.map(|(_, radius)| (paint(color), radius));
        self
    }

    /// Odak çerçevesi verilen renktedir ve parçanın içinde durur; kenarı kesilen yerler içindir.\
    /// The focus ring has the given color and stands inside the part; it is for places whose edge
    /// is cut.
    pub(crate) fn ring_within(mut self, color: turevia_theme::Color) -> Self {
        self.within = true;
        self.ring(color)
    }

    /// Odak çerçevesi çizilmez; üstünde durulan satırın kendi çerçevesi vardır.\
    /// No focus ring is drawn; the row the keyboard is on has its own.
    pub(crate) fn without_ring(mut self) -> Self {
        self.ring = None;
        self
    }

    /// Çerçeveyi parçanın çevresi yerine klavyenin durduğu satır taşır; ileti çerçevenin görünüp
    /// görünmeyeceğini söyler.\
    /// The row the keyboard is on carries the ring instead of the part; the message tells whether
    /// the ring is to be seen.
    pub(crate) fn ring_inside(mut self, on_ring: impl Fn(bool) -> Message + 'a) -> Self {
        self.on_ring = Some(Box::new(on_ring));
        self.without_ring()
    }

    /// Ekran okuyucu basınca gönderilecek ileti.\
    /// The message to send when the screen reader presses.
    #[must_use]
    pub fn on_press(mut self, message: Message) -> Self {
        self.facts.pressable = true;
        self.on_press = Some(message);
        self
    }

    /// Ekran okuyucu öğeye yazınca gönderilecek ileti; öğenin yeni yazısını alır.\
    /// The message to send when the screen reader writes to the item; it takes the new text of the
    /// item.
    #[must_use]
    pub fn on_write(mut self, on_write: impl Fn(String) -> Message + 'a) -> Self {
        self.facts.writable = true;
        self.on_write = Some(Box::new(on_write));
        self
    }

    /// Öğe seçili mi? Seçilebilen satır, hücre ve düğme içindir.\
    /// Is the item chosen? It is for a row, a cell and a button that can be chosen.
    #[must_use]
    pub fn selected(mut self, ui: &Ui, selected: bool) -> Self {
        self.facts.selected = Some(selected);
        self.facts.tell_state(ui);
        self
    }

    /// Öğe işaretli mi? Onay kutusu, açma kapama ve seçenek içindir.\
    /// Is the item ticked? It is for a checkbox, a switch and an option.
    #[must_use]
    pub fn checked(mut self, ui: &Ui, checked: bool) -> Self {
        self.facts.checked = Some(checked);
        self.facts.tell_state(ui);
        self
    }

    /// Öğenin açtığı bölüm açık mı?\
    /// Is the section the item opens open?
    #[must_use]
    pub fn expanded(mut self, ui: &Ui, expanded: bool) -> Self {
        self.facts.expanded = Some(expanded);
        self.facts.tell_state(ui);
        self
    }

    /// Adından sonra okunan değeri: kutudaki yazı veya seçili olan.\
    /// Its value read after the name: the text in the box or what is chosen.
    #[must_use]
    pub fn value(mut self, text: impl Into<String>) -> Self {
        self.facts.value = Some(text.into());
        self
    }

    /// Ağaçtaki veya iç içe listedeki düzeyi, kardeşleri arasındaki yeri ve kardeş sayısı. Üçü de
    /// birden başlar.\
    /// Its level in a tree or a nested list, its place among its siblings and the number of
    /// siblings. All three start from one.
    #[must_use]
    pub const fn level(mut self, level: usize, place: usize, count: usize) -> Self {
        self.facts.place = Some([level, place, count]);
        self
    }

    /// Öğe kullanılamıyor mu? Öyleyse ekran okuyucunun basması ve yazması ileti göndermez.\
    /// Can the item not be used? If so, a press or a text from the screen reader sends no message.
    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.facts.disabled = disabled;
        self
    }

    /// Fare öğenin üstünde oynayınca gönderilecek ileti. Duran farenin altına kayan öğe göndermez;
    /// yoksa fare, klavyenin durduğu satırı değiştirirdi.\
    /// The message to send when the mouse moves over the item. An item that scrolls under a resting
    /// mouse sends nothing; otherwise the mouse would change the row the keyboard is on.
    pub(crate) fn on_hover(mut self, message: Message) -> Self {
        self.on_hover = Some(message);
        self
    }

    /// Addan sonra okunan açıklama.\
    /// The description read after the name.
    #[must_use]
    pub fn description(mut self, text: impl Into<String>) -> Self {
        self.facts.description = Some(text.into());
        self
    }

    /// Fare bekleyince ve klavyeyle odaklanınca açılan ipucu. Esc ile ve basınca kapanır.\
    /// The tooltip that opens when the mouse rests and when focused by keyboard. It closes with Esc
    /// and on a press.
    #[must_use]
    pub fn tip(mut self, ui: &Ui, tip: impl Into<String>) -> Self {
        let tip = tip.into();
        // Adla başlayan ipucunun yalnız kalanı okunur; ad iki kez söylenmez.
        // Only the rest of a tooltip that begins with the name is read; the name is not said twice.
        let rest = tip.strip_prefix(self.facts.name.as_str()).unwrap_or(&tip);
        if !rest.is_empty() {
            self.facts.description = Some(rest.trim_start().to_owned());
        }
        self.tip = Some(ui.bubble(tip));
        self
    }

    /// Odaktayken yön tuşları içindeki alanı kaydırır.\
    /// While focused, the arrow keys scroll the area inside.
    pub(crate) fn scrolls(self, ui: &Ui) -> Self {
        let mut own = self.keys(ui, |_| None);
        own.scrolls = true;
        own
    }

    /// Bölgenin değişmeyen kimliği.\
    /// The identity of the region, which never changes.
    pub(crate) fn mark(mut self, mark: &'static str) -> Self {
        self.facts.mark = Some(mark);
        self
    }

    /// Aynı yere gelebilen öğeleri ayırır; kimliği değişen öğe odağı devralmaz.\
    /// Tells apart items that can land in the same place; an item whose identity changes does not
    /// inherit the focus.
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> Self {
        self.id = Some(id.into());
        self
    }
}

#[derive(Default)]
struct State {
    id: Option<Id>,
    focused: bool,
    /// Odak klavyeyle geldi; fareyle basılan öğe çerçevelenmez.\
    /// The focus came by keyboard; an item pressed with the mouse gets no ring.
    ring: bool,
    /// Çerçevenin son bildirilen hâli.\
    /// The state of the ring told last.
    told: bool,
    /// Ekran okuyucunun isteği; sonraki olayda iletiye çevrilir.\
    /// The screen reader's request; it becomes a message on the next event.
    press: bool,
    /// Ekran okuyucunun yazdığı; o da sonraki olayda iletiye çevrilir.\
    /// What the screen reader wrote; it too becomes a message on the next event.
    text: Option<String>,
    /// Farenin öğenin üstüne geldiği an.\
    /// The moment the mouse came over the item.
    hovered: Option<Instant>,
    /// Kullanıcı ipucunu kapattı; fare veya odak gidip gelene kadar açılmaz.\
    /// The user closed the tooltip; it does not open until the mouse or the focus leaves and
    /// returns.
    closed: bool,
    /// İpucu son çizimde açık mıydı?\
    /// Was the tooltip open in the last drawing?
    tipped: bool,
}

impl State {
    fn shows_tip(&self, now: Instant) -> bool {
        let waited = self.hovered.is_some_and(|since| now >= since + DELAY);
        !self.closed && (self.ring || waited)
    }
}

impl operation::Focusable for State {
    fn is_focused(&self) -> bool {
        self.focused
    }

    fn focus(&mut self) {
        self.closed &= self.focused;
        (self.focused, self.ring) = (true, true);
    }

    fn unfocus(&mut self) {
        (self.focused, self.ring) = (false, false);
    }
}

impl<Message: Clone> Widget<Message, Theme, iced::Renderer> for Part<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            id: self.id.clone(),
            ..State::default()
        })
    }

    fn children(&self) -> Vec<Tree> {
        let mut all = vec![Tree::new(&self.content)];
        all.extend(self.tip.as_ref().map(Tree::new));
        all
    }

    fn diff(&self, tree: &mut Tree) {
        let state: &mut State = tree.state.downcast_mut();
        if state.id != self.id {
            *state = State {
                id: self.id.clone(),
                ..State::default()
            };
        } else if self.on_key.is_none() {
            (state.focused, state.ring) = (false, false);
        }
        let mut all = vec![&self.content];
        all.extend(&self.tip);
        tree.diff_children(&all);
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn size_hint(&self) -> Size<Length> {
        self.content.as_widget().size_hint()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &iced::Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        let content = self.content.as_widget_mut();
        content.layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        let state: &mut State = tree.state.downcast_mut();
        let mut talk = Talk {
            facts: self.facts.clone(),
            ..Talk::default()
        };
        operation.custom(self.id.as_ref(), layout.bounds(), &mut talk);
        if !self.facts.disabled {
            state.press |= talk.press;
            state.text = talk.text.or(state.text.take());
        }
        operation.traverse(&mut |operation| {
            if self.on_key.is_some() {
                operation.focusable(self.id.as_ref(), layout.bounds(), state);
            }
            let content = self.content.as_widget_mut();
            content.operate(&mut tree.children[0], layout, renderer, operation);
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
        // Önce içerik: içerideki bir öğe odaktaysa tuş onundur.
        // Content first: if an item inside has the focus, the key belongs to it.
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
        let state: &mut State = tree.state.downcast_mut();
        if std::mem::take(&mut state.press)
            && let Some(message) = &self.on_press
        {
            shell.publish(message.clone());
        }
        if let Some(text) = state.text.take()
            && let Some(on_write) = &self.on_write
        {
            shell.publish(on_write(text));
        }
        if self.tip.is_some() {
            follow_tip(state, event, cursor.is_over(layout.bounds()), shell);
        }
        if let Some(message) = &self.on_hover
            && matches!(event, Event::Mouse(mouse::Event::CursorMoved { .. }))
            && cursor.is_over(layout.bounds())
        {
            shell.publish(message.clone());
        }
        if let Some(on_ring) = &self.on_ring
            && matches!(event, Event::Window(window::Event::RedrawRequested(_)))
            && state.told != state.ring
        {
            state.told = state.ring;
            shell.publish(on_ring(state.ring));
        }
        let Some(on_key) = &self.on_key else {
            return;
        };
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(_))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                if state.ring {
                    shell.request_redraw();
                }
                state.focused = cursor.is_over(layout.bounds()) && cursor.is_over(*viewport);
                state.ring = false;
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(key),
                modifiers,
                ..
            }) if state.focused && modifiers.command() && self.on_command.is_some() => {
                let on_command = self.on_command.as_ref();
                if let Some(message) = on_command.and_then(|on_command| on_command(*key)) {
                    shell.publish(message);
                    shell.capture_event();
                }
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(key),
                modifiers,
                repeat,
                ..
            }) if state.focused && modifiers.is_empty() && !shell.is_event_captured() => {
                // Basılı tutulan Enter işi yinelemez.
                // Holding Enter down does not repeat the action.
                if *repeat && matches!(key, Named::Enter | Named::Space) {
                    return;
                }
                if self.scrolls && Push::accepts(*key) {
                    let mut push = Push {
                        key: *key,
                        done: false,
                    };
                    let content = self.content.as_widget_mut();
                    content.operate(&mut tree.children[0], layout, renderer, &mut push);
                    shell.request_redraw();
                    shell.capture_event();
                } else if let Some(message) = on_key(*key) {
                    shell.publish(message);
                    shell.capture_event();
                }
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Character(letters),
                modifiers,
                ..
            }) if state.focused && (*modifiers - keyboard::Modifiers::SHIFT).is_empty() => {
                let on_letter = self.on_letter.as_ref();
                let letter = letters.chars().next();
                if let Some(message) = letter.and_then(|letter| on_letter?(letter)) {
                    shell.publish(message);
                    shell.capture_event();
                }
            }
            _ => {}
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
        let content = self.content.as_widget();
        content.mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer)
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
        self.content.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
        let Some((color, radius)) = self.ring else {
            return;
        };
        let out = if self.within {
            -size::FOCUS
        } else {
            size::FOCUS * 2.0
        };
        let bounds = layout.bounds().expand(out);
        if let Some(visible) = bounds.intersection(viewport)
            && tree.state.downcast_ref::<State>().ring
        {
            // Kendi katmanında çizilir; yoksa içerideki kaydırma alanının altında kalırdı.
            // Drawn in its own layer; otherwise it would stay under the scroll area inside.
            renderer.with_layer(visible, |renderer| {
                let border = Border {
                    color,
                    width: size::FOCUS,
                    radius: (radius + out).into(),
                };
                let ring = renderer::Quad {
                    bounds,
                    border,
                    ..renderer::Quad::default()
                };
                renderer.fill_quad(ring, iced::Color::TRANSPARENT);
            });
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
        let shown = tree.state.downcast_ref::<State>().shows_tip(Instant::now());
        let (first, rest) = tree.children.split_at_mut(1);
        let content = self.content.as_widget_mut();
        let inner = content.overlay(&mut first[0], layout, renderer, viewport, translation);
        let tip = self.tip.as_mut().filter(|_| shown).map(|content| {
            overlay::Element::new(Box::new(Bubble {
                content,
                tree: &mut rest[0],
                owner: layout.bounds() + translation,
            }))
        });
        match (inner, tip) {
            (Some(inner), Some(tip)) => {
                Some(overlay::Group::with_children(vec![inner, tip]).overlay())
            }
            (inner, tip) => inner.or(tip),
        }
    }
}

/// İpucunun açılıp kapanacağı anları izler.\
/// Follows the moments when the tooltip opens and closes.
fn follow_tip<Message>(
    state: &mut State,
    event: &Event,
    over: bool,
    shell: &mut Shell<'_, Message>,
) {
    match event {
        Event::Mouse(mouse::Event::CursorMoved { .. } | mouse::Event::CursorLeft) => {
            if over && state.hovered.is_none() {
                let now = Instant::now();
                (state.hovered, state.closed) = (Some(now), false);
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
            // Odak bu çizimde gelip gitmiş olabilir. Üstteki yüzeyler yeniden dizilmezse ipucunun
            // yeriyle başka bir yüzey çizilir ve uygulama çöker.
            // The focus may have come or gone in this drawing. If the surfaces above are not laid
            // out again, another surface is drawn with the place of the tooltip and the app
            // crashes.
            let shown = state.shows_tip(*now);
            if state.tipped != shown {
                state.tipped = shown;
                shell.invalidate_layout();
            }
        }
        Event::Mouse(mouse::Event::ButtonPressed(_))
        | Event::Keyboard(keyboard::Event::KeyPressed {
            key: Key::Named(Named::Escape | Named::Enter | Named::Space),
            ..
        }) if state.shows_tip(Instant::now()) || state.hovered.is_some() => {
            state.closed = true;
            shell.request_redraw();
        }
        _ => {}
    }
}

impl Ui {
    /// İpucunun kutusu.\
    /// The box of a tooltip.
    pub(crate) fn bubble<'a, Message: 'a>(&self, tip: impl Into<String>) -> Element<'a, Message> {
        let colors = self.colors();
        let (ground, ink) = (paint(colors.text), paint(colors.background));
        let words = text(tip.into())
            .size(size::SMALL_TEXT)
            .font(self.font())
            .color(ink);
        let bubble = container(words)
            .max_width(320)
            .padding([size::GAP / 2.0, size::GAP])
            .style(move |_| {
                container::background(ground).border(iced::border::rounded(size::SMALL_RADIUS))
            });
        bubble.into()
    }
}

/// Açık ipucu. Öğenin altında durur; sığmazsa üstüne geçer, pencereden taşmaz.\
/// The open tooltip. It sits under the item; if it does not fit it moves above, and it never leaves
/// the window.
pub(crate) struct Bubble<'a, 'b, Message> {
    pub content: &'b mut Element<'a, Message>,
    pub tree: &'b mut Tree,
    pub owner: Rectangle,
}

impl<Message> overlay::Overlay<Message, Theme, iced::Renderer> for Bubble<'_, '_, Message> {
    fn layout(&mut self, renderer: &iced::Renderer, window: Size) -> layout::Node {
        let limits = layout::Limits::new(Size::ZERO, window);
        let node = self
            .content
            .as_widget_mut()
            .layout(self.tree, renderer, &limits);
        let place = place(self.owner, node.size(), window);
        node.move_to(place)
    }

    fn draw(
        &self,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        let bounds = layout.bounds();
        let content = self.content.as_widget();
        content.draw(self.tree, renderer, theme, style, layout, cursor, &bounds);
    }
}

/// İpucunun yeri: altta ortalı, alta sığmazsa üstte, hep pencerenin içinde.\
/// The place of the tooltip: centered below, above if it does not fit below, always inside the
/// window.
fn place(owner: Rectangle, tip: Size, window: Size) -> Point {
    let gap = size::GAP;
    let below = owner.y + owner.height + gap;
    let y = if below + tip.height <= window.height {
        below
    } else {
        owner.y - gap - tip.height
    };
    let x = owner.center_x() - tip.width / 2.0;
    Point::new(
        x.min(window.width - tip.width).max(0.0),
        y.min(window.height - tip.height).max(0.0),
    )
}

impl<'a, Message: Clone + 'a> From<Part<'a, Message>> for Element<'a, Message> {
    fn from(part: Part<'a, Message>) -> Self {
        Element::new(part)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neyi: ipucunun pencerenin içinde kalması. Niçin: kenardaki düğmenin ipucu dışarı taşarsa
    /// okunmaz. Nasıl: düğme sağ alt ve sol üst köşeye konur, ipucunun yeri hesaplanır.
    /// What: a tip stays inside the window. Why: the tip of a button at the edge cannot be read if
    /// it goes outside. How: the button is put in the bottom right and the top left corner and the
    /// place of the tip is worked out.
    #[test]
    fn a_tip_stays_inside_the_window() {
        let (window, tip) = (Size::new(300.0, 200.0), Size::new(120.0, 24.0));
        let corner = Rectangle::new(Point::new(270.0, 170.0), Size::new(30.0, 30.0));
        assert_eq!(place(corner, tip, window), Point::new(180.0, 138.0));
        let top = Rectangle::new(Point::ORIGIN, Size::new(30.0, 30.0));
        assert_eq!(place(top, tip, window), Point::new(0.0, 38.0));
    }

    /// Neyi: ipucunun farede beklemesi, klavyede hemen çıkması. Niçin: fare geçerken her düğmede
    /// ipucu yanıp sönmemelidir; klavyeyle gelen ise orada durmuştur. Nasıl: fareyle gelinen,
    /// kapatılan ve odaklanan düğmenin durumu sorulur.
    /// What: a tip waits for the mouse but not for the keyboard. Why: tips must not flash on every
    /// button the mouse passes, while a keyboard user has stopped there. How: a hovered, a closed
    /// and a focused button are asked for their state.
    #[test]
    fn a_tip_waits_for_the_mouse_but_not_for_the_keyboard() {
        let now = Instant::now();
        let mut state = State {
            hovered: Some(now),
            ..State::default()
        };
        assert!(!state.shows_tip(now) && state.shows_tip(now + DELAY));
        state.closed = true;
        assert!(!state.shows_tip(now + DELAY));
        state = State::default();
        operation::Focusable::focus(&mut state);
        assert!(state.shows_tip(now));
    }
}
