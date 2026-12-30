//! Hazır ekranlar: işler, takvim, akış, belge onayı, sohbet, e-posta, notlar ve araçlar. Göndermek
//! ve komut çalıştırmak taklittir.
//! The ready screens: tasks, calendar, timeline, document approval, chat, email, notes and tools.
//! Sending and running commands are imitated.

use std::time::Duration;

use gallery_common::{
    GalleryTexts, ME, TODAY, Task as Work, at, column_title, event_color, events, first_board,
    moments, note_tags, ready_flow, sample_chats, sample_mails, sample_notes, tasks, team,
};
use iced::{Element, Task};
use turevia::desktop::{
    AgendaView, Button, Carousel, ChatView, CodeEditor, ConsoleView, FlowEditor, LogView, MailView,
    NotesView, PeopleFilter, Segments, TaskBoardView, Timeline, Ui,
};
use turevia::locale::Locale;
use turevia::messages::Words;
use turevia::screens::{
    Chat, ChatMessage, Console, ConsoleKind, Delivery, Flow, Language, Log, LogLevel, Mail,
    MailAct, Note, NoteAct, TaskBoard,
};
use turevia::theme::{ButtonKind, Icon};

use crate::sample::wait;

/// Örnek sorgu.
/// The sample query.
const QUERY: &str = "-- 2026\nselect name, total\nfrom orders\nwhere state = 'paid' and total > 1000\norder by total desc;\n";

/// Günlükte tutulan en çok satır.
/// The greatest number of lines kept in the log.
const LINES: usize = 1000;

pub struct Screens {
    tasks: Vec<Work>,
    board: TaskBoard,
    owners: Vec<String>,
    writers: Vec<String>,
    older: bool,
    chats: Vec<Chat>,
    sent: u8,
    mails: Vec<Mail>,
    notes: Vec<Note>,
    added: u32,
    kind: &'static str,
    flow: Flow,
    code: String,
    console: Console,
    log: Log,
}

#[derive(Debug, Clone)]
pub enum Event {
    Board(TaskBoard),
    Owners(Vec<String>),
    Writers(Vec<String>),
    Say(String),
    Older,
    Read(String),
    Send(String, String),
    Retry(String, String),
    Delivered(String, String, Delivery),
    Mail(MailAct),
    Note(NoteAct),
    Kind(&'static str),
    Flow(Flow),
    Begin,
    Approve,
    Code(String),
    Run(String),
    Log,
}

impl Screens {
    pub fn new(locale: &Locale) -> Self {
        let texts = GalleryTexts::of(locale);
        let mut own = Self {
            tasks: tasks(),
            board: first_board(),
            owners: Vec::new(),
            writers: Vec::new(),
            older: false,
            chats: sample_chats(texts),
            sent: 0,
            mails: sample_mails(texts),
            notes: sample_notes(texts),
            added: 0,
            kind: "offer",
            flow: ready_flow("offer"),
            code: QUERY.to_owned(),
            console: Console::default(),
            log: Log::new(LINES),
        };
        own.console.write(ConsoleKind::Output, texts.console_help);
        for _ in 0..4 {
            own.add_line(texts);
        }
        own
    }

    fn add_line(&mut self, texts: &GalleryTexts) {
        let (level, text) = match self.log.lines().len() % 4 {
            0 => (LogLevel::Info, texts.log_start),
            1 => (LogLevel::Debug, texts.log_read),
            2 => (LogLevel::Warning, texts.log_slow),
            _ => (LogLevel::Error, texts.log_failed),
        };
        let second = self.log.lines().len() % 60;
        self.log.push(format!("15:04:{second:02}"), level, text);
    }

    fn deliver(&mut self, chat: String, message: String, to: Delivery) -> Task<Event> {
        self.mark(&chat, &message, Delivery::Sending);
        wait(Event::Delivered(chat, message, to))
    }

    fn mark(&mut self, chat: &str, message: &str, delivery: Delivery) {
        let chat = self.chats.iter_mut().find(|one| one.id == chat);
        let messages = chat.into_iter().flat_map(|chat| &mut chat.messages);
        for one in messages.filter(|one| one.id == message) {
            one.delivery = delivery;
        }
    }

