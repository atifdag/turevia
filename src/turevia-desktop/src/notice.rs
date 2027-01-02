//! Kısa süre görünen bildirimler.\
//! Notices that are seen for a short time.

use accesskit::Role;
use iced::advanced::layout::Node;
use iced::advanced::widget::operation::Focusable;
use iced::advanced::widget::{Id, Operation, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget};
use iced::widget::{container, keyed};
use iced::{
    Alignment, Element, Event, Length, Point, Rectangle, Size, Theme, Vector, mouse, window,
};
use turevia_locale::Locale;
use turevia_messages::Words;
use turevia_shell::{NoticeLook, NoticePlace, NoticeQueue, NoticeStyle, Shown};
use turevia_theme::{Icon, Tone, size};
use turevia_validation::Fault;

use crate::Button;
use crate::app_layout::BAR;
use crate::focus::Go;
use crate::over::Over;
use crate::part::Part;
use crate::shade::shade;
use crate::timed::Timed;
use crate::ui::{Ui, paint};
use crate::wrap::passes;

/// Bildirimlerin en çok genişliği ve ortalandıkları pencere genişliği.\
/// The largest width of the notices and the window width where they are centered.
const WIDTH: f32 = 416.0;
const NARROW: f32 = 640.0;

/// Kısa süre görünen bildirim.\
/// A notice that is seen for a short time.
///
/// ```
/// use turevia_desktop::Notice;
/// use turevia_locale::Locale;
/// use turevia_messages::Words;
///
/// #[derive(Clone)]
/// enum Message {
///     Restore,
/// }
///
/// let words = Words::of(&Locale::TURKISH);
/// let sent = Notice::success(words.sent).action(words.undo, Message::Restore);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice<Message> {
    tone: Tone,
    text: String,
    action: Option<(String, Message)>,
}

impl<Message> Notice<Message> {
    /// Verilen türde bildirim.\
    /// A notice of the given kind.
    #[must_use]
    pub fn new(tone: Tone, text: impl Into<String>) -> Self {
        Self {
            tone,
            text: text.into(),
            action: None,
        }
    }

    /// Biten iş.\
    /// Work that is done.
    #[must_use]
    pub fn success(text: impl Into<String>) -> Self {
        Self::new(Tone::Success, text)
    }

    /// Olmayan iş; kullanıcı kapatana kadar kalır.\
    /// Work that failed; it stays until the user closes it.
    #[must_use]
    pub fn error(text: impl Into<String>) -> Self {
        Self::new(Tone::Danger, text)
    }

    /// Yapılamayan işin bildirimi: sade cümlesi ve varsa hata kodu. Uygulamanın kendi türünde
    /// cümle [`error`](Self::error) ile verilir.\
    /// The notice of work that could not be done: its plain sentence and the error code if there is
    /// one. For the app's own kind the sentence is given with [`error`](Self::error).
    #[must_use]
    pub fn fault(fault: &Fault, locale: &Locale) -> Self {
        let words = Words::of(locale);
        let sentence = words.fault(fault.kind).unwrap_or(words.fault_unexpected);
        let code = words.fault_line(fault, locale);
        Self::error(code.map_or_else(|| sentence.to_owned(), |code| format!("{sentence} {code}")))
    }

    /// Bildirimin tek düğmesi; basınca bildirim kapanır ve ileti uygulamaya gelir.\
    /// The single button of the notice; pressing it closes the notice and the message comes to the
    /// app.
    #[must_use]
    pub fn action(mut self, label: impl Into<String>, message: Message) -> Self {
        self.action = Some((label.into(), message));
        self
    }
}

/// Bildirimde olan.\
/// What happened to a notice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeEvent {
    /// Süresi bitti veya kullanıcı kapattı.\
    /// Its time is over or the user closed it.
    Close(u64),
    /// Düğmesine basıldı.\
    /// Its button was pressed.
    Act(u64),
}

/// Ekrandaki bildirimler. Uygulama durumunda durur, [`Ui::with_notices`] ile görünür.\
/// The notices on the screen. They are kept in the state of the app and shown with
/// [`Ui::with_notices`].
#[derive(Debug, Clone)]
pub struct Notices<Message>(NoticeQueue<Notice<Message>>, NoticeStyle);

impl<Message> Default for Notices<Message> {
    fn default() -> Self {
        Self(NoticeQueue::default(), NoticeStyle::default())
    }
}

impl<Message: Clone> Notices<Message> {
    /// Bildirimlerin yeri, görünüşü ve kapatma düğmesi; görünenler de değişir.\
    /// The place, the look and the close button of the notices; the ones that are seen change too.
    pub fn set_style(&mut self, style: NoticeStyle) {
        self.1 = style;
    }

    /// Bildirimi gösterir; onu kapatmaya yarayan numarasını verir.\
    /// Shows the notice; gives its number, which can be used to close it.
    pub fn show(&mut self, notice: Notice<Message>) -> u64 {
        let stays = notice.tone == Tone::Danger;
        self.0.push(notice, stays)
    }

