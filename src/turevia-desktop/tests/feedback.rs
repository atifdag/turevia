//! Bildirimin, pencerenin ve durum parçalarının klavye ve ekran okuyucuyla davranışı.
//! How the notice, the window and the status parts behave with a keyboard and a screen reader.

mod common;

use std::time::{Duration, Instant};

use accesskit::{Live, TreeUpdate};
use common::{Screen, find, focused, ui};
use iced::keyboard::key::Named;
use iced::{Element, Event, Point, mouse, window};
use turevia_desktop::{
    Button, Carousel, Dialog, Naming, Notice, NoticeEvent, NoticeLook, NoticePlace, NoticeStyle,
    Notices, Role, Select, Ui,
};
use turevia_locale::Locale;
use turevia_theme::{ButtonKind, Tone};

fn draw(now: Instant) -> Event {
    Event::Window(window::Event::RedrawRequested(now))
}

fn page<'a>(ui: &Ui) -> Element<'a, u8> {
    iced::widget::column![
        Button::new(ui, "Baş").on_press(1),
        Button::new(ui, "Aç").on_press(2),
    ]
    .into()
}

fn asking<'a>(open: bool, busy: bool) -> Element<'a, u8> {
    let ui = ui(Locale::TURKISH);
    let dialog = open.then(|| {
        let delete = Button::new(&ui, "Sil").kind(ButtonKind::Danger);
        let delete = delete.busy(busy).on_press(3);
        Dialog::confirm(&ui, "Kayıt silinsin mi?", "Geri alınamaz.", delete, 4)
    });
    ui.with_dialog(page(&ui), dialog)
}

/// Neyi: onay penceresinin odağı, Tab sırası ve kapanışı. Niçin: arkadaki sayfa kullanılabilirse
/// yanlış kayıt silinir; odak kaybolursa klavye kullanan yerini bulamaz. Nasıl: ikinci düğmeden
/// pencere açılır, Tab ile bir tur atılır, Esc'ten sonra odağa bakılır.
/// What: the focus, the Tab order and the closing of the confirmation window. Why: the wrong record
/// is deleted if the page behind can be used; someone using a keyboard loses their place if the
/// focus is lost. How: the window is opened from the second button, Tab goes round once and the
/// focus is checked after Esc.
#[test]
fn a_window_keeps_the_focus_inside_and_gives_it_back() {
    let mut screen = common::screen();
    screen.tab(asking(false, false));
    screen.tab(asking(false, false));
    assert_eq!(focused(&screen.read(asking(false, false))), "Aç");

    assert!(
        screen
            .send(asking(true, false), draw(Instant::now()))
            .is_empty()
    );
    let mut seen = vec![focused(&screen.read(asking(true, false)))];
    for _ in 0..3 {
        screen.tab(asking(true, false));
        seen.push(focused(&screen.read(asking(true, false))));
    }
    assert_eq!(seen, ["Vazgeç", "Sil", "Kapat", "Vazgeç"]);
    let tree = screen.read(asking(true, false));
    let (_, window) = find(&tree, "Kayıt silinsin mi?");
    assert!(window.role() == Role::Dialog && window.is_modal());
    assert!(
        tree.nodes
            .iter()
            .all(|(_, node)| node.label() != Some("Baş"))
    );

    assert_eq!(screen.key(asking(true, false), Named::Escape), [4]);
    screen.send(asking(false, false), draw(Instant::now()));
    assert_eq!(focused(&screen.read(asking(false, false))), "Aç");
}

/// Neyi: seçim kutusundayken Esc'in pencereyi kapatması. Niçin: kapalı liste tuşu kendine alıyordu
/// ve pencere kapanmıyordu. Nasıl: penceredeki kutuda önce liste kapalıyken, sonra açıkken Esc'e
/// basılır; açık listede yalnız liste kapanır.
/// What: Esc closes the window while on a select box. Why: a closed list kept the key to itself and
/// the window did not close. How: in a box inside the window Esc is pressed first with the list
/// closed and then open; with an open list only the list closes.
#[test]
fn escape_on_a_closed_list_closes_the_window() {
    let editing = || {
        let ui = ui(Locale::TURKISH);
        let cities = [("06", "Ankara"), ("16", "Bursa")];
        let cities = cities.map(|(id, name)| (id.to_owned(), name.to_owned()));
        let city = Select::new(&ui, &Naming::new("Şehir"), cities.into(), Some("06"), |_| 5);
        ui.with_dialog(page(&ui), Some(Dialog::new(&ui, "Kaydı düzenle", city, 4)))
    };
    let mut screen = common::screen();
    screen.send(editing(), draw(Instant::now()));
    assert_eq!(focused(&screen.read(editing())), "Şehir");
    assert_eq!(screen.key(editing(), Named::Escape), [4]);
    screen.key(editing(), Named::ArrowDown);
    assert!(screen.key(editing(), Named::Escape).is_empty());
    assert_eq!(screen.key(editing(), Named::Escape), [4]);
}

