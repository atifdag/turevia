//! Açılan seçim listesi: tek seçim, aranan tek seçim ve aranan çoklu seçim.\
//! The list that opens for choosing: single choice, searched single choice and searched multiple
//! choice.

use std::rc::Rc;

use accesskit::Role;
use iced::advanced::widget::Id;
use iced::keyboard::key::Named;
use iced::widget::{Column, container, mouse_area};
use iced::{Element, Length};
use turevia_form::{Key, Pick, Picker};
use turevia_locale::fill;
use turevia_messages::Words;
use turevia_theme::{ButtonKind, Icon, size};
use turevia_validation::Input;

use crate::choice::{Line, Options};
use crate::frame::{INSET, Naming};
use crate::local::{Local, Wish};
use crate::part::Part;
use crate::popup::Popup;
use crate::short::Short;
use crate::ui::{Ui, paint};
use crate::watch::Watch;
use crate::{Button, TextBox};

/// Listenin en çok yüksekliği.\
/// The largest height of the list.
const HEIGHT: f32 = 288.0;
/// Bir seferde çizilen satır sayısı; aşağı kaydıkça artar.\
/// How many rows are drawn at once; it grows while scrolling down.
const ROWS: usize = 60;
const EDGE: f32 = size::GAP / 2.0;

/// Seçim listesi. Kapalıyken seçileni, seçim yoksa “Seçin” veya verilen boş metni yazar.\
/// A list to choose from. When closed it shows the chosen option; if there is none, “Choose” or the
/// given empty text.
pub struct Select<'a, Message>(List<'a, Message>);

/// Yazınca daralan tek seçim listesi.\
/// A single choice list that narrows while typing.
pub struct SearchSelect<'a, Message>(List<'a, Message>);

/// Yazınca daralan çoklu seçim listesi. Seçilenler kutunun altında durur.\
/// A multiple choice list that narrows while typing. The chosen ones stand under the box.
pub struct SearchChecks<'a, Message>(List<'a, Message>);

struct List<'a, Message> {
    ui: Ui,
    naming: Naming,
    options: Options,
    selected: Vec<String>,
    search: bool,
    many: bool,
    on_change: Box<dyn Fn(Vec<String>) -> Message + 'a>,
    on_submit: Option<Message>,
    /// Verilirse liste bu aramayla açık başlar.\
    /// If it is given, the list starts open with this search.
    opened: Option<String>,
    /// Seçimi kaldıran ilk satır bulunsun mu? Yalnız arama kutusu olmayan listede kullanılır.\
    /// Should there be a first row that removes the choice? Used only in a list without a search
    /// box.
    empty_row: bool,
    /// Seçim yokken görünen metin; verilmezse “Seçin”.\
    /// The text shown while nothing is chosen; “Choose” if it is not given.
    empty_text: Option<String>,
}

macro_rules! single {
    ($name:ident, $search:expr) => {
        impl<'a, Message: Clone + 'a> $name<'a, Message> {
            /// Seçenekleri ve seçili olanla kurar; seçim kaldırılınca `on_select` `None` alır.\
            /// Sets up the options with the chosen one; `on_select` takes `None` when the choice is
            /// removed.
            pub fn new(
                ui: &Ui,
                naming: &Naming,
                options: Options,
                selected: Option<&str>,
                on_select: impl Fn(Option<String>) -> Message + 'a,
            ) -> Self {
                Self(List {
                    ui: *ui,
                    naming: naming.clone(),
                    options,
                    selected: selected.map(str::to_owned).into_iter().collect(),
                    search: $search,
                    many: false,
                    on_change: Box::new(move |all| on_select(all.into_iter().next())),
                    on_submit: None,
                    opened: None,
                    empty_row: true,
                    empty_text: None,
                })
            }

            /// Liste kapalıyken Enter basılınca gönderilecek ileti.\
            /// The message to send when Enter is pressed while the list is closed.
            #[must_use]
            pub fn on_submit(mut self, message: Message) -> Self {
                self.0.on_submit = Some(message);
                self
            }
        }
    };
}

single!(Select, false);
single!(SearchSelect, true);

