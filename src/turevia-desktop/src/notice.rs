//! Kısa süre görünen bildirimler.
//! Notices that are seen for a short time.

use std::time::{Duration, Instant};

use accesskit::Role;
use iced::advanced::layout::Node;
use iced::advanced::widget::operation::Focusable;
use iced::advanced::widget::{Id, Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget};
use iced::widget::{container, keyed};
use iced::{
    Alignment, Color, Element, Event, Length, Point, Rectangle, Shadow, Size, Theme, Vector, mouse,
    window,
};
use turevia_messages::Words;
use turevia_shell::NoticeQueue;
use turevia_theme::{Icon, Tone, size};

use crate::Button;
use crate::focus::Go;
use crate::over::Over;
use crate::part::Part;
use crate::ui::{Ui, paint};
use crate::watch::Inside;
use crate::wrap::passes;

/// Bildirimlerin en çok genişliği ve ortalandıkları pencere genişliği.
/// The largest width of the notices and the window width where they are centered.
const WIDTH: f32 = 416.0;
const NARROW: f32 = 640.0;

/// Kısa süre görünen bildirim.
/// A notice that is seen for a short time.
///
/// ```
/// use turevia_desktop::Notice;
///
/// #[derive(Clone)]
/// enum Message {
///     Restore,
/// }
///
/// let deleted = Notice::success("Kayıt silindi").action("Geri al", Message::Restore);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice<Message> {
    tone: Tone,
    text: String,
    action: Option<(String, Message)>,
}

impl<Message> Notice<Message> {
    /// Verilen türde bildirim.
    /// A notice of the given kind.
    #[must_use]
    pub fn new(tone: Tone, text: impl Into<String>) -> Self {
        Self {
            tone,
            text: text.into(),
            action: None,
        }
    }

    /// Biten iş.
    /// Work that is done.
    #[must_use]
    pub fn success(text: impl Into<String>) -> Self {
        Self::new(Tone::Success, text)
    }

    /// Olmayan iş; kullanıcı kapatana kadar kalır.
    /// Work that failed; it stays until the user closes it.
    #[must_use]
    pub fn error(text: impl Into<String>) -> Self {
        Self::new(Tone::Danger, text)
    }

    /// Bildirimin tek düğmesi; basınca bildirim kapanır ve ileti uygulamaya gelir.
    /// The single button of the notice; pressing it closes the notice and the message comes to the
    /// app.
    #[must_use]
    pub fn action(mut self, label: impl Into<String>, message: Message) -> Self {
        self.action = Some((label.into(), message));
        self
    }
}

/// Bildirimde olan.
/// What happened to a notice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeEvent {
    /// Süresi bitti veya kullanıcı kapattı.
    /// Its time is over or the user closed it.
    Close(u64),
    /// Düğmesine basıldı.
    /// Its button was pressed.
    Act(u64),
}

/// Ekrandaki bildirimler. Uygulama durumunda durur, [`Ui::with_notices`] ile görünür.
/// The notices on the screen. They are kept in the state of the app and shown with
/// [`Ui::with_notices`].
#[derive(Debug, Clone)]
pub struct Notices<Message>(NoticeQueue<Notice<Message>>);

impl<Message> Default for Notices<Message> {
    fn default() -> Self {
        Self(NoticeQueue::default())
    }
}

impl<Message: Clone> Notices<Message> {
    /// Bildirimi gösterir; onu kapatmaya yarayan numarasını verir.
    /// Shows the notice; gives its number, which can be used to close it.
    pub fn show(&mut self, notice: Notice<Message>) -> u64 {
        let stays = notice.tone == Tone::Danger;
        self.0.push(notice, stays)
    }

    /// Bildirimi kapatır.
    /// Closes the notice.
    pub fn close(&mut self, id: u64) {
        self.0.close(id);
    }

    /// Bildirimde olanı işler. Düğmesine basıldıysa düğmenin iletisini verir.
    /// Handles what happened to a notice. If its button was pressed, gives the message of the
    /// button.
    #[must_use]
    pub fn update(&mut self, event: NoticeEvent) -> Option<Message> {
        let (NoticeEvent::Close(id) | NoticeEvent::Act(id)) = event;
        let mut shown = self.0.shown().iter();
        let action = shown.find(|one| one.id == id && matches!(event, NoticeEvent::Act(_)));
        let action = action.and_then(|one| one.notice.action.as_ref());
        let message = action.map(|(_, message)| message.clone());
        self.0.close(id);
        message
    }
}