/// Neyi: boş satırı kapatılan listenin ilk seçenekten başlaması ve seçim yokken verilen metni
/// yazması. Niçin: biri hep seçili olan listede “Seçin” satırı yanlış bir seçenek gibi durur. Nasıl:
/// kutu boş satırlı ve boş satırsız açılır, kutunun değeri ve listenin satırları okunur.
/// What: a list whose empty row is turned off starts with the first option and writes the given text
/// while nothing is chosen. Why: in a list where one is always chosen, a “Choose” row looks like a
/// wrong option. How: the box is opened with and without the empty row, and the value of the box and
/// the rows of the list are read.
#[test]
fn the_empty_row_of_a_list_is_optional() {
    for (row, expected) in [
        (true, vec!["Bütün şubeler", "Ankara"]),
        (false, vec!["Ankara"]),
    ] {
        let branches = || {
            let ui = ui(Locale::TURKISH);
            let options = vec![("06".to_owned(), "Ankara".to_owned())];
            let list = Select::new(&ui, &Naming::new("Şube"), options, None, |_| 5);
            let list = list.empty_row(row).empty_text("Bütün şubeler");
            ui.with_dialog(page(&ui), Some(Dialog::new(&ui, "Kaydı düzenle", list, 4)))
        };
        let mut screen = common::screen();
        screen.send(branches(), draw(Instant::now()));
        screen.key(branches(), Named::ArrowDown);
        let tree = screen.read(branches());
        let nodes = || tree.nodes.iter().map(|(_, node)| node);
        let mut boxes = nodes().filter(|node| node.role() == Role::ComboBox);
        assert_eq!(
            boxes.next().and_then(|one| one.value()),
            Some("Bütün şubeler")
        );
        let rows = nodes().filter(|node| node.role() == Role::ListBoxOption);
        assert_eq!(
            rows.filter_map(|one| one.label()).collect::<Vec<_>>(),
            expected
        );
    }
}

/// Neyi: iş sürerken pencerenin kapanmaması. Niçin: silme sürerken kapanan pencere, işin durduğunu
/// sandırır. Nasıl: bekleyen pencerede Esc'e basılır ve pencerenin dışına tıklanır.
/// What: the window does not close while work is in progress. Why: a window that closes while
/// deleting makes one think the work has stopped. How: Esc is pressed in a waiting window and the
/// outside of the window is clicked.
#[test]
fn a_window_does_not_close_while_working_or_with_a_press_outside() {
    let mut screen = common::screen();
    assert!(screen.key(asking(true, true), Named::Escape).is_empty());
    let press = Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left));
    for busy in [true, false] {
        let sent = screen.at(asking(true, busy), press.clone(), Point::new(4.0, 4.0));
        assert!(sent.is_empty());
    }
}

fn close(event: NoticeEvent) -> u8 {
    match event {
        NoticeEvent::Close(_) => 8,
        NoticeEvent::Act(_) => 9,
    }
}

fn noticed<'a>(notices: &Notices<u8>) -> Element<'a, u8> {
    let ui = ui(Locale::TURKISH);
    ui.with_notices(page(&ui), notices, close)
}