impl<Message> Select<'_, Message> {
    /// Listenin başında seçimi kaldıran boş satır bulunsun mu? Verilmezse bulunur. Bulunmazsa boş
    /// metin yalnız seçim yokken kapalı kutuda görünür.\
    /// Should the list start with an empty row that removes the choice? It does if this is not
    /// given. Without it, the empty text is only seen in the closed box while nothing is chosen.
    #[must_use]
    pub fn empty_row(mut self, shown: bool) -> Self {
        self.0.empty_row = shown;
        self
    }

    /// Seçim yokken görünen metin ve boş satırın yazısı. Verilmezse “Seçin” yazar.\
    /// The text shown while nothing is chosen, also written on the empty row. “Choose” if it is not
    /// given.
    #[must_use]
    pub fn empty_text(mut self, text: impl Into<String>) -> Self {
        self.0.empty_text = Some(text.into());
        self
    }
}

impl<Message> SearchSelect<'_, Message> {
    /// Liste, verilen aramayla açık başlar.\
    /// The list starts open with the given search.
    pub(crate) fn opened(mut self, query: String) -> Self {
        self.0.opened = Some(query);
        self
    }
}

impl<'a, Message: Clone + 'a> SearchChecks<'a, Message> {
    /// Seçenekleri ve seçili olanlarla kurar; `on_change` seçilenlerin yeni listesini alır.\
    /// Sets up the options with the chosen ones; `on_change` takes the new list of the chosen
    /// ones.
    pub fn new(
        ui: &Ui,
        naming: &Naming,
        options: Options,
        selected: &[String],
        on_change: impl Fn(Vec<String>) -> Message + 'a,
    ) -> Self {
        Self(List {
            ui: *ui,
            naming: naming.clone(),
            options,
            selected: selected.to_vec(),
            search: true,
            many: true,
            on_change: Box::new(on_change),
            on_submit: None,
            opened: None,
            empty_row: true,
            empty_text: None,
        })
    }
}

/// Listenin kendi durumu.\
/// The list's own state.
struct State {
    id: Id,
    list: Id,
    picker: Picker,
    rows: usize,
}

#[derive(Clone)]
enum Event {
    Key(Key),
    Letter(char),
    Typed(Input),
    Open,
    Toggle,
    Close,
    Focus(bool),
    Pick(usize),
    Hover(usize),
    More,
    All,
    Remove(String),
    Clear,
    Submit,
}

/// Listede iş gören tuş.\
/// A key that works in the list.
fn key(named: Named) -> Option<Key> {
    Some(match named {
        Named::ArrowUp => Key::Up,
        Named::ArrowDown => Key::Down,
        Named::PageUp => Key::PageUp,
        Named::PageDown => Key::PageDown,
        Named::Enter => Key::Enter,
        Named::Escape => Key::Escape,
        _ => return None,
    })
}

struct Shown<'a, Message> {
    own: List<'a, Message>,
    labels: Vec<String>,
    empty: String,
}

