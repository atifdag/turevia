//! Tablonun ve filtre çubuğunun klavye, fare ve ekran okuyucuyla davranışı.
//! How the table and the filter bar behave with a keyboard, a mouse and a screen reader.

mod common;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use accesskit::{SortDirection, Toggled, TreeUpdate};
use common::{Screen, find, focused, screen, ui};
use iced::keyboard::{self, Modifiers, key::Named};
use iced::{Element, Event, Point, mouse, window};
use turevia_data::{Cell, Column, Filter, Order, Row, Table};
use turevia_desktop::{FilterBar, Role, TableView};
use turevia_locale::Locale;

/// Tablonun durumunu tutan küçük uygulama.
/// A small app that keeps the state of the table.
struct App {
    screen: Screen,
    locale: Locale,
    table: Table,
    rows: Vec<Row>,
    bar: bool,
    told: Rc<RefCell<Vec<Told>>>,
}

#[derive(Debug, Clone, PartialEq)]
enum Told {
    Table(Box<Table>),
    Move(String, String),
    Open(String),
}

impl App {
    fn new(locale: Locale) -> Self {
        let row = |id: &str, name: &str, orders: i64| {
            Row::new(id, [Cell::from(name), Cell::from(orders)])
        };
        Self {
            screen: screen(),
            locale,
            table: Table::new([Column::text("name"), Column::number("orders", 0).filtered()]),
            rows: vec![row("a", "Ada", 3), row("b", "Berk", 1), row("c", "Can", 2)],
            bar: false,
            told: Rc::default(),
        }
    }

    fn view<'a>(&self) -> Element<'a, u8> {
        self.told.borrow_mut().clear();
        let tell = |told: &Rc<RefCell<Vec<Told>>>| {
            let told = Rc::clone(told);
            move |one| {
                told.borrow_mut().push(one);
                u8::try_from(told.borrow().len() - 1).expect("ileti sayısı")
            }
        };
        let (change, bar) = (tell(&self.told), tell(&self.told));
        let (moved, open) = (tell(&self.told), tell(&self.told));
        let (ui, heading) = (ui(self.locale), |id: &str| id.to_owned());
        let table = TableView::new(
            &ui,
            "Müşteriler",
            &self.table,
            self.rows.clone(),
            heading,
            move |table| change(Told::Table(Box::new(table))),
        )
        .pickable()
        .on_open(move |id| open(Told::Open(id.to_owned())))
        .on_move(move |id, to| moved(Told::Move(id.to_owned(), to.to_owned())));
        if self.bar {
            let change = move |table| bar(Told::Table(Box::new(table)));
            let bar = FilterBar::new(&ui, &self.table, heading, change);
            return ui.column(vec![bar.into(), table.into()]).into();
        }
        table.into()
    }

    /// Olayı gönderir, gelen iletileri uygulamaya işler.
    /// Sends the event and works the messages into the app.
    fn after(&mut self, messages: &[u8]) -> Vec<Told> {
        let told: Vec<_> = {
            let all = self.told.borrow();
            let one = |at: &u8| all[usize::from(*at)].clone();
            messages.iter().map(one).collect()
        };
        for one in &told {
            match one {
                Told::Table(table) => self.table = (**table).clone(),
                Told::Move(id, to) => {
                    let place = |id: &str| self.rows.iter().position(|row| row.id == id).unwrap();
                    let (from, to) = (place(id), place(to));
                    let row = self.rows.remove(from);
                    self.rows.insert(to, row);
                }
                Told::Open(_) => {}
            }
        }
        told
    }

    fn key(&mut self, key: Named) -> Vec<Told> {
        let messages = self.screen.key(self.view(), key);
        self.after(&messages)
    }

    fn at(&mut self, event: mouse::Event, place: Point) -> Vec<Told> {
        let messages = self.screen.at(self.view(), Event::Mouse(event), place);
        self.after(&messages)
    }

    fn click(&mut self, place: Point) -> Vec<Told> {
        self.at(mouse::Event::CursorMoved { position: place }, place);
        let left = mouse::Button::Left;
        let mut told = self.at(mouse::Event::ButtonPressed(left), place);
        told.extend(self.at(mouse::Event::ButtonReleased(left), place));
        told
    }

    fn shift(&mut self, held: bool) {
        let keys = if held {
            Modifiers::SHIFT
        } else {
            Modifiers::empty()
        };
        let event = Event::Keyboard(keyboard::Event::ModifiersChanged(keys));
        self.screen.send(self.view(), event);
    }

    fn redraw(&mut self) {
        let event = Event::Window(window::Event::RedrawRequested(Instant::now()));
        self.screen.send(self.view(), event);
    }

    fn read(&mut self) -> TreeUpdate {
        self.screen.read(self.view())
    }

