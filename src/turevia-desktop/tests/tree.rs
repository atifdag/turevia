//! Menünün, ağacın ve konum yolunun klavye, fare ve ekran okuyucuyla davranışı.
//! How the menu, the tree and the path bar behave with a keyboard, a mouse and a screen reader.

mod common;

use std::time::Instant;

use accesskit::{Node, TreeUpdate};
use common::{find, focused, screen, ui};
use iced::keyboard::key::Named;
use iced::{Element, Event, window};
use turevia_data::{Tree, TreeItem};
use turevia_desktop::{Button, Dialog, MenuButton, MenuItem, Role, TreeView};
use turevia_locale::Locale;

fn redraw() -> Event {
    Event::Window(window::Event::RedrawRequested(Instant::now()))
}

/// Odaktaki listede üstünde durulan satırın adı.
/// The name of the row the keyboard is on in the focused list.
fn current(tree: &TreeUpdate) -> String {
    let name = |id| {
        let node = tree.nodes.iter().find(|(one, _)| *one == id);
        node.expect("öğe").1.label().unwrap_or_default().to_owned()
    };
    let node = tree.nodes.iter().find(|(id, _)| *id == tree.focus);
    let row = node.and_then(|(_, node)| node.active_descendant());
    row.map(name).unwrap_or_default()
}

fn menu<'a>(asking: bool) -> Element<'a, u8> {
    let ui = ui(Locale::TURKISH);
    let items = vec![
        MenuItem::new("Kes"),
        MenuItem::new("Kopyala").on_press(1),
        MenuItem::new("Sil").on_press(2).danger().separated(),
    ];
    let page = MenuButton::new(&ui, "İşlemler", items);
    let dialog = asking.then(|| {
        let delete = Button::new(&ui, "Evet, sil").on_press(3);
        Dialog::confirm(&ui, "Silinsin mi?", "Geri alınamaz.", delete, 4)
    });
    ui.with_dialog(page, dialog)
}

/// Neyi: menünün açılması, basılamayan satırın atlanması, seçimin iletiyi göndermesi ve odağın
/// düğmeye dönmesi. Niçin: klavye kullanan, menü kapanınca sayfanın başına düşmemeli. Nasıl: düğme
/// Enter ile açılır, okla gezilip seçilir; ardından yeniden açılıp Esc ile kapatılır.
/// What: opening the menu, skipping the row that cannot be pressed, the choice sending its message
/// and the focus returning to the button. Why: someone using a keyboard must not be thrown to the
/// start of the page when the menu closes. How: the button is opened with Enter, a row is walked to
/// and chosen; then it is opened again and closed with Esc.
#[test]
fn a_menu_is_walked_and_gives_the_focus_back() {
    let mut screen = screen();
    screen.tab(menu(false));
    assert!(screen.key(menu(false), Named::Enter).is_empty());
    screen.send(menu(false), redraw());
    let tree = screen.read(menu(false));
    assert_eq!(current(&tree), "Kopyala");
    assert!(find(&tree, "Kes").1.is_disabled());
    assert_eq!(find(&tree, "İşlemler").1.is_expanded(), Some(true));

    screen.key(menu(false), Named::ArrowDown);
    assert_eq!(current(&screen.read(menu(false))), "Sil");
    assert_eq!(screen.key(menu(false), Named::Enter), [2]);
    screen.send(menu(false), redraw());
    assert_eq!(focused(&screen.read(menu(false))), "İşlemler");

    screen.key(menu(false), Named::Space);
    screen.send(menu(false), redraw());
    assert_eq!(current(&screen.read(menu(false))), "Kopyala");
    assert!(screen.key(menu(false), Named::Escape).is_empty());
    screen.send(menu(false), redraw());
    assert_eq!(focused(&screen.read(menu(false))), "İşlemler");
}

/// Neyi: hesap menüsünün üstündeki ad. Niçin: basılabilir görünen ama iş yapmayan satır yanıltır,
/// okunmayan ad da hangi hesapta olduğunu söylemez. Nasıl: başlıklı menü açılır, klavyenin başlığı
/// atladığına ve ekran okuyucunun adı ile adresi okuduğuna bakılır.
/// What: the name at the top of an account menu. Why: a row that looks pressable but does nothing
/// misleads, and a name that is not read does not tell which account it is. How: a menu with a
/// heading is opened; the keyboard must skip it and the screen reader must read the name and address.
#[test]
fn the_heading_of_a_menu_is_read_but_not_pressed() {
    let account = || -> Element<'_, u8> {
        let items = vec![
            MenuItem::heading("Ada Brook").detail("ada@example.com"),
            MenuItem::new("Ayarlar").on_press(1).separated(),
            MenuItem::new("Çıkış").on_press(2),
        ];
        MenuButton::person(&ui(Locale::TURKISH), "Ada Brook", items).into()
    };
    let mut screen = screen();
    screen.tab(account());
    screen.key(account(), Named::Enter);
    screen.send(account(), redraw());
    let tree = screen.read(account());
    assert_eq!(current(&tree), "Ayarlar");
    for name in ["Ada Brook", "ada@example.com"] {
        let is_name =
            |(_, node): &(_, Node)| node.role() == Role::Label && node.value() == Some(name);
        assert!(tree.nodes.iter().any(is_name), "{name}");
    }
    screen.key(account(), Named::ArrowUp);
    assert_eq!(current(&screen.read(account())), "Çıkış");
}

