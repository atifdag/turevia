//! Konsol: komut satırı ve üstünde çıktısı.\
//! The console: a command line and its output above it.

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use iced::advanced::widget::Id;
use iced::keyboard::key::Named;
use iced::widget::text_editor::{Action, Binding, Content, Edit, KeyPress, Motion};
use iced::widget::{column, container};
use iced::{Element, Length};
use turevia_messages::Words;
use turevia_screens::{Console, ConsoleKind, Recall};
use turevia_theme::size;
use turevia_validation::Input;

use crate::code::{HEIGHT, TOLD};
use crate::edit_menu::edited;
use crate::local::{Local, Wish};
use crate::pad::{Pad, Paints, Palette};
use crate::stay::Stay;
use crate::ui::{Ui, paint};
use crate::{Naming, TextBox};

/// Komutun yazıldığı ve çıktısının okunduğu alan. Yazılanları uygulama saklar: `on_run` komutu
/// alır, uygulama onu [`Console::run`] ile ekler ve çıktısını yazar.\
/// The area where commands are typed and their output is read. The app stores what is written:
/// `on_run` takes the command; the app adds it with [`Console::run`] and writes its output.
///
/// ```
/// use turevia_desktop::{ConsoleView, Ui};
/// use turevia_messages::Words;
/// use turevia_screens::Console;
///
/// fn view<'a>(ui: &Ui, console: &'a Console) -> iced::Element<'a, String> {
///     let words = Words::of(&ui.locale);
///     ConsoleView::new(ui, words.system, console, |command| command).into()
/// }
/// ```
pub struct ConsoleView<'a, Message> {
    ui: Ui,
    label: String,
    console: &'a Console,
    running: bool,
    height: f32,
    on_run: Box<dyn Fn(String) -> Message + 'a>,
}

impl<'a, Message> ConsoleView<'a, Message> {
    /// `label` çıktının ekran okuyucuda okunan adıdır.\
    /// `label` is the name of the output read by the screen reader.
    pub fn new(
        ui: &Ui,
        label: impl Into<String>,
        console: &'a Console,
        on_run: impl Fn(String) -> Message + 'a,
    ) -> Self {
        Self {
            ui: *ui,
            label: label.into(),
            console,
            running: false,
            height: HEIGHT,
            on_run: Box::new(on_run),
        }
    }

    /// Komut sürerken yenisi yazılmaz.\
    /// While a command is running no other can be typed.
    #[must_use]
    pub fn running(mut self, running: bool) -> Self {
        self.running = running;
        self
    }

    /// Alanın boyu.\
    /// The height of the area.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }
}

/// Ekrandaki çıktı.\
/// The output on the screen.
#[derive(Default)]
struct Output {
    text: Rc<RefCell<Content>>,
    kinds: Rc<Vec<ConsoleKind>>,
    removed: u64,
}

impl Output {
    /// Yeni satırları sona ekler, böylece seçim kalır; baştan silinen varsa yeniden kurulur.\
    /// Adds the new lines at the end, so the selection stays; if some were removed from the start
    /// it is set up again.
    fn follow(&mut self, console: &Console) {
        let (count, shown) = (console.lines().len(), self.kinds.len());
        if self.removed == console.removed() && count == shown {
            return;
        }
        let grows = self.removed == console.removed() && count > shown && shown > 0;
        let lines = |from: usize| {
            let lines = console.lines().skip(from).map(|(_, text)| text);
            lines.collect::<Vec<_>>().join("\n")
        };
        let mut text = self.text.borrow_mut();
        if grows {
            let before = text.cursor();
            text.perform(Action::Move(Motion::DocumentEnd));
            let added = Arc::new(format!("\n{}", lines(shown)));
            text.perform(Action::Edit(Edit::Paste(added)));
            text.move_to(before);
        } else {
            *text = Content::with_text(&lines(0));
        }
        self.kinds = Rc::new(console.lines().map(|(kind, _)| kind).collect());
        self.removed = console.removed();
    }
}

