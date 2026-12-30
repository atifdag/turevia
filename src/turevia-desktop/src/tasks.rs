//! İş panosu.
//! The task board.

use std::rc::Rc;

use accesskit::Role;
use iced::advanced::widget::Id;
use iced::keyboard::key::Named;
use iced::widget::{button, container, responsive};
use iced::{Border, Color, Element, Length, Shadow, Vector};
use turevia_locale::fill;
use turevia_messages::Words;
use turevia_screens::{Priority, TaskBoard, TaskCard, TaskColumn, TaskStep};
use turevia_theme::{Icon, size};

use crate::carry::{Carry, Lane, Place};
use crate::local::{Local, Wish};
use crate::part::Part;
use crate::ui::{Ui, paint};
use crate::{Button, MenuButton, MenuItem};

/// Sütunun en az eni ve sütunlar arasındaki boşluk.
/// The least width of a column and the space between the columns.
const LEAST: f32 = 256.0;
const SPACE: f32 = size::GAP * 2.0;

/// Boş sütunda da kart bırakılabilen yükseklik.
/// The height on which a card can be dropped even in an empty column.
const ROOM: f32 = 64.0;

type ById<'a, T> = Box<dyn Fn(&str) -> T + 'a>;

/// İş panosu. Kart fareyle taşınır; odaktayken oklarla gezilir, Ctrl veya Cmd ile birlikte oklarla
/// taşınır. Kartın menüsü aynı işleri yapar ve onu başka sütuna taşır. Panoyu uygulama tutar,
/// `on_change` yeni hâlini alır.
/// The task board. A card is carried with the mouse; with the focus on it the arrows walk between
/// the cards and move the card together with Ctrl or Cmd. The menu of a card does the same and
/// moves it to another column. The app keeps the board; `on_change` takes its new state.
///
/// ```
/// use iced::Element;
/// use turevia_desktop::{TaskBoardView, Ui};
/// use turevia_screens::{TaskBoard, TaskCard};
///
/// fn view<'a>(ui: &Ui, board: &TaskBoard) -> Element<'a, TaskBoard> {
///     let title = |column: &str| if column == "todo" { "Yapılacak" } else { "Bitti" }.to_owned();
///     let card = |id: &str| TaskCard { title: format!("İş {id}"), ..TaskCard::default() };
///     TaskBoardView::new(ui, "İşler", board, title, card, |board| board).into()
/// }
/// ```
pub struct TaskBoardView<'a, Message> {
    ui: Ui,
    label: String,
    board: TaskBoard,
    shown: TaskBoard,
    title: ById<'a, String>,
    card: ById<'a, TaskCard>,
    on_change: Box<dyn Fn(TaskBoard) -> Message + 'a>,
    on_open: Option<ById<'a, Message>>,
    on_add: Option<ById<'a, Message>>,
}

