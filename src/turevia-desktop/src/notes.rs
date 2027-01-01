//! Notlar.\
//! Notes.

use std::rc::Rc;

use accesskit::Role;
use iced::advanced::widget::Id;
use iced::widget::{container, mouse_area};
use iced::{Element, Length};
use turevia_messages::Words;
use turevia_screens::{Note, NoteAct, NoteList, Tag};
use turevia_theme::{ButtonKind, Icon, size};
use turevia_validation::Input;

use crate::local::{Local, Wish};
use crate::part::Part;
use crate::ui::{Ui, paint};
use crate::{Button, Checkbox, Checks, Dialog, Grid, LongText, Naming, Segments, Select, TextBox};

/// Bütün etiketleri gösteren seçenek.\
/// The option that shows all labels.
const ALL: &str = "*";

/// Kartın en az eni, arama kutusunun ve etiket listesinin eni.\
/// The least width of a card and the widths of the search box and the list of labels.
const CARD: f32 = 256.0;
const SEARCH: f32 = 288.0;
const LABELS: f32 = 192.0;

/// Notların kartları, araması ve düzenleme penceresi. Kayıtları uygulama saklar; kullanıcının
/// yaptığını `on_act` alır.\
/// The cards of notes, their search and their editing window. The app stores the records; `on_act`
/// takes what the user did.
///
/// ```
/// use turevia_desktop::{NotesView, Ui};
/// use turevia_screens::{Note, NoteAct};
///
/// fn view<'a>(ui: &Ui, notes: &[Note]) -> iced::Element<'a, NoteAct> {
///     let count = notes.len();
///     NotesView::new(ui, notes, move || format!("note-{count}"), |act| act).into()
/// }
/// ```
pub struct NotesView<'a, Message> {
    ui: Ui,
    notes: Vec<Note>,
    tags: Vec<Tag>,
    new_id: Box<dyn Fn() -> String + 'a>,
    on_act: Box<dyn Fn(NoteAct) -> Message + 'a>,
}

impl<'a, Message> NotesView<'a, Message> {
    /// `new_id` yeni notun kısa adını verir.\
    /// `new_id` gives the short name of a new note.
    pub fn new(
        ui: &Ui,
        notes: &[Note],
        new_id: impl Fn() -> String + 'a,
        on_act: impl Fn(NoteAct) -> Message + 'a,
    ) -> Self {
        Self {
            ui: *ui,
            notes: notes.to_vec(),
            tags: Vec::new(),
            new_id: Box::new(new_id),
            on_act: Box::new(on_act),
        }
    }

    /// Notlara takılabilen etiketler.\
    /// The labels that can be put on notes.
    #[must_use]
    pub fn tags(mut self, tags: &[Tag]) -> Self {
        self.tags = tags.to_vec();
        self
    }
}

/// Düzenlenen notun yazıları.\
/// The texts of the note being edited.
struct Draft {
    note: Note,
    title: Input,
    text: String,
    todos: String,
}

impl Draft {
    fn new(note: Note) -> Self {
        Self {
            title: Input::at_end(note.title.clone()),
            text: note.text.clone(),
            todos: note.todo_lines(),
            note,
        }
    }

    fn is_empty(&self) -> bool {
        let texts = [&self.title.text, &self.text, &self.todos];
        texts.iter().all(|text| text.trim().is_empty())
    }
}

struct State {
    list: NoteList,
    typed: Input,
    search: Id,
    draft: Option<Draft>,
    deleting: Option<String>,
}

#[derive(Debug, Clone)]
enum Event {
    Search(Input),
    Label(Option<String>),
    Archive(bool),
    Add,
    Edit(String),
    Act(NoteAct),
    Ask(String),
    Title(Input),
    Text(Input),
    Todos(Input),
    Tag(String),
    Save,
    Close,
}

