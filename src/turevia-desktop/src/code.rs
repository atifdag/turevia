//! Kod düzenleyicisi.\
//! The code editor.

use std::cell::RefCell;
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

use iced::advanced::widget::Id;
use iced::keyboard::{Key, key::Named};
use iced::widget::text::Wrapping;
use iced::widget::text_editor::{
    self, Action, Binding, Content, Cursor, Edit, KeyPress, Motion, Position,
};
use iced::widget::{column, container, responsive, row};
use iced::{Element, Pixels, Rectangle, Size};
use turevia_locale::search::find;
use turevia_messages::Words;
use turevia_screens::Language;
use turevia_theme::{Icon, size};
use turevia_validation::Input;

use crate::edit_menu::edited;
use crate::local::{Local, Wish};
use crate::pad::{EDGE, MONO, Pad, Paints, Palette, ROW, TEXT, advance, measure};
use crate::ui::{Ui, paint};
use crate::{Button, Naming, TextBox};

/// Geri alınabilen en çok adım.\
/// The greatest number of steps that can be undone.
const HISTORY: usize = 200;

/// Page Up ve Page Down'ın geçtiği satır.\
/// The lines that Page Up and Page Down pass.
const PAGE: usize = 20;

/// Uygulama başka bir boy vermezse alanın boyu.\
/// The height of the area if the app gives no other.
pub(crate) const HEIGHT: f32 = 320.0;

/// Konsolda ve günlükte ekran okuyucunun değer olarak okuduğu son satırlar.\
/// The last lines that the screen reader reads as the value in a console and a log.
pub(crate) const TOLD: usize = 20;

/// Arama kutusunun en çok eni.\
/// The greatest width of the search box.
const SEARCH: f32 = 320.0;

/// Satır numaralı ve renkli kod düzenleyicisi; geri alması ve araması kendindedir. Kod
/// uygulamanındır; `on_edit` her değişiklikte yeni kodu alır.\
/// A code editor with line numbers and colors, with its own undo and search. The code belongs to
/// the app; `on_edit` takes the new code at every change.
///
/// ```
/// use turevia_desktop::{CodeEditor, Ui};
/// use turevia_messages::Words;
/// use turevia_screens::Language;
///
/// fn view<'a>(ui: &Ui, query: &str) -> iced::Element<'a, String> {
///     let words = Words::of(&ui.locale);
///     CodeEditor::new(ui, words.search, Language::Sql, query, |query| query).into()
/// }
/// ```
pub struct CodeEditor<'a, Message> {
    ui: Ui,
    label: String,
    language: Language,
    code: String,
    height: f32,
    on_edit: Box<dyn Fn(String) -> Message + 'a>,
}

impl<'a, Message> CodeEditor<'a, Message> {
    /// `label` ekran okuyucuda okunan addır.\
    /// `label` is the name read by the screen reader.
    pub fn new(
        ui: &Ui,
        label: impl Into<String>,
        language: Language,
        code: impl Into<String>,
        on_edit: impl Fn(String) -> Message + 'a,
    ) -> Self {
        Self {
            ui: *ui,
            label: label.into(),
            language,
            code: code.into(),
            height: HEIGHT,
            on_edit: Box::new(on_edit),
        }
    }

    /// Alanın boyu.\
    /// The height of the area.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }
}

/// Geri dönülebilen an.\
/// A moment that can be gone back to.
struct Moment {
    text: String,
    at: Position,
}

/// Süren iş; aynı işin harfleri tek adımda geri alınır.\
/// The work going on; the letters of the same work are undone in one step.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Run {
    Typing,
    Erasing,
}

struct State {
    text: Rc<RefCell<Content>>,
    /// Uygulamanın en son bildiği kod.\
    /// The code the app knew last.
    given: RefCell<String>,
    undo: Vec<Moment>,
    redo: Vec<Moment>,
    run: Option<Run>,
    /// Arama açıksa aranan söz.\
    /// The searched words if the search is open.
    query: Option<Input>,
    editor: Id,
    area: Id,
    search: Id,
}

#[derive(Debug, Clone)]
enum Event {
    Act(Action),
    Undo,
    Redo,
    Search,
    Query(Input),
    Next,
    Previous,
    Close,
}

/// Seçimin başı ve sonu, satır ve sütun olarak.\
/// The start and the end of the selection as line and column.
fn ends(cursor: Cursor) -> [(usize, usize); 2] {
    let place = |at: Position| (at.line, at.column);
    let one = place(cursor.position);
    let other = cursor.selection.map_or(one, place);
    [one.min(other), one.max(other)]
}

