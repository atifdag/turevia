//! Hesap tablosunun klavye, fare ve ekran okuyucuyla davranışı.
//! How the sheet behaves with a keyboard, a mouse and a screen reader.

mod common;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use accesskit::{Node, TreeUpdate};
use common::{Screen, find, focused, screen, ui};
use iced::keyboard::key::Named;
use iced::keyboard::{self, Key, Location, Modifiers, key};
use iced::{Element, Event, Point, mouse, window};
use turevia_data::{Cell, Row, Sheet, SheetChanges, SheetColumn, SheetKind};
use turevia_desktop::{Role, SheetView};
use turevia_locale::{Date, Locale};
use turevia_validation::{DateRule, NumberRule, TextRule};

/// Tablonun durumunu tutan ve kaydedilenleri biriktiren küçük uygulama.
/// A small app that keeps the state of the sheet and collects what is saved.
struct App {
    screen: Screen,
    locale: Locale,
    sheet: Sheet,
    saved: Vec<SheetChanges>,
    told: Rc<RefCell<Vec<Told>>>,
}

#[derive(Clone)]
enum Told {
    Sheet(Box<Sheet>),
    Save(SheetChanges),
}

impl App {
    fn new(locale: Locale) -> Self {
        let units = [("piece", "Adet"), ("box", "Kutu")];
        let units = units.map(|(id, label)| (id.to_owned(), label.to_owned()));
        let columns = [
            SheetColumn::new("name", SheetKind::Text(TextRule::new())).required(),
            SheetColumn::new("stock", SheetKind::Number(NumberRule::new(0))),
            SheetColumn::new("unit", SheetKind::Choice(units.to_vec())),
            SheetColumn::new("sold", SheetKind::Switch),
            SheetColumn::new("since", SheetKind::Date(DateRule::new())),
        ];
        let row = |id: &str, name: &str, stock: i64| Row::new(id, [name.into(), stock.into()]);
        let rows = [row("1", "Çay", 5), row("2", "Tepsi", 8)];
        let mut screen = screen();
        screen.size.width = 900.0;
        Self {
            screen,
            locale,
            sheet: Sheet::new(columns, rows).growing(),
            saved: Vec::new(),
            told: Rc::default(),
        }
    }

    fn view<'a>(&self) -> Element<'a, u8> {
        self.told.borrow_mut().clear();
        let tell = || {
            let told = Rc::clone(&self.told);
            move |one| {
                told.borrow_mut().push(one);
                u8::try_from(told.borrow().len() - 1).expect("ileti sayısı")
            }
        };
        let (change, save) = (tell(), tell());
        SheetView::new(
            &ui(self.locale),
            "Fiyatlar",
            &self.sheet,
            str::to_owned,
            move |sheet| change(Told::Sheet(Box::new(sheet))),
            move |changes| save(Told::Save(changes)),
        )
        .into()
    }

    fn after(&mut self, messages: &[u8]) {
        let told = self.told.borrow().clone();
        for at in messages {
            match told[usize::from(*at)].clone() {
                Told::Sheet(sheet) => self.sheet = *sheet,
                Told::Save(changes) => self.saved.push(changes),
            }
        }
    }

    /// Olayı gönderir, ardından ekranı çizdirir; odak ancak çizimde yerine gider.
    /// Sends the event and then has the screen drawn; the focus goes to its place only on drawing.
    fn send(&mut self, event: Event, place: Option<Point>) {
        let messages = match place {
            Some(place) => self.screen.at(self.view(), event, place),
            None => self.screen.send(self.view(), event),
        };
        self.after(&messages);
        let drawn = Event::Window(window::Event::RedrawRequested(Instant::now()));
        let messages = self.screen.send(self.view(), drawn);
        self.after(&messages);
    }

