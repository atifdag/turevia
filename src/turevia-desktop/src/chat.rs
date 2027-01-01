//! Yazışma.\
//! Chat.

use std::collections::BTreeMap;
use std::rc::Rc;

use accesskit::Role;
use iced::advanced::widget::Id;
use iced::widget::{container, hover, space};
use iced::{Alignment, Border, Element, Length};
use turevia_locale::Date;
use turevia_messages::Words;
use turevia_screens::{Chat, ChatGroup, ChatList, ChatMessage, DayName, Delivery, short_moment};
use turevia_theme::{ButtonKind, Icon, size};
use turevia_validation::Input;

use crate::inbox::{Entry, HEIGHT};
use crate::local::{Local, Wish};
use crate::part::Part;
use crate::people::today;
use crate::stay::Stay;
use crate::timeline::day_mark;
use crate::ui::{Ui, paint};
use crate::{Button, LongText, Naming, Segments};

/// İletinin en çok eni.\
/// The greatest width of a message.
const BUBBLE: f32 = 544.0;

/// Yazma kutusunun en çok kaç satır büyüdüğü.\
/// How many lines the writing box grows to at most.
const LINES: usize = 5;

type OnTwo<'a, Message> = Box<dyn Fn(String, String) -> Message + 'a>;

/// Sohbetler, açık olanın iletileri ve yazma kutusu. Kayıtları uygulama saklar: `on_open` açılan
/// sohbetin, `on_send` sohbetin ve yazılanın, `on_retry` sohbetin ve gönderilemeyen iletinin kısa
/// adını alır.\
/// The chats, the messages of the open one and the writing box. The app stores the records:
/// `on_open` takes the short name of the opened chat, `on_send` that of the chat and what was
/// written, and `on_retry` those of the chat and of the message that could not be sent.
///
/// ```
/// use turevia_desktop::{ChatView, Ui};
/// use turevia_screens::Chat;
///
/// #[derive(Clone)]
/// enum Message { Open(String), Send(String, String), Retry(String, String) }
///
/// fn view<'a>(ui: &Ui, chats: &[Chat]) -> iced::Element<'a, Message> {
///     ChatView::new(ui, chats, Message::Open, Message::Send, Message::Retry).into()
/// }
/// ```
pub struct ChatView<'a, Message> {
    ui: Ui,
    chats: Vec<Chat>,
    today: Option<Date>,
    height: f32,
    on_open: Box<dyn Fn(String) -> Message + 'a>,
    on_send: OnTwo<'a, Message>,
    on_retry: OnTwo<'a, Message>,
}

impl<'a, Message> ChatView<'a, Message> {
    /// Sohbetleri gösterir; sıraları önemsizdir.\
    /// Shows the chats; their order does not matter.
    pub fn new(
        ui: &Ui,
        chats: &[Chat],
        on_open: impl Fn(String) -> Message + 'a,
        on_send: impl Fn(String, String) -> Message + 'a,
        on_retry: impl Fn(String, String) -> Message + 'a,
    ) -> Self {
        Self {
            ui: *ui,
            chats: chats.to_vec(),
            today: None,
            height: HEIGHT,
            on_open: Box::new(on_open),
            on_send: Box::new(on_send),
            on_retry: Box::new(on_retry),
        }
    }

    /// Bugün; verilmezse cihazın günüdür.\
    /// Today; it is the day of the device if it is not given.
    #[must_use]
    pub fn today(mut self, today: Date) -> Self {
        self.today = Some(today);
        self
    }

    /// Ekranın boyu.\
    /// The height of the screen.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }
}

#[derive(Clone)]
struct State {
    list: ChatList,
    typed: Input,
    drafts: BTreeMap<String, String>,
    search: Id,
    write: Id,
}

#[derive(Debug, Clone)]
enum Event {
    Search(Input),
    Unread(bool),
    Open(String),
    Back,
    Write(Input),
    Send,
    Retry(String),
    Copy(String),
}