impl<'a, Message: Clone + 'a> Shown<'a, Message> {
    fn new(mut own: List<'a, Message>) -> Self {
        let empty = own.empty_text.take();
        let empty = empty.unwrap_or_else(|| Words::of(&own.ui.locale).choose.to_owned());
        // Arama kutusu olmayan listede seçim, ilk satırdaki boş metinle kaldırılır.
        // In a list without a search box the choice is removed with the empty text in the first row.
        if !own.search && own.empty_row {
            own.options.insert(0, (String::new(), empty.clone()));
        }
        Self {
            empty,
            labels: own.options.iter().map(|(_, label)| label.clone()).collect(),
            own,
        }
    }

    fn id(&self, state: &State) -> Id {
        let given = self.own.naming.id.as_ref();
        given.unwrap_or(&state.id).clone()
    }

    fn start(&self) -> State {
        let mut picker = Picker::default();
        if let Some(query) = &self.own.opened {
            picker.open(self.chosen());
            if !query.is_empty() {
                picker.search(query.as_str());
            }
        }
        State {
            id: Id::unique(),
            list: Id::unique(),
            picker,
            rows: ROWS,
        }
    }

    fn is_chosen(&self, index: usize) -> bool {
        let id = &self.own.options[index].0;
        if id.is_empty() {
            self.own.selected.is_empty()
        } else {
            self.own.selected.contains(id)
        }
    }

    /// Seçili olanın yeri; çoklu seçimde liste baştan açılır.\
    /// The place of the chosen one; a multiple choice opens from the start.
    fn chosen(&self) -> Option<usize> {
        let mut all = 0..self.own.options.len();
        all.find(|index| self.is_chosen(*index) && !self.own.many)
    }

    fn label(&self, id: &str) -> String {
        let found = self.own.options.iter().find(|(one, _)| one == id);
        found.map_or_else(|| id.to_owned(), |(_, label)| label.clone())
    }

    fn view(&self, state: &State) -> Element<'a, Event> {
        let (ui, naming) = (&self.own.ui, &self.own.naming);
        let open = state.picker.is_open();
        let current = state.picker.current(&self.labels);
        let anchor = if self.own.search {
            self.search_box(state)
        } else {
            self.closed_box(state)
        };
        let panel = open.then(|| self.panel(state, current));
        let popup = Popup::new(ui, anchor, panel, Event::Close).fit();
        let boxed = naming.noted(ui, true, popup);
        let content = if self.own.many {
            // Seçim yokken de aynı sütunda durur; yoksa ilk seçimde kutu odağı yitirirdi.
            // It stands in the same column without a choice too; otherwise the box would lose the
            // focus on the first choice.
            let mut parts = vec![boxed];
            if !self.own.selected.is_empty() {
                parts.push(self.tags());
            }
            ui.column(parts).into()
        } else {
            boxed
        };
        Watch::new(self.id(state), content, Event::Focus).into()
    }

    /// Arama kutusu olmayan listenin kutusu: etiketi üstte, seçileni altında yazar.\
    /// The box of a list without a search box: the label on top and the chosen one under it.
    fn closed_box(&self, state: &State) -> Element<'a, Event> {
        let open = state.picker.is_open();
        let (ui, naming) = (&self.own.ui, &self.own.naming);
        let colors = *ui.colors();
        let value = self.chosen().map_or(&self.empty, |at| &self.labels[at]);
        let (label, wrong) = (naming.written(ui), naming.is_wrong());
        let mut lines = Vec::new();
        if !label.is_empty() {
            let ink = if wrong { colors.danger } else { colors.muted };
            lines.push(Short::new(ui, label).color(ink).small().into());
        }
        lines.push(Short::new(ui, value.clone()).into());
        let (field, edge) = (
            paint(colors.field).scale_alpha(if naming.locked { 0.0 } else { 1.0 }),
            if wrong { colors.danger } else { colors.line },
        );
        let row = ui.row(vec![
            Column::with_children(lines).width(Length::Fill).into(),
            ui.icon(Icon::ChevronDown, colors.muted),
        ]);
        let drawn = container(row)
            .center_y(naming.height())
            .width(Length::Fill)
            .padding([0.0, INSET])
            .style(move |_| {
                container::background(field).border(iced::Border {
                    color: paint(edge),
                    width: 1.0,
                    radius: size::CONTROL_RADIUS.into(),
                })
            });
        let mut part = Part::new(
            Role::ComboBox,
            "",
            mouse_area(drawn)
                .on_press(Event::Toggle)
                .interaction(iced::mouse::Interaction::Pointer),
        );
        part.facts = naming.facts(Role::ComboBox);
        part.facts.expanded = Some(open);
        part.facts.tell_state(ui);
        part.facts.value = Some(value.clone());
        part.keys(ui, move |named| {
            let named = if named == Named::Space {
                Named::Enter
            } else {
                named
            };
            // Kapalı listenin bırakacağı ve gezilecek bir şeyi yoktur; Esc, Home ve End içinde
            // durduğu pencereye kalır. Aranan listede Home ve End yazının imlecini taşır.
            // A closed list has nothing to let go of or to walk through; Esc, Home and End are left
            // to the window it is in. In a searched list Home and End move the caret of the text.
            let key = match named {
                Named::Home => Some(Key::Home),
                Named::End => Some(Key::End),
                named => key(named),
            };
            let key = key.filter(|key| open || !matches!(key, Key::Escape | Key::Home | Key::End));
            key.map(Event::Key)
        })
        .letters(|letter| Some(Event::Letter(letter)))
        .on_press(Event::Toggle)
        .id(self.id(state))
        .into()
    }

    fn search_box(&self, state: &State) -> Element<'a, Event> {
        let (ui, open) = (&self.own.ui, state.picker.is_open());
        let chosen = self.chosen().map(|at| self.labels[at].clone());
        let value = if open {
            state.picker.query().to_owned()
        } else {
            chosen.clone().unwrap_or_default()
        };
        // Açıklamayı ve hatayı, listenin de içinde durduğu çerçeve yazar.
        // The explanation and the error are written by the frame that also holds the list.
        let mut naming = self.own.naming.clone();
        naming = naming.id(self.id(state)).told_outside();
        TextBox::new(ui, &naming, Input::at_end(value), Event::Typed)
            .placeholder(chosen.unwrap_or_else(|| self.empty.clone()))
            .tail(
                container(ui.icon(Icon::ChevronDown, ui.colors().muted)).padding([0.0, EDGE * 2.0]),
            )
            .list(open)
            .on_click(Event::Open)
            .on_key(move |named| match key(named) {
                Some(Key::Enter | Key::Escape) if !open => None,
                key => key.map(Event::Key),
            })
            .on_submit(Event::Submit)
            .into()
    }

    fn panel(&self, state: &State, current: Option<usize>) -> Element<'a, Event> {
        let ui = &self.own.ui;
        let words = Words::of(&ui.locale);
        let shown = state.picker.shown(&self.labels);
        if shown.is_empty() {
            let told = Part::new(Role::Status, words.no_results, ui.muted(words.no_results));
            return container(told.live()).padding(size::GAP * 1.5).into();
        }
        let count = shown.len();
        let mut lines = Vec::new();
        for &index in shown.iter().take(state.rows) {
            let chosen = self.is_chosen(index);
            let mut items = vec![Short::new(ui, self.labels[index].clone()).into()];
            if chosen {
                items.push(ui.icon(Icon::Check, ui.colors().text));
            }
            let line = Line {
                content: ui.row(items).into(),
                chosen,
                current: current == Some(index),
                message: Some(Event::Pick(index)),
            };
            let mut part = Part::new(
                Role::ListBoxOption,
                self.labels[index].clone(),
                line.draw(ui),
            );
            part.facts.selected = Some(chosen);
            part.facts.current = current == Some(index);
            if current != Some(index) {
                part = part.on_hover(Event::Hover(index));
            }
            lines.push(part.on_press(Event::Pick(index)).into());
        }
        let rows = container(Column::with_children(lines)).padding(EDGE);
        let more = count > state.rows;
        let mut area = ui.bare_scroll(rows).id(state.list.clone());
        if more {
            area = area.on_scroll(|_| Event::More);
        }
        let list = Part::new(
            Role::ListBox,
            self.own.naming.name(),
            container(area).max_height(HEIGHT),
        );
        let mut parts: Vec<Element<'a, Event>> = vec![list.into()];
        if self.own.many {
            let all = Button::new(ui, words.select_all)
                .kind(ButtonKind::Quiet)
                .on_press(Event::All);
            parts.push(ui.separator());
            parts.push(container(all).padding([EDGE, size::GAP]).into());
        }
        if self.own.search && !state.picker.query().is_empty() {
            // Kaç sonuç kaldığı yalnız ekran okuyucuya söylenir.
            // How many results are left is told only to the screen reader.
            let count = i64::try_from(count).unwrap_or(i64::MAX);
            let told = fill(words.results, &ui.locale, &[("count", count.into())]);
            parts.push(
                Part::new(Role::Status, told, iced::widget::space())
                    .live()
                    .into(),
            );
        }
        ui.column(parts).spacing(0).into()
    }

    /// Seçilenler: her biri tek tek veya “Temizle” ile hep birlikte kaldırılır.\
    /// The chosen ones: each is removed one by one, or all together with “Clear”.
    fn tags(&self) -> Element<'a, Event> {
        let ui = &self.own.ui;
        let (words, colors) = (Words::of(&ui.locale), *ui.colors());
        let mut items = Vec::new();
        for id in &self.own.selected {
            let label = self.label(id);
            let remove = Button::only_icon(ui, Icon::Close, format!("{}: {label}", words.remove))
                .on_press(Event::Remove(id.clone()));
            let row = ui
                .row(vec![ui.text(label).into(), remove.into()])
                .spacing(0);
            let (start, end) = (size::GAP * 1.5, 0.0);
            let padding = if ui.rtl() { [end, start] } else { [start, end] };
            let tag = container(row).padding(iced::Padding {
                left: padding[0],
                right: padding[1],
                ..iced::Padding::ZERO
            });
            let tag = tag.style(move |_| {
                container::background(paint(colors.selected))
                    .border(iced::border::rounded(size::BUTTON / 2.0))
            });
            items.push(tag.into());
        }
        if self.own.selected.len() > 1 {
            let clear = Button::new(ui, words.clear).kind(ButtonKind::Quiet);
            items.push(clear.on_press(Event::Clear).into());
        }
        let row = ui.row(items).wrap().spacing(EDGE);
        Part::new(Role::List, words.chosen, row).into()
    }

    fn change(&self, all: Vec<String>, out: &mut Vec<Message>) {
        if !self.own.naming.locked && all != self.own.selected {
            out.push((self.own.on_change)(all));
        }
    }

    fn pick(&self, state: &mut State, index: usize, out: &mut Vec<Message>) {
        let id = &self.own.options[index].0;
        if !self.own.many {
            let one = Some(id.clone()).filter(|id| !id.is_empty());
            self.change(one.into_iter().collect(), out);
            state.picker.close();
            return;
        }
        let mut all = self.own.selected.clone();
        match all.iter().position(|one| one == id) {
            Some(at) => {
                all.remove(at);
            }
            None => all.push(id.clone()),
        }
        self.change(all, out);
    }

    /// Klavyenin durduğu satırı görünür kılar.\
    /// Makes the row the keyboard is on visible.
    fn see(&self, state: &mut State) -> Wish {
        let shown = state.picker.shown(&self.labels);
        let current = state.picker.current(&self.labels);
        let place = shown.iter().position(|one| Some(*one) == current);
        let place = place.unwrap_or(0);
        state.rows = state.rows.max(place + ROWS);
        let top = EDGE + place as f32 * size::BUTTON;
        Wish::show(state.list.clone(), top, size::BUTTON)
    }

    fn update(&self, state: &mut State, event: Event, out: &mut Vec<Message>) -> Wish {
        let locked = self.own.naming.locked;
        match event {
            Event::Key(_) | Event::Letter(_) | Event::Typed(_) | Event::Open | Event::Toggle
                if locked => {}
            Event::Key(key) => {
                let chosen = self.chosen();
                match state.picker.press(&self.labels, key, chosen) {
                    Pick::Ignored => {}
                    Pick::Chosen(index) => self.pick(state, index, out),
                    Pick::Moved if state.picker.is_open() => return self.see(state),
                    Pick::Moved => state.rows = ROWS,
                }
            }
            Event::Letter(letter) => {
                let from = if state.picker.is_open() {
                    state.picker.current(&self.labels)
                } else {
                    self.chosen()
                };
                let Some(next) = Picker::starting_with(&self.labels, letter, from) else {
                    return Wish::NONE;
                };
                if state.picker.is_open() {
                    state.picker.hover(&self.labels, next);
                    return self.see(state);
                }
                self.pick(state, next, out);
            }
            Event::Typed(input) => {
                state.rows = ROWS;
                state.picker.search(input.text);
                return self.see(state);
            }
            Event::Toggle if state.picker.is_open() => state.picker.close(),
            Event::Open | Event::Toggle => {
                if !state.picker.is_open() {
                    state.picker.open(self.chosen());
                }
                let wish = self.see(state);
                return Wish {
                    focus: Some(self.id(state)),
                    ..wish
                };
            }
            Event::Close | Event::Focus(false) => {
                state.picker.close();
                state.rows = ROWS;
            }
            Event::Pick(index) => self.pick(state, index, out),
            Event::Hover(index) => state.picker.hover(&self.labels, index),
            Event::More => state.rows += ROWS,
            Event::All => {
                // Arama daraltmışsa yalnız görünenler eklenir.
                // If the search narrowed the list, only the visible ones are added.
                let mut all = self.own.selected.clone();
                for index in state.picker.shown(&self.labels) {
                    let id = &self.own.options[index].0;
                    if !all.contains(id) {
                        all.push(id.clone());
                    }
                }
                self.change(all, out);
                return Wish::focus(self.id(state));
            }
            Event::Remove(id) => {
                let mut all = self.own.selected.clone();
                all.retain(|one| *one != id);
                self.change(all, out);
                return Wish::focus(self.id(state));
            }
            Event::Clear => {
                self.change(Vec::new(), out);
                return Wish::focus(self.id(state));
            }
            Event::Submit => out.extend(self.own.on_submit.clone()),
            Event::Focus(true) => {}
        }
        Wish::NONE
    }
}

impl<'a, Message: Clone + 'a> From<List<'a, Message>> for Element<'a, Message> {
    fn from(own: List<'a, Message>) -> Self {
        let shown = Rc::new(Shown::new(own));
        let (view, first) = (Rc::clone(&shown), Rc::clone(&shown));
        Local::new(
            shown.own.naming.id.clone(),
            move || first.start(),
            move |state| view.view(state),
            move |state, event, out| shown.update(state, event, out),
        )
        .into()
    }
}

macro_rules! draws {
    ($($name:ident),*) => {
        $(impl<'a, Message: Clone + 'a> From<$name<'a, Message>> for Element<'a, Message> {
            fn from(own: $name<'a, Message>) -> Self {
                own.0.into()
            }
        })*
    };
}

draws!(Select, SearchSelect, SearchChecks);