/// Yazının sonuna Iced'in eklediği satır sonu olmadan kod.\
/// The code without the line end that Iced adds after the text.
fn written(content: &Content) -> String {
    let mut text = content.text();
    let lines = content.line_count();
    if text.matches('\n').count() >= lines && text.ends_with('\n') {
        text.pop();
    }
    text
}

impl State {
    fn new(code: &str) -> Self {
        Self {
            text: Rc::new(RefCell::new(Content::with_text(code))),
            given: RefCell::new(code.to_owned()),
            undo: Vec::new(),
            redo: Vec::new(),
            run: None,
            query: None,
            editor: Id::unique(),
            area: Id::unique(),
            search: Id::unique(),
        }
    }

    fn moment(&self) -> Moment {
        let text = self.text.borrow();
        Moment {
            text: written(&text),
            at: text.cursor().position,
        }
    }

    fn restore(&mut self, moment: Moment) {
        let mut text = self.text.borrow_mut();
        text.perform(Action::SelectAll);
        if moment.text.is_empty() {
            text.perform(Action::Edit(Edit::Delete));
        } else {
            text.perform(Action::Edit(Edit::Paste(Arc::new(moment.text))));
        }
        text.move_to(Cursor {
            position: moment.at,
            selection: None,
        });
        self.run = None;
    }

    fn act(&mut self, action: Action) {
        let mut indent = String::new();
        match &action {
            Action::Edit(edit) => {
                let run = match edit {
                    Edit::Insert(letter) if !letter.is_whitespace() => Some(Run::Typing),
                    Edit::Backspace | Edit::Delete => Some(Run::Erasing),
                    _ => None,
                };
                if run.is_none() || run != self.run {
                    self.undo.push(self.moment());
                    let extra = self.undo.len().saturating_sub(HISTORY);
                    self.undo.drain(..extra);
                }
                self.run = run;
                self.redo.clear();
                if matches!(edit, Edit::Enter) {
                    let text = self.text.borrow();
                    let [(line, column), _] = ends(text.cursor());
                    let own = text.line(line).map(|line| line.text.into_owned());
                    let own = own.unwrap_or_default();
                    let spaces = own.len() - own.trim_start_matches([' ', '\t']).len();
                    indent = own[..spaces.min(column)].to_owned();
                }
            }
            Action::Scroll { .. } => {}
            // İmleç başka yere gidince yazılanlar ayrı adım olur.
            // When the caret goes elsewhere, what is typed becomes a separate step.
            _ => self.run = None,
        }
        let mut text = self.text.borrow_mut();
        text.perform(action);
        if !indent.is_empty() {
            text.perform(Action::Edit(Edit::Paste(Arc::new(indent))));
        }
    }

    /// Aranan sözün geçtiği yerler: satır ve satırdaki yeri.\
    /// Where the searched words occur: the line and the place in it.
    fn matches(&self) -> Vec<(usize, Range<usize>)> {
        let Some(query) = &self.query else {
            return Vec::new();
        };
        let mut all = Vec::new();
        for (at, line) in self.text.borrow().lines().enumerate() {
            let mut from = 0;
            while let Some(found) = find(&line.text[from..], &query.text) {
                if found.is_empty() {
                    break;
                }
                let found = from + found.start..from + found.end;
                from = found.end;
                all.push((at, found));
            }
        }
        all
    }

    /// Seçili olan sonuç.\
    /// The match that is selected.
    fn current(&self, matches: &[(usize, Range<usize>)]) -> Option<usize> {
        let [start, end] = ends(self.text.borrow().cursor());
        let is_own = |(line, part): &(usize, Range<usize>)| {
            start == (*line, part.start) && end == (*line, part.end)
        };
        matches.iter().position(is_own)
    }

    fn select(&mut self, from: (usize, usize), forward: bool) {
        let matches = self.matches();
        let start = |one: &&(usize, Range<usize>)| (one.0, one.1.start);
        let mut all = matches.iter();
        let found = if forward {
            all.find(|one| start(one) >= from).or(matches.first())
        } else {
            all.rfind(|one| start(one) < from).or(matches.last())
        };
        if let Some((line, part)) = found {
            let at = |column| Position {
                line: *line,
                column,
            };
            self.text.borrow_mut().move_to(Cursor {
                position: at(part.end),
                selection: Some(at(part.start)),
            });
            self.run = None;
        }
    }

