//! Panonun klavye, fare ve ekran okuyucuyla davranışı.
//! How the board behaves with a keyboard, a mouse and a screen reader.

mod common;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use accesskit::TreeUpdate;
use common::{Screen, find, focused, screen, ui};
use iced::keyboard::key::Named;
use iced::{Element, Event, Point, Size, mouse, window};
use turevia_data::{Board, Tile};
use turevia_desktop::BoardView;
use turevia_locale::{Locale, fill};
use turevia_messages::Words;

/// Panonun durumunu tutan küçük uygulama.
/// A small app that keeps the state of the board.
struct App {
    screen: Screen,
    locale: Locale,
    board: Board,
    told: Rc<RefCell<Vec<Board>>>,
    now: Instant,
}

impl App {
    fn new(locale: Locale, width: f32) -> Self {
        let mut screen = screen();
        screen.size = Size::new(width, 700.0);
        let mut app = Self {
            screen,
            locale,
            board: Board::new([
                Tile::new("a", 0, 0, 6, 3),
                Tile::new("b", 6, 0, 6, 3),
                Tile::new("c", 0, 3, 12, 4),
            ]),
            told: Rc::default(),
            now: Instant::now(),
        };
        app.redraw();
        app.redraw();
        app
    }

    fn view<'a>(&self) -> Element<'a, u8> {
        self.told.borrow_mut().clear();
        let (told, ui) = (Rc::clone(&self.told), ui(self.locale));
        let change = move |board| {
            told.borrow_mut().push(board);
            u8::try_from(told.borrow().len() - 1).expect("ileti sayısı")
        };
        let draw = move |id: &str| ui.text(format!("{id} içi")).into();
        BoardView::new(&ui, "Özet", &self.board, str::to_uppercase, draw, change).into()
    }

    fn after(&mut self, messages: &[u8]) {
        if let Some(last) = messages.last() {
            let board = self.told.borrow()[usize::from(*last)].clone();
            self.board = board;
        }
    }

    fn key(&mut self, key: Named) {
        let messages = self.screen.key(self.view(), key);
        self.after(&messages);
        self.redraw();
        self.redraw();
    }

    fn at(&mut self, event: mouse::Event, place: Point) {
        let messages = self.screen.at(self.view(), Event::Mouse(event), place);
        self.after(&messages);
    }

    fn press(&mut self, place: Point) {
        self.at(mouse::Event::CursorMoved { position: place }, place);
        self.at(mouse::Event::ButtonPressed(mouse::Button::Left), place);
    }

    /// Verilen yerden basıp öteki yere çeker; `drop` ise bırakır.
    /// Presses at the given place and pulls to the other; lets go if `drop`.
    fn pull(&mut self, from: Point, to: Point, drop: bool) {
        self.press(from);
        self.at(mouse::Event::CursorMoved { position: to }, to);
        if drop {
            self.at(mouse::Event::ButtonReleased(mouse::Button::Left), to);
        }
    }

    /// Ekranı, kayan kutular yerine varmış olacak kadar sonra yeniler.
    /// Refreshes the screen late enough for the gliding boxes to have arrived.
    fn redraw(&mut self) {
        self.now += Duration::from_secs(1);
        let event = Event::Window(window::Event::RedrawRequested(self.now));
        let messages = self.screen.send(self.view(), event);
        self.after(&messages);
    }

    fn read(&mut self) -> TreeUpdate {
        self.screen.read(self.view())
    }

    fn go(&mut self, name: &str) {
        for _ in 0..40 {
            if focused(&self.read()) == name {
                return;
            }
            self.screen.tab(self.view());
        }
        panic!("{name} odağı almadı");
    }

    fn places(&self) -> Vec<(&str, u16, u16)> {
        let shown = self.board.shown().into_iter();
        let place = |tile: &Tile| tile.place();
        shown
            .map(|tile| (tile.id(), place(tile).0, place(tile).1))
            .collect()
    }

    /// Kutunun köşesi; kutu ekran okuyucuya söylediği yerdedir.
    /// The corner of a box; the box is where it tells the screen reader it is.
    fn corner(&mut self, name: &str) -> Point {
        let tree = self.read();
        let mut nodes = tree.nodes.iter().map(|(_, node)| node);
        let found = nodes
            .find(|node| node.role() == accesskit::Role::Region && node.label() == Some(name))
            .and_then(accesskit::Node::bounds)
            .expect("kutu");
        Point::new(found.x0 as f32, found.y0 as f32)
    }
}

/// Neyi: kutunun başlığından taşınması, imleci izlemesi ve Esc ile geri dönmesi. Niçin: Arapçada
/// sütunlar sağdan başlar; yön ters alınırsa kutu imleçten kaçar. Nasıl: ikinci kutu iki dilde de
/// okuma yönünün başına çekilir, önce Esc'e basılır, sonra bırakılır.
/// What: a box being moved by its title, following the pointer and going back with Esc. Why: in
/// Arabic the columns begin on the right; if the direction is taken the wrong way the box runs away
/// from the pointer. How: in both languages the second box is pulled to the start of the reading
/// direction; first Esc is pressed, then it is let go.
#[test]
fn a_box_is_moved_by_its_title() {
    for (locale, by) in [(Locale::TURKISH, -400.0), (Locale::ARABIC, 400.0)] {
        let mut app = App::new(locale, 800.0);
        let first = app
            .places()
            .iter()
            .map(|one| one.0.to_owned())
            .collect::<String>();
        assert_eq!(first, "abc");
        let corner = app.corner("B");
        let from = Point::new(corner.x + 150.0, corner.y + 24.0);
        let to = Point::new(from.x + by, from.y);
        app.pull(from, to, false);
        assert_eq!(app.places(), [("b", 0, 0), ("a", 0, 3), ("c", 0, 6)]);
        let now = app.corner("B");
        assert!((now.x - corner.x - by).abs() < 1.0, "imleci izlemedi");
        app.key(Named::Escape);
        assert_eq!(app.places(), [("a", 0, 0), ("b", 6, 0), ("c", 0, 3)]);

        app.pull(from, to, true);
        app.redraw();
        app.redraw();
        assert_eq!(app.places(), [("b", 0, 0), ("a", 0, 3), ("c", 0, 6)]);
    }
}

