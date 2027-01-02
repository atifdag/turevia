//! Tablo: üst şeridi, sütun ve sıralama menüleri, satırları ve sayfaları.\
//! The table: its top bar, the column and sorting menus, its rows and its pages.

use std::borrow::Cow;
use std::cell::Cell;
use std::rc::Rc;

use accesskit::{Role, SortDirection};
use iced::advanced::widget::{Id, Tree, tree};
use iced::advanced::{Clipboard, Layout, Shell, Widget};
use iced::keyboard::{self, key::Named};
use iced::widget::{Space, button, container};
use iced::{Border, Element, Event, Length, Rectangle, Theme, mouse, touch};
use turevia_data::{Cell as Value, Column, Order, Remote, Row, Table, Total};
use turevia_locale::fill;
use turevia_messages::Words;
use turevia_theme::{Icon, size};
use turevia_validation::Fault;

use crate::cells::{Cells, Edge, Head, Kind, Line, Roomy};
use crate::choice::{Mark, tick};
use crate::motion::{LINE, Motion, Shape};
use crate::opener::{Opener, line};
use crate::part::{Facts, Part};
use crate::short::Short;
use crate::ui::{Ui, paint};
use crate::wrap::passes;
use crate::{Button, MenuButton, MenuItem, Naming};

/// Bir tuş basışının sütuna kattığı en.\
/// The width one key press adds to a column.
const STEP: f32 = 16.0;

type Heading<'a> = Box<dyn Fn(&'static str) -> String + 'a>;
type DrawCell<'a, Message> = Box<dyn Fn(&'static str, &Row) -> Option<Element<'a, Message>> + 'a>;
type ByRow<'a, Message> = Box<dyn Fn(&str) -> Message + 'a>;
pub(crate) type OnMove<'a, Message> = Rc<dyn Fn(&str, &str) -> Message + 'a>;
type OnChange<'a, Message> = Rc<dyn Fn(Table) -> Message + 'a>;

/// Sütunları sıralanan, gizlenen ve genişliği değişen, satırları seçilen ve sayfalara bölünen
/// tablo. Durumunu uygulama tutar, `on_change` yeni hâlini alır.\
/// A table whose columns are sorted, hidden and resized, and whose rows are chosen and split into
/// pages. The app keeps its state; `on_change` takes the new one.
pub struct TableView<'a, Message> {
    ui: Ui,
    label: String,
    table: Rc<Table>,
    rows: Cow<'a, [Row]>,
    heading: Heading<'a>,
    on_change: OnChange<'a, Message>,
    total: Option<usize>,
    draw: Option<DrawCell<'a, Message>>,
    pickable: bool,
    actions: Vec<(Icon, String, ByRow<'a, Message>)>,
    on_open: Option<ByRow<'a, Message>>,
    on_move: Option<OnMove<'a, Message>>,
    busy: bool,
    empty: Option<String>,
    remote: Option<Link<Message>>,
    tools: Vec<Element<'a, Message>>,
}

/// Sunucudan gelen kayıtların tabloda görünen durumu.\
/// The state of the records from a server, as seen in the table.
struct Link<Message> {
    place: String,
    fault: Option<Fault>,
    grows: bool,
    /// Listenin devamı var mı?\
    /// Is there more of the list?
    more: bool,
    /// Son sayfanın yeri biliniyor mu?\
    /// Is the place of the last page known?
    known: bool,
    on_retry: Message,
    on_more: Message,
}

