//! Kutuları taşınan, boyu değişen, kapanan ve gizlenen özet panosu.\
//! A summary board whose boxes are moved, resized, folded and hidden.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use accesskit::Role;
use iced::Element;
use iced::advanced::widget::Id;
use iced::widget::container;
use turevia_data::{Board, Tile, TileStep};
use turevia_locale::fill;
use turevia_messages::Words;
use turevia_theme::{Icon, size};

use crate::Button;
use crate::local::{Local, Wish};
use crate::opener::{Opener, line};
use crate::part::Part;
use crate::short::Short;
use crate::tiles::{Item, Tiles};
use crate::ui::Ui;

/// Kutunun menüsünün eni.\
/// The width of the menu of a box.
const MENU: f32 = 224.0;

type Draw<'a, Message> = Box<dyn Fn(&str) -> Element<'a, Message> + 'a>;

/// Kullanıcının düzenlediği özet panosu. Kutu başlığından taşınır, kenarından ve köşesinden
/// boyutlanır; menüsü aynı işleri klavyeyle yapar. Dar yerde kutular alt alta iner.\
/// A summary board the user arranges. A box is moved by its title and resized by its edges and
/// corners; its menu does the same with the keyboard. In a narrow place the boxes go below each
/// other.
///
/// ```
/// use iced::Element;
/// use turevia_data::{Board, Tile};
/// use turevia_desktop::{BoardView, Ui};
/// use turevia_messages::Words;
///
/// fn view<'a>(ui: &Ui, board: &Board) -> Element<'a, Board> {
///     let words = Words::of(&ui.locale);
///     let title = |id: &str| if id == "notes" { words.notes } else { words.messages }.to_owned();
///     let own = *ui;
///     let draw = move |id: &str| own.text(id.to_owned()).into();
///     BoardView::new(ui, words.workspace, board, title, draw, |board| board).into()
/// }
/// ```
pub struct BoardView<'a, Message> {
    ui: Ui,
    label: String,
    board: Board,
    title: Box<dyn Fn(&str) -> String + 'a>,
    draw: Draw<'a, Message>,
    on_change: Box<dyn Fn(Board) -> Message + 'a>,
}