/// Neyi: bildirimin süresi. Niçin: okunmadan kapanan bildirim ve kendiliğinden giden hata,
/// kullanıcıdan bilgi saklar. Nasıl: saat ileri alınır; odak bildirimdeyken ve hata varken hiçbir
/// bildirimin kapanmadığına bakılır.
/// What: how long a notice stays. Why: a notice that closes before it is read and an error that
/// goes by itself hide information from the user. How: the clock is moved forward; no notice may
/// close while the focus is in it or if it is an error.
#[test]
fn a_notice_leaves_in_time_but_not_while_it_is_used() {
    let mut notices = Notices::default();
    notices.show(Notice::success("Kaydedildi"));
    let (mut screen, start) = (common::screen(), Instant::now());
    let after = |seconds| draw(start + Duration::from_secs(seconds));
    assert!(screen.send(noticed(&notices), after(0)).is_empty());
    assert!(screen.send(noticed(&notices), after(4)).is_empty());
    for _ in 0..3 {
        screen.tab(noticed(&notices));
    }
    assert_eq!(focused(&screen.read(noticed(&notices))), "Kapat");
    assert!(screen.send(noticed(&notices), after(60)).is_empty());
    screen.tab(noticed(&notices));
    assert!(screen.send(noticed(&notices), after(61)).is_empty());
    assert_eq!(screen.send(noticed(&notices), after(66)), [8]);

    let (mut errors, mut screen) = (Notices::default(), common::screen());
    errors.show(Notice::error("Kaydedilemedi"));
    screen.send(noticed(&errors), after(0));
    assert!(screen.send(noticed(&errors), after(600)).is_empty());
    let tree = screen.read(noticed(&errors));
    let (_, node) = find(&tree, "Hata: Kaydedilemedi");
    assert_eq!(
        (node.role(), node.live()),
        (Role::Alert, Some(Live::Assertive))
    );
}

/// Neyi: bildirimin düğmesi ve kapanınca odağın yeri. Niçin: geri alma bir kez çalışmalı ve
/// klavye kullanan kaldığı yerden sürdürmelidir. Nasıl: odak sayfadan bildirimin düğmesine
/// götürülür, düğmeye basılır, bildirim kapandıktan sonra odağa bakılır.
/// What: the button of a notice and where the focus is after it closes. Why: undo must run once and
/// someone using a keyboard must go on from where they were. How: the focus is taken from the page
/// to the button of the notice, the button is pressed and the focus is checked after the notice
/// closes.
#[test]
fn the_button_of_a_notice_runs_once_and_the_focus_returns() {
    let mut notices = Notices::default();
    let id = notices.show(Notice::success("Silindi").action("Geri al", 7));
    let (mut screen, now) = (common::screen(), Instant::now());
    screen.tab(noticed(&notices));
    screen.tab(noticed(&notices));
    screen.send(noticed(&notices), draw(now));
    screen.tab(noticed(&notices));
    screen.send(noticed(&notices), draw(now));
    assert_eq!(focused(&screen.read(noticed(&notices))), "Geri al");
    assert_eq!(screen.key(noticed(&notices), Named::Enter), [9]);

    assert_eq!(notices.update(NoticeEvent::Act(id)), Some(7));
    assert_eq!(notices.update(NoticeEvent::Act(id)), None);
    screen.send(noticed(&notices), draw(now));
    assert_eq!(focused(&screen.read(noticed(&notices))), "Aç");
}

/// Neyi: üste alınan ve kapatma düğmesi kaldırılan bildirim. Niçin: üst çubuğu örten bildirim
/// düğmelere bastırmaz, kapatılamayan hata ise hep ekranda kalır. Nasıl: bildirim üste alınır;
/// yerine, hatanın kapatma düğmesinin durduğuna ve biten işinkinin durmadığına bakılır.
/// What: a notice moved to the top and without its close button. Why: a notice over the top bar
/// blocks its buttons, and an error that cannot be closed stays on the screen forever. How: the
/// notices are moved to the top; their place is checked, and that the close button stands on the
/// error and not on finished work.
#[test]
fn notices_at_the_top_leave_the_bar_free_and_errors_can_be_closed() {
    let mut notices = Notices::default();
    let style = NoticeStyle::new(NoticePlace::TopLeft, NoticeLook::Soft);
    notices.set_style(style.without_close());
    notices.show(Notice::success("Kaydedildi"));
    let mut screen = common::screen();
    let closes = |tree: &TreeUpdate| {
        let nodes = tree.nodes.iter();
        nodes
            .filter(|(_, node)| node.label() == Some("Kapat"))
            .count()
    };
    let tree = screen.read(noticed(&notices));
    let bounds = find(&tree, "Başarılı: Kaydedildi")
        .1
        .bounds()
        .expect("yeri");
    assert!(bounds.y0 >= 64.0 && bounds.x0 < 100.0, "{bounds:?}");
    assert_eq!(closes(&tree), 0);
    notices.show(Notice::error("Kaydedilemedi"));
    assert_eq!(closes(&screen.read(noticed(&notices))), 1);
}

