//! Öne açılan pencere.
//! A window that opens in front.

use accesskit::Role;
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Renderer as _, Shell, Widget, layout, overlay, renderer};
use iced::keyboard::{self, Key, key::Named};
use iced::widget::{Column, container};
use iced::{
    Border, Color, Element, Event, Length, Point, Rectangle, Shadow, Size, Theme, Vector, mouse,
    touch,
};
use turevia_locale::fill;
use turevia_messages::Words;
use turevia_theme::{ButtonKind, Icon, size};

use crate::Button;
use crate::focus::Go;
use crate::part::Part;
use crate::ui::{Ui, paint};
use crate::wrap::passes;

/// Öne açılan pencere. Açıkken arkası kullanılamaz; Esc ve çarpı kapatır, dışına basmak kapatmaz.
/// Sayfanın üstünde [`Ui::with_dialog`] ile açılır.
/// A window that opens in front. What is behind cannot be used while it is open; Esc and the cross
/// close it, a press outside does not. It is opened over the page with [`Ui::with_dialog`].
pub struct Dialog<'a, Message> {
    ui: Ui,
    title: String,
    body: Element<'a, Message>,
    on_close: Message,
    wide: bool,
    busy: bool,
}

impl<'a, Message: Clone + 'a> Dialog<'a, Message> {
    /// `on_close`, kullanıcı kapatmak isteyince gönderilir; pencereyi uygulama kapatır.
    /// `on_close` is sent when the user wants to close it; the app closes the window.
    pub fn new(
        ui: &Ui,
        title: impl Into<String>,
        body: impl Into<Element<'a, Message>>,
        on_close: Message,
    ) -> Self {
        Self {
            ui: *ui,
            title: title.into(),
            body: body.into(),
            on_close,
            wide: false,
            busy: false,
        }
    }

    /// Sonucu ağır bir işten önce sorulan soru. Açılınca odak “Vazgeç” düğmesindedir.
    /// The question asked before an action with heavy results. When it opens the focus is on
    /// “Cancel”.
    ///
    /// Başlık işi ve kaydı söyler, `action` düğmesi işin adını taşır: “Ada Brook silinsin mi?” ve
    /// “Sil”. `text` sonucu ve geri dönüş yolunu anlatır.
    /// The title tells the action and the record, the button `action` carries the name of the
    /// action: “Delete Ada Brook?” and “Delete”. `text` explains the result and the way back.
    pub fn confirm(
        ui: &Ui,
        title: impl Into<String>,
        text: &str,
        action: Button<'a, Message>,
        on_close: Message,
    ) -> Self {
        let busy = action.is_busy();
        let mut cancel = Button::new(ui, Words::of(&ui.locale).cancel).kind(ButtonKind::Quiet);
        if !busy {
            cancel = cancel.on_press(on_close.clone());
        }
        let body = ui.column(vec![
            ui.filling(ui.passage(text, ui.colors().text, size::TEXT)),
            ui.actions(vec![cancel.into(), action.into()]),
        ]);
        Self::new(ui, title, body.spacing(size::GAP * 2.5), on_close).busy(busy)
    }

    /// Geri getirilemeyen silmenin sorusu: “Ada Brook silinsin mi?”.
    /// The question for a deletion that cannot be brought back: “Delete Ada Brook?”.
    pub fn delete(ui: &Ui, name: &str, on_delete: Message, on_close: Message) -> Self {
        let words = Words::of(&ui.locale);
        let title = fill(words.delete_question, &ui.locale, &[("name", name.into())]);
        let action = Button::new(ui, words.delete).kind(ButtonKind::Danger);
        let action = action.on_press(on_delete);
        Self::confirm(ui, title, words.delete_forever, action, on_close)
    }

    /// Sütunlu form gibi geniş içerik için.
    /// For wide content such as a form with columns.
    #[must_use]
    pub fn wide(mut self) -> Self {
        self.wide = true;
        self
    }

    /// İş sürüyor mu? Sürerken pencere kapanmaz.
    /// Is work in progress? The window does not close while it is.
    #[must_use]
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// Sayfanın üstüne konan hâli.
    /// The form that is put over the page.
    pub(crate) fn opened(self) -> Opened<'a, Message> {
        Opened {
            width: if self.wide { 896.0 } else { 480.0 },
            high: false,
            on_close: (!self.busy).then(|| self.on_close.clone()),
            on_away: None,
            content: self.drawn(),
        }
    }

    fn drawn(self) -> Element<'a, Message> {
        let (ui, colors) = (self.ui, *self.ui.colors());
        let mut close = Button::only_icon(&ui, Icon::Close, Words::of(&ui.locale).close);
        if !self.busy {
            close = close.on_press(self.on_close);
        }
        let head = ui.row(vec![
            ui.filling(ui.strong_text(self.title.clone()).size(18)),
            close.into(),
        ]);
        let edge = size::GAP * 3.0;
        // Odak çerçevesi kaydırma alanının kenarında kesilmesin diye boşluk içeridedir.
        // The space is inside so that the focus ring is not cut at the edge of the scroll area.
        let body = container(self.body).padding(iced::Padding {
            top: size::GAP,
            right: edge,
            bottom: edge,
            left: edge,
        });
        let content = Column::with_children(vec![
            container(head)
                .padding(iced::Padding {
                    top: size::GAP * 2.0,
                    right: if ui.rtl() { edge } else { size::GAP * 2.0 },
                    bottom: 0.0,
                    left: if ui.rtl() { size::GAP * 2.0 } else { edge },
                })
                .into(),
            ui.bare_scroll(body).into(),
        ]);
        let panel = container(content).style(move |_| container::Style {
            background: Some(paint(colors.surface).into()),
            border: Border {
                color: paint(colors.line),
                width: 1.0,
                radius: size::PANEL_RADIUS.into(),
            },
            shadow: Shadow {
                color: Color::from_rgba(0.0, 0.0, 0.0, 0.3),
                offset: Vector::new(0.0, 16.0),
                blur_radius: 48.0,
            },
            ..container::Style::default()
        });
        let mut part = Part::new(Role::Dialog, self.title, panel);
        part.facts.modal = true;
        part.into()
    }
}