    /// Olayı işler; kullanıcıya bildirilecek bir söz varsa onu da verir.
    /// Handles the event; it also gives the words to notify the user with, if there are any.
    pub fn update(&mut self, event: Event, locale: &Locale) -> (Task<Event>, Option<String>) {
        let (texts, words) = (GalleryTexts::of(locale), Words::of(locale));
        let mut said = None;
        match event {
            Event::Board(board) => self.board = board,
            Event::Owners(owners) => self.owners = owners,
            Event::Writers(writers) => self.writers = writers,
            Event::Say(text) => said = Some(text),
            Event::Older => self.older = true,
            Event::Read(chat) => {
                for one in self.chats.iter_mut().filter(|one| one.id == chat) {
                    one.unread = 0;
                }
            }
            Event::Send(chat, text) => {
                self.sent = self.sent.wrapping_add(1);
                let id = format!("own-{}", self.sent);
                for one in self.chats.iter_mut().filter(|one| one.id == chat) {
                    one.messages.push(ChatMessage {
                        id: id.clone(),
                        from: None,
                        text: text.clone(),
                        at: at(25, 15, self.sent % 60),
                        delivery: Delivery::Sending,
                    });
                }
                // İlk ileti gitmez; yeniden deneme böyle görülür.
                // The first message does not go, which shows trying again.
                let first = self.sent == 1;
                let to = if first {
                    Delivery::Failed
                } else {
                    Delivery::Read
                };
                return (self.deliver(chat, id, to), None);
            }
            Event::Retry(chat, message) => {
                return (self.deliver(chat, message, Delivery::Read), None);
            }
            Event::Delivered(chat, message, to) => self.mark(&chat, &message, to),
            Event::Mail(act) => {
                let text = match act {
                    MailAct::Write => Some(words.write_mail),
                    MailAct::Reply(_) => Some(words.reply),
                    MailAct::Forward(_) => Some(words.forward),
                    _ => None,
                };
                said = text.map(str::to_owned);
                act.apply(&mut self.mails);
            }
            Event::Note(act) => {
                self.added += u32::from(matches!(act, NoteAct::Save(_)));
                act.apply(&mut self.notes);
            }
            Event::Kind(kind) => (self.kind, self.flow) = (kind, ready_flow(kind)),
            Event::Flow(flow) => self.flow = flow,
            Event::Begin => {
                let begun = self.flow.start();
                let text = if begun {
                    texts.did_start
                } else {
                    texts.flow_empty_step
                };
                said = Some(text.to_owned());
            }
            Event::Approve => {
                if self.flow.approve(ME) {
                    said = Some(texts.flow_approved.to_owned());
                }
            }
            Event::Code(code) => self.code = code,
            Event::Run(command) => {
                self.console.run(&command);
                match &*command {
                    "date" => {
                        let today = locale.dates.format(TODAY);
                        self.console.write(ConsoleKind::Output, &today);
                    }
                    "help" => self.console.write(ConsoleKind::Output, texts.console_help),
                    "clear" => self.console.clear(),
                    _ => {
                        let text = format!("{}: {command}", texts.console_unknown);
                        self.console.write(ConsoleKind::Error, &text);
                    }
                }
            }
            Event::Log => self.add_line(texts),
        }
        (Task::none(), said)
    }

