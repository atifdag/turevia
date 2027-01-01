//! Seçenekleri iki liste arasında taşıyan parça.\
//! The part that moves options between two lists.

use std::rc::Rc;

use accesskit::Role;
use iced::advanced::widget::Id;
use iced::keyboard::key::Named;
use iced::widget::{Column, container, mouse_area};
use iced::{Border, Element, Length, mouse};
use turevia_form::{move_marked, place};
use turevia_locale::search;
use turevia_messages::Words;
use turevia_theme::{ButtonKind, Icon, size};
use turevia_validation::Input;

use crate::choice::{Mark, Options, tick};
use crate::frame::Naming;
use crate::grid::Grid;
use crate::local::{Local, Wish};
use crate::part::Part;
use crate::short::Short;
use crate::ui::{Ui, paint};
use crate::{Button, TextBox};

/// Listenin yüksekliği.\
/// The height of a list.
const HEIGHT: f32 = 216.0;
/// Bir listenin en dar hâli; daha az yerde listeler alt alta durur.\
/// The narrowest a list gets; with less room the lists stand one under the other.
const WIDTH: f32 = 200.0;

/// Seçenekleri iki liste arasında taşır. Seçilenlerin sırası da değiştirilir. Satırlar sürüklenir,
/// çift tıklanır veya işaretlenip ortadaki düğmelerle taşınır.\
/// Moves options between two lists. The order of the chosen ones can be changed too. Rows are
/// dragged, double clicked, or marked and moved with the buttons in the middle.
pub struct Transfer<'a, Message> {
    ui: Ui,
    naming: Naming,
    options: Options,
    selected: Vec<String>,
    on_change: Box<dyn Fn(Vec<String>) -> Message + 'a>,
}

impl<'a, Message: Clone + 'a> Transfer<'a, Message> {
    /// Seçenekleri ve seçili olanlarla kurar; `on_change` seçilenlerin yeni listesini, sırasıyla
    /// alır.\
    /// Sets up the options with the chosen ones; `on_change` takes the new list of the chosen
    /// ones, in order.
    pub fn new(
        ui: &Ui,
        naming: &Naming,
        options: Options,
        selected: &[String],
        on_change: impl Fn(Vec<String>) -> Message + 'a,
    ) -> Self {
        Self {
            ui: *ui,
            naming: naming.clone(),
            options,
            selected: selected.to_vec(),
            on_change: Box::new(on_change),
        }
    }
}

/// Listelerden birinin kendi durumu.\
/// The own state of one of the lists.
struct Side {
    list: Id,
    query: Input,
    marked: Vec<String>,
    /// Klavyenin üstünde durduğu satır; fareyle basılınca unutulur.\
    /// The row the keyboard is on; it is forgotten on a mouse press.
    current: Option<String>,
}

/// İlki seçenekler, ikincisi seçilenlerdir.\
/// The first one is the options, the second the chosen ones.
struct State {
    sides: [Side; 2],
    /// Basılan satır ve listesi.\
    /// The pressed row and its list.
    held: Option<(usize, String)>,
    /// Farenin üstünde durduğu liste ve satır.\
    /// The list and the row the mouse is over.
    over: Option<(usize, Option<String>)>,
}

#[derive(Clone)]
enum Event {
    Query(usize, Input),
    Key(usize, Named),
    Press(usize, String),
    /// Farenin düğmesi bırakıldı.\
    /// The mouse button was let go.
    Drop,
    Double(usize, String),
    Over(usize, Option<String>),
    Left(usize, String),
    Gone,
    Mark(usize, String),
    All(usize, bool),
    Carry(usize),
    Shift(bool),
}

struct Shown<'a, Message> {
    own: Transfer<'a, Message>,
}