    /// Adı verilen öğeye Tab ile gider.
    /// Goes to the item with the given name with Tab.
    fn go(&mut self, name: &str) {
        for _ in 0..40 {
            if focused(&self.read()) == name {
                return;
            }
            self.screen.tab(self.view());
        }
        panic!("{name} odağı almadı");
    }

    /// Adı ve türü verilen öğenin ortası.
    /// The middle of the item with the given name and role.
    fn middle(&mut self, role: Role, name: &str) -> Point {
        let tree = self.read();
        let mut nodes = tree.nodes.iter();
        let found = nodes.find(|(_, node)| node.role() == role && node.label() == Some(name));
        let place = found.and_then(|(_, node)| node.bounds()).expect("yer");
        let middle = |from: f64, to: f64| f64::midpoint(from, to) as f32;
        Point::new(middle(place.x0, place.x1), middle(place.y0, place.y1))
    }
}

/// Neyi: başlığa basınca sıralama, Shift ile ikinci sütunun eklenmesi ve yönün ekran okuyucuya
/// söylenmesi. Niçin: Shift görülmezse ikinci basış ilk sıralamayı siler. Nasıl: bir başlığa düz,
/// ötekine Shift basılıyken tıklanır.
/// What: sorting when a heading is pressed, a second column being added with Shift, and the
/// direction being told to the screen reader. Why: if Shift is missed the second press wipes the
/// first sorting. How: one heading is clicked plainly, the other while Shift is held.
#[test]
fn a_heading_sorts_and_shift_adds_another() {
    let mut app = App::new(Locale::TURKISH);
    let place = app.middle(Role::Button, "orders");
    app.click(place);
    assert_eq!(app.table.query().sort, [("orders", Order::Up)]);
    let tree = app.read();
    let mut heads = tree.nodes.iter().map(|(_, node)| node);
    let head =
        heads.find(|node| node.role() == Role::ColumnHeader && node.label() == Some("orders"));
    let sorted = head.and_then(accesskit::Node::sort_direction);
    assert_eq!(sorted, Some(SortDirection::Ascending));

    app.shift(true);
    let place = app.middle(Role::Button, "name");
    app.click(place);
    let both = [("orders", Order::Up), ("name", Order::Up)];
    assert_eq!(app.table.query().sort, both);
}

/// Neyi: Shift ile aralık seçimi ve sayfa kutusunun yarım hâli. Niçin: aralık çalışmazsa uzun
/// listede her satıra ayrı basmak gerekir; yarım seçim okunmazsa görmeyen kişi hepsini seçili
/// sanır. Nasıl: ilk satır, sonra Shift ile sonuncusu tıklanır; ardından biri bırakılır.
/// What: choosing a range with Shift and the half state of the page box. Why: without the range
/// every row of a long list has to be pressed; if the half choice is not read, someone who cannot
/// see thinks all are chosen. How: the first row is clicked, then the last with Shift; then one is
/// let go.
#[test]
fn shift_picks_a_range_and_the_page_box_tells_a_part() {
    let mut app = App::new(Locale::TURKISH);
    let words = turevia_messages::Words::of(&Locale::TURKISH);
    let place = app.middle(Role::CheckBox, "Seç: Ada");
    app.click(place);
    assert_eq!(app.table.picked().len(), 1);
    let (_, page) = find(&app.read(), words.pick_page).clone();
    assert_eq!(page.toggled(), Some(Toggled::Mixed));

    app.shift(true);
    let place = app.middle(Role::CheckBox, "Seç: Can");
    app.click(place);
    assert_eq!(app.table.picked().len(), 3);
    let (_, page) = find(&app.read(), words.pick_page).clone();
    assert_eq!(page.toggled(), Some(Toggled::True));
}

/// Neyi: sütunun eninin okla, sürükleyerek ve Enter ile değişmesi. Niçin: Arapçada sütunun sonu
/// soldadır; ters çalışan tutamaç sütunu büyüteceğine küçültür. Nasıl: iki dilde aynı iş yapılır,
/// enin aynı yönde değiştiğine bakılır.
/// What: the width of a column changing with an arrow, by dragging and with Enter. Why: in Arabic
/// the end of a column is on the left; a handle that works the other way round shrinks the column
/// instead of widening it. How: the same is done in two languages and the width must change the same
/// way.
#[test]
fn a_column_is_resized_in_the_reading_direction() {
    for (locale, wider, by) in [
        (Locale::TURKISH, Named::ArrowRight, 40.0),
        (Locale::ARABIC, Named::ArrowLeft, -40.0),
    ] {
        let mut app = App::new(locale);
        let words = turevia_messages::Words::of(&locale);
        let values = [("name", "name".into())];
        let handle = turevia_locale::fill(words.column_width, &locale, &values);
        app.go(&handle);
        app.key(wider);
        let first = app.table.width("name").expect("en");
        app.key(wider);
        assert_eq!(app.table.width("name"), Some(first + 16));

        let place = app.middle(Role::Splitter, &handle);
        app.at(mouse::Event::CursorMoved { position: place }, place);
        app.at(mouse::Event::ButtonPressed(mouse::Button::Left), place);
        let there = Point::new(place.x + by, place.y + 90.0);
        app.at(mouse::Event::CursorMoved { position: there }, there);
        app.at(mouse::Event::ButtonReleased(mouse::Button::Left), there);
        assert_eq!(app.table.width("name"), Some(first + 56));

        app.go(&handle);
        app.key(Named::Enter);
        assert_eq!(app.table.width("name"), None);
    }
}