impl<'a, Message: Clone + 'a> ChatView<'a, Message> {
    fn row_id(chat: &str) -> Id {
        Id::from(format!("chat-{chat}"))
    }

    fn open(&self, state: &State) -> Option<&Chat> {
        let id = state.list.open.as_ref()?;
        self.chats.iter().find(|chat| chat.id == *id)
    }

    fn list(&self, state: &State) -> Element<'a, Event> {
        let (ui, colors) = (&self.ui, *self.ui.colors());
        let words = Words::of(&ui.locale);
        let today = today(self.today);
        let row = |chat: &Chat| {
            let last = chat.messages.last();
            let time = last.map(|last| short_moment(last.at, Some(today), &ui.locale));
            let (mut marks, mut told) = (Vec::new(), Vec::new());
            if chat.unread > 0 {
                let count = ui.text(chat.unread.to_string()).size(size::SMALL_TEXT);
                let count = container(count.color(paint(colors.on_accent))).padding([0, 6]);
                let count = count.style(move |_| {
                    container::background(paint(colors.accent)).border(iced::border::rounded(10))
                });
                marks.push(count.into());
                told.push(format!("{} {}", chat.unread, words.unread));
            }
            Entry {
                id: Self::row_id(&chat.id),
                name: chat.name.clone(),
                time: time.unwrap_or_default(),
                subject: None,
                text: last.map(|last| last.text.clone()).unwrap_or_default(),
                marks,
                told,
                unread: chat.unread > 0,
                open: state.list.open.as_ref() == Some(&chat.id),
                message: Event::Open(chat.id.clone()),
            }
        };
        let rows = state.list.found(&self.chats).into_iter().map(row).collect();
        let shows = [(false, words.all), (true, words.unread)];
        let shows = shows.map(|(unread, name)| (unread, name.to_owned()));
        let shows = Segments::new(ui, words.filter, shows, &state.list.unread, Event::Unread);
        let search = ui.search(&state.search, state.typed.clone(), Event::Search);
        ui.inbox_list(search, shows.into(), rows, (Icon::Search, words.no_results))
    }

    fn page(&self, state: &State, narrow: bool) -> Element<'a, Event> {
        let ui = &self.ui;
        let words = Words::of(&ui.locale);
        let Some(chat) = self.open(state) else {
            let empty = ui.empty(None, words.choose_chat, "", None);
            return container(empty).center_y(Length::Fill).into();
        };
        let face = Some(ui.face(&chat.name));
        let top = ui.inbox_top(narrow.then_some(Event::Back), face, &chat.name, Vec::new());
        let lines = vec![
            top,
            self.talk(chat),
            ui.separator(),
            self.write(state, chat),
        ];
        ui.column(lines).spacing(0).into()
    }

    fn talk(&self, chat: &Chat) -> Element<'a, Event> {
        let (ui, day) = (self.ui, today(self.today));
        let own = chat.clone();
        let view = move |(): &()| -> Element<'a, Event> {
            let mut lines = Vec::new();
            for group in own.groups() {
                if let Some(at) = group.day {
                    let name = DayName::of(at, day).text(&ui.locale);
                    let mark = container(day_mark(&ui, name)).center_x(Length::Fill);
                    lines.push(mark.into());
                }
                lines.push(said(&ui, &group));
            }
            let lines = ui.column(lines).spacing(size::GAP * 1.5);
            let lines = container(lines).padding(size::GAP * 1.5);
            let area = Stay::new(ui.bare_scroll(lines).height(Length::Fill));
            let label = Words::of(&ui.locale).messages;
            Part::new(Role::Log, label, area).scrolls(&ui).into()
        };
        // Başka bir sohbet açılınca hep sondan başlanır.
        // Another chat always starts from its end.
        let id = Some(Id::from(chat.id.clone()));
        let pass = |(): &mut (), event, out: &mut Vec<Event>| {
            out.push(event);
            Wish::NONE
        };
        let talk = Local::new(id, || (), view, pass);
        container(talk).height(Length::Fill).into()
    }

    fn write(&self, state: &State, chat: &Chat) -> Element<'a, Event> {
        let ui = &self.ui;
        let words = Words::of(&ui.locale);
        let draft = state.drafts.get(&chat.id).cloned().unwrap_or_default();
        let count = draft.matches('\n').count() + 1;
        #[expect(clippy::cast_precision_loss, reason = "en çok beş satırdır")]
        let lines = count.min(LINES) as f32;
        let can_send = !draft.trim().is_empty();
        let naming = Naming::new(words.write_message).bare();
        let naming = naming.id(state.write.clone());
        let write = LongText::new(ui, &naming, draft, Event::Write)
            .placeholder(words.write_message)
            .lines(lines)
            .on_submit(Event::Send);
        let send = Button::only_icon(ui, Icon::Send, words.send).kind(ButtonKind::Primary);
        let send = if can_send {
            send.on_press(Event::Send)
        } else {
            send
        };
        let row = ui.row(vec![ui.filling(write), send.into()]);
        container(row).padding(size::GAP * 1.5).into()
    }

    fn update(&self, state: &mut State, event: Event, out: &mut Vec<Message>) -> Wish {
        match event {
            Event::Search(typed) => {
                state.list.query.clone_from(&typed.text);
                state.typed = typed;
            }
            Event::Unread(unread) => state.list.unread = unread,
            Event::Open(id) => {
                state.list.open = Some(id.clone());
                out.push((self.on_open)(id));
                return Wish::focus(state.write.clone());
            }
            Event::Back => {
                if let Some(id) = state.list.open.take() {
                    return Wish::seen(Self::row_id(&id));
                }
            }
            Event::Copy(text) => return Wish::copy(text),
            Event::Write(input) => {
                if let Some(id) = &state.list.open {
                    state.drafts.insert(id.clone(), input.text);
                }
            }
            Event::Send => {
                let Some(id) = &state.list.open else {
                    return Wish::NONE;
                };
                let draft = state.drafts.get(id).map(|draft| draft.trim().to_owned());
                if let Some(text) = draft.filter(|draft| !draft.is_empty()) {
                    state.drafts.remove(id);
                    out.push((self.on_send)(id.clone(), text));
                }
            }
            Event::Retry(message) => {
                if let Some(id) = &state.list.open {
                    out.push((self.on_retry)(id.clone(), message));
                }
            }
        }
        Wish::NONE
    }
}