impl<'a, Message: Clone + 'a> TableView<'a, Message> {
    /// `label` ekran okuyucuda okunan addır, `heading` sütunun başlığını verir.\
    /// `label` is the name read by the screen reader; `heading` gives the heading of a column.
    pub fn new(
        ui: &Ui,
        label: impl Into<String>,
        table: &Table,
        rows: impl Into<Cow<'a, [Row]>>,
        heading: impl Fn(&'static str) -> String + 'a,
        on_change: impl Fn(Table) -> Message + 'a,
    ) -> Self {
        Self {
            ui: *ui,
            label: label.into(),
            table: Rc::new(table.clone()),
            rows: rows.into(),
            heading: Box::new(heading),
            on_change: Rc::new(on_change),
            total: None,
            draw: None,
            pickable: false,
            actions: Vec::new(),
            on_open: None,
            on_move: None,
            busy: false,
            empty: None,
            remote: None,
            tools: Vec::new(),
        }
    }

    /// Kayıtlar sunucudan sayfa sayfa geliyorsa hepsinin sayısı. Verilirse tablo süzmez ve
    /// sıralamaz, verilen kayıtlar açık sayfadır.\
    /// The number of all records, if they come from a server page by page. If it is given, the
    /// table does not filter or sort and the given records are the open page.
    #[must_use]
    pub fn total(mut self, total: usize) -> Self {
        self.total = Some(total);
        self
    }

    /// Kayıtları sunucuda duran tablo; kayıt olarak [`Remote::rows`] verilir. Sayıyı, beklemeyi,
    /// hatayı ve “Daha fazla göster” düğmesini kendisi gösterir. `on_retry` iletisinde
    /// [`Remote::retry`], `on_more` iletisinde [`Remote::load_more`] çağrılır; sorular
    /// [`ask_records`](crate::ask_records) ile gönderilir.\
    /// A table whose records are on a server; [`Remote::rows`] is given as its records. It shows the
    /// number, the waiting, the fault and the “Show more” button itself. [`Remote::retry`] is called at
    /// the `on_retry` message and [`Remote::load_more`] at `on_more`; the queries are sent with
    /// [`ask_records`](crate::ask_records).
    #[must_use]
    pub fn remote(mut self, remote: &Remote, on_retry: Message, on_more: Message) -> Self {
        self.total = Some(remote.count());
        self.busy = remote.is_busy();
        self.remote = Some(Link {
            place: remote.place(&self.table, &self.ui.locale),
            fault: remote.fault().cloned(),
            grows: remote.grows(),
            more: remote.has_more(),
            known: !remote.has_more() || matches!(remote.total(), Total::Exact(_)),
            on_retry,
            on_more,
        });
        self
    }

    /// Rozet gibi, uygulamanın çizdiği hücreler. Sütunun adını ve satırı alır; `None` verirse değer
    /// yazıyla görünür.\
    /// Cells drawn by the app, such as a badge. It takes the name of the column and the row; if it
    /// gives `None`, the value is seen as text.
    #[must_use]
    pub fn draw(
        mut self,
        draw: impl Fn(&'static str, &Row) -> Option<Element<'a, Message>> + 'a,
    ) -> Self {
        self.draw = Some(Box::new(draw));
        self
    }

    /// Satırlar işaretlenerek seçilir.\
    /// Rows are chosen by ticking them.
    #[must_use]
    pub fn pickable(mut self) -> Self {
        self.pickable = true;
        self
    }

    /// Satırın sonunda duran düğme; satırın kısa adını alır.\
    /// A button at the end of a row; it takes the short name of the row.
    #[must_use]
    pub fn action(
        mut self,
        icon: Icon,
        label: impl Into<String>,
        on_press: impl Fn(&str) -> Message + 'a,
    ) -> Self {
        self.actions.push((icon, label.into(), Box::new(on_press)));
        self
    }

    /// Satırın adına basılınca veya satıra çift tıklanınca gönderilecek ileti; satırın kısa adını
    /// alır.\
    /// The message to send when the name of a row is pressed or the row is double-clicked; takes the
    /// short name of the row.
    #[must_use]
    pub fn on_open(mut self, on_open: impl Fn(&str) -> Message + 'a) -> Self {
        self.on_open = Some(Box::new(on_open));
        self
    }

    /// Satırlar taşınabilir. İleti, taşınanın ve yerine geçtiği satırın kısa adını alır.\
    /// Rows can be moved. The message takes the short names of the moved row and of the row whose
    /// place it takes.
    #[must_use]
    pub fn on_move(mut self, on_move: impl Fn(&str, &str) -> Message + 'a) -> Self {
        self.on_move = Some(Rc::new(on_move));
        self
    }

    /// Kayıtlar bekleniyor mu?\
    /// Are the records awaited?
    #[must_use]
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    /// Hiç kayıt yokken görünen yazı.\
    /// The text seen when there is no record at all.
    #[must_use]
    pub fn empty(mut self, text: impl Into<String>) -> Self {
        self.empty = Some(text.into());
        self
    }

    /// Üst şeridin sonuna uygulamanın düğmesini koyar.\
    /// Puts a button of the app at the end of the top bar.
    #[must_use]
    pub fn tool(mut self, tool: impl Into<Element<'a, Message>>) -> Self {
        self.tools.push(tool.into());
        self
    }

    fn change(&self) -> Change<'a, Message> {
        Change {
            table: Rc::clone(&self.table),
            on_change: Rc::clone(&self.on_change),
        }
    }

    fn top(&mut self) -> Element<'a, Message> {
        let ui = self.ui;
        let words = Words::of(&ui.locale);
        let change = self.change();
        let count = i64::try_from(self.table.picked().len()).unwrap_or(i64::MAX);
        let picked: Element<'a, Message> = if self.pickable && count > 0 {
            let told = fill(words.picked, &ui.locale, &[("count", count.into())]);
            let clear = Button::only_icon(&ui, Icon::Close, words.clear);
            let clear = clear.on_press(change.with(Table::clear_picked));
            let written = ui.strong_text(told.clone());
            let status = Part::new(Role::Status, told, written).live();
            ui.row(vec![status.into(), clear.into()]).into()
        } else {
            Space::new().height(size::BUTTON).into()
        };
        let names = |ids: Vec<&'static str>| -> Rc<[(&'static str, String)]> {
            ids.into_iter().map(|id| (id, (self.heading)(id))).collect()
        };
        let all = names(self.table.columns().map(Column::id).collect());
        let sortable = self.table.columns().filter(|column| column.is_sortable());
        let sortable = names(sortable.map(Column::id).collect());
        let columns = change.clone();
        let mut tools: Vec<Element<'a, Message>> = vec![
            Opener::new(&ui, Some(Icon::Columns), words.columns, move || {
                column_menu(&ui, &all, &columns)
            })
            .into(),
        ];
        if !sortable.is_empty() {
            let menu = Opener::new(&ui, Some(Icon::Sort), words.sort, move || {
                sort_menu(&ui, &sortable, &change)
            });
            tools.push(menu.into());
        }
        tools.append(&mut self.tools);
        let tools = ui.row(tools).wrap().spacing(size::GAP / 2.0);
        let bar = ui.row(vec![picked, tools.into()]).apart();
        container(bar).padding([size::GAP, size::GAP * 2.0]).into()
    }

    fn head(&self, column: Column) -> Head<'a, Message> {
        let (ui, id) = (&self.ui, column.id());
        let words = Words::of(&ui.locale);
        let accent = ui.colors().accent;
        let label = (self.heading)(id);
        let end = column.kind().is_number();
        let order = self.table.order(id);
        let written = Short::new(ui, label.clone()).strong().color(accent);
        let written = if end { written.at_end() } else { written };
        let content = if column.is_sortable() {
            let mut items = vec![written.into()];
            items.extend(sort_mark(ui, &self.table, id));
            let change = self.change();
            let act = move |add: bool| change.with(move |table| table.press_heading(id, add));
            let keys = act.clone();
            let row = container(ui.row(items).spacing(size::GAP / 2.0)).center_y(size::BUTTON);
            let press = Press::new(row, act.clone());
            Part::new(Role::Button, label.clone(), press)
                .keys(ui, move |key| {
                    matches!(key, Named::Enter | Named::Space).then(|| keys(false))
                })
                .on_press(act(false))
                .id(Id::from(format!("table-head-{id}")))
                .into()
        } else {
            written.into()
        };
        let now = Rc::new(Cell::new(0.0));
        let change = self.change();
        let on_width: Rc<dyn Fn(Option<f32>) -> Message + 'a> = Rc::new(move |width| {
            let width = width.map(|width| width.round() as u32);
            change.with(move |table| table.set_width(id, width))
        });
        let (rtl, last, resize) = (ui.rtl(), Rc::clone(&now), Rc::clone(&on_width));
        let name = fill(
            words.column_width,
            &ui.locale,
            &[("name", label.as_str().into())],
        );
        let mut edge = Part::new(Role::Splitter, name, Space::new().width(Length::Fill));
        edge.facts.value = self.table.width(id).map(|width| width.to_string());
        let edge = edge
            .keys(ui, move |key| {
                let by = match key {
                    Named::ArrowRight if rtl => -STEP,
                    Named::ArrowLeft if rtl => STEP,
                    Named::ArrowRight => STEP,
                    Named::ArrowLeft => -STEP,
                    Named::Enter => return Some(resize(None)),
                    _ => return None,
                };
                Some(resize(Some((last.get() + by).max(64.0))))
            })
            .id(Id::from(format!("table-edge-{id}")));
        let mut facts = Facts {
            role: Role::ColumnHeader,
            name: label,
            sort: order.map(|order| match order {
                Order::Up => SortDirection::Ascending,
                Order::Down => SortDirection::Descending,
            }),
            ..Facts::default()
        };
        facts.tell_state(ui);
        Head {
            kind: Kind::Data {
                width: self.table.width(id).map(|width| width as f32),
                end,
            },
            facts,
            content,
            edge: Some(Edge {
                content: edge.into(),
                now,
                on_width,
            }),
        }
    }

    fn narrow(&self, content: Element<'a, Message>) -> Head<'a, Message> {
        Head {
            kind: Kind::Narrow,
            facts: Facts {
                role: Role::Cell,
                ..Facts::default()
            },
            content,
            edge: None,
        }
    }

    /// Bütün sayfayı seçen kutu.\
    /// The box that chooses the whole page.
    fn page_tick(&self, open: &Rc<[String]>) -> Element<'a, Message> {
        let ui = &self.ui;
        let label = Words::of(&ui.locale).pick_page;
        let ids: Vec<&str> = open.iter().map(String::as_str).collect();
        let state = self.table.is_page_picked(&ids);
        let mark = match state {
            None => ui.mark(Mark::Some, true, false),
            Some(on) => ui.mark(Mark::Tick, on, false),
        };
        let (change, open) = (self.change(), Rc::clone(open));
        let act = change.with(move |table| {
            table.pick_page(&open.iter().map(String::as_str).collect::<Vec<_>>());
        });
        let press = act.clone();
        let drawn = Press::new(container(mark).center(size::BUTTON), move |_| press.clone());
        let naming = Naming::new(label);
        let mut part = tick(
            ui,
            &naming,
            Role::CheckBox,
            state == Some(true),
            drawn.into(),
            Some(act),
        );
        part.facts.mixed = state.is_none();
        part.id(Id::new("table-pick-page")).into()
    }

    fn line(&self, row: &Row, at: usize, open: &Rc<[String]>) -> Line<'a, Message> {
        let ui = &self.ui;
        let words = Words::of(&ui.locale);
        let id = row.id.clone();
        let picked = self.table.is_picked(&id);
        let first = self.table.columns().next();
        let name = first
            .zip(row.cells.first())
            .map(|(column, cell)| cell.format(column.kind(), &ui.locale))
            .unwrap_or_default();
        let named = |pattern| fill(pattern, &ui.locale, &[("name", name.as_str().into())]);
        let mut cells: Vec<Element<'a, Message>> = Vec::new();
        if let Some(on_move) = &self.on_move {
            let place = |at: Option<usize>| at.and_then(|at| open.get(at));
            let up = place(at.checked_sub(1)).map(|to| on_move(&id, to));
            let down = place(at.checked_add(1)).map(|to| on_move(&id, to));
            let moves = self.can_move();
            let muted = paint(ui.colors().muted).scale_alpha(if moves { 1.0 } else { 0.4 });
            let icon = container(ui.painted_icon(Icon::Grip, muted)).padding(size::GAP / 4.0);
            let mut grip = Part::new(Role::Button, named(words.move_row), icon);
            grip.facts.disabled = !moves;
            if moves {
                grip = grip.keys(ui, move |key| match key {
                    Named::ArrowUp => up.clone(),
                    Named::ArrowDown => down.clone(),
                    _ => None,
                });
            }
            cells.push(grip.id(Id::from(format!("table-grip-{id}"))).into());
        }
        if self.pickable {
            let (change, open, own) = (self.change(), Rc::clone(open), id.clone());
            let act = move |range: bool| {
                let (open, own) = (Rc::clone(&open), own.clone());
                change.with(move |table| {
                    let open: Vec<&str> = open.iter().map(String::as_str).collect();
                    table.pick(&own, range, &open);
                })
            };
            let message = act(false);
            let mark = container(ui.mark(Mark::Tick, picked, false)).center(size::BUTTON);
            let drawn = Press::new(mark, act);
            let naming = Naming::new(named(words.pick_row));
            let part = tick(
                ui,
                &naming,
                Role::CheckBox,
                picked,
                drawn.into(),
                Some(message),
            );
            cells.push(part.id(Id::from(format!("table-pick-{id}"))).into());
        }
        for (at, column) in self.table.visible() {
            let own = self
                .draw
                .as_ref()
                .and_then(|draw| draw(column.id(), row))
                .unwrap_or_else(|| self.written(row, at, column, picked));
            let on_open = self.on_open.as_ref().filter(|_| at == 0);
            cells.push(match on_open {
                Some(on_open) => self.opening(&name, own, on_open(&id), &id),
                None => own,
            });
        }
        if !self.actions.is_empty() {
            let buttons = self.actions.iter().map(|(icon, label, on_press)| {
                let label = format!("{label}: {name}");
                let button = Button::only_icon(ui, *icon, label.clone()).on_press(on_press(&id));
                button
                    .id(Id::from(format!("table-act-{label}-{id}")))
                    .into()
            });
            cells.push(ui.row(buttons.collect()).spacing(0).into());
        }
        Line {
            on_open: self.on_open.as_ref().map(|on_open| on_open(&id)),
            key: id,
            picked,
            cells,
        }
    }

    /// Değeri yazıyla gösteren hücre.\
    /// A cell that shows the value as text.
    fn written(&self, row: &Row, at: usize, column: &Column, picked: bool) -> Element<'a, Message> {
        let cell = row.cells.get(at).unwrap_or(&Value::Empty);
        let mut text = cell.format(column.kind(), &self.ui.locale);
        if text.is_empty() {
            "-".clone_into(&mut text);
        }
        let mut short = Short::new(&self.ui, text);
        if column.kind().is_number() {
            short = short.at_end();
        }
        if at == 0 && picked {
            short = short.strong();
        }
        short.into()
    }

    /// Satırı açan düğme.\
    /// The button that opens the row.
    fn opening(
        &self,
        name: &str,
        content: Element<'a, Message>,
        message: Message,
        id: &str,
    ) -> Element<'a, Message> {
        let press = message.clone();
        let content = container(content).center_y(size::BUTTON);
        let drawn = Press::new(content, move |_| press.clone());
        let keys = message.clone();
        Part::new(Role::Button, name, drawn)
            .keys(&self.ui, move |key| {
                matches!(key, Named::Enter | Named::Space).then(|| keys.clone())
            })
            .on_press(message)
            .id(Id::from(format!("table-open-{id}")))
            .into()
    }

    /// Sıralı tabloda satırın yeri sıralamadan gelir; taşınmaz.\
    /// In a sorted table the place of a row comes from the sorting; it is not moved.
    fn can_move(&self) -> bool {
        self.on_move.is_some() && self.table.query().sort.is_empty()
    }

    fn nothing(&self) -> Element<'a, Message> {
        let ui = &self.ui;
        let words = Words::of(&ui.locale);
        if self.busy {
            let rows = container(ui.skeleton(5)).padding(size::GAP * 2.0);
            return rows.into();
        }
        let clear = self.table.is_filtered().then(|| {
            let clear = Button::new(ui, words.clear);
            let message = self.change().with(Table::clear_filters);
            clear.on_press(message).into()
        });
        let title = match &self.empty {
            Some(empty) if clear.is_none() => empty,
            None if clear.is_none() => words.no_records,
            _ => words.no_results,
        };
        ui.empty(Some(Icon::Search), title, "", clear)
    }

    fn pages(&self, total: usize) -> Element<'a, Message> {
        let ui = &self.ui;
        let words = Words::of(&ui.locale);
        let change = self.change();
        let write = |number: usize| {
            let number = i64::try_from(number).unwrap_or(i64::MAX);
            ui.locale.numbers.format(number, 0)
        };
        let table = &self.table;
        let place = match &self.remote {
            Some(link) => link.place.clone(),
            None => Total::Exact(total).place(&table.range(total), &ui.locale),
        };
        let grows = self.remote.as_ref().is_some_and(|link| link.grows);
        let mut start: Vec<Element<'a, Message>> = Vec::new();
        if table.sizes().len() > 1 && !grows {
            let items = table.sizes().iter().map(|&one| {
                MenuItem::new(write(one))
                    .checked(one == table.size())
                    .on_press(change.with(move |table| table.set_size(one)))
            });
            let own = write(table.size());
            let told = format!("{}: {own}", words.rows_per_page);
            start.push(ui.muted(words.rows_per_page).into());
            start.push(MenuButton::new(ui, own, items.collect()).told(told).into());
        }
        let (page, last) = (table.page(total), table.pages(total) - 1);
        let turn = |icon, label, to: usize, stuck: bool| -> Element<'a, Message> {
            let button = Button::only_icon(ui, icon, label);
            if stuck || self.busy {
                button.into()
            } else {
                let message = change.with(move |table| table.open_page(to));
                button.on_press(message).into()
            }
        };
        let (at_first, at_last) = (page == 0, page == last);
        let known = self.remote.as_ref().is_none_or(|link| link.known);
        let before = page.saturating_sub(1);
        let buttons = ui.row(vec![
            turn(Icon::First, words.first_page, 0, at_first),
            turn(Icon::ChevronStart, words.previous_page, before, at_first),
            turn(Icon::ChevronEnd, words.next_page, page + 1, at_last),
            turn(Icon::Last, words.last_page, last, at_last || !known),
        ]);
        let told = Part::new(Role::Status, place.clone(), ui.muted(place)).live();
        let mut end = vec![told.into()];
        match &self.remote {
            Some(link) if link.grows => {
                if link.more {
                    let more = Button::new(ui, words.show_more).busy(self.busy);
                    end.push(more.on_press(link.on_more.clone()).into());
                }
            }
            _ => end.push(buttons.spacing(0).into()),
        }
        let end = ui.row(end);
        let bar = ui.row(vec![ui.row(start).into(), end.into()]).apart();
        container(bar).padding([size::GAP, size::GAP * 2.0]).into()
    }

    fn grid(&self, open: &[Row]) -> Element<'a, Message> {
        let ui = &self.ui;
        let ids: Rc<[String]> = open.iter().map(|row| row.id.clone()).collect();
        let blank = || Space::new().into();
        let mut heads = Vec::new();
        heads.extend(self.on_move.as_ref().map(|_| self.narrow(blank())));
        if self.pickable {
            heads.push(self.narrow(self.page_tick(&ids)));
        }
        heads.extend(self.table.visible().map(|(_, column)| self.head(*column)));
        if !self.actions.is_empty() {
            heads.push(self.narrow(blank()));
        }
        let rows = open.iter().enumerate();
        let grid = Cells {
            ui: *ui,
            heads,
            lines: rows.map(|(at, row)| self.line(row, at, &ids)).collect(),
            on_move: self.on_move.clone().filter(|_| self.can_move()),
            actions: !self.actions.is_empty(),
        };
        grid.into()
    }
}