impl Ui {
    /// Düğmeleri satırın sonuna yaslar; sığmayan alt satıra geçer.
    /// Leans the buttons on the end of the row; one that does not fit moves to the next line.
    pub fn actions<'a, Message: 'a>(
        &self,
        buttons: Vec<Element<'a, Message>>,
    ) -> Element<'a, Message> {
        let side = if self.rtl() {
            iced::Alignment::Start
        } else {
            iced::Alignment::End
        };
        container(self.row(buttons).wrap())
            .width(Length::Fill)
            .align_x(side)
            .into()
    }

    /// Pencere varsa onu sayfanın üstünde açar. Kapanınca odak açan öğeye döner. Sayfanın tamamı
    /// verilir; `dialog` yokken de çağrılır.
    /// Opens the window over the page if there is one. When it closes the focus returns to the item
    /// that opened it. The whole page is given; it is called while there is no `dialog` too.
    pub fn with_dialog<'a, Message: Clone + 'a>(
        &self,
        page: impl Into<Element<'a, Message>>,
        dialog: Option<Dialog<'a, Message>>,
    ) -> Element<'a, Message> {
        front(page.into(), dialog.map(Dialog::opened))
    }
}

/// Sayfanın üstünde açılan yüzey.
/// The surface that opens over the page.
pub(crate) struct Opened<'a, Message> {
    pub width: f32,
    /// Ortada değil, pencerenin üst yanında mı durur?
    /// Does it stand near the top of the window instead of the middle?
    pub high: bool,
    /// Esc'e basılınca gönderilir; iş sürerken yoktur.
    /// It is sent when Esc is pressed; there is none while work is in progress.
    pub on_close: Option<Message>,
    /// Dışına basılınca gönderilir.
    /// It is sent when outside is pressed.
    pub on_away: Option<Message>,
    pub content: Element<'a, Message>,
}

impl<'a, Message: 'a> Opened<'a, Message> {
    pub(crate) fn map<Other: 'a>(self, change: fn(Message) -> Other) -> Opened<'a, Other> {
        Opened {
            width: self.width,
            high: self.high,
            on_close: self.on_close.map(change),
            on_away: self.on_away.map(change),
            content: self.content.map(change),
        }
    }
}