impl<'a, Message: Clone + 'a> Shown<'a, Message> {
    /// Listede görünenler; seçilenler kendi sırasında durur.\
    /// What is seen in the list; the chosen ones keep their own order.
    fn rows(&self, side: usize, query: &str) -> Vec<&(String, String)> {
        let own = &self.own;
        let mut rows: Vec<_> = if side == 1 {
            let named = |id| own.options.iter().find(|(one, _)| one == id);
            own.selected.iter().filter_map(named).collect()
        } else {
            let free = |one: &&(String, String)| !own.selected.contains(&one.0);
            own.options.iter().filter(free).collect()
        };
        if !query.trim().is_empty() {
            rows.retain(|(_, label)| search::find(label, query).is_some());
        }
        rows
    }

    fn view(&self, state: &State) -> Element<'a, Event> {
        let (ui, naming) = (&self.own.ui, &self.own.naming);
        let words = Words::of(&ui.locale);
        let button = |side: usize, icon, label| {
            let button = Button::only_icon(ui, icon, label).kind(ButtonKind::Secondary);
            if naming.locked || state.sides[side].marked.is_empty() {
                button
            } else {
                button.on_press(Event::Carry(side))
            }
        };
        let moves = Column::with_children(vec![
            button(0, Icon::ChevronEnd, words.add).into(),
            button(1, Icon::ChevronStart, words.remove).into(),
        ]);
        let grid = Grid::new(
            ui,
            vec![
                self.side(state, 0),
                moves.spacing(size::GAP).into(),
                self.side(state, 1),
            ],
        )
        .least(WIDTH)
        .spacing(size::GAP, size::GAP)
        .middle();
        let dragged = mouse_area(grid)
            .on_release(Event::Drop)
            .on_exit(Event::Gone);
        let mut group = Part::new(Role::Group, "", dragged);
        group.facts = naming.facts(Role::Group);
        naming.headed(ui, group)
    }

    fn side(&self, state: &State, at: usize) -> Element<'a, Event> {
        let (ui, naming) = (&self.own.ui, &self.own.naming);
        let (words, colors) = (Words::of(&ui.locale), *ui.colors());
        let side = &state.sides[at];
        let title = if at == 0 { words.options } else { words.chosen };
        let rows = self.rows(at, &side.query.text);
        let marked = |id: &String| side.marked.contains(id);
        let count = rows.iter().filter(|(id, _)| marked(id)).count();
        let full = count > 0 && count == rows.len();

        let mark = if full { Mark::Tick } else { Mark::Some };
        let mark = ui.mark(mark, count > 0, false);
        let every = Naming::new(format!("{title}: {}", words.select_all));
        let message = (!naming.locked && !rows.is_empty()).then_some(Event::All(at, !full));
        let press = message.clone();
        let mark = mouse_area(mark).interaction(mouse::Interaction::Pointer);
        let mark = match press {
            Some(press) => mark.on_press(press),
            None => mark,
        };
        let every = tick(ui, &every, Role::CheckBox, full, mark.into(), message);
        let told = if count == 0 {
            rows.len().to_string()
        } else {
            format!("{count} / {}", rows.len())
        };
        let mut head = vec![
            every.into(),
            Short::new(ui, title).strong().into(),
            ui.muted(told).size(size::SMALL_TEXT).into(),
        ];
        if at == 1 {
            for (icon, label, up) in [
                (Icon::ChevronUp, words.move_up, true),
                (Icon::ChevronDown, words.move_down, false),
            ] {
                let button = Button::only_icon(ui, icon, label);
                let button = if naming.locked || side.marked.is_empty() {
                    button
                } else {
                    button.on_press(Event::Shift(up))
                };
                head.push(button.into());
            }
        }
        let head = container(ui.row(head)).center_y(size::BUTTON);
        let head = head.padding([0.0, size::GAP / 2.0]);

        let search = Naming::new(format!("{title}: {}", words.search)).bare();
        let search = TextBox::new(ui, &search, side.query.clone(), move |input| {
            Event::Query(at, input)
        });
        let search = search.icon(Icon::Search).placeholder(words.search);

        let empty = rows.is_empty();
        let lines = rows.into_iter().map(|row| self.line(state, at, row));
        let lines: Vec<_> = lines.collect();
        let content: Element<'a, Event> = if empty {
            container(ui.muted(words.no_results))
                .padding(size::GAP)
                .into()
        } else {
            Column::with_children(lines).into()
        };
        let area = ui.bare_scroll(content).id(side.list.clone());
        let list = container(area).width(Length::Fill).height(HEIGHT);
        let mut list = Part::new(Role::ListBox, title, list).keys(ui, move |key| {
            let known = matches!(
                key,
                Named::ArrowUp | Named::ArrowDown | Named::Home | Named::End | Named::Space
            );
            known.then_some(Event::Key(at, key))
        });
        // Hatalı alana gidince odak ilk listeye gelir.
        // Going to a wrong field brings the focus to the first list.
        if let Some(id) = naming.id.as_ref().filter(|_| at == 0) {
            list = list.id(id.clone());
        }
        // Başka listeden sürüklenen satır buraya bırakılabilir.
        // A row dragged from the other list can be dropped here.
        let target = matches!(&state.held, Some((from, _)) if *from != at)
            && matches!(&state.over, Some((over, _)) if *over == at);
        let edge = if target { colors.accent } else { colors.line };
        let content = ui.column(vec![head.into(), search.into(), list.into()]);
        let drawn = container(content).padding(size::GAP).style(move |_| {
            container::background(paint(colors.surface)).border(Border {
                color: paint(edge),
                width: 1.0,
                radius: size::CONTROL_RADIUS.into(),
            })
        });
        mouse_area(drawn).on_enter(Event::Over(at, None)).into()
    }

    fn line(&self, state: &State, at: usize, (id, label): &(String, String)) -> Element<'a, Event> {
        let ui = &self.own.ui;
        let colors = *ui.colors();
        let side = &state.sides[at];
        let marked = side.marked.contains(id);
        let current = side.current.as_ref() == Some(id);
        let over = matches!(&state.over, Some((over, Some(row))) if *over == at && row == id);
        let held = matches!(&state.held, Some((_, row)) if row != id);
        // Yalnız seçilenlerin sırası vardır; bırakılacak yer orada belli olur.
        // Only the chosen ones have an order; the place to drop is shown there.
        let before = over && held && at == 1;
        let items = vec![
            ui.mark(Mark::Tick, marked, false),
            Short::new(ui, label.clone()).into(),
            ui.icon(Icon::Grip, colors.muted),
        ];
        let drawn = container(ui.row(items))
            .width(Length::Fill)
            .center_y(size::BUTTON)
            .padding([0.0, size::GAP])
            .style(move |_| {
                let ground = match (marked, over) {
                    (true, _) => paint(colors.selected),
                    (_, true) => paint(colors.surface.mix(colors.text, turevia_theme::HOVER)),
                    _ => iced::Color::TRANSPARENT,
                };
                container::background(ground).border(Border {
                    color: paint(colors.accent),
                    width: if current || before { size::FOCUS } else { 0.0 },
                    radius: size::ITEM_RADIUS.into(),
                })
            });
        let drawn = mouse_area(drawn)
            .interaction(if state.held.is_some() {
                mouse::Interaction::Grabbing
            } else {
                mouse::Interaction::Pointer
            })
            .on_press(Event::Press(at, id.clone()))
            .on_double_click(Event::Double(at, id.clone()))
            .on_enter(Event::Over(at, Some(id.clone())))
            .on_exit(Event::Left(at, id.clone()));
        let mut part = Part::new(Role::ListBoxOption, label.clone(), drawn);
        part.facts.selected = Some(marked);
        part.facts.current = current;
        part.on_press(Event::Mark(at, id.clone())).into()
    }

    /// Verilenleri öteki listeye geçirir.\
    /// Takes the given ones to the other list.
    fn carry(&self, from: usize, ids: &[String], before: Option<&str>, out: &mut Vec<Message>) {
        let mut now = self.own.selected.clone();
        if from == 0 {
            now = place(now, ids, before);
        } else {
            now.retain(|id| !ids.contains(id));
        }
        self.change(now, out);
    }

    fn change(&self, all: Vec<String>, out: &mut Vec<Message>) {
        if !self.own.naming.locked && all != self.own.selected {
            out.push((self.own.on_change)(all));
        }
    }

    fn update(&self, state: &mut State, event: Event, out: &mut Vec<Message>) -> Wish {
        match event {
            Event::Query(at, input) => {
                state.sides[at].query = input;
                state.sides[at].current = None;
            }
            Event::Key(at, key) => return self.press(&mut state.sides[at], at, key),
            Event::Press(at, id) => {
                state.sides[at].current = None;
                state.held = Some((at, id));
            }
            Event::Drop => {
                let Some((from, id)) = state.held.take() else {
                    return Wish::NONE;
                };
                let Some((to, row)) = state.over.clone() else {
                    return Wish::NONE;
                };
                if from == to && row.as_ref() == Some(&id) {
                    mark(&mut state.sides[from], id);
                    return Wish::NONE;
                }
                // İşaretli satır sürüklenince işaretlilerin hepsi taşınır.
                // When a marked row is dragged, all the marked ones move.
                let marked = &mut state.sides[from].marked;
                let ids = if marked.contains(&id) {
                    std::mem::take(marked)
                } else {
                    vec![id]
                };
                if from != to {
                    self.carry(from, &ids, row.as_deref(), out);
                } else if from == 1 {
                    let now = self.own.selected.clone();
                    self.change(place(now, &ids, row.as_deref()), out);
                }
            }
            Event::Double(at, id) => {
                state.held = None;
                state.sides[at].marked.retain(|one| *one != id);
                self.carry(at, &[id], None, out);
            }
            Event::Over(at, row) => {
                // Listeye girildiği, içindeki satıra girildikten sonra söylenir.
                // Entering the list is told after entering the row inside it.
                let here = matches!(&state.over, Some((over, _)) if *over == at);
                if row.is_some() || !here {
                    state.over = Some((at, row));
                }
            }
            Event::Left(at, id) => {
                if state.over == Some((at, Some(id))) {
                    state.over = Some((at, None));
                }
            }
            Event::Gone => (state.held, state.over) = (None, None),
            Event::Mark(at, id) => mark(&mut state.sides[at], id),
            Event::All(at, on) => {
                let side = &mut state.sides[at];
                let rows = self.rows(at, &side.query.text);
                side.marked = if on {
                    rows.into_iter().map(|(id, _)| id.clone()).collect()
                } else {
                    Vec::new()
                };
            }
            Event::Carry(at) => {
                let ids = std::mem::take(&mut state.sides[at].marked);
                self.carry(at, &ids, None, out);
            }
            Event::Shift(up) => {
                let now = self.own.selected.clone();
                self.change(move_marked(now, &state.sides[1].marked, up), out);
            }
        }
        Wish::NONE
    }

    fn press(&self, side: &mut Side, at: usize, key: Named) -> Wish {
        let rows = self.rows(at, &side.query.text);
        let now = rows
            .iter()
            .position(|(id, _)| side.current.as_ref() == Some(id));
        let Some(last) = rows.len().checked_sub(1) else {
            return Wish::NONE;
        };
        let next = match (key, now) {
            (Named::Space, Some(now)) => {
                let id = rows[now].0.clone();
                mark(side, id);
                return Wish::NONE;
            }
            (Named::End, _) => last,
            (Named::ArrowDown, Some(now)) => (now + 1).min(last),
            (Named::ArrowUp, Some(now)) => now.saturating_sub(1),
            _ => 0,
        };
        side.current = Some(rows[next].0.clone());
        #[allow(clippy::cast_precision_loss)]
        let top = next as f32 * size::BUTTON;
        Wish::show(side.list.clone(), top, size::BUTTON)
    }
}

fn mark(side: &mut Side, id: String) {
    match side.marked.iter().position(|one| *one == id) {
        Some(at) => {
            side.marked.remove(at);
        }
        None => side.marked.push(id),
    }
}

impl<'a, Message: Clone + 'a> From<Transfer<'a, Message>> for Element<'a, Message> {
    fn from(own: Transfer<'a, Message>) -> Self {
        let shown = Rc::new(Shown { own });
        let view = Rc::clone(&shown);
        let side = || Side {
            list: Id::unique(),
            query: Input::default(),
            marked: Vec::new(),
            current: None,
        };
        Local::new(
            shown.own.naming.id.clone(),
            move || State {
                sides: [side(), side()],
                held: None,
                over: None,
            },
            move |state| view.view(state),
            move |state, event, out| shown.update(state, event, out),
        )
        .into()
    }
}