    /// Bildirimi kapatır.\
    /// Closes the notice.
    pub fn close(&mut self, id: u64) {
        self.0.close(id);
    }

    /// Bildirimde olanı işler. Düğmesine basıldıysa düğmenin iletisini verir.\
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
    /// Bildirimleri sayfanın köşesinde gösterir.\
    /// Shows the notices at the corner of the page.
    pub fn with_notices<'a, Message: Clone + 'a, T>(
        &self,
        page: impl Into<Element<'a, Message>>,
        notices: &Notices<T>,
        on_event: impl Fn(NoticeEvent) -> Message + 'a,
    ) -> Element<'a, Message> {
        let mut ids = Vec::new();
        let style = notices.1;
        let rows = notices.0.rows(style.place).map(|one| {
            ids.push(one.id);
            let row = one_notice(self, one, style, &on_event);
            let time = NoticeQueue::<T>::time(one.notice.action.is_some());
            let timed = Timed {
                content: row,
                time: (!one.stays).then_some(time),
                message: on_event(NoticeEvent::Close(one.id)),
                keys_only: false,
            };
            (one.id, Element::new(timed))
        });
        let rows = keyed::Column::with_children(rows)
            .spacing(size::GAP)
            .align_items(match style.place {
                NoticePlace::TopLeft | NoticePlace::BottomLeft => Alignment::Start,
                NoticePlace::Top | NoticePlace::Bottom => Alignment::Center,
                NoticePlace::TopRight | NoticePlace::BottomRight => Alignment::End,
            });
        let corner = Part::new(Role::Region, Words::of(&self.locale).notices, rows);
        let corner = corner.id(Id::new(CORNER));
        let content = Over::new(
            page,
            corner,
            room,
            move |window, corner, _| place(style.place, window, corner),
            self.rtl(),
        );
        Element::new(Back {
            content: content.into(),
            ids,
        })
    }
}

/// Bildirimlerin köşesinin kimliği.\
/// The identity of the corner of the notices.
const CORNER: &str = "turevia-notices";

fn room(window: Size) -> Size {
    let edge = size::GAP * 4.0;
    Size::new(
        (window.width - edge).clamp(0.0, WIDTH),
        (window.height - edge).max(0.0),
    )
}

/// Sağ ve sol, yazının yönüyle değişmez; dar pencerede bildirimler ortalanır. Üsttekiler üst
/// çubuğu örtmez.\
/// Right and left do not change with the writing direction; the notices are centered in a narrow
/// window. The ones at the top do not cover the top bar.
fn place(place: NoticePlace, window: Size, corner: Node) -> Node {
    let size = corner.size();
    let free = window.width - size.width;
    let edge = size::GAP * 2.0;
    let y = if place.is_top() {
        BAR + edge
    } else {
        window.height - size.height - edge
    };
    if window.width > NARROW {
        let x = edge + (free - edge * 2.0) * place.across();
        return corner.move_to(Point::new(x, y));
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
    one: &Shown<Notice<T>>,
    style: NoticeStyle,
    on_event: &impl Fn(NoticeEvent) -> Message,
) -> Element<'a, Message> {
    let (notice, id) = (&one.notice, one.id);
    let colors = ui.colors();
    let tone = notice.tone.color(colors);
    let (ink, mark, ground) = match style.look {
        NoticeLook::Filled => (colors.surface, colors.surface, tone),
        NoticeLook::Outlined => (colors.text, tone, colors.surface),
        NoticeLook::Soft => {
            let ground = colors.surface.mix(tone, NoticeLook::SOFT);
            (colors.text, tone, ground)
        }
    };
    let (ground, line) = (paint(ground), paint(tone));
    let width = if style.look == NoticeLook::Outlined {
        1.0
    } else {
        0.0
    };
    let mut said = Vec::new();
    said.extend(notice.tone.icon().map(|icon| ui.icon(icon, mark)));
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
    if style.shows_close(one.stays) {
        let close = Button::only_icon(ui, Icon::Close, Words::of(&ui.locale).close).ink(ink);
        all.push(close.on_press(on_event(NoticeEvent::Close(id))).into());
    }
    iced::widget::opaque(
        container(ui.row(all).hug())
            .padding([size::GAP / 2.0, size::GAP * 1.5])
            .center_y(Length::Shrink)
            .style(move |_| container::Style {
                shadow: shade(0.18, Vector::new(0.0, 8.0), 24.0),
                ..container::background(ground).border(
                    iced::border::rounded(size::CONTROL_RADIUS)
                        .color(line)
                        .width(width),
                )
            }),
    )
}

/// Bildirim kapanınca odağı, bildirimlere gelmeden önceki yerine götürür.\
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

/// Odağın sayfadaki sırasını ve köşede olup olmadığını bulan iş.\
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