    fn press(&mut self, key: Key, modifiers: Modifiers) {
        let text = match &key {
            Key::Character(text) => Some(text.clone()),
            _ => None,
        };
        let event = keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: key::Physical::Unidentified(key::NativeCode::Unidentified),
            location: Location::Standard,
            modifiers,
            text,
            repeat: false,
        };
        self.send(Event::Keyboard(event), None);
    }

    fn key(&mut self, key: Named) {
        self.press(Key::Named(key), Modifiers::empty());
    }

    fn letter(&mut self, letter: &str) {
        self.press(Key::Character(letter.into()), Modifiers::empty());
    }

    fn mouse(&mut self, event: mouse::Event, place: Point) {
        self.send(Event::Mouse(event), Some(place));
    }

    fn down(&mut self, place: Point) {
        self.mouse(mouse::Event::ButtonPressed(mouse::Button::Left), place);
    }

    fn up(&mut self, place: Point) {
        self.mouse(mouse::Event::ButtonReleased(mouse::Button::Left), place);
    }

    fn click(&mut self, name: &str) {
        let place = middle(&find(&self.read(), name).1);
        self.down(place);
        self.up(place);
    }

    fn read(&mut self) -> TreeUpdate {
        self.screen.read(self.view())
    }

    /// Hücrenin ortası.
    /// The middle of a cell.
    fn at(&mut self, row: usize, column: usize) -> Point {
        let tree = self.read();
        let cells = tree
            .nodes
            .iter()
            .filter(|(_, one)| one.role() == Role::GridCell);
        middle(cells.map(|(_, one)| one).nth(row * 5 + column).unwrap())
    }

    /// Ekran okuyucunun okuduğu hücre: sütunu ve değeri.
    /// The cell the screen reader reads: its column and its value.
    fn current(&mut self) -> (String, String) {
        let tree = self.read();
        let node = |id| &tree.nodes.iter().find(|(own, _)| *own == id).unwrap().1;
        let cell = node(node(tree.focus).active_descendant().expect("etkin hücre"));
        let text = |text: Option<&str>| text.unwrap_or_default().to_owned();
        (text(cell.label()), text(cell.value()))
    }
}

fn middle(node: &Node) -> Point {
    let own = node.bounds().expect("görünen yeri");
    let half = |from: f64, to: f64| f64::midpoint(from, to) as f32;
    Point::new(half(own.x0, own.x1), half(own.y0, own.y1))
}

/// Klavyeyle bütün düzenleme yolunu sınar: tabloya Tab ile girilir, okla gezilir, rakam yazınca
/// hücre açılır, Enter alttaki hücreye iner, Esc eski değeri geri getirir.
/// Tests the whole way of editing with the keyboard: the table is entered with Tab, walked with the
/// arrows, a digit opens the cell, Enter goes down a cell and Esc brings the old value back.
#[test]
fn a_cell_is_edited_with_the_keyboard() {
    let mut app = App::new(Locale::TURKISH);
    app.screen.tab(app.view());
    assert_eq!(app.current(), ("name".to_owned(), "Çay".to_owned()));
    app.key(Named::ArrowRight);
    assert_eq!(app.current(), ("stock".to_owned(), "5".to_owned()));
    app.letter("4");
    let tree = app.read();
    assert_eq!(focused(&tree), "stock", "odak açılan kutudadır");
    assert!(app.sheet.open().is_some());
    app.letter("2");
    app.key(Named::Enter);
    assert_eq!(*app.sheet.value((0, 1)), Cell::Number(42));
    assert_eq!(app.current(), ("stock".to_owned(), "8".to_owned()));
    app.letter("9");
    app.key(Named::Escape);
    assert_eq!(*app.sheet.value((1, 1)), Cell::Number(8));
    app.key(Named::F2);
    app.key(Named::Tab);
    assert_eq!(app.current().0, "unit", "Tab açık hücreden yandakine geçer");
    app.press(Key::Character("z".into()), Modifiers::COMMAND);
    assert_eq!(app.sheet.changes().count(), 0);
}

/// Seçenekli hücrenin yazınca listesiyle açıldığını sınar: harf yazılır, Enter ile süzülen
/// seçenek alınır ve odak tabloya döner.
/// Tests that a cell with options opens with its list on typing: a letter is typed, Enter takes the
/// filtered option and the focus returns to the table.
#[test]
fn typing_in_a_cell_with_options_opens_its_list() {
    let mut app = App::new(Locale::TURKISH);
    app.sheet.select((0, 2), &Locale::TURKISH);
    app.screen.tab(app.view());
    app.letter("k");
    let tree = app.read();
    let options = tree
        .nodes
        .iter()
        .filter(|(_, one)| one.role() == Role::ListBoxOption);
    assert_eq!(options.count(), 1);
    app.key(Named::Enter);
    assert_eq!(*app.sheet.value((0, 2)), Cell::choice("box", "Kutu"));
    assert_eq!(app.current(), ("unit".to_owned(), "Kutu".to_owned()));
}