    /// İmlecin kayan alandaki yeri.\
    /// The place of the caret in the scrolling area.
    #[expect(clippy::cast_precision_loss, reason = "satır sayısı küçüktür")]
    fn caret(&self) -> Rectangle {
        let text = self.text.borrow();
        let at = text.cursor().position;
        let line = text.line(at.line);
        let before = line.map_or(0.0, |line| {
            measure(line.text.get(..at.column).unwrap_or_default())
        });
        let numbers = numbers_width(text.line_count());
        let room = 2.0 * advance();
        // Satırın başındayken numaralar da görünür.
        // The numbers are seen too when it is at the start of the line.
        let x = if before < numbers {
            0.0
        } else {
            numbers + EDGE + before - room
        };
        Rectangle {
            x,
            y: at.line as f32 * ROW,
            width: numbers + EDGE + before + room - x,
            height: ROW + 2.0 * EDGE,
        }
    }
}

#[expect(clippy::cast_precision_loss, reason = "basamak sayısı küçüktür")]
fn numbers_width(count: usize) -> f32 {
    let digits = count.max(10).to_string().len() as f32;
    (digits * advance() + 2.0 * EDGE).ceil()
}

impl<'a, Message: Clone + 'a> CodeEditor<'a, Message> {
    fn view(&self, state: &State) -> Element<'a, Event> {
        // Uygulama kodu kendisi değiştirdiyse onunki gösterilir.
        // If the app changed the code itself, its own is shown.
        if *state.given.borrow() != self.code {
            *state.text.borrow_mut() = Content::with_text(&self.code);
            state.given.borrow_mut().clone_from(&self.code);
        }
        let ui = self.ui;
        let (label, language) = (self.label.clone(), self.language);
        let (text, editor) = (Rc::clone(&state.text), state.editor.clone());
        let area = state.area.clone();
        let code = responsive(move |room| {
            let pad = pad(&ui, &label, language, &text, &editor, room);
            ui.code_scroll(pad).id(area.clone()).into()
        });
        let content = match &state.query {
            Some(query) => {
                let search = self.search(state, query);
                column![search, ui.separator(), code].into()
            }
            None => Element::from(code),
        };
        ui.code_frame(content, self.height)
    }

    fn search(&self, state: &State, query: &Input) -> Element<'a, Event> {
        let ui = &self.ui;
        let words = Words::of(&ui.locale);
        let matches = state.matches();
        let count = if !matches.is_empty() {
            let at = state.current(&matches).map_or(0, |at| at + 1);
            format!("{at} / {}", matches.len())
        } else if query.text.trim().is_empty() {
            String::new()
        } else {
            words.no_results.to_owned()
        };
        let naming = Naming::new(words.search).bare().id(state.search.clone());
        let input = TextBox::new(ui, &naming, query.clone(), Event::Query)
            .placeholder(words.search)
            .icon(Icon::Search)
            .on_submit(Event::Next)
            .on_key(|key| match key {
                Named::Escape => Some(Event::Close),
                Named::ArrowDown | Named::F3 => Some(Event::Next),
                Named::ArrowUp => Some(Event::Previous),
                _ => None,
            });
        let step = |icon, label, event| {
            let button = Button::only_icon(ui, icon, label);
            if matches.is_empty() {
                button
            } else {
                button.on_press(event)
            }
        };
        let row = ui.row(vec![
            container(input).max_width(SEARCH).into(),
            ui.filling(ui.muted(count)),
            step(Icon::ChevronUp, words.previous, Event::Previous).into(),
            step(Icon::ChevronDown, words.next, Event::Next).into(),
            Button::only_icon(ui, Icon::Close, words.close)
                .on_press(Event::Close)
                .into(),
        ]);
        container(row).padding(size::GAP).into()
    }

    fn update(&self, state: &mut State, event: Event, out: &mut Vec<Message>) -> Wish {
        let mut wish = Wish::NONE;
        match event {
            Event::Act(action) => state.act(action),
            Event::Undo => {
                if let Some(moment) = state.undo.pop() {
                    state.redo.push(state.moment());
                    state.restore(moment);
                }
            }
            Event::Redo => {
                if let Some(moment) = state.redo.pop() {
                    state.undo.push(state.moment());
                    state.restore(moment);
                }
            }
            Event::Search => {
                let chosen = state.text.borrow().selection();
                let chosen = chosen.filter(|text| !text.contains('\n'));
                let query = chosen.map(Input::at_end).or(state.query.take());
                state.query = Some(query.unwrap_or_default());
                return Wish::focus(state.search.clone());
            }
            Event::Query(query) => {
                state.query = Some(query);
                let [start, _] = ends(state.text.borrow().cursor());
                state.select(start, true);
            }
            Event::Next => {
                let [_, end] = ends(state.text.borrow().cursor());
                state.select(end, true);
            }
            Event::Previous => {
                let [start, _] = ends(state.text.borrow().cursor());
                state.select(start, false);
            }
            Event::Close => {
                state.query = None;
                wish = Wish::focus(state.editor.clone());
            }
        }
        let text = written(&state.text.borrow());
        if text != *state.given.borrow() {
            state.given.borrow_mut().clone_from(&text);
            out.push((self.on_edit)(text));
        }
        wish.show = Some((state.area.clone(), state.caret()));
        wish
    }
}