/// Neyi: kenarından çekilen kutunun boyu ve kapalı kutunun içinin okunmaması. Niçin: kenar ile
/// başlık karışırsa boyutlanmak istenen kutu taşınır; kapalı kutunun içi okunursa ekran okuyucu
/// görünmeyeni söyler. Nasıl: birinci kutunun sonu iki sütun çekilir, sonra kutu düğmesiyle
/// kapatılır.
/// What: the size of a box pulled by its edge, and the inside of a folded box not being read. Why:
/// if the edge and the title are mixed up, a box meant to be resized is moved; if the inside of a
/// folded box is read, the screen reader tells what is not seen. How: the end of the first box is
/// pulled by two columns, then the box is folded with its button.
#[test]
fn an_edge_resizes_and_a_folded_box_is_silent() {
    let mut app = App::new(Locale::TURKISH, 800.0);
    let corner = app.corner("B");
    // İkinci kutunun başı, birincinin sonundan bir aralık sonradır.
    // The start of the second box is one gap after the end of the first.
    let end = Point::new(corner.x - 18.0, corner.y + 80.0);
    app.pull(end, Point::new(end.x + 136.0, end.y), true);
    assert_eq!(app.board.tile("a").unwrap().size(), (8, 3));
    app.redraw();
    app.redraw();

    let read = |app: &mut App| {
        let tree = app.read();
        tree.nodes
            .iter()
            .any(|(_, node)| node.value().or(node.label()) == Some("a içi"))
    };
    assert!(read(&mut app));
    app.go("A");
    app.key(Named::Enter);
    assert!(app.board.tile("a").unwrap().is_folded());
    assert!(!read(&mut app));
    assert_eq!(find(&app.read(), "A").1.label(), Some("A"));
}

/// Neyi: menüden art arda taşıma, gizleme ve geri getirme sırasında odağın yeri. Niçin: menü her
/// işte kapanırsa veya odak kaybolursa klavye kullanan kişi her adımda baştan başlar. Nasıl: kutu
/// menüden iki kez genişletilir, gizlenir ve “Kutu ekle” ile geri getirilir; her adımda odağa
/// bakılır.
/// What: where the focus is while a box is moved again and again from the menu, hidden and brought
/// back. Why: if the menu closed at each step or the focus were lost, someone using a keyboard would
/// begin again at every step. How: a box is widened twice from the menu, hidden and brought back
/// with “Add box”; the focus is checked at each step.
#[test]
fn the_menu_keeps_the_focus() {
    let mut app = App::new(Locale::TURKISH, 800.0);
    let words = Words::of(&Locale::TURKISH);
    let menu = fill(words.options_of, &Locale::TURKISH, &[("name", "B".into())]);
    app.board.resize("b", 4, 3);
    app.go(&menu);
    app.key(Named::Enter);
    app.go(words.wider);
    app.key(Named::Enter);
    app.key(Named::Enter);
    assert_eq!(app.board.tile("b").unwrap().size(), (6, 3));
    app.go(words.hide);
    app.key(Named::Enter);
    assert_eq!(app.board.hidden().collect::<Vec<_>>(), ["b"]);
    assert_eq!(focused(&app.read()), words.add_box);

    app.key(Named::Enter);
    app.go("B");
    app.key(Named::Enter);
    assert_eq!(app.board.hidden().count(), 0);
    let tree = app.read();
    assert_eq!(focused(&tree), "B");
    let node = tree.nodes.iter().find(|(id, _)| *id == tree.focus).unwrap();
    assert_eq!(node.1.is_expanded(), Some(true));
}

/// Neyi: dar yerde kutuların alt alta inmesi, sürüklenmemesi ve menüde yana taşımanın olmaması.
/// Niçin: tek sütunda yana taşımak görünür bir şey yapmaz, sürüklemek ise sayfayı kaydırmayı
/// engeller. Nasıl: dar pencerede başlıktan çekilir, sonra menüden aşağı taşınır.
/// What: in a narrow place the boxes going below each other, not being dragged and the menu having
/// no sideways moves. Why: in one column moving sideways does nothing that is seen, and dragging
/// would keep the page from scrolling. How: in a narrow window a title is pulled, then the box is
/// moved down from the menu.
#[test]
fn a_narrow_board_is_one_column() {
    let mut app = App::new(Locale::TURKISH, 400.0);
    let words = Words::of(&Locale::TURKISH);
    let (a, b) = (app.corner("A"), app.corner("B"));
    assert!((a.x - b.x).abs() < 1.0 && b.y > a.y + 100.0);
    let from = Point::new(a.x + 100.0, a.y + 24.0);
    app.pull(from, Point::new(from.x, from.y + 300.0), true);
    assert_eq!(app.places()[0].0, "a");

    let menu = fill(words.options_of, &Locale::TURKISH, &[("name", "A".into())]);
    app.go(&menu);
    app.key(Named::Enter);
    let tree = app.read();
    let has = |name| {
        tree.nodes
            .iter()
            .any(|(_, node)| node.label() == Some(name))
    };
    assert!(has(words.move_down) && !has(words.wider));
    app.go(words.move_down);
    app.key(Named::Enter);
    assert_eq!(app.places()[0].0, "b");
}