impl<'a, Message: Clone + 'a> TaskBoardView<'a, Message> {
    /// `label` ekran okuyucuda okunan addır. `title` sütunun başlığını, `card` kartta yazanları
    /// verir; ikisi de kısa adı alır.
    /// `label` is the name read by the screen reader. `title` gives the title of a column and
    /// `card` what is written on a card; both take the short name.
    pub fn new(
        ui: &Ui,
        label: impl Into<String>,
        board: &TaskBoard,
        title: impl Fn(&str) -> String + 'a,
        card: impl Fn(&str) -> TaskCard + 'a,
        on_change: impl Fn(TaskBoard) -> Message + 'a,
    ) -> Self {
        Self {
            ui: *ui,
            label: label.into(),
            board: board.clone(),
            shown: board.clone(),
            title: Box::new(title),
            card: Box::new(card),
            on_change: Box::new(on_change),
            on_open: None,
            on_add: None,
        }
    }

    /// Yalnız koşula uyan kartları gösterir; ötekiler yerinde kalır.
    /// Shows only the cards that meet the condition; the others keep their place.
    #[must_use]
    pub fn filter(mut self, keep: impl Fn(&str) -> bool) -> Self {
        self.shown = self.board.only(keep);
        self
    }

    /// Kartın başlığına basılınca gönderilecek ileti; kartın kısa adını alır.
    /// The message to send when the title of a card is pressed; takes the short name of the card.
    #[must_use]
    pub fn on_open(mut self, on_open: impl Fn(&str) -> Message + 'a) -> Self {
        self.on_open = Some(Box::new(on_open));
        self
    }

    /// Sütunun başına ekleme düğmesi koyar; ileti sütunun kısa adını alır.
    /// Puts an add button at the head of a column; the message takes the short name of the column.
    #[must_use]
    pub fn on_add(mut self, on_add: impl Fn(&str) -> Message + 'a) -> Self {
        self.on_add = Some(Box::new(on_add));
        self
    }

    fn card_id(&self, card: &str) -> Id {
        Id::from(format!("task-{}-{card}", self.label))
    }

    fn title_id(&self, card: &str) -> Id {
        Id::from(format!("task-title-{}-{card}", self.label))
    }

    fn column_id(&self, column: &str) -> Id {
        Id::from(format!("task-column-{}-{column}", self.label))
    }

    fn view(&self, room: f32) -> Element<'a, Event<Message>> {
        let ui = &self.ui;
        let columns = self.shown.columns();
        #[expect(clippy::cast_precision_loss, reason = "birkaç sütun vardır")]
        let count = columns.len().max(1) as f32;
        let width = ((room - SPACE * (count - 1.0)) / count).max(LEAST);
        let drawn = columns.iter().map(|column| self.column(column, width));
        let row = ui.row(drawn.collect()).top().spacing(SPACE);
        let lane = |column: &TaskColumn| Lane {
            id: self.column_id(&column.id),
            items: column
                .cards
                .iter()
                .map(|card| (self.card_id(card), true))
                .collect(),
            first: 0,
        };
        let lanes = columns.iter().map(lane).collect();
        let row = container(row.hug()).padding(size::FOCUS);
        let content = Carry::new(ui, row, lanes, Event::Drop);
        let area = ui.wide_scroll(content).width(Length::Fill);
        Part::new(Role::Group, self.label.clone(), area).into()
    }

    fn column(&self, column: &TaskColumn, width: f32) -> Element<'a, Event<Message>> {
        let (ui, colors) = (&self.ui, *self.ui.colors());
        let name = (self.title)(&column.id);
        let title = ui.strong_text(name.clone()).size(16);
        let title = title.color(paint(colors.accent));
        let title = Part::new(Role::Heading, name.clone(), title);
        let count = ui.muted(column.cards.len().to_string());
        let mut head: Vec<Element<'a, Event<Message>>> =
            vec![ui.filling(ui.row(vec![title.into(), count.into()]))];
        if let Some(on_add) = &self.on_add {
            let label = format!("{}: {name}", Words::of(&ui.locale).add);
            let add = Button::only_icon(ui, Icon::Add, label);
            let add = add.on_press(Event::Own(on_add(&column.id)));
            head.push(add.into());
        }
        let head = container(ui.row(head)).center_y(size::BUTTON);
        let mut lines = vec![head.into()];
        lines.extend(column.cards.iter().map(|card| self.card(card)));
        if column.cards.is_empty() {
            lines.push(container("").height(ROOM).into());
        }
        let ground = paint(colors.background.mix(colors.text, 0.05));
        let drawn = container(ui.column(lines))
            .padding(size::GAP * 1.5)
            .width(width)
            .style(move |_| {
                container::background(ground).border(iced::border::rounded(size::PANEL_RADIUS))
            });
        let part = Part::new(Role::Group, name, drawn);
        part.id(self.column_id(&column.id)).into()
    }

    fn card(&self, id: &str) -> Element<'a, Event<Message>> {
        let (ui, colors) = (&self.ui, *self.ui.colors());
        let card = (self.card)(id);
        let mut code = Vec::new();
        code.extend(card.priority.map(|priority| dot(ui, priority)));
        code.extend(card.code.clone().map(|code| small(ui, code, colors.muted)));
        let top = vec![ui.filling(ui.row(code)), self.menu(id, &card.title)];
        let mut lines = vec![ui.row(top).into(), self.title(id, &card.title)];
        if !card.tags.is_empty() {
            lines.push(ui.tags(&card.tags));
        }
        lines.extend(self.foot(&card));
        let drawn = container(ui.column(lines).spacing(size::GAP / 2.0))
            .padding([size::GAP, size::GAP * 1.5])
            .style(move |_| container::Style {
                border: Border {
                    color: paint(colors.line),
                    width: 1.0,
                    radius: size::CONTROL_RADIUS.into(),
                },
                shadow: Shadow {
                    color: Color::from_rgba(0.0, 0.0, 0.0, 0.12),
                    offset: Vector::new(0.0, 1.0),
                    blur_radius: 2.0,
                },
                ..container::background(paint(colors.surface))
            });
        let part = Part::new(Role::ListItem, card.title, drawn);
        part.id(self.card_id(id)).into()
    }

    /// Kartın altı: kişiler ve bitiş günü, sonda biten adımlar ve yorumlar.
    /// The foot of a card: the people and the day it is due, then the finished steps and the
    /// comments at the end.
    fn foot(&self, card: &TaskCard) -> Option<Element<'a, Event<Message>>> {
        let (ui, colors) = (&self.ui, *self.ui.colors());
        let words = Words::of(&ui.locale);
        let marked = |icon, text: String, color| {
            let icon = ui.sized_icon(icon, paint(color), 16.0);
            ui.row(vec![icon, small(ui, text, color)])
                .spacing(size::GAP / 2.0)
                .hug()
        };
        let told = |label: String, drawn: crate::Row<'a, Event<Message>>| {
            Part::new(Role::Image, label.clone(), drawn)
                .tip(ui, label)
                .into()
        };
        let (mut start, mut end) = (Vec::new(), Vec::new());
        if !card.people.is_empty() {
            start.push(ui.people(&card.people, 3));
        }
        if let Some(due) = card.due {
            let due = ui.locale.dates.format(due);
            start.push(marked(Icon::Calendar, due, colors.muted).into());
        }
        if let Some((done, all)) = card.steps {
            let values = [
                ("done", i64::from(done).into()),
                ("all", i64::from(all).into()),
            ];
            let label = fill(words.steps_done, &ui.locale, &values);
            let color = if done == all {
                colors.success
            } else {
                colors.muted
            };
            let steps = marked(Icon::Success, format!("{done}/{all}"), color);
            end.push(told(label, steps));
        }
        if card.comments > 0 {
            let values = [("count", i64::from(card.comments).into())];
            let label = fill(words.comment_count, &ui.locale, &values);
            let comments = marked(Icon::Comment, card.comments.to_string(), colors.muted);
            end.push(told(label, comments));
        }
        let parts = [start, end].into_iter().filter(|part| !part.is_empty());
        let parts: Vec<_> = parts.map(|part| ui.row(part).wrap().into()).collect();
        (!parts.is_empty()).then(|| ui.row(parts).apart().into())
    }

    fn title(&self, id: &str, title: &str) -> Element<'a, Event<Message>> {
        let ui = &self.ui;
        let open = self.on_open.as_ref().map(|open| Event::Own(open(id)));
        let words = ui.strong_text(title.to_owned());
        let drawn = button(ui.leaned(words, Length::Fill))
            .padding(0)
            .width(Length::Fill)
            .on_press_maybe(open.clone())
            .style(|_, _| button::Style::default());
        let (walk, moved, press) = (id.to_owned(), id.to_owned(), open.clone());
        let rtl = ui.rtl();
        let mut part = Part::new(Role::Button, title, drawn)
            .keys(ui, move |key| match key {
                Named::Enter | Named::Space => press.clone(),
                _ => Some(Event::Walk(walk.clone(), step(key, rtl)?)),
            })
            .commands(move |key| Some(Event::Step(moved.clone(), step(key, rtl)?)))
            .id(self.title_id(id));
        if let Some(open) = open {
            part = part.on_press(open);
        }
        part.into()
    }

    fn menu(&self, id: &str, title: &str) -> Element<'a, Event<Message>> {
        let ui = &self.ui;
        let words = Words::of(&ui.locale);
        let name = fill(words.options_of, &ui.locale, &[("name", title.into())]);
        let step = |label: &str, icon, step| {
            let item = MenuItem::new(label).icon(icon);
            item.on_press(Event::Step(id.to_owned(), step))
        };
        let mut items = vec![
            step(words.move_up, Icon::ArrowUp, TaskStep::Up),
            step(words.move_down, Icon::ArrowDown, TaskStep::Down),
        ];
        let own = self.shown.place(id).map(|place| place.0);
        let others = self.shown.columns().iter().enumerate();
        let others = others.filter(|(at, _)| Some(*at) != own);
        for (at, (_, column)) in others.enumerate() {
            let name = (self.title)(&column.id);
            let name = fill(words.move_to, &ui.locale, &[("name", name.as_str().into())]);
            let item = MenuItem::new(name);
            let item = item.on_press(Event::Put(id.to_owned(), column.id.clone()));
            items.push(if at == 0 { item.separated() } else { item });
        }
        MenuButton::only_icon(ui, Icon::More, name, items).into()
    }

    /// Görünen panodaki değişikliği bütün panoya işler; kart taşındıysa odak ona gider.
    /// Applies a change of the seen board to the whole board; if the card moved, the focus goes to
    /// it.
    fn change(
        &self,
        card: &str,
        change: impl Fn(&mut TaskBoard) -> bool,
        out: &mut Vec<Message>,
    ) -> Wish {
        let (mut shown, mut board) = (self.shown.clone(), self.board.clone());
        if !change(&mut shown) || !board.follow(&shown, card) {
            return Wish::NONE;
        }
        out.push((self.on_change)(board));
        Wish::seen(self.title_id(card))
    }

    fn update(&self, event: Event<Message>, out: &mut Vec<Message>) -> Wish {
        match event {
            Event::Own(message) => out.push(message),
            Event::Drop((lane, row), (to, at)) => {
                let columns = self.shown.columns();
                let card = columns.get(lane).and_then(|column| column.cards.get(row));
                if let (Some(card), Some(to)) = (card, columns.get(to)) {
                    return self.change(card, |board| board.move_to(card, &to.id, at), out);
                }
            }
            Event::Put(card, column) => {
                return self.change(&card, |board| board.move_to(&card, &column, 0), out);
            }
            Event::Step(card, step) => {
                return self.change(&card, |board| board.step(&card, step), out);
            }
            Event::Walk(card, step) => {
                if let Some(next) = self.shown.neighbor(&card, step) {
                    return Wish::seen(self.title_id(next));
                }
            }
        }
        Wish::NONE
    }
}