/// Yüzey varsa onu sayfanın üstünde açar; açıkken sayfa kullanılamaz, kapanınca odak yerine döner.
/// Opens the surface over the page if there is one; the page cannot be used while it is open, and
/// the focus returns to its place when it closes.
pub(crate) fn front<'a, Message: Clone + 'a>(
    page: Element<'a, Message>,
    open: Option<Opened<'a, Message>>,
) -> Element<'a, Message> {
    Element::new(Front { page, open })
}

/// Sayfa ve üstünde açılan pencere.
/// The page and the window open over it.
struct Front<'a, Message> {
    page: Element<'a, Message>,
    open: Option<Opened<'a, Message>>,
}

#[derive(Default)]
struct State {
    open: bool,
    /// Pencere açılmadan önce odağın sayfadaki sırası.
    /// The order of the focus on the page before the window opened.
    before: Option<usize>,
    /// Odak pencereye alındı mı?
    /// Has the focus been taken to the window?
    entered: bool,
}

impl<Message: Clone> Widget<Message, Theme, iced::Renderer> for Front<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        let mut all = vec![Tree::new(&self.page)];
        all.extend(self.open.as_ref().map(|open| Tree::new(&open.content)));
        all
    }

    fn diff(&self, tree: &mut Tree) {
        let mut all = vec![&self.page];
        all.extend(self.open.as_ref().map(|open| &open.content));
        tree.diff_children(&all);
    }

    passes!(page: size layout);

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        // Tab ve ekran okuyucu yalnız pencereyi gezer.
        // Tab and the screen reader walk only the window.
        if self.open.is_none() {
            let page = self.page.as_widget_mut();
            page.operate(&mut tree.children[0], layout, renderer, operation);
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
        let page = self.page.as_widget_mut();
        let inner = &mut tree.children[0];
        if self.open.is_none() && std::mem::take(&mut state.open) {
            state.entered = false;
            if let Some(before) = state.before.take() {
                page.operate(inner, layout, renderer, &mut Go::to(before));
                shell.request_redraw();
            }
        }
        let cursor = if self.open.is_none() {
            cursor
        } else if matches!(
            event,
            Event::Window(_) | Event::Keyboard(keyboard::Event::ModifiersChanged(_))
        ) {
            mouse::Cursor::Unavailable
        } else {
            return;
        };
        page.update(
            inner, event, layout, cursor, renderer, clipboard, shell, viewport,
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
        if self.open.is_some() {
            return mouse::Interaction::None;
        }
        let page = self.page.as_widget();
        page.mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer)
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
        let cursor = if self.open.is_some() {
            mouse::Cursor::Unavailable
        } else {
            cursor
        };
        let (page, tree) = (self.page.as_widget(), &tree.children[0]);
        page.draw(tree, renderer, theme, style, layout, cursor, viewport);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, iced::Renderer>> {
        let (first, rest) = tree.children.split_at_mut(1);
        let page = self.page.as_widget_mut();
        let Some(open) = &mut self.open else {
            return page.overlay(&mut first[0], layout, renderer, viewport, translation);
        };
        let state: &mut State = tree.state.downcast_mut();
        if !std::mem::replace(&mut state.open, true) {
            let mut away = Go::away();
            page.operate(&mut first[0], layout, renderer, &mut away);
            state.before = away.was;
        }
        Some(overlay::Element::new(Box::new(Open {
            tree: &mut rest[0],
            panel: &mut open.content,
            width: open.width,
            high: open.high,
            on_close: open.on_close.as_ref(),
            on_away: open.on_away.as_ref(),
            entered: &mut state.entered,
        })))
    }
}

struct Open<'a, 'b, Message> {
    panel: &'b mut Element<'a, Message>,
    tree: &'b mut Tree,
    width: f32,
    high: bool,
    on_close: Option<&'b Message>,
    on_away: Option<&'b Message>,
    entered: &'b mut bool,
}

impl<Message> Open<'_, '_, Message> {
    /// Odak kapatma düğmesinde değil, içeriğin ilk öğesinde başlar.
    /// The focus starts at the first item of the content, not at the close button.
    fn enter(&mut self, layout: Layout<'_>, renderer: &iced::Renderer) {
        if std::mem::replace(self.entered, true) {
            return;
        }
        let panel = self.panel.as_widget_mut();
        let mut all = Go::away();
        panel.operate(self.tree, layout, renderer, &mut all);
        let first = usize::from(all.count > 1 && !self.high);
        panel.operate(self.tree, layout, renderer, &mut Go::to(first));
    }
}