/// Satır numaraları ve kod.\
/// The line numbers and the code.
fn pad<'a>(
    ui: &Ui,
    label: &str,
    language: Language,
    text: &Rc<RefCell<Content>>,
    id: &Id,
    room: Size,
) -> Element<'a, Event> {
    let colors = ui.colors();
    let content = text.borrow();
    let count = content.line_count().max(1);
    let numbers = (1..=count).map(|number| number.to_string());
    let numbers = numbers.collect::<Vec<_>>().join("\n");
    let numbers = ui
        .muted(numbers)
        .font(MONO)
        .size(TEXT)
        .line_height(Pixels(ROW))
        .wrapping(Wrapping::None)
        .align_x(iced::advanced::text::Alignment::Right);
    let beside = numbers_width(count);
    let numbers = container(numbers).align_right(beside).padding([EDGE, EDGE]);
    let longest = content
        .lines()
        .max_by_key(|line| line.text.chars().count())
        .map_or(0.0, |line| measure(&line.text));
    // İmleç satırın sonundayken de görünür.
    // The caret is seen even at the end of the line.
    let width = (longest + 2.0 * EDGE + 2.0 * advance()).max(room.width - beside);
    let pad = Pad {
        id: id.clone(),
        label: label.to_owned(),
        told: written(&content),
        text: Rc::clone(text),
        paints: Paints::Code(language, Palette::new(colors)),
        selection: paint(colors.accent).scale_alpha(0.35),
        width: Some(width),
        least: room.height,
        read_only: false,
        on_action: Event::Act,
        bind,
    };
    row![numbers, edited(ui, None, pad, true)].into()
}

fn bind(press: KeyPress) -> Option<Binding<Event>> {
    if !matches!(press.status, text_editor::Status::Focused { .. }) {
        return None;
    }
    let shift = press.modifiers.shift();
    if press.modifiers.command() && !press.modifiers.alt() {
        let event = match press.key.to_latin(press.physical_key) {
            Some('z') if shift => Some(Event::Redo),
            Some('z') => Some(Event::Undo),
            Some('y') if !cfg!(target_os = "macos") => Some(Event::Redo),
            Some('f') => Some(Event::Search),
            _ => None,
        };
        if let Some(event) = event {
            return Some(Binding::Custom(event));
        }
    }
    match press.key {
        Key::Named(Named::F3) if shift => Some(Binding::Custom(Event::Previous)),
        Key::Named(Named::F3) => Some(Binding::Custom(Event::Next)),
        // Tab odağı ilerletir; onu pencere yapar.
        // Tab moves the focus on; the window does it.
        Key::Named(Named::Tab) => None,
        Key::Named(key @ (Named::PageUp | Named::PageDown)) => {
            let motion = if key == Named::PageUp {
                Motion::Up
            } else {
                Motion::Down
            };
            let step = |_| {
                if shift {
                    Binding::Select(motion)
                } else {
                    Binding::Move(motion)
                }
            };
            Some(Binding::Sequence((0..PAGE).map(step).collect()))
        }
        _ => Binding::from_key_press(press),
    }
}

impl<'a, Message: Clone + 'a> From<CodeEditor<'a, Message>> for Element<'a, Message> {
    fn from(own: CodeEditor<'a, Message>) -> Self {
        let own = Rc::new(own);
        let (first, shown) = (Rc::clone(&own), Rc::clone(&own));
        let start = move || State::new(&first.code);
        let view = move |state: &State| shown.view(state);
        let update =
            move |state: &mut State, event, out: &mut Vec<Message>| own.update(state, event, out);
        Local::new(None, start, view, update).into()
    }
}