#[derive(Debug, Clone)]
enum Event<Message> {
    Own(Message),
    Drop(Place, Place),
    /// Kartı bu sütunun başına taşır.
    /// Moves the card to the top of this column.
    Put(String, String),
    Step(String, TaskStep),
    Walk(String, TaskStep),
}

fn step(key: Named, rtl: bool) -> Option<TaskStep> {
    Some(match key {
        Named::ArrowUp => TaskStep::Up,
        Named::ArrowDown => TaskStep::Down,
        Named::ArrowLeft if rtl => TaskStep::Forward,
        Named::ArrowRight if rtl => TaskStep::Back,
        Named::ArrowLeft => TaskStep::Back,
        Named::ArrowRight => TaskStep::Forward,
        _ => return None,
    })
}

fn small<'a, Message: 'a>(
    ui: &Ui,
    text: String,
    color: turevia_theme::Color,
) -> Element<'a, Message> {
    let text = ui.text(text).size(size::SMALL_TEXT);
    text.color(paint(color)).into()
}

/// Önceliğin renkli noktası; adı ekran okuyucuda ve ipucunda okunur.
/// The colored dot of a priority; its name is read by the screen reader and in the tooltip.
fn dot<'a, Message: Clone + 'a>(ui: &Ui, priority: Priority) -> Element<'a, Message> {
    let color = paint(priority.tone().color(ui.colors()));
    let dot = container("").width(10).height(10);
    let dot = dot.style(move |_| container::background(color).border(iced::border::rounded(5)));
    let name = priority.name(Words::of(&ui.locale));
    Part::new(Role::Image, name, dot).tip(ui, name).into()
}

impl<'a, Message: Clone + 'a> From<TaskBoardView<'a, Message>> for Element<'a, Message> {
    fn from(own: TaskBoardView<'a, Message>) -> Self {
        let own = Rc::new(own);
        let shown = Rc::clone(&own);
        let view = move |(): &()| {
            let own = Rc::clone(&shown);
            responsive(move |room| own.view(room.width))
                .height(Length::Shrink)
                .into()
        };
        let update = move |(): &mut (), event, out: &mut Vec<Message>| own.update(event, out);
        Local::new(None, || (), view, update).into()
    }
}