/// Üst yanda duran yüzeyin üstünde kalan pay.
/// The share left above a surface that stands near the top.
const HIGH: f32 = 0.12;

/// Pencerenin çevresinde kalan en az boşluk.
/// The least space left around the window.
const EDGE: f32 = size::GAP * 2.0;

fn inner(layout: Layout<'_>) -> Layout<'_> {
    layout.children().next().expect("pencere")
}

impl<Message: Clone> overlay::Overlay<Message, Theme, iced::Renderer> for Open<'_, '_, Message> {
    fn layout(&mut self, renderer: &iced::Renderer, window: Size) -> layout::Node {
        let width = (window.width - EDGE * 2.0).clamp(0.0, self.width);
        let height = (window.height - EDGE * 2.0).max(0.0);
        let limits = layout::Limits::new(Size::new(width, 0.0), Size::new(width, height));
        let panel = self.panel.as_widget_mut();
        let node = panel.layout(self.tree, renderer, &limits);
        let place = Point::new(
            (window.width - node.size().width) / 2.0,
            if self.high {
                (window.height * HIGH).min(window.height - node.size().height)
            } else {
                (window.height - node.size().height) / 2.0
            },
        );
        layout::Node::with_children(window, vec![node.move_to(place)])
    }

    fn draw(
        &self,
        renderer: &mut iced::Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        let cover = renderer::Quad {
            bounds: layout.bounds(),
            ..renderer::Quad::default()
        };
        renderer.fill_quad(cover, Color::from_rgba(0.0, 0.0, 0.0, 0.45));
        let (panel, place) = (self.panel.as_widget(), inner(layout));
        let seen = layout.bounds();
        renderer.with_layer(seen, |renderer| {
            panel.draw(self.tree, renderer, theme, style, place, cursor, &seen);
        });
    }

    fn operate(
        &mut self,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.enter(inner(layout), renderer);
        let panel = self.panel.as_widget_mut();
        panel.operate(self.tree, inner(layout), renderer, operation);
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        self.enter(inner(layout), renderer);
        self.panel.as_widget_mut().update(
            self.tree,
            event,
            inner(layout),
            cursor,
            renderer,
            clipboard,
            shell,
            &layout.bounds(),
        );
        match event {
            Event::Mouse(mouse::Event::WheelScrolled { .. }) => shell.capture_event(),
            Event::Mouse(mouse::Event::ButtonPressed(_))
            | Event::Touch(touch::Event::FingerPressed { .. }) => {
                // Dışındaki basış pencerenin taşınıp boyutlanması içindir; sayfaya geçmez.
                // A press outside is for moving and resizing the window; it does not reach the page.
                if cursor.is_over(inner(layout).bounds()) {
                    shell.capture_event();
                } else if let Some(message) = self.on_away {
                    shell.publish(message.clone());
                    shell.capture_event();
                }
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: Key::Named(Named::Escape),
                ..
            }) if !shell.is_event_captured() => {
                shell.capture_event();
                if let Some(message) = self.on_close {
                    shell.publish(message.clone());
                }
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let (panel, seen) = (self.panel.as_widget(), layout.bounds());
        // Dışında kalan fareyi pencerenin kenarları görmelidir.
        // The edges of the window must see a mouse that is outside.
        if !cursor.is_over(inner(layout).bounds()) {
            return mouse::Interaction::None;
        }
        let own = panel.mouse_interaction(self.tree, inner(layout), cursor, &seen, renderer);
        own.max(mouse::Interaction::Idle)
    }

    fn overlay<'c>(
        &'c mut self,
        layout: Layout<'c>,
        renderer: &iced::Renderer,
    ) -> Option<overlay::Element<'c, Message, Theme, iced::Renderer>> {
        let bounds = layout.bounds();
        let panel = self.panel.as_widget_mut();
        panel.overlay(self.tree, inner(layout), renderer, &bounds, Vector::ZERO)
    }
}