/// Neyi: menüden açılan onay penceresinin odağı. Niçin: menü odağı düğmeye, pencere kendine çeker;
/// yanlış olan kazanırsa Enter arkadaki düğmeye basar. Nasıl: satır seçilir, pencere aynı anda
/// açılır, odağın pencerede olduğuna ve kapanınca düğmeye döndüğüne bakılır.
/// What: the focus of a confirmation window opened from a menu. Why: the menu pulls the focus to
/// its button and the window to itself; if the wrong one wins, Enter presses the button behind.
/// How: a row is chosen and the window opens at once; the focus must be in the window and return to
/// the button when it closes.
#[test]
fn a_window_opened_from_a_menu_takes_the_focus() {
    let mut screen = screen();
    screen.tab(menu(false));
    screen.key(menu(false), Named::Enter);
    screen.send(menu(false), redraw());
    assert_eq!(screen.key(menu(false), Named::End), []);
    assert_eq!(screen.key(menu(false), Named::Enter), [2]);
    for _ in 0..2 {
        screen.send(menu(true), redraw());
        assert_eq!(focused(&screen.read(menu(true))), "Vazgeç");
    }
    assert_eq!(screen.key(menu(true), Named::Escape), [4]);
    for _ in 0..2 {
        screen.send(menu(false), redraw());
    }
    assert_eq!(focused(&screen.read(menu(false))), "İşlemler");
}

fn files<'a>(tree: &Tree, locale: Locale) -> Element<'a, u8> {
    let items = vec![
        TreeItem::branch("archive", "Arşiv", [TreeItem::leaf("tea", "çay.pdf")]),
        TreeItem::later("backup", "Yedek"),
    ];
    let told = |tree: Tree| {
        let open = |id| u8::from(tree.is_open(id));
        100 + open("archive") + 2 * open("backup")
    };
    TreeView::new(&ui(locale), "Dosyalar", items, tree, told)
        .on_load(|_| 9)
        .into()
}

/// Neyi: ağacın okuma yönüne uyan okları, ekran okuyucuya söylediği düzey ve içeriği sonradan
/// yüklenen dalın bir kez istenmesi. Niçin: Arapçada ters çalışan ok dalı açacağına kapatır; her
/// tuşta istenen içerik sunucuyu yorar. Nasıl: iki dilde kapalı dal okla açılır, sonra yüklenecek
/// dal açılıp gönderilen iletilere bakılır.
/// What: the arrows of the tree following the reading direction, the level it tells the screen
/// reader, and a branch loaded later being asked for once. Why: an arrow that works the other way
/// round in Arabic closes the branch instead of opening it; content asked for at every key tires
/// the server. How: in two languages a closed branch is opened with an arrow, then the branch to be
/// loaded is opened and the messages sent are checked.
#[test]
fn a_tree_follows_the_reading_direction_and_loads_once() {
    for (locale, inwards, outwards) in [
        (Locale::TURKISH, Named::ArrowRight, Named::ArrowLeft),
        (Locale::ARABIC, Named::ArrowLeft, Named::ArrowRight),
    ] {
        let mut screen = screen();
        let closed = Tree::default();
        screen.tab(files(&closed, locale));
        assert_eq!(screen.key(files(&closed, locale), outwards), [100]);
        assert_eq!(screen.key(files(&closed, locale), inwards), [101]);
        let open = Tree::opened(["archive"]);
        let tree = screen.read(files(&open, locale));
        let (_, leaf) = find(&tree, "çay.pdf");
        assert_eq!((leaf.role(), leaf.level()), (Role::TreeItem, Some(2)));
        assert_eq!(current(&tree), "Arşiv");
    }
    let mut last = Tree::default();
    last.press(
        turevia_data::TreeKey::Last,
        &[TreeItem::later("backup", "Yedek")],
    );
    let mut screen = screen();
    screen.tab(files(&last, Locale::TURKISH));
    let sent = screen.key(files(&last, Locale::TURKISH), Named::ArrowRight);
    assert_eq!(sent, [102, 9]);
}

/// Neyi: dar yerde konum yolunun ortadaki adımlarının menüye girmesi. Niçin: sığmayan yol
/// kesilirse kullanıcı üst klasöre dönemez. Nasıl: uzun bir yol dar pencerede açılır, görünen
/// düğmelere ve menünün içine bakılır, menüden bir adıma gidilir.
/// What: the middle steps of the path bar going into a menu when there is little room. Why: if a
/// path that does not fit is cut, the user cannot go back to an upper folder. How: a long path is
/// opened in the window, the buttons seen and the inside of the menu are checked and a step is
/// chosen from the menu.
#[test]
fn the_middle_of_a_long_path_goes_into_a_menu() {
    fn long<'a>() -> Element<'a, u8> {
        let names = [
            "Arşiv",
            "Müşteri belgeleri",
            "İmzalanan sözleşmeler",
            "2026",
            "Aralık",
        ];
        let steps = names.iter().enumerate();
        let steps = steps.map(|(at, name)| (at.to_string(), (*name).to_owned()));
        let go = |id: &str| id.parse().expect("adım");
        let path = ui(Locale::TURKISH).path(steps.collect(), go);
        iced::widget::container(path).width(300).into()
    }
    let mut screen = screen();
    let tree = screen.read(long());
    let seen = |name: &str| {
        let mut nodes = tree.nodes.iter();
        nodes.any(|(_, node)| node.label() == Some(name))
    };
    assert!(seen("Arşiv") && seen("Aralık") && !seen("Müşteri belgeleri"));
    screen.tab(long());
    screen.tab(long());
    screen.key(long(), Named::Enter);
    screen.send(long(), redraw());
    assert_eq!(current(&screen.read(long())), "Müşteri belgeleri");
    assert_eq!(screen.key(long(), Named::Enter), [1]);
}
