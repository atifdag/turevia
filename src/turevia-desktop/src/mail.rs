//! E-posta kutusu.\
//! The mailbox.

use std::rc::Rc;

use accesskit::Role;
use iced::advanced::widget::Id;
use iced::widget::container;
use iced::{Border, Element, Length};
use turevia_locale::Date;
use turevia_messages::Words;
use turevia_screens::{Folder, Mail, MailAct, MailShow, Mailbox, short_moment};
use turevia_theme::{ButtonKind, Icon, size};
use turevia_validation::Input;

use crate::inbox::{Entry, HEIGHT};
use crate::local::{Local, Wish};
use crate::part::Part;
use crate::people::today;
use crate::ui::{Ui, paint};
use crate::{Button, Dialog, Segments};

/// Klasörler, e-postalar ve açık olanın metni. Kayıtları uygulama saklar; kullanıcının istediğini
/// `on_act` alır. Yazma, yanıtlama ve iletme ekranını uygulama açar.\
/// The folders, the mails and the text of the open one. The app stores the records; `on_act` takes
/// what the user asks for. The app opens the screen for writing, answering and forwarding.
///
/// ```
/// use turevia_desktop::{MailView, Ui};
/// use turevia_screens::{Mail, MailAct};
///
/// fn view<'a>(ui: &Ui, mails: &[Mail]) -> iced::Element<'a, MailAct> {
///     MailView::new(ui, mails, |act| act).into()
/// }
/// ```
pub struct MailView<'a, Message> {
    ui: Ui,
    mails: Vec<Mail>,
    today: Option<Date>,
    height: f32,
    on_act: Box<dyn Fn(MailAct) -> Message + 'a>,
}

impl<'a, Message> MailView<'a, Message> {
    /// E-postaları gösterir; sıraları önemsizdir.\
    /// Shows the mails; their order does not matter.
    pub fn new(ui: &Ui, mails: &[Mail], on_act: impl Fn(MailAct) -> Message + 'a) -> Self {
        Self {
            ui: *ui,
            mails: mails.to_vec(),
            today: None,
            height: HEIGHT,
            on_act: Box::new(on_act),
        }
    }

    /// Bugün; verilmezse cihazın günüdür.\
    /// Today; it is the day of the device if it is not given.
    #[must_use]
    pub fn today(mut self, today: Date) -> Self {
        self.today = Some(today);
        self
    }

    /// Klasörlerin altındaki bölümün boyu.\
    /// The height of the part below the folders.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }
}

#[derive(Clone)]
struct State {
    own: Mailbox,
    typed: Input,
    search: Id,
    page: Id,
    deleting: Option<(String, String)>,
}

#[derive(Debug, Clone)]
enum Event {
    Folder(Folder),
    Search(Input),
    Show(MailShow),
    Open(String),
    Back,
    Act(MailAct),
    Ask(String, String),
    Close,
    Copy(String),
}