impl Ui {
    /// Bildirimleri sayfanın köşesinde gösterir.
    /// Shows the notices at the corner of the page.
    pub fn with_notices<'a, Message: Clone + 'a, T>(
        &self,
        page: impl Into<Element<'a, Message>>,
        notices: &Notices<T>,
        on_event: impl Fn(NoticeEvent) -> Message + 'a,
    ) -> Element<'a, Message> {
        let mut ids = Vec::new();
        let rows = notices.0.shown().iter().map(|one| {
            ids.push(one.id);
            let row = one_notice(self, &one.notice, one.id, &on_event);
            let time = NoticeQueue::<T>::time(one.notice.action.is_some());
            let timed = Timed {
                content: row,
                time: (!one.stays).then_some(time),
                message: on_event(NoticeEvent::Close(one.id)),
            };
            (one.id, Element::new(timed))
        });
        let rows = keyed::Column::with_children(rows)
            .spacing(size::GAP)
            .align_items(Alignment::End);
        let corner = Part::new(Role::Region, Words::of(&self.locale).notices, rows);
        let corner = corner.id(Id::new(CORNER));
        let content = Over::new(page, corner, room, place, self.rtl());
        Element::new(Back {
            content: content.into(),
            ids,
        })
    }
}

/// Bildirimlerin köşesinin kimliği.
/// The identity of the corner of the notices.
const CORNER: &str = "turevia-notices";

fn room(window: Size) -> Size {
    let edge = size::GAP * 4.0;
    Size::new(
        (window.width - edge).clamp(0.0, WIDTH),
        (window.height - edge).max(0.0),
    )
}

/// Bildirimler sağdan sola dilde de sağda durur; dar pencerede ortalanır.
/// The notices are on the right in a right-to-left language too; they are centered in a narrow
/// window.
fn place(window: Size, corner: Node, _rtl: bool) -> Node {
    let size = corner.size();
    let free = window.width - size.width;
    let y = window.height - size.height - size::GAP * 2.0;
    if window.width > NARROW {
        return corner.move_to(Point::new(free - size::GAP * 2.0, y));
    }
    let rows = corner.children().iter().map(|row| {
        let bounds = row.bounds();
        let x = (size.width - bounds.width) / 2.0;
        row.clone().move_to(Point::new(x, bounds.y))
    });
    Node::with_children(size, rows.collect()).move_to(Point::new(free / 2.0, y))
}

fn one_notice<'a, Message: Clone + 'a, T>(
    ui: &Ui,
    notice: &Notice<T>,
    id: u64,
    on_event: &impl Fn(NoticeEvent) -> Message,
) -> Element<'a, Message> {
    let colors = ui.colors();
    let (ink, ground) = (colors.surface, paint(notice.tone.color(colors)));
    let mut said = Vec::new();
    said.extend(notice.tone.icon().map(|icon| ui.icon(icon, ink)));
    said.push(ui.passage(&notice.text, ink, size::TEXT));
    let role = if notice.tone == Tone::Danger {
        Role::Alert
    } else {
        Role::Status
    };
    let name = ui.told(notice.tone, &notice.text);
    let said = Part::new(role, name, ui.row(said).hug()).live();
    let mut all = vec![said.into()];
    if let Some((label, _)) = &notice.action {
        let button = Button::new(ui, label.as_str()).ink(ink);
        all.push(button.on_press(on_event(NoticeEvent::Act(id))).into());
    }
    let close = Button::only_icon(ui, Icon::Close, Words::of(&ui.locale).close).ink(ink);
    all.push(close.on_press(on_event(NoticeEvent::Close(id))).into());
    iced::widget::opaque(
        container(ui.row(all).hug())
            .padding([size::GAP / 2.0, size::GAP * 1.5])
            .center_y(Length::Shrink)
            .style(move |_| container::Style {
                shadow: Shadow {
                    color: Color::from_rgba(0.0, 0.0, 0.0, 0.18),
                    offset: Vector::new(0.0, 8.0),
                    blur_radius: 24.0,
                },
                ..container::background(ground).border(iced::border::rounded(size::CONTROL_RADIUS))
            }),
    )
}