/// Neyi: kendiliğinden geçen kartlar. Niçin: kullanıcı okurken veya durdurduktan sonra geçen kart
/// yazıyı elinden alır; sonda takılan kartlar da bir daha geçmez. Nasıl: saat ileri alınır; odak
/// içindeyken ve durdurulunca görünen karta bakılır.
/// What: cards that move by themselves. Why: a card that moves while the user reads or after they
/// stopped it takes the text away, and cards stuck at the end never move again. How: the clock is
/// moved forward; the seen card is checked while the focus is inside and after they are stopped.
#[test]
fn cards_turn_by_themselves_until_they_are_used_or_stopped() {
    let ui = ui(Locale::TURKISH);
    let view = || {
        let card = move |at: usize| ui.text(format!("kart {at}")).into();
        let cards = Carousel::new(&ui, "Duyurular", 2, card);
        let page = vec![
            cards.every(Duration::from_secs(5)).into(),
            Button::new(&ui, "Son").on_press(1).into(),
        ];
        Element::from(ui.column(page))
    };
    let (mut screen, start) = (common::screen(), Instant::now());
    let after = |seconds| draw(start + Duration::from_secs(seconds));
    let shown = |screen: &mut Screen| {
        let tree = screen.read(view());
        let first = tree
            .nodes
            .iter()
            .any(|(_, node)| node.role() == Role::Group && node.label() == Some("2 karttan 1."));
        if first { 1 } else { 2 }
    };
    let mut seen = Vec::new();
    for seconds in [0, 4, 5, 6, 11, 12] {
        screen.send(view(), after(seconds));
        seen.push(shown(&mut screen));
    }
    assert_eq!(seen, [1, 1, 2, 2, 1, 1]);

    while focused(&screen.read(view())) != "Kartları durdur" {
        screen.tab(view());
    }
    screen.send(view(), after(60));
    assert_eq!(shown(&mut screen), 1);
    screen.key(view(), Named::Enter);
    while focused(&screen.read(view())) != "Son" {
        screen.tab(view());
    }
    screen.send(view(), after(70));
    screen.send(view(), after(80));
    assert_eq!(shown(&mut screen), 1);
}

/// Neyi: durum parçalarının ekran okuyucuda okunanı. Niçin: renk, çizgi ve sayı ekranı görmeyene
/// yalnız bu sözlerle ulaşır. Nasıl: parçalar bir ekrana konur ve okunan ağaca bakılır.
/// What: what a screen reader reads of the status parts. Why: colors, lines and numbers reach
/// someone who does not see the screen only with these words. How: the parts are put on a screen
/// and the tree that is read is checked.
#[test]
fn the_state_is_read_with_words() {
    let ui = ui(Locale::TURKISH);
    let view = || -> Element<'_, u8> {
        let messages = Button::new(&ui, "İletiler").on_press(1);
        iced::widget::column![
            ui.alert(Tone::Warning, "Bağlantı yok", None),
            ui.progress("Dosya gönderiliyor", Some(40)),
            ui.count_badge(120, "120 okunmamış ileti", messages),
            ui.skeleton(2),
            ui.loading(Some("Rapor hazırlanıyor")),
        ]
        .into()
    };
    let mut screen = common::screen();
    let tree = screen.read(view());
    assert_eq!(find(&tree, "Uyarı: Bağlantı yok").1.role(), Role::Status);
    let (_, progress) = find(&tree, "Dosya gönderiliyor");
    assert_eq!(progress.numeric_value(), Some(40.0));
    assert_eq!(progress.value(), Some("%40"));
    let _ = find(&tree, "120 okunmamış ileti");
    assert!(find(&tree, "Yükleniyor").1.is_busy());
    // Kısa süren iş okunmaz.
    // Short work is not read.
    let late = |tree: &accesskit::TreeUpdate| {
        let mut nodes = tree.nodes.iter();
        nodes.any(|(_, node)| node.label() == Some("Rapor hazırlanıyor"))
    };
    assert!(!late(&tree));
    screen.send(view(), draw(Instant::now() + Duration::from_secs(1)));
    assert!(late(&screen.read(view())));
}