struct State {
    output: RefCell<Output>,
    typed: Input,
    recall: Recall,
    text: Id,
    command: Id,
}

#[derive(Debug, Clone)]
enum Event {
    Typed(Input),
    Run,
    Recall(bool),
    Act(Action),
}

impl<'a, Message: Clone + 'a> ConsoleView<'a, Message> {
    fn view(&self, state: &State) -> Element<'a, Event> {
        let (ui, colors) = (&self.ui, self.ui.colors());
        let mut output = state.output.borrow_mut();
        output.follow(self.console);
        let palette = Palette::new(colors);
        let pad = Pad {
            id: state.text.clone(),
            label: self.label.clone(),
            told: last_lines(self.console),
            text: Rc::clone(&output.text),
            paints: Paints::Console(Rc::clone(&output.kinds), palette),
            selection: paint(colors.accent).scale_alpha(0.35),
            width: None,
            least: 0.0,
            read_only: true,
            on_action: Event::Act,
            bind,
        };
        let pad = edited(ui, None, pad, true);
        let area = ui.bare_scroll(pad).width(Length::Fill);
        let area = Stay::new(area.height(Length::Fill));
        let label = Words::of(&ui.locale).write_command;
        let naming = Naming::new(label).bare().locked(self.running);
        let naming = naming.id(state.command.clone());
        let command = TextBox::new(ui, &naming, state.typed.clone(), Event::Typed)
            .placeholder(label)
            .on_submit(Event::Run)
            .on_key(|key| match key {
                Named::ArrowUp => Some(Event::Recall(true)),
                Named::ArrowDown => Some(Event::Recall(false)),
                _ => None,
            });
        let command = container(command).padding(size::GAP);
        let content = column![Element::from(area), ui.separator(), command];
        ui.code_frame(content, self.height)
    }

    fn update(&self, state: &mut State, event: Event, out: &mut Vec<Message>) -> Wish {
        match event {
            Event::Typed(typed) => {
                state.typed = typed;
                state.recall = Recall::default();
            }
            Event::Run => {
                let command = state.typed.text.trim().to_owned();
                if !command.is_empty() && !self.running {
                    (state.typed, state.recall) = (Input::default(), Recall::default());
                    out.push((self.on_run)(command));
                }
            }
            Event::Recall(back) => {
                let commands = self.console.commands();
                if let Some(command) = state.recall.step(commands, back, &state.typed.text) {
                    state.typed = Input::at_end(command);
                }
            }
            // Çıktı seçilir ama değiştirilmez.
            // The output can be selected but not changed.
            Event::Act(action) => {
                if !action.is_edit() {
                    let output = state.output.borrow();
                    output.text.borrow_mut().perform(action);
                }
            }
        }
        Wish::NONE
    }
}

/// Ekran okuyucu bütün çıktıyı değil, son satırları okur.\
/// The screen reader reads the last lines, not the whole output.
fn last_lines(console: &Console) -> String {
    let lines = console.lines();
    let skipped = lines.len().saturating_sub(TOLD);
    let lines = lines.skip(skipped).map(|(_, text)| text);
    lines.collect::<Vec<_>>().join("\n")
}

fn bind(press: KeyPress) -> Option<Binding<Event>> {
    Binding::from_key_press(press)
}

impl<'a, Message: Clone + 'a> From<ConsoleView<'a, Message>> for Element<'a, Message> {
    fn from(own: ConsoleView<'a, Message>) -> Self {
        let own = Rc::new(own);
        let shown = Rc::clone(&own);
        let start = || State {
            output: RefCell::default(),
            typed: Input::default(),
            recall: Recall::default(),
            text: Id::unique(),
            command: Id::unique(),
        };
        let view = move |state: &State| shown.view(state);
        let update =
            move |state: &mut State, event, out: &mut Vec<Message>| own.update(state, event, out);
        Local::new(None, start, view, update).into()
    }
}