/// Neyi: satırın okla ve fareyle taşınması, sıralıyken taşınmaması. Niçin: yeri değişen satır
/// odağını yitirirse ikinci basış başka satırı taşır; sıralı tabloda taşınan satır geri döner.
/// Nasıl: satır iki kez aşağı yürütülür, sonra fareyle başa çekilir, ardından tablo sıralanır.
/// What: moving a row with an arrow and with the mouse, and not while sorted. Why: if a row whose
/// place changes loses the focus the second press moves another row; a row moved in a sorted table
/// goes back. How: a row is walked down twice, dragged to the top with the mouse, then the table is
/// sorted.
#[test]
fn a_moved_row_keeps_the_focus() {
    let mut app = App::new(Locale::TURKISH);
    let words = turevia_messages::Words::of(&Locale::TURKISH);
    let name = [("name", "Ada".into())];
    let grip = turevia_locale::fill(words.move_row, &Locale::TURKISH, &name);
    app.go(&grip);
    app.key(Named::ArrowDown);
    app.key(Named::ArrowDown);
    let order = |app: &App| {
        app.rows
            .iter()
            .map(|row| row.id.clone())
            .collect::<String>()
    };
    assert_eq!(order(&app), "bca");
    assert_eq!(focused(&app.read()), grip);

    let place = app.middle(Role::Button, &grip);
    app.at(mouse::Event::CursorMoved { position: place }, place);
    app.at(mouse::Event::ButtonPressed(mouse::Button::Left), place);
    let there = Point::new(place.x, place.y - 90.0);
    app.at(mouse::Event::CursorMoved { position: there }, there);
    app.at(mouse::Event::ButtonReleased(mouse::Button::Left), there);
    assert_eq!(order(&app), "abc");

    app.table.press_heading("orders", false);
    assert!(find(&app.read(), &grip).1.is_disabled());
}

/// Neyi: menüden eklenen filtrenin penceresi ve yazılan sınırın listeyi süzmesi. Niçin: pencere
/// açık gelmezse veya odak onda değilse klavyeyle gelen kişi yeni filtreyi aramak zorunda kalır.
/// Nasıl: filtre menüden eklenir, odağa ve yazılan sayıdan sonra kalan satırlara bakılır; Esc ile
/// pencere kapanır.
/// What: the window of a filter added from the menu and the typed limit narrowing the list. Why: if
/// the window does not come open or the focus is not in it, someone using a keyboard has to look for
/// the new filter. How: a filter is added from the menu, then the focus and the rows left after a
/// typed number are checked; Esc closes the window.
#[test]
fn a_new_filter_opens_and_narrows_the_list() {
    let mut app = App::new(Locale::TURKISH);
    app.bar = true;
    let words = turevia_messages::Words::of(&Locale::TURKISH);
    app.go(words.add_filter);
    app.key(Named::Enter);
    app.redraw();
    app.key(Named::Enter);
    assert_eq!(app.table.filters().len(), 1);
    app.redraw();
    app.redraw();
    let tree = app.read();
    let node = tree.nodes.iter().find(|(id, _)| *id == tree.focus).unwrap();
    assert_eq!(
        (node.1.role(), focused(&tree).as_str()),
        (Role::Dialog, "orders")
    );

    app.screen.tab(app.view());
    assert_eq!(focused(&app.read()), words.at_least);
    let typed =
        iced_test::simulator::press_key(keyboard::Key::Character("2".into()), Some("2".into()));
    let messages = app.screen.send(app.view(), typed);
    app.after(&messages);
    assert_eq!(
        app.table.filter("orders"),
        Some(&Filter::Between(Some(2), None))
    );
    let tree = app.read();
    assert!(
        tree.nodes
            .iter()
            .all(|(_, node)| node.value() != Some("Berk"))
    );

    app.key(Named::Escape);
    app.redraw();
    assert_eq!(focused(&app.read()), "orders: ≥ 2");
}