/// Süresi dolunca haber veren bildirim. Fare üstündeyken ve odak içindeyken süre işlemez, ikisi de
/// çıkınca baştan başlar.
/// A notice that tells when its time is over. The time does not run while the mouse is over it or
/// the focus is in it, and starts again when both have left.
struct Timed<'a, Message> {
    content: Element<'a, Message>,
    time: Option<Duration>,
    message: Message,
}

#[derive(Default)]
struct Clock {
    since: Option<Instant>,
    over: bool,
}

impl<Message: Clone> Widget<Message, Theme, iced::Renderer> for Timed<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Clock>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Clock::default())
    }

    passes!(content: children size layout operate mouse draw overlay);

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
        let content = self.content.as_widget_mut();
        let inner = &mut tree.children[0];
        content.update(
            inner, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
        let Some(time) = self.time else {
            return;
        };
        let clock: &mut Clock = tree.state.downcast_mut();
        match event {
            Event::Mouse(mouse::Event::CursorMoved { .. } | mouse::Event::CursorLeft) => {
                let over = cursor.is_over(layout.bounds());
                if over != clock.over {
                    clock.over = over;
                    shell.request_redraw();
                }
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                let mut inside = Inside::default();
                content.operate(inner, layout, renderer, &mut inside);
                if clock.over || inside.0 {
                    clock.since = None;
                    return;
                }
                let end = *clock.since.get_or_insert(*now) + time;
                if *now >= end {
                    shell.publish(self.message.clone());
                } else {
                    shell.request_redraw_at(end);
                }
            }
            _ => {}
        }
    }
}

/// Bildirim kapanınca odağı, bildirimlere gelmeden önceki yerine götürür.
/// Takes the focus back to where it was before it came to the notices when a notice closes.
struct Back<'a, Message> {
    content: Element<'a, Message>,
    ids: Vec<u64>,
}

#[derive(Default)]
struct Before {
    ids: Vec<u64>,
    focus: Option<usize>,
    inside: bool,
}

/// Odağın sayfadaki sırasını ve köşede olup olmadığını bulan iş.
/// The operation that finds the order of the focus on the page and whether it is in the corner.
#[derive(Default)]
struct Look {
    count: usize,
    corner: bool,
    page: Option<usize>,
    inside: bool,
}

impl Operation for Look {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn custom(&mut self, id: Option<&Id>, _bounds: Rectangle, _state: &mut dyn std::any::Any) {
        self.corner |= id == Some(&Id::new(CORNER));
    }

    fn focusable(&mut self, _id: Option<&Id>, _bounds: Rectangle, state: &mut dyn Focusable) {
        if state.is_focused() {
            if self.corner {
                self.inside = true;
            } else {
                self.page = Some(self.count);
            }
        }
        self.count += 1;
    }
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Back<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Before>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Before::default())
    }

    passes!(content: children size layout operate mouse draw overlay);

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
        let content = self.content.as_widget_mut();
        let inner = &mut tree.children[0];
        let before: &mut Before = tree.state.downcast_mut();
        let draws = matches!(event, Event::Window(window::Event::RedrawRequested(_)));
        if draws && !(self.ids.is_empty() && before.ids.is_empty()) {
            let mut look = Look::default();
            content.operate(inner, layout, renderer, &mut look);
            let closed = before.ids.iter().any(|id| !self.ids.contains(id));
            if look.inside {
                before.inside = true;
            } else if let Some(page) = look.page {
                (before.focus, before.inside) = (Some(page), false);
            } else if std::mem::take(&mut before.inside)
                && closed
                && let Some(focus) = before.focus
            {
                content.operate(inner, layout, renderer, &mut Go::to(focus));
                shell.request_redraw();
            }
            before.ids.clone_from(&self.ids);
        }
        content.update(
            inner, event, layout, cursor, renderer, clipboard, shell, viewport,
        );
    }
}