impl<'a, Message: Clone + 'a> From<TableView<'a, Message>> for Element<'a, Message> {
    fn from(mut own: TableView<'a, Message>) -> Self {
        let ui = own.ui;
        let (open, total) = match own.total {
            Some(total) => (own.rows.to_vec(), total),
            None => {
                let found = own.table.found(&own.rows, &ui.locale);
                let range = own.table.range(found.len());
                let open = found[range].iter().map(|&at| own.rows[at].clone());
                (open.collect(), found.len())
            }
        };
        let top = own.top();
        let waits = own.busy && !open.is_empty();
        let accent = paint(ui.colors().accent);
        let wait: Element<'a, Message> = if waits {
            let line = Shape::Slide(accent, iced::Color::TRANSPARENT);
            Element::new(Motion::new(line, ui.still))
        } else {
            Space::new().height(LINE).into()
        };
        let pages = own.pages(total);
        let fault = own.remote.as_ref().and_then(|link| {
            let fault = link.fault.as_ref()?;
            Some(ui.fault(fault, None, Some(link.on_retry.clone())))
        });
        let below = fault.or_else(|| open.is_empty().then(|| own.nothing()));
        let area = ui.wide_scroll(own.grid(&open)).width(Length::Fill);
        let table = Part::new(Role::Table, own.label.clone(), Roomy(area.into()));
        let mut parts: Vec<Element<'a, Message>> =
            vec![top, wait, ui.separator(), table.into(), ui.separator()];
        if let Some(below) = below {
            parts.push(below);
            parts.push(ui.separator());
        }
        parts.push(pages);
        framed(&ui, parts)
    }
}