/// Bir kişinin art arda yazdıkları.\
/// What one person wrote one after another.
fn said<'a>(ui: &Ui, group: &ChatGroup<'_>) -> Element<'a, Event> {
    // Kullanıcının kendi yazdıkları okuma yönünün sonunda durur.
    // What the user wrote themselves is at the end of the reading direction.
    let own = group.from.is_none();
    let side = if own == ui.rtl() {
        Alignment::Start
    } else {
        Alignment::End
    };
    let mut lines = Vec::new();
    if let Some(from) = group.from {
        let from = ui.strong_text(from.to_owned()).size(size::SMALL_TEXT);
        lines.push(from.into());
    }
    let messages = group.messages.iter();
    lines.extend(messages.map(|message| bubble(ui, message, own, side)));
    ui.column(lines)
        .spacing(size::GAP / 2.0)
        .align_x(side)
        .into()
}

fn bubble<'a>(ui: &Ui, message: &ChatMessage, own: bool, side: Alignment) -> Element<'a, Event> {
    let colors = *ui.colors();
    let words = Words::of(&ui.locale);
    let failed = own && message.delivery == Delivery::Failed;
    let ground = if own {
        colors.selected
    } else {
        colors.surface.mix(colors.text, 0.08)
    };
    let text = container(ui.passage(&message.text, colors.text, size::TEXT))
        .padding([size::GAP, size::GAP * 1.5])
        .max_width(BUBBLE)
        .style(move |_| {
            container::background(paint(ground)).border(Border {
                color: paint(colors.danger),
                width: if failed { 1.0 } else { 0.0 },
                radius: size::PANEL_RADIUS.into(),
            })
        });
    // Kopyalama düğmesi fareyle veya klavyeyle gelinince görünür; yeri hep ayrılıdır.
    // The copy button is seen when it is reached with the mouse or the keyboard; its place is
    // always kept.
    let room = space().width(size::BUTTON).height(size::BUTTON).into();
    let mut row = vec![text.into(), room];
    if own {
        row.reverse();
    }
    let copy = Button::only_icon(ui, Icon::Copy, words.copy);
    let copy = copy.on_press(Event::Copy(message.text.clone()));
    let far = if side == Alignment::Start {
        Alignment::End
    } else {
        Alignment::Start
    };
    let copy = container(copy)
        .width(Length::Fill)
        .align_x(far)
        .center_y(Length::Fill);
    let line = hover(ui.row(row).spacing(size::GAP / 2.0).hug(), copy);
    let mut told = ui.locale.times.format(message.at.time);
    if own {
        told = format!("{told} {}", message.delivery.name(words));
    }
    let color = if failed { colors.danger } else { colors.muted };
    let time = ui.text(told.clone()).size(size::SMALL_TEXT);
    let mut lines = vec![line, time.color(paint(color)).into()];
    if failed {
        let retry = Button::new(ui, words.retry).kind(ButtonKind::Quiet);
        let retry = retry.icon(Icon::Refresh);
        lines.push(retry.on_press(Event::Retry(message.id.clone())).into());
    }
    let lines = ui.column(lines).spacing(2).align_x(side);
    let name = format!("{}, {told}", message.text);
    Part::new(Role::ListItem, name, lines).into()
}

impl<'a, Message: Clone + 'a> From<ChatView<'a, Message>> for Element<'a, Message> {
    fn from(own: ChatView<'a, Message>) -> Self {
        let own = Rc::new(own);
        let shown = Rc::clone(&own);
        let start = || State {
            list: ChatList::default(),
            typed: Input::default(),
            drafts: BTreeMap::new(),
            search: Id::unique(),
            write: Id::unique(),
        };
        let view = move |state: &State| -> Element<'a, Event> {
            let (left, right) = (Rc::clone(&shown), Rc::clone(&shown));
            let is_open = shown.open(state).is_some();
            let (first, second) = (state.clone(), state.clone());
            let list = move || left.list(&first);
            let page = move |narrow| right.page(&second, narrow);
            shown.ui.inbox(shown.height, is_open, list, page)
        };
        let update =
            move |state: &mut State, event, out: &mut Vec<Message>| own.update(state, event, out);
        Local::new(None, start, view, update).into()
    }
}
