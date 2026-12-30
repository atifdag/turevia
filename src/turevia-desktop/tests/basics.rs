//! Parçaların klavye ve ekran okuyucuyla davranışı.
//! How the parts behave with a keyboard and a screen reader.

mod common;

use std::time::Instant;

use accesskit::{Action, ActionRequest, TreeId};
use common::{Screen, WINDOW, find, ui};
use iced::keyboard::{self, Key, key::Named};
use iced::{Element, Event, window};
use turevia_desktop::{Button, Role, Segments, answer};
use turevia_locale::Locale;
use turevia_theme::Icon;

fn save<'a>(busy: bool) -> Element<'a, u8> {
    Button::new(&ui(Locale::TURKISH), "Kaydet")
        .icon(Icon::Save)
        .busy(busy)
        .on_press(1)
        .into()
}

/// Neyi: bekleyen düğmenin basışı almaması ama odağı bırakmaması. Niçin: iş iki kez başlamamalı,
/// klavye kullanan da yerini kaybetmemelidir. Nasıl: düğmeye beklemezken, beklerken ve bekleme
/// bitince klavyeyle basılır.
/// What: a waiting button takes no press but keeps the focus. Why: the work must not start twice
/// and a keyboard user must not lose the place. How: the button is pressed by keyboard before,
/// during and after the wait.
#[test]
fn a_waiting_button_ignores_presses_and_keeps_the_focus() {
    let mut screen = Screen::new();
    assert!(screen.key(save(false), Named::Enter).is_empty(), "odak yok");
    screen.tab(save(false));
    assert_eq!(screen.key(save(false), Named::Enter), [1]);
    assert_eq!(screen.key(save(false), Named::Space), [1]);
    assert!(screen.key(save(true), Named::Enter).is_empty());
    let tree = screen.read(save(true));
    let (id, node) = find(&tree, "Kaydet");
    assert_eq!(tree.focus, *id);
    assert!(node.is_busy() && node.is_disabled() && !node.supports_action(Action::Click));
    assert_eq!(screen.key(save(false), Named::Enter), [1]);
}

/// Neyi: Tab tuşunun kapalı düğmeyi atlaması ve simgeli düğmenin adı. Niçin: işe yaramayan durak
/// klavye kullananı yavaşlatır, adsız düğme ekran okuyucuda anlaşılmaz. Nasıl: üç düğmeli satırda
/// Tab'a basılır ve ekran okuyucunun gördüğü ağaca bakılır.
/// What: Tab skips a disabled button and an icon button has a name. Why: a stop that does nothing
/// slows a keyboard user, and a button without a name means nothing to a screen reader. How: Tab is
/// pressed in a row of three buttons and the tree seen by the screen reader is read.
#[test]
fn a_disabled_button_is_skipped_and_an_icon_button_has_a_name() {
    let view = || -> Element<'_, u8> {
        let ui = ui(Locale::TURKISH);
        iced::widget::row![
            Button::new(&ui, "Pasif"),
            Button::only_icon(&ui, Icon::Delete, "Sil").on_press(2),
            Button::new(&ui, "Ayrıntılar")
                .tip("Son değişiklikler")
                .on_press(3),
        ]
        .into()
    };
    let mut screen = Screen::new();
    screen.tab(view());
    let tree = screen.read(view());
    assert_eq!(tree.focus, find(&tree, "Sil").0);
    assert!(find(&tree, "Pasif").1.is_disabled());
    let details = &find(&tree, "Ayrıntılar").1;
    assert_eq!(details.description(), Some("Son değişiklikler"));
}

/// Neyi: ekran okuyucudan gelen basışın tek ileti olması. Niçin: istek ekran çizilirken işlenir;
/// silinmezse her çizimde yeniden basılmış olur. Nasıl: basış isteği verilir ve ekran iki kez
/// çizilir.
/// What: a press from a screen reader becomes one message. Why: the request is handled while
/// drawing; if it is not cleared, every drawing presses again. How: a press is requested and the
/// screen is drawn twice.
#[test]
fn a_screen_reader_press_becomes_the_message_once() {
    let mut screen = Screen::new();
    let tree = screen.read(save(false));
    let request = ActionRequest {
        action: Action::Click,
        target_tree: TreeId::ROOT,
        target_node: find(&tree, "Kaydet").0,
        data: None,
    };
    screen.with(save(false), |ui, renderer| {
        answer(&request, WINDOW, |operation| {
            ui.operate(renderer, operation)
        });
    });
    let draw = || Event::Window(window::Event::RedrawRequested(Instant::now()));
    assert_eq!(screen.send(save(false), draw()), [1]);
    assert!(screen.send(save(false), draw()).is_empty());
}