/// Tablonun kartı: içindekiler üst üste, aralıksız durur.\
/// The card of a table: what is inside stands one under the other without a gap.
pub(crate) fn framed<'a, Message: 'a>(
    ui: &Ui,
    parts: Vec<Element<'a, Message>>,
) -> Element<'a, Message> {
    let colors = *ui.colors();
    container(ui.column(parts).spacing(0))
        .width(Length::Fill)
        .padding(1)
        .style(move |_| {
            container::background(paint(colors.surface)).border(Border {
                color: paint(colors.line),
                width: 1.0,
                radius: size::PANEL_RADIUS.into(),
            })
        })
        .into()
}

/// Tablonun yeni hâlini kurup iletiye çevirir.\
/// Builds the new state of the table and turns it into a message.
#[derive(Clone)]
pub(crate) struct Change<'a, Message> {
    pub table: Rc<Table>,
    pub on_change: OnChange<'a, Message>,
}

impl<Message> Change<'_, Message> {
    pub(crate) fn with(&self, act: impl FnOnce(&mut Table)) -> Message {
        let mut table = (*self.table).clone();
        act(&mut table);
        (self.on_change)(table)
    }
}

/// Sıralamanın yönü ve önceliği.\
/// The direction and the priority of sorting.
fn sort_mark<'a, Message: 'a>(ui: &Ui, table: &Table, id: &str) -> Vec<Element<'a, Message>> {
    let accent = ui.colors().accent;
    let Some(order) = table.order(id) else {
        return Vec::new();
    };
    let icon = match order {
        Order::Up => Icon::ArrowUp,
        Order::Down => Icon::ArrowDown,
    };
    let mut items = vec![ui.sized_icon(icon, paint(accent), 16.0)];
    let rank = table.rank(id).and_then(|rank| i64::try_from(rank).ok());
    items.extend(rank.map(|rank| {
        let rank = ui.locale.numbers.format(rank, 0);
        let rank = ui.text(rank).size(size::SMALL_TEXT).color(paint(accent));
        rank.into()
    }));
    items
}