impl<'a, Message: Clone + 'a> NotesView<'a, Message> {
    fn view(&self, state: &State) -> Element<'a, Event> {
        let ui = &self.ui;
        let words = Words::of(&ui.locale);
        let mut lines = vec![self.tools(state)];
        let (pinned, others) = state.list.found(&self.notes);
        if pinned.is_empty() && others.is_empty() {
            lines.push(ui.empty(Some(Icon::Note), words.no_notes, "", None));
        }
        let titled = !pinned.is_empty();
        for (title, notes) in [(words.pinned, pinned), (words.other_notes, others)] {
            if notes.is_empty() {
                continue;
            }
            if titled {
                let drawn = ui.strong_text(title).size(16);
                let drawn = drawn.color(paint(ui.heading()));
                lines.push(Part::new(Role::Heading, title, drawn).into());
            }
            let cards = notes.into_iter().map(|note| self.card(note));
            let grid = Grid::new(ui, cards.collect()).least(CARD);
            let grid = grid.spacing(size::GAP * 2.0, size::GAP * 2.0);
            lines.push(Part::new(Role::List, title, grid).into());
        }
        let page = ui.column(lines).spacing(size::GAP * 2.0);
        let find = |id: &String| self.notes.iter().find(|note| note.id == *id);
        let dialog = if let Some(note) = state.deleting.as_ref().and_then(find) {
            let delete = Event::Act(NoteAct::Delete(note.id.clone()));
            Some(Dialog::delete(ui, note.name(words), delete, Event::Close))
        } else {
            let draft = state.draft.as_ref();
            draft.map(|draft| Dialog::new(ui, words.note, self.form(draft), Event::Close))
        };
        ui.with_dialog(page, dialog)
    }

    fn tools(&self, state: &State) -> Element<'a, Event> {
        let ui = &self.ui;
        let words = Words::of(&ui.locale);
        let search = ui.search(&state.search, state.typed.clone(), Event::Search);
        let mut tools = vec![container(search).width(SEARCH).into()];
        if !self.tags.is_empty() {
            let mut options = vec![(ALL.to_owned(), words.all_labels.to_owned())];
            options.extend(self.options());
            let chosen = state.list.label.as_deref().unwrap_or(ALL);
            let naming = Naming::new(words.labels).bare();
            let labels = Select::new(ui, &naming, options, Some(chosen), Event::Label);
            let labels = labels.empty_row(false);
            tools.push(container(labels).width(LABELS).into());
        }
        let places = [(false, words.notes), (true, words.archive)];
        let places = places.map(|(archive, name)| (archive, name.to_owned()));
        let segments = Segments::new(ui, words.notes, places, &state.list.archive, Event::Archive);
        tools.push(segments.into());
        let add = Button::new(ui, words.add_note).kind(ButtonKind::Primary);
        let add = add.icon(Icon::Add).on_press(Event::Add);
        let tools = ui.row(tools).wrap().spacing(size::GAP * 1.5);
        ui.card(ui.row(vec![tools.into(), add.into()]).apart())
    }

    fn options(&self) -> impl Iterator<Item = (String, String)> {
        let tags = self.tags.iter();
        tags.map(|tag| (tag.id.clone(), tag.label.clone()))
    }

    fn card(&self, note: &Note) -> Element<'a, Event> {
        let ui = &self.ui;
        let words = Words::of(&ui.locale);
        let id = || note.id.clone();
        let mut lines = Vec::new();
        let own = self.tags.iter().filter(|tag| note.labels.contains(&tag.id));
        let own: Vec<Tag> = own.cloned().collect();
        if !own.is_empty() {
            lines.push(ui.tags(&own));
        }
        let mut texts = Vec::new();
        if !note.title.is_empty() {
            texts.push(ui.strong_text(note.title.clone()).size(16).into());
        }
        if !note.text.is_empty() {
            texts.push(ui.passage(&note.text, ui.colors().text, size::TEXT));
        }
        if !texts.is_empty() {
            let texts = mouse_area(ui.column(texts)).on_press(Event::Edit(id()));
            let texts = texts.interaction(iced::mouse::Interaction::Pointer);
            lines.push(texts.into());
        }
        let todos = note.todos.iter().enumerate().map(|(at, (todo, done))| {
            let naming = Naming::new(todo.clone());
            let act = Event::Act(NoteAct::Tick(id(), at));
            let todo = Checkbox::new(ui, &naming, *done, move |_| act.clone());
            todo.crossed().into()
        });
        let todos: Vec<_> = todos.collect();
        if !todos.is_empty() {
            lines.push(ui.column(todos).spacing(0).into());
        }
        let tool = |icon, label: &str, event| Button::only_icon(ui, icon, label).on_press(event);
        let mut tools = vec![tool(Icon::Edit, words.edit, Event::Edit(id())).into()];
        if !note.archived {
            let pin = tool(Icon::Pin, words.pin, Event::Act(NoteAct::Pin(id())));
            tools.push(pin.pressed(note.pinned).into());
        }
        let archive = if note.archived {
            words.bring_back
        } else {
            words.to_archive
        };
        let archive = tool(Icon::Archive, archive, Event::Act(NoteAct::Archive(id())));
        tools.push(archive.into());
        tools.push(tool(Icon::Delete, words.delete, Event::Ask(id())).into());
        lines.push(ui.actions(tools));
        let card = ui.card(ui.column(lines));
        Part::new(Role::ListItem, note.name(words), card).into()
    }

    fn form(&self, draft: &Draft) -> Element<'a, Event> {
        let ui = &self.ui;
        let words = Words::of(&ui.locale);
        let title = TextBox::new(
            ui,
            &Naming::new(words.title),
            draft.title.clone(),
            Event::Title,
        );
        let text = LongText::new(ui, &Naming::new(words.note), &*draft.text, Event::Text);
        let todos = Naming::new(words.todos).help(words.one_per_line);
        let todos = LongText::new(ui, &todos, &*draft.todos, Event::Todos);
        let mut lines = vec![title.into(), text.into(), todos.into()];
        if !self.tags.is_empty() {
            let naming = Naming::new(words.labels);
            let options = self.options().collect();
            let labels = Checks::new(ui, &naming, options, &draft.note.labels, Event::Tag);
            lines.push(labels.into());
        }
        let cancel = Button::new(ui, words.cancel).kind(ButtonKind::Quiet);
        let mut save = Button::new(ui, words.save).kind(ButtonKind::Primary);
        if !draft.is_empty() {
            save = save.on_press(Event::Save);
        }
        let save = save.icon(Icon::Save);
        lines.push(ui.actions(vec![cancel.on_press(Event::Close).into(), save.into()]));
        let form = ui.column(lines).spacing(size::GAP * 1.5);
        form.width(Length::Fill).into()
    }

    fn update(&self, state: &mut State, event: Event, out: &mut Vec<Message>) -> Wish {
        match event {
            Event::Search(typed) => {
                state.list.query.clone_from(&typed.text);
                state.typed = typed;
            }
            Event::Label(label) => state.list.label = label.filter(|label| label != ALL),
            Event::Archive(archive) => state.list.archive = archive,
            Event::Add => {
                state.draft = Some(Draft::new(Note {
                    id: (self.new_id)(),
                    ..Note::default()
                }));
            }
            Event::Edit(id) => {
                let note = self.notes.iter().find(|note| note.id == id);
                state.draft = note.cloned().map(Draft::new);
            }
            Event::Act(act) => {
                state.deleting = None;
                out.push((self.on_act)(act));
            }
            Event::Ask(id) => state.deleting = Some(id),
            Event::Close => (state.draft, state.deleting) = (None, None),
            Event::Save => {
                if let Some(Draft {
                    mut note,
                    title,
                    text,
                    todos,
                }) = state.draft.take()
                {
                    note.write(&title.text, &text, &todos);
                    out.push((self.on_act)(NoteAct::Save(note)));
                }
            }
            edit => {
                let Some(draft) = &mut state.draft else {
                    return Wish::NONE;
                };
                match edit {
                    Event::Title(input) => draft.title = input,
                    Event::Text(input) => draft.text = input.text,
                    Event::Todos(input) => draft.todos = input.text,
                    Event::Tag(tag) => {
                        let labels = &mut draft.note.labels;
                        if labels.contains(&tag) {
                            labels.retain(|one| *one != tag);
                        } else {
                            labels.push(tag);
                        }
                    }
                    _ => {}
                }
            }
        }
        Wish::NONE
    }
}

impl<'a, Message: Clone + 'a> From<NotesView<'a, Message>> for Element<'a, Message> {
    fn from(own: NotesView<'a, Message>) -> Self {
        let own = Rc::new(own);
        let shown = Rc::clone(&own);
        let start = || State {
            list: NoteList::default(),
            typed: Input::default(),
            search: Id::unique(),
            draft: None,
            deleting: None,
        };
        let view = move |state: &State| shown.view(state);
        let update =
            move |state: &mut State, event, out: &mut Vec<Message>| own.update(state, event, out);
        Local::new(None, start, view, update).into()
    }
}