/// Farenin üç işini sınar: sürükleyerek seçmek, anahtara basıp çevirmek, çift tıklayıp açmak.
/// Başka hücreye basmak yazılanı alır.
/// Tests the three things the mouse does: choosing by dragging, turning a switch over by pressing
/// it, and opening with a double click. Pressing another cell takes what was typed.
#[test]
fn the_mouse_chooses_turns_and_opens() {
    let mut app = App::new(Locale::TURKISH);
    let (first, other) = (app.at(0, 0), app.at(1, 1));
    app.down(first);
    app.mouse(mouse::Event::CursorMoved { position: other }, other);
    app.up(other);
    assert_eq!(app.sheet.block(), (0..=1, 0..=1));
    let switch = app.at(0, 3);
    app.down(switch);
    app.up(switch);
    assert_eq!(*app.sheet.value((0, 3)), Cell::On);
    for _ in 0..2 {
        app.down(other);
        app.up(other);
    }
    assert!(app.sheet.open().is_some());
    app.letter("1");
    app.down(first);
    assert_eq!(*app.sheet.value((1, 1)), Cell::Number(81));
    assert_eq!((app.sheet.place(), app.sheet.open()), ((0, 0), None));
}

/// Kaydetmenin hatada durduğunu sınar: zorunlu ad boşaltılır, başka hücredeyken hata yeriyle
/// yazar, kaydet hatalı hücreye götürür; geri alıp başka değer yazınca değişiklikler verilir.
/// Tests that saving stops at an error: the required name is emptied, the error is written with its
/// place while on another cell, and save goes to the wrong cell; once that is undone and another
/// value is written, the changes are given.
#[test]
fn save_stops_at_the_wrong_cell() {
    let mut app = App::new(Locale::TURKISH);
    app.screen.tab(app.view());
    app.key(Named::Delete);
    app.key(Named::ArrowDown);
    let tree = app.read();
    let mut told = tree.nodes.iter().filter_map(|(_, one)| one.label());
    assert!(told.any(|text| text.starts_with("name, 1: ")));
    app.click("Kaydet");
    assert_eq!((app.sheet.place(), app.saved.len()), ((0, 0), 0));
    app.click("Geri al");
    app.key(Named::ArrowRight);
    app.letter("7");
    app.key(Named::Enter);
    app.click("Kaydet");
    let changed = &app.saved[0].changed;
    assert_eq!(
        changed[0],
        ("1".to_owned(), vec![("stock", Cell::Number(7))])
    );
}

/// Tarih hücresinin takvimle doldurulduğunu ve Arapçada okların yön değiştirdiğini sınar.
/// Tests that a date cell is filled with the calendar and that the arrows change direction in
/// Arabic.
#[test]
fn a_date_comes_from_the_calendar_in_right_to_left() {
    let mut app = App::new(Locale::ARABIC);
    app.screen.tab(app.view());
    app.key(Named::ArrowLeft);
    assert_eq!(app.current().0, "stock");
    let day = Date::new(2026, 12, 7).unwrap();
    app.sheet.select((0, 4), &Locale::ARABIC);
    app.sheet.put(Cell::Date(day));
    app.key(Named::Enter);
    app.click("اختيار التاريخ");
    app.key(Named::ArrowDown);
    app.key(Named::Enter);
    let next = Date::new(2026, 12, 14).unwrap();
    assert_eq!(*app.sheet.value((0, 4)), Cell::Date(next));
    assert_eq!(app.current().0, "since");
}

/// Uzun tabloda klavyenin durduğu hücrenin hep göründüğünü sınar: aşağı ve sonra yukarı gidilir,
/// hücre ne alanın dışında ne de üstte duran başlığın altında kalır.
/// Tests that the cell the keyboard is on is always visible in a long table: the keyboard goes down
/// and then up, and the cell stays neither outside the area nor under the heading at the top.
#[test]
fn the_current_cell_stays_visible() {
    let mut app = App::new(Locale::TURKISH);
    app.screen.size.height = 1000.0;
    let row = |at: usize| Row::new(at.to_string(), [Cell::from("Çay"), Cell::from(1)]);
    app.sheet.set_rows((0..40).map(row));
    app.screen.tab(app.view());
    for (key, count) in [(Named::ArrowDown, 30), (Named::ArrowUp, 15)] {
        (0..count).for_each(|_| app.key(key));
        let tree = app.read();
        let node = |id| &tree.nodes.iter().find(|(own, _)| *own == id).unwrap().1;
        let cell = node(tree.focus).active_descendant().unwrap();
        let bounds = node(cell).bounds().expect("hücre görünür");
        assert!((bounds.y1 - bounds.y0 - 48.0).abs() < 0.5, "{bounds:?}");
        assert!(bounds.y0 > 47.0, "başlığın altında: {bounds:?}");
    }
}