type Names = Rc<[(&'static str, String)]>;

/// Sütunları gizleme ve sıralarını değiştirme.\
/// Hiding the columns and changing their order.
fn column_menu<'a, Message: Clone + 'a>(
    ui: &Ui,
    names: &Names,
    change: &Change<'a, Message>,
) -> Element<'a, Message> {
    let words = Words::of(&ui.locale);
    let first = [("name", names[0].1.as_str().into())];
    let note = fill(words.always_shown, &ui.locale, &first);
    let mut rows: Vec<Element<'a, Message>> = vec![
        ui.strong_text(words.columns).into(),
        ui.filling(ui.flowing(&note, ui.colors().muted)),
    ];
    for (at, (id, name)) in names.iter().enumerate().skip(1) {
        let id = *id;
        let on = change.table.is_visible(id);
        let message = change.with(|table| table.show_column(id, !on));
        let content = ui.row(vec![
            ui.mark(Mark::Tick, on, false),
            Short::new(ui, name.clone()).into(),
        ]);
        let drawn = plain(container(content).center_y(size::BUTTON), message.clone());
        let naming = Naming::new(name.clone());
        let part = tick(ui, &naming, Role::CheckBox, on, drawn, Some(message));
        let shift = |icon, word: &str, by: isize, stuck: bool| -> Element<'a, Message> {
            let button = Button::only_icon(ui, icon, format!("{name}: {word}"));
            // Yeri değişen sütunun düğmesi odağını korur.
            // The button of a column whose place changes keeps its focus.
            let button = button.id(Id::from(format!("table-shift-{id}-{by}")));
            if stuck {
                button.into()
            } else {
                button
                    .on_press(change.with(|table| table.move_column(id, by)))
                    .into()
            }
        };
        let up = shift(Icon::ChevronUp, words.move_up, -1, at == 1);
        let last = at + 1 == names.len();
        let down = shift(Icon::ChevronDown, words.move_down, 1, last);
        let part = part.id(Id::from(format!("table-show-{id}")));
        rows.push(ui.row(vec![part.into(), up, down]).spacing(0).into());
    }
    ui.column(rows).spacing(0).into()
}