    pub fn board<'a>(&'a self, ui: &Ui) -> Element<'a, Event> {
        let texts = GalleryTexts::of(&ui.locale);
        let task = |id: &str| self.tasks.iter().find(|task| task.id == id);
        let filter = PeopleFilter::new(ui, texts.assignees, &team(), &self.owners, Event::Owners);
        let title = |id: &str| column_title(id, texts).to_owned();
        let card = move |id: &str| task(id).map(|task| task.card(texts)).unwrap_or_default();
        let board = TaskBoardView::new(ui, texts.work, &self.board, title, card, Event::Board)
            .filter(|id| {
                let people = task(id).map(|task| task.people.as_slice());
                let mut people = people.unwrap_or_default().iter();
                self.owners.is_empty() || people.any(|name| self.owners.contains(name))
            })
            .on_open(move |id| {
                Event::Say(task(id).map(|task| task.title(texts)).unwrap_or_default())
            });
        ui.column(vec![filter.into(), board.into()]).into()
    }

    pub fn calendar<'a>(&self, ui: &Ui) -> Element<'a, Event> {
        let events = events(GalleryTexts::of(&ui.locale));
        let own = events.clone();
        AgendaView::new(ui, &events, TODAY)
            .today(TODAY)
            .color(event_color)
            .on_open(move |id| {
                let event = own.iter().find(|event| event.id == id);
                Event::Say(event.map(|event| event.title.clone()).unwrap_or_default())
            })
            .into()
    }

    pub fn stream<'a>(&self, ui: &Ui) -> Element<'a, Event> {
        let texts = GalleryTexts::of(&ui.locale);
        let mut records = moments(&ui.locale, self.older);
        records.retain(|one| {
            let person = one.person.as_ref();
            self.writers.is_empty() || person.is_some_and(|who| self.writers.contains(&who.name))
        });
        let filter = PeopleFilter::new(ui, texts.persons, &team(), &self.writers, Event::Writers);
        let mut stream = Timeline::new(ui, &records)
            .today(TODAY)
            .on_open(|id| Event::Say(id.to_owned()));
        if !self.older {
            stream = stream.more(Event::Older, false);
        }
        ui.column(vec![filter.into(), ui.card(stream)]).into()
    }

    pub fn approval<'a>(&self, ui: &Ui) -> Element<'a, Event> {
        let texts = GalleryTexts::of(&ui.locale);
        let kinds = [
            ("offer", texts.flow_offer.to_owned()),
            ("contract", texts.flow_contract.to_owned()),
            ("invoice", texts.flow_invoice.to_owned()),
        ];
        let kinds = Segments::new(ui, texts.flow_ready, kinds, &self.kind, Event::Kind);
        let mut tools = vec![kinds.into()];
        let button = |label, icon, event| {
            let button = Button::new(ui, label).kind(ButtonKind::Primary);
            button.icon(icon).on_press(event)
        };
        if !self.flow.is_started() {
            tools.push(button(texts.flow_begin, Icon::Send, Event::Begin).into());
        } else if self.flow.waits_for(ME) {
            tools.push(button(texts.approve, Icon::Check, Event::Approve).into());
        }
        let flow = FlowEditor::new(ui, texts.flows, &self.flow, &team(), Event::Flow)
            .locked(self.flow.is_finished());
        ui.column(vec![ui.row(tools).wrap().into(), flow.into()])
            .into()
    }

    pub fn chat<'a>(&self, ui: &Ui) -> Element<'a, Event> {
        ChatView::new(ui, &self.chats, Event::Read, Event::Send, Event::Retry)
            .today(TODAY)
            .into()
    }

    pub fn mail<'a>(&self, ui: &Ui) -> Element<'a, Event> {
        MailView::new(ui, &self.mails, Event::Mail)
            .today(TODAY)
            .into()
    }

    pub fn notes<'a>(&self, ui: &Ui) -> Element<'a, Event> {
        let next = self.added;
        NotesView::new(ui, &self.notes, move || format!("new-{next}"), Event::Note)
            .tags(&note_tags(GalleryTexts::of(&ui.locale)))
            .into()
    }

    pub fn code<'a>(&self, ui: &Ui) -> Element<'a, Event> {
        let texts = GalleryTexts::of(&ui.locale);
        CodeEditor::new(ui, texts.code, Language::Sql, &*self.code, Event::Code).into()
    }

    pub fn console<'a>(&'a self, ui: &Ui) -> Element<'a, Event> {
        let texts = GalleryTexts::of(&ui.locale);
        ConsoleView::new(ui, texts.console, &self.console, Event::Run).into()
    }

    pub fn log<'a>(&'a self, ui: &Ui) -> Element<'a, Event> {
        let texts = GalleryTexts::of(&ui.locale);
        let add = Button::new(ui, texts.add_line)
            .icon(Icon::Add)
            .on_press(Event::Log);
        let log = LogView::new(ui, texts.server_log, &self.log);
        ui.column(vec![ui.row(vec![add.into()]).into(), log.into()])
            .into()
    }
}

/// Kayan kartlar.
/// The sliding cards.
pub fn slides<'a, Message: Clone + 'a>(ui: &Ui) -> Element<'a, Message> {
    let texts = GalleryTexts::of(&ui.locale);
    let own = *ui;
    let cards = [
        (texts.event_fair, texts.say_order),
        (texts.event_meeting, texts.say_slides),
        (texts.task_training, texts.say_ready),
    ];
    let card = move |at: usize| {
        let (title, text) = cards[at];
        let lines = vec![own.strong_text(title).into(), own.muted(text).into()];
        own.card(own.column(lines))
    };
    Carousel::new(ui, texts.cards_slide, cards.len(), card)
        .beside()
        .every(Duration::from_secs(6))
        .into()
}