impl<'a, Message: Clone + 'a> MailView<'a, Message> {
    fn row_id(mail: &str) -> Id {
        Id::from(format!("mail-{mail}"))
    }

    fn open(&self, state: &State) -> Option<&Mail> {
        let id = state.own.open.as_ref()?;
        let holds = |mail: &&Mail| mail.id == *id && mail.folder == state.own.folder;
        self.mails.iter().find(holds)
    }

    fn tools(&self, state: &State) -> Element<'a, Event> {
        let ui = &self.ui;
        let words = Words::of(&ui.locale);
        let folders = Mailbox::folders(&self.mails, words);
        let folder = &state.own.folder;
        let folders = Segments::new(ui, words.folders, folders, folder, Event::Folder);
        let write = Button::new(ui, words.write_mail).kind(ButtonKind::Primary);
        let write = write.icon(Icon::Edit).on_press(Event::Act(MailAct::Write));
        ui.card(ui.row(vec![folders.into(), write.into()]).apart())
    }

    fn list(&self, state: &State) -> Element<'a, Event> {
        let (ui, colors) = (&self.ui, *self.ui.colors());
        let words = Words::of(&ui.locale);
        let today = today(self.today);
        let row = |mail: &Mail| {
            let (mut marks, mut told) = (Vec::new(), Vec::new());
            let mark = |icon, color| ui.sized_icon(icon, paint(color), 16.0);
            if !mail.files.is_empty() {
                marks.push(mark(Icon::Attach, colors.muted));
            }
            if mail.starred {
                marks.push(mark(Icon::Star, colors.accent));
                told.push(words.starred.to_owned());
            }
            if mail.unread {
                let dot = container("").width(8).height(8);
                let dot = dot.style(move |_| {
                    container::background(paint(colors.accent)).border(iced::border::rounded(4))
                });
                marks.push(dot.into());
                told.push(words.unread.to_owned());
            }
            Entry {
                id: Self::row_id(&mail.id),
                name: mail.person.clone(),
                time: short_moment(mail.at, Some(today), &ui.locale),
                subject: Some(mail.subject.clone()),
                text: mail.text.clone(),
                marks,
                told,
                unread: mail.unread,
                open: state.own.open.as_ref() == Some(&mail.id),
                message: Event::Open(mail.id.clone()),
            }
        };
        let rows = state.own.found(&self.mails).into_iter().map(row).collect();
        let shows = [
            (MailShow::All, words.all),
            (MailShow::Unread, words.unread),
            (MailShow::Starred, words.starred),
        ];
        let shows = shows.map(|(show, name)| (show, name.to_owned()));
        let shows = Segments::new(ui, words.filter, shows, &state.own.show, Event::Show);
        let search = ui.search(&state.search, state.typed.clone(), Event::Search);
        ui.inbox_list(search, shows.into(), rows, (Icon::Mail, words.no_messages))
    }

    fn page(&self, state: &State, narrow: bool) -> Element<'a, Event> {
        let (ui, colors) = (&self.ui, *self.ui.colors());
        let words = Words::of(&ui.locale);
        let Some(mail) = self.open(state) else {
            let empty = ui.empty(None, words.choose_mail, "", None);
            return container(empty).center_y(Length::Fill).into();
        };
        let id = || mail.id.clone();
        let tool = |icon, label, event| Button::only_icon(ui, icon, label).on_press(event);
        // Silinenlerden silinen geri gelmez.
        // What is deleted from the deleted ones does not come back.
        let delete = if mail.folder == Folder::Trash {
            Event::Ask(id(), mail.name().to_owned())
        } else {
            Event::Act(MailAct::Delete(id()))
        };
        let star = tool(Icon::Star, words.star, Event::Act(MailAct::Star(id())));
        let copy = Event::Copy(mail.text.clone());
        let tools = vec![
            star.pressed(mail.starred).into(),
            tool(Icon::Copy, words.copy, copy).into(),
            tool(Icon::Reply, words.reply, Event::Act(MailAct::Reply(id()))).into(),
            tool(
                Icon::Forward,
                words.forward,
                Event::Act(MailAct::Forward(id())),
            )
            .into(),
            tool(Icon::Delete, words.delete, delete).into(),
        ];
        let top = ui.inbox_top(narrow.then_some(Event::Back), None, &mail.subject, tools);
        let when = ui.muted(ui.locale.format_date_time(mail.at));
        let person = ui.row(vec![
            ui.face(&mail.person),
            ui.filling(ui.strong_text(mail.person.clone())),
            when.size(size::SMALL_TEXT).into(),
        ]);
        let mut lines = vec![person.into()];
        for line in mail.text.split('\n') {
            lines.push(ui.passage(line, colors.text, size::TEXT));
        }
        if !mail.files.is_empty() {
            let files = mail.files.iter().map(|file| {
                let icon = ui.sized_icon(Icon::Attach, paint(colors.muted), 16.0);
                let row = ui.row(vec![icon, ui.text(file.clone()).into()]).hug();
                let row = container(row.spacing(size::GAP / 2.0));
                row.padding([size::GAP / 2.0, size::GAP])
                    .style(move |_| container::Style {
                        border: Border {
                            color: paint(colors.line),
                            width: 1.0,
                            radius: size::CONTROL_RADIUS.into(),
                        },
                        ..container::Style::default()
                    })
                    .into()
            });
            lines.push(ui.row(files.collect()).wrap().into());
        }
        let text = container(ui.column(lines)).padding(size::GAP * 2.0);
        let area = ui.bare_scroll(text).height(Length::Fill);
        let area = Part::new(Role::Article, mail.name(), area).scrolls(ui);
        let area = area.id(state.page.clone());
        ui.column(vec![top, area.into()]).spacing(0).into()
    }

    fn update(&self, state: &mut State, event: Event, out: &mut Vec<Message>) -> Wish {
        match event {
            Event::Folder(folder) => {
                state.own.go(folder);
                state.typed = Input::default();
            }
            Event::Search(typed) => {
                state.own.query.clone_from(&typed.text);
                state.typed = typed;
            }
            Event::Show(show) => state.own.show = show,
            Event::Open(id) => {
                state.own.open = Some(id.clone());
                out.push((self.on_act)(MailAct::Open(id)));
                return Wish::focus(state.page.clone());
            }
            Event::Back => {
                if let Some(id) = state.own.open.take() {
                    return Wish::seen(Self::row_id(&id));
                }
            }
            Event::Act(act) => {
                state.deleting = None;
                out.push((self.on_act)(act));
            }
            Event::Ask(id, name) => state.deleting = Some((id, name)),
            Event::Close => state.deleting = None,
            Event::Copy(text) => return Wish::copy(text),
        }
        Wish::NONE
    }
}

impl<'a, Message: Clone + 'a> From<MailView<'a, Message>> for Element<'a, Message> {
    fn from(own: MailView<'a, Message>) -> Self {
        let own = Rc::new(own);
        let shown = Rc::clone(&own);
        let start = || State {
            own: Mailbox::default(),
            typed: Input::default(),
            search: Id::unique(),
            page: Id::unique(),
            deleting: None,
        };
        let view = move |state: &State| -> Element<'a, Event> {
            let ui = &shown.ui;
            let (left, right) = (Rc::clone(&shown), Rc::clone(&shown));
            let is_open = shown.open(state).is_some();
            let (first, second) = (state.clone(), state.clone());
            let list = move || left.list(&first);
            let page = move |narrow| right.page(&second, narrow);
            let sides = ui.inbox(shown.height, is_open, list, page);
            let lines = ui.column(vec![shown.tools(state), sides]);
            let dialog = state.deleting.as_ref().map(|(id, name)| {
                let delete = Event::Act(MailAct::Delete(id.clone()));
                Dialog::delete(ui, name, delete, Event::Close)
            });
            ui.with_dialog(lines.spacing(size::GAP * 2.0), dialog)
        };
        let update =
            move |state: &mut State, event, out: &mut Vec<Message>| own.update(state, event, out);
        Local::new(None, start, view, update).into()
    }
}