/// Birden çok sütuna göre sıralama.\
/// Sorting by more than one column.
fn sort_menu<'a, Message: Clone + 'a>(
    ui: &Ui,
    names: &Names,
    change: &Change<'a, Message>,
) -> Element<'a, Message> {
    let title = ui.strong_text(Words::of(&ui.locale).sort);
    let mut rows: Vec<Element<'a, Message>> = vec![title.into()];
    for (id, name) in names.iter() {
        let message = change.with(|table| table.press_heading(id, true));
        let mark = sort_mark(ui, &change.table, id);
        let mut row = line(ui, name.clone(), mark, message);
        row.facts.checked = Some(change.table.order(id).is_some());
        rows.push(row.into());
    }
    ui.column(rows).spacing(0).into()
}

/// Kendi görünüşü olmayan, satırı kaplayan düğme.\
/// A button that has no look of its own and takes the whole row.
fn plain<'a, Message: Clone + 'a>(
    content: impl Into<Element<'a, Message>>,
    message: Message,
) -> Element<'a, Message> {
    let button = button(content).padding(0).width(Length::Fill);
    let button = button.on_press(message);
    button.style(|_, _| button::Style::default()).into()
}

/// Basıldığında Shift tuşunun basılı olup olmadığını da bildiren alan.\
/// An area that also tells whether the Shift key was held when it was pressed.
struct Press<'a, Message> {
    content: Element<'a, Message>,
    act: Box<dyn Fn(bool) -> Message + 'a>,
}