impl<'a, Message: Clone + 'a> BoardView<'a, Message> {
    /// `label` ekran okuyucuda okunan addır. `title` kutunun başlığını, `draw` içini verir; ikisi
    /// de kutunun kısa adını alır. `on_change` panonun yeni hâlini alır.\
    /// `label` is the name read by the screen reader. `title` gives the title of a box and `draw`
    /// what is inside; both take the short name of the box. `on_change` takes the new state of the
    /// board.
    pub fn new(
        ui: &Ui,
        label: impl Into<String>,
        board: &Board,
        title: impl Fn(&str) -> String + 'a,
        draw: impl Fn(&str) -> Element<'a, Message> + 'a,
        on_change: impl Fn(Board) -> Message + 'a,
    ) -> Self {
        Self {
            ui: *ui,
            label: label.into(),
            board: board.clone(),
            title: Box::new(title),
            draw: Box::new(draw),
            on_change: Box::new(on_change),
        }
    }

    fn view(&self, state: &State) -> Element<'a, Event<Message>> {
        let ui = &self.ui;
        let shown = self.board.shown().into_iter();
        let items = shown.map(|tile| self.item(tile, state)).collect();
        let tiles = Tiles::new(ui, &self.board, items, state.stacked);
        let add = container(self.add(state)).width(iced::Length::Fill);
        let add = add.align_x(if ui.rtl() {
            iced::Alignment::Start
        } else {
            iced::Alignment::End
        });
        let content = ui.column(vec![add.into(), tiles.into()]);
        let content = content.spacing(size::GAP * 2.0);
        Part::new(Role::Group, self.label.clone(), content).into()
    }

    /// Gizlenen kutuları geri getiren düğme.\
    /// The button that brings back the hidden boxes.
    fn add(&self, state: &State) -> Opener<'a, Event<Message>> {
        let ui = self.ui;
        let hidden = self.board.hidden();
        let hidden: Vec<_> = hidden.map(|id| (id.to_owned(), (self.title)(id))).collect();
        let on = !hidden.is_empty();
        let panel = move || {
            let row = |(id, name): &(String, String)| {
                line(&ui, name.clone(), Vec::new(), Event::Show(id.clone())).into()
            };
            ui.column(hidden.iter().map(row).collect())
                .spacing(0)
                .into()
        };
        Opener::new(&ui, Some(Icon::Add), Words::of(&ui.locale).add_box, panel)
            .labeled()
            .enabled(on)
            .id(state.add.clone())
    }

    fn item(&self, tile: &Tile, state: &State) -> Item<'a, Event<Message>> {
        let (ui, id) = (&self.ui, tile.id().to_owned());
        let name = (self.title)(&id);
        let title = Short::new(ui, name.clone()).strong();
        let title = title.color(ui.heading());
        let icon = if tile.is_folded() {
            Icon::ChevronDown
        } else {
            Icon::ChevronUp
        };
        let fold = Button::only_icon(ui, icon, name.clone())
            .expanded(!tile.is_folded())
            .on_press(Event::Fold(id.clone()))
            .id(state.fold(&id));
        let tools = vec![fold.into(), self.menu(&id, &name, state).into()];
        Item {
            parts: [
                ui.icon(Icon::Grip, ui.colors().muted),
                Part::new(Role::Heading, name.clone(), title).into(),
                ui.row(tools).spacing(0).hug().into(),
                (self.draw)(&id).map(Event::Own),
            ],
            key: id,
            name,
        }
    }

    /// Taşımayı ve boyutlamayı klavyeyle de yapan menü. İş görülünce açık kalır; kutu birkaç kez
    /// yürütülebilir.\
    /// The menu that also moves and resizes with the keyboard. It stays open after the work, so
    /// that the box can be walked several times.
    fn menu(&self, id: &str, name: &str, state: &State) -> Opener<'a, Event<Message>> {
        let (ui, id, stacked) = (self.ui, id.to_owned(), state.stacked);
        let words = Words::of(&ui.locale);
        let own = Id::from(format!("tile-{id}"));
        let panel = move || {
            let across = [
                (TileStep::Back, words.move_back),
                (TileStep::Forward, words.move_forward),
                (TileStep::Wider, words.wider),
                (TileStep::Narrower, words.narrower),
            ];
            let mut steps = vec![
                (TileStep::Up, words.move_up),
                (TileStep::Down, words.move_down),
            ];
            if !stacked {
                steps.extend(across);
            }
            steps.extend([
                (TileStep::Taller, words.taller),
                (TileStep::Shorter, words.shorter),
            ]);
            let step = |(step, label): (TileStep, &str)| {
                line(&ui, label, Vec::new(), Event::Step(id.clone(), step)).into()
            };
            let mut rows: Vec<_> = steps.into_iter().map(step).collect();
            rows.push(line(&ui, words.hide, Vec::new(), Event::Hide(id.clone())).into());
            ui.column(rows).spacing(0).into()
        };
        let label = fill(words.options_of, &ui.locale, &[("name", name.into())]);
        Opener::new(&ui, Some(Icon::More), label, panel)
            .width(MENU)
            .id(own)
    }

    fn update(&self, state: &mut State, event: Event<Message>, out: &mut Vec<Message>) -> Wish {
        let mut change = |act: &dyn Fn(&mut Board)| {
            let mut board = self.board.clone();
            act(&mut board);
            if board != self.board {
                out.push((self.on_change)(board));
            }
        };
        match event {
            Event::Own(message) => out.push(message),
            Event::Board(board) => out.push((self.on_change)(board)),
            Event::Stacked(stacked) => state.stacked = stacked,
            Event::Fold(id) => change(&|board| board.fold(&id)),
            Event::Step(id, step) => change(&|board| match step {
                TileStep::Up if state.stacked => board.swap(&id, false),
                TileStep::Down if state.stacked => board.swap(&id, true),
                step => board.step(&id, step),
            }),
            Event::Hide(id) => {
                change(&|board| board.hide(&id));
                return Wish::focus(state.add.clone());
            }
            Event::Show(id) => {
                change(&|board| board.show(&id));
                return Wish::focus(state.fold(&id));
            }
        }
        Wish::NONE
    }
}

struct State {
    /// Kutular alt alta mı?\
    /// Are the boxes below each other?
    stacked: bool,
    add: Id,
    folds: RefCell<HashMap<String, Id>>,
}

impl State {
    /// Kutunun kapatma düğmesinin kimliği; geri gelen kutuda odak ona gider.\
    /// The identity of the fold button of a box; the focus goes to it on a box that comes back.
    fn fold(&self, id: &str) -> Id {
        let mut folds = self.folds.borrow_mut();
        folds
            .entry(id.to_owned())
            .or_insert_with(Id::unique)
            .clone()
    }
}

#[derive(Debug, Clone)]
pub(crate) enum Event<Message> {
    Own(Message),
    /// Sürüklenirken panonun yeni hâli.\
    /// The new state of the board while dragging.
    Board(Board),
    Stacked(bool),
    Fold(String),
    Step(String, TileStep),
    Hide(String),
    Show(String),
}

impl<'a, Message: Clone + 'a> From<BoardView<'a, Message>> for Element<'a, Message> {
    fn from(own: BoardView<'a, Message>) -> Self {
        let own = Rc::new(own);
        let shown = Rc::clone(&own);
        let start = || State {
            stacked: false,
            add: Id::unique(),
            folds: RefCell::default(),
        };
        let view = move |state: &State| shown.view(state);
        let update =
            move |state: &mut State, event, out: &mut Vec<Message>| own.update(state, event, out);
        Local::new(None, start, view, update).into()
    }
}