/// Neyi: okların seçimi değiştirmesi ve sağdan sola dilde yer değiştirmesi. Niçin: Arapçada sonraki
/// seçenek soldadır; ok ters yöne giderse kullanıcı şaşırır. Nasıl: aynı liste iki dilde oklarla
/// gezilir.
/// What: the arrows choose and swap sides in right to left languages. Why: in Arabic the next
/// option is on the left; an arrow that goes the other way confuses the user. How: the same list is
/// walked with the arrows in two languages.
#[test]
fn arrows_choose_and_swap_sides_in_right_to_left_languages() {
    let view = |locale, selected: u8| -> Element<'_, u8> {
        let options =
            [(0, "Bir"), (1, "İki"), (2, "Üç")].map(|(value, text)| (value, text.to_owned()));
        Segments::new(&ui(locale), "Sayı", options, &selected, |value| value).into()
    };
    for (locale, forward, back) in [
        (Locale::TURKISH, Named::ArrowRight, Named::ArrowLeft),
        (Locale::ARABIC, Named::ArrowLeft, Named::ArrowRight),
    ] {
        let mut screen = Screen::new();
        screen.tab(view(locale, 0));
        assert_eq!(screen.key(view(locale, 0), forward), [1]);
        assert_eq!(screen.key(view(locale, 1), Named::ArrowDown), [2]);
        assert_eq!(screen.key(view(locale, 0), back), [2]);
        let tree = screen.read(view(locale, 1));
        assert_eq!(find(&tree, "Sayı").1.role(), Role::RadioGroup);
        assert_eq!(
            tree.focus,
            find(&tree, "İki").0,
            "odakta seçili olan okunur"
        );
    }
}

/// Neyi: Enter basılı tutulunca işin yinelenmemesi. Niçin: sistem basılı tuşu saniyede onlarca kez
/// bildirir; kayıt defalarca gönderilir. Nasıl: yineleme işaretli bir tuş olayı verilir.
/// What: holding Enter does not repeat the work. Why: the system reports a held key tens of times a
/// second, and a record would be sent again and again. How: a key event marked as repeated is
/// given.
#[test]
fn holding_enter_does_not_repeat_the_press() {
    let mut screen = Screen::new();
    screen.tab(save(false));
    let Event::Keyboard(keyboard::Event::KeyPressed {
        key,
        modified_key,
        physical_key,
        location,
        modifiers,
        text,
        ..
    }) = iced_test::simulator::press_key(Key::Named(Named::Enter), None)
    else {
        panic!("tuş");
    };
    let held = Event::Keyboard(keyboard::Event::KeyPressed {
        key,
        modified_key,
        physical_key,
        location,
        modifiers,
        text,
        repeat: true,
    });
    assert!(screen.send(save(false), held).is_empty());
}

/// Neyi: sağdan sola satırın sağ üstten başlaması ve okuma sırasının bozulmaması. Niçin: yalnız
/// görünüş ters çevrilirse ekran okuyucu ve Tab sondan başlar. Nasıl: taşan bir satırda düğmelerin
/// yeri ve ağaçtaki sırası okunur.
/// What: a right to left row starts at the top right and keeps the reading order. Why: if only the
/// look were turned, the screen reader and Tab would start from the end. How: the places of the
/// buttons and their order in the tree are read in a row that wraps.
#[test]
fn a_right_to_left_row_starts_at_the_top_right_and_keeps_the_reading_order() {
    let names = [
        "Bir", "İki", "Üç", "Dört", "Beş", "Altı", "Yedi", "Sekiz", "Dokuz", "On",
    ];
    let view = || -> Element<'_, u8> {
        let ui = ui(Locale::ARABIC);
        let buttons = names.map(|name| Button::new(&ui, name).on_press(1).into());
        ui.row(buttons.into()).wrap().into()
    };
    let mut screen = Screen::new();
    screen.tab(view());
    let tree = screen.read(view());
    assert_eq!(tree.focus, find(&tree, "Bir").0);
    let place = |name| find(&tree, name).1.bounds().expect("yeri");
    let (first, second, last) = (place("Bir"), place("İki"), place("On"));
    assert!((first.x1 - 600.0).abs() < 1.0 && second.x1 < first.x0);
    assert!(
        last.y0 > first.y1 && last.x1 > second.x0,
        "taşan satır da sağdan başlar"
    );
    let read: Vec<_> = tree
        .nodes
        .iter()
        .filter_map(|(_, node)| node.label())
        .collect();
    assert_eq!(read[1..], names);
}