impl<'a, Message> Press<'a, Message> {
    fn new(content: impl Into<Element<'a, Message>>, act: impl Fn(bool) -> Message + 'a) -> Self {
        Self {
            content: content.into(),
            act: Box::new(act),
        }
    }
}

#[derive(Default)]
struct Held {
    pressed: bool,
    shift: bool,
}

impl<Message> Widget<Message, Theme, iced::Renderer> for Press<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<Held>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(Held::default())
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let state: &mut Held = tree.state.downcast_mut();
        let over = cursor.is_over(layout.bounds()) && cursor.is_over(*viewport);
        match event {
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
                state.shift = modifiers.shift();
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerPressed { .. })
                if over =>
            {
                state.pressed = true;
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left))
            | Event::Touch(touch::Event::FingerLifted { .. }) => {
                if std::mem::take(&mut state.pressed) && over {
                    shell.publish((self.act)(state.shift));
                    shell.capture_event();
                }
            }
            Event::Touch(touch::Event::FingerLost { .. }) => state.pressed = false,
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        if cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::None
        }
    }

    passes!(content: children size layout operate draw overlay);
}

impl<'a, Message: 'a> From<Press<'a, Message>> for Element<'a, Message> {
    fn from(own: Press<'a, Message>) -> Self {
        Element::new(own)
    }
}
