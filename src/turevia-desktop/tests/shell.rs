//! Uygulama çerçevesinin ve sayfa parçalarının klavye, fare ve ekran okuyucuyla davranışı.
//! How the frame of the app and the parts of a page behave with a keyboard, a mouse and a screen
//! reader.

mod common;

use common::{App, Draw};
use iced::keyboard::{Key, Modifiers, key::Named};
use iced::{Element, Point, mouse};
use turevia_desktop::{
    AppFrame, AuthenticatorSetup, Button, CodeForm, Collapse, ContextMenu, DeviceList, Dialog,
    FormEvent, MenuButton, MenuItem, PanelView, Role, SignIn, SignInForm, SplitButton, Tabs, Ui,
    WindowWork,
};
use turevia_form::{Form, Submit};
use turevia_locale::Locale;
use turevia_screens::{CodeWay, SignedDevice, code_form};
use turevia_shell::{Command, NavItem, Panel, Region};
use turevia_theme::{Icon, size};

#[derive(Debug, Clone, PartialEq)]
enum Told {
    Go(String),
    Run(String),
    Nav(Panel),
    Work(&'static str),
    Panel(Panel),
    Tab(usize),
    Did(&'static str),
}

/// Uygulamanın tuttuğu durum.
/// The state kept by the app.
struct Shown {
    current: String,
    nav: Panel,
    panel: Panel,
    tab: usize,
    asks: bool,
}

fn open(width: f32, draw: Draw<Shown, Told>) -> App<Shown, Told> {
    let shown = Shown {
        current: "home".to_owned(),
        nav: Panel::NAVIGATION,
        panel: Panel::new(300, 200, 500),
        tab: 0,
        asks: false,
    };
    App::new((width, 600.0), shown, draw, |shown, told| match told {
        Told::Go(id) => shown.current.clone_from(id),
        Told::Nav(panel) => shown.nav = *panel,
        Told::Panel(panel) => shown.panel = *panel,
        Told::Tab(tab) => shown.tab = *tab,
        _ => {}
    })
}

fn frame(ui: &Ui, shown: &Shown) -> Element<'static, Told> {
    let items = vec![
        NavItem::new("home", "Pano"),
        NavItem::section("sales", "Satış", [NavItem::new("orders", "Siparişler")]),
    ];
    let page = Button::new(ui, "Sayfadaki").on_press(Told::Did("sayfa"));
    let work = |work| {
        Told::Work(match work {
            WindowWork::Drag => "taşı",
            WindowWork::Maximize => "kapla",
            WindowWork::Resize(_) => "boyutla",
            _ => "öteki",
        })
    };
    let icon = |id: &str| if id == "home" { Icon::Home } else { Icon::File };
    let ask = || Dialog::delete(ui, "Ada", Told::Did("sil"), Told::Did("vazgeç"));
    AppFrame::new(
        ui,
        "Deneme",
        items,
        shown.current.clone(),
        icon,
        Told::Go,
        page,
    )
    .pinned(vec![NavItem::new("settings", "Ayarlar")])
    .commands(vec![Command::new("new", "Yeni sipariş")], Told::Run)
    .navigation(shown.nav, Told::Nav)
    .window(false, work)
    .dialog(shown.asks.then(ask))
    .tool(Button::only_icon(ui, Icon::Star, "Araç").on_press(Told::Did("araç")))
    .into()
}

/// Neyi: menüde oklarla gezme, bölümün açılması ve gidilen yerin işaretlenmesi. Niçin: menü
/// yalnız fareyle çalışırsa klavye kullanan uygulamada gezemez. Nasıl: Pano'dan aşağı inilir, bölüm
/// Enter ile açılır, içindeki yere gidilir ve seçili olduğu okunur.
/// What: walking the menu with the arrows, a section opening and the place gone to being marked.
/// Why: if the menu works only with a mouse, a keyboard user cannot move in the app. How: one goes
/// down from the dashboard, opens the section with Enter, goes to the place in it and reads that it
/// is selected.
#[test]
fn the_menu_is_walked_with_the_arrows() {
    let mut app = open(1200.0, frame);
    app.go("Pano");
    app.key(Named::ArrowDown);
    assert_eq!(app.focus(), "Satış");
    app.key(Named::Enter);
    app.key(Named::ArrowDown);
    assert_eq!(app.focus(), "Siparişler");
    assert_eq!(app.key(Named::Enter), [Told::Go("orders".to_owned())]);
    let place = app.node(Role::Link, "Siparişler").expect("yer");
    assert_eq!(place.is_selected(), Some(true));
    app.key(Named::ArrowDown);
    assert_eq!(app.focus(), "Ayarlar");
}

/// Neyi: uygulama başka yere geçince öteki bölümlerin kapanması ve yeni yerin satırının görünmesi.
/// Niçin: açık bölümler birikirse menü uzar ve seçili satır ekranın dışında kalır. Nasıl: kısa bir
/// pencerede üstteki uzun bölüm açıkken alttaki uzun bölümün son yerine geçilir, satırın yeri
/// ölçülür.
/// What: the other sections close and the row of the new place is seen when the app goes to another
/// place. Why: if open sections pile up the menu grows and the chosen row stays off the screen. How:
/// in a short window, while the long section above is open, the last place of the long section below
/// is gone to and the place of the row is measured.
#[test]
fn going_to_a_place_closes_the_other_sections_and_shows_its_row() {
    fn long(ui: &Ui, shown: &Shown) -> Element<'static, Told> {
        let places = |name: &str| (0..20).map(|at| format!("{name}{at}")).collect::<Vec<_>>();
        let section = |name: &str| {
            let places = places(name).into_iter();
            NavItem::section(name, name, places.map(|id| NavItem::new(id.clone(), id)))
        };
        let items = vec![section("a"), section("b")];
        let page = Button::new(ui, "Sayfadaki").on_press(Told::Did("sayfa"));
        let icon = |_: &str| Icon::File;
        AppFrame::new(
            ui,
            "Deneme",
            items,
            shown.current.clone(),
            icon,
            Told::Go,
            page,
        )
        .into()
    }
    let mut app = open(1200.0, long);
    app.shown.current = "a0".to_owned();
    app.settle();
    assert!(app.node(Role::Link, "a0").is_some());
    app.shown.current = "b19".to_owned();
    app.settle();
    assert!(app.node(Role::Link, "a0").is_none());
    let row = app.middle(Role::Link, "b19");
    assert!((0.0..600.0).contains(&row.y), "satır {} noktasında", row.y);
}

/// Neyi: menüde arama. Niçin: kapalı bölümdeki yer aranınca görünmezse arama işe yaramaz. Nasıl:
/// kutuya bir harf öbeği yazılır, aşağı okla bulunan satıra inilir.
/// What: searching the menu. Why: the search is of no use if a place in a closed section is not
/// seen when searched for. How: a few letters are typed in the box and the arrow goes down to the
/// found row.
#[test]
fn searching_the_menu_opens_the_section() {
    let mut app = open(1200.0, frame);
    app.go("Menüde ara");
    app.write("sip");
    assert!(app.node(Role::Link, "Pano").is_none());
    app.key(Named::ArrowDown);
    app.key(Named::ArrowDown);
    assert_eq!(app.focus(), "Siparişler");
}

/// Neyi: menüyü atlayan düğme. Niçin: klavye kullanan her sayfada bütün menüyü geçmek zorunda
/// kalmamalı. Nasıl: ilk Tab ile odak düğmeye gelir, Enter odağı sayfaya götürür ve sonraki Tab
/// sayfadaki düğmededir.
/// What: the button that skips the menu. Why: a keyboard user must not have to pass the whole menu
/// on every page. How: the first Tab brings the focus to the button, Enter takes it to the page and
/// the next Tab is on the button in the page.
#[test]
fn the_first_stop_skips_the_menu() {
    let mut app = open(1200.0, frame);
    app.tab();
    assert_eq!(app.focus(), "İçeriğe geç");
    app.key(Named::Enter);
    app.tab();
    assert_eq!(app.focus(), "Sayfadaki");
}

/// Neyi: komut araması. Niçin: seçilen iş yanlış yere giderse veya kapanınca odak kaybolursa
/// kullanıcı nerede olduğunu bilemez. Nasıl: Ctrl+K ile açılır, uygulamanın işi ve menüdeki bir yer
/// aranıp seçilir, Esc ile kapanınca odağın yerinde olduğuna bakılır.
/// What: the command search. Why: if the chosen action goes to the wrong place, or the focus is
/// lost when it closes, the user does not know where they are. How: it is opened with Ctrl+K, an
/// action of the app and a place of the menu are searched for and chosen, and the focus is seen to
/// be in its place after Esc.
#[test]
fn the_search_runs_actions_and_goes_to_places() {
    let mut app = open(1200.0, frame);
    app.go("Sayfadaki");
    app.command("k");
    app.write("yeni");
    assert_eq!(app.key(Named::Enter), [Told::Run("new".to_owned())]);
    assert_eq!(app.focus(), "Sayfadaki");

    app.command("k");
    app.write("ayar");
    assert_eq!(app.key(Named::Enter), [Told::Go("settings".to_owned())]);

    app.go("Sayfadaki");
    app.command("k");
    assert_eq!(app.focus(), "Ara veya komut yaz");
    app.key(Named::Escape);
    assert_eq!(app.focus(), "Sayfadaki");
}

/// Neyi: ince gezinme panelinde bölümün yanda açılması ve panelin gizlenip geri gelmesi. Niçin: ince
/// panelde yalnız simge kalır; bölümün yerlerine başka yol yoktur. Nasıl: panel kendi düğmesiyle
/// inceltilir, bölümün menüsünden bir yer seçilir, Ctrl+B ile gizlenir, bir daha basınca yine ince
/// geldiğine bakılır.
/// What: a section opening beside the thin navigation pane, and the pane being hidden and coming
/// back. Why: only icons remain in the thin pane and there is no other way to the places of a
/// section. How: the pane is shrunk with its own button, a place is chosen from the menu of the
/// section, the pane is hidden with Ctrl+B and is seen to come back thin when pressed again.
#[test]
fn the_thin_pane_still_reaches_every_place() {
    let mut app = open(1200.0, frame);
    app.go("Gezinme panelini incelt");
    app.key(Named::Enter);
    assert!(app.shown.nav.is_thin());
    assert_eq!(app.focus(), "Gezinme panelini genişlet");
    app.go("Satış");
    app.key(Named::Enter);
    assert_eq!(app.key(Named::Enter), [Told::Go("orders".to_owned())]);
    app.command("b");
    assert!(app.node(Role::Button, "Satış").is_none());
    app.command("b");
    assert!(app.node(Role::Button, "Satış").is_some());
    assert!(app.shown.nav.is_thin());
}

/// Neyi: dar pencerede gezinme panelinin sayfanın üstünde açılması. Niçin: örtülen sayfa klavyeyle
/// kullanılabilirse odak görünmeyen yerde kalır. Nasıl: panelin düğmesine basılır, sayfanın
/// okunmadığına ve Esc'in odağı düğmeye döndürdüğüne bakılır; sonra bir yere gidilir.
/// What: the navigation pane opening over the page in a narrow window. Why: if the covered page can
/// be used with the keyboard the focus stays in a place that is not seen. How: the button of the
/// pane is pressed, the page is seen not to be read and Esc to return the focus to the button; then
/// a place is gone to.
#[test]
fn the_menu_covers_a_narrow_page() {
    let mut app = open(500.0, frame);
    assert!(app.node(Role::Navigation, "Gezinme paneli").is_none());
    app.go("Gezinme panelini göster");
    app.key(Named::Enter);
    assert_eq!(app.focus(), "Menüde ara");
    assert!(app.node(Role::Button, "Sayfadaki").is_none());
    app.key(Named::Escape);
    assert_eq!(app.focus(), "Gezinme panelini göster");
    assert!(app.node(Role::Button, "Sayfadaki").is_some());

    app.key(Named::Enter);
    let place = app.middle(Role::Link, "Ayarlar");
    let told = app.click(mouse::Button::Left, place);
    assert_eq!(told, [Told::Go("settings".to_owned())]);
    assert!(app.node(Role::Navigation, "Gezinme paneli").is_none());
    assert_eq!(app.shown.nav, Panel::NAVIGATION);
}

/// Üç paneli olan çerçeve; panellerin hâlini `Region::PANES` sırasıyla tutar.
/// A frame with three panes; it keeps the state of the panes in the order of `Region::PANES`.
fn with_panes(size: (f32, f32)) -> App<[Panel; 3], (usize, Panel)> {
    App::new(
        size,
        [Panel::NAVIGATION, Panel::DETAILS, Panel::BOTTOM],
        |ui, &[navigation, details, bottom]| {
            let items = vec![NavItem::new("home", "Pano")];
            let page = Button::new(ui, "Sayfadaki").on_press((1, details));
            let within = Button::new(ui, "Paneldeki").on_press((1, details));
            let go = move |_| (0, navigation);
            AppFrame::new(ui, "Deneme", items, "home", |_| Icon::Home, go, page)
                .navigation(navigation, |panel| (0, panel))
                .details(details, |panel| (1, panel), within)
                .bottom(bottom, |panel| (2, panel), ui.text("Sonuç"))
                .into()
        },
        |panels, &(at, panel)| panels[at] = panel,
    )
}

/// Bölgeyi dilden bağımsız kimliğiyle bulur; soldan, üstten, sağdan ve alttan sınırlarını verir.
/// Finds the region by its identity, in any language; gives its left, top, right and bottom borders.
fn place(app: &mut App<[Panel; 3], (usize, Panel)>, region: Region) -> Option<[f64; 4]> {
    let tree = app.read();
    let mut nodes = tree.nodes.iter().map(|(_, node)| node);
    let node = nodes.find(|node| node.author_id() == Some(region.id()))?;
    let bounds = node.bounds()?;
    Some([bounds.x0, bounds.y0, bounds.x1, bounds.y1])
}

/// Neyi: bölgelerin yerleri. Niçin: sağdan sola dilde panel yanlış yana düşerse veya bölgeler üst
/// üste binerse sayfa okunmaz. Nasıl: altı bölge kimliğiyle bulunur ve sınırları iki yönde
/// karşılaştırılır.
/// What: the places of the regions. Why: if a pane falls on the wrong side in a right-to-left
/// language, or regions overlap, the page cannot be read. How: the six regions are found by their
/// identity and their borders are compared in both directions.
#[test]
fn the_regions_stand_around_the_workspace() {
    let mut app = with_panes((1200.0, 720.0));
    for rtl in [false, true] {
        let mut find = |region| place(&mut app, region).expect("bölge");
        let [bar, work] = [Region::TitleBar, Region::Workspace].map(&mut find);
        let [nav, details, bottom] = Region::PANES.map(&mut find);
        let (first, last) = if rtl { (details, nav) } else { (nav, details) };
        assert!(bar[3] < work[1] && work[3] < bottom[1]);
        assert!(first[2] < work[0] && work[2] < last[0]);
        assert_eq!((nav[1], nav[3]), (details[1], details[3]));
        assert_eq!((bottom[0], bottom[2]), (work[0], work[2]));
        assert_eq!(bottom[3], nav[3]);
        app.locale = Locale::ARABIC;
        app.settle();
    }
}

/// Neyi: üç panelin aynı hareketleri tanıması. Niçin: biri başka davranırsa kullanıcı her paneli
/// ayrı öğrenir. Nasıl: her panel üst çubuktaki düğmesiyle ve kısayoluyla gizlenip açılır, kendi
/// düğmesiyle inceltilip genişletilir, kenarından sürüklenerek büyütülür, inceltilir, kapatılır ve
/// çift tıkla ilk boyutuna döndürülür.
/// What: the three panes knowing the same moves. Why: if one behaves differently the user has to
/// learn each pane. How: every pane is hidden and shown with its button in the title bar and with
/// its shortcut, shrunk and widened with its own button, grown, shrunk and closed by dragging its
/// edge, and brought back to its first size with a double click.
#[test]
fn the_three_panes_know_the_same_moves() {
    let names = [
        ["Gezinme panelini", "b"],
        ["Ayrıntı panelini", "b"],
        ["Alt paneli", "j"],
    ];
    let first = [Panel::NAVIGATION, Panel::DETAILS, Panel::BOTTOM];
    for (at, region) in Region::PANES.into_iter().enumerate() {
        let mut app = with_panes((1200.0, 720.0));
        let [name, letter] = names[at];
        let left = mouse::Button::Left;
        for (act, thin, open) in [
            ("gizle", false, false),
            ("göster", false, true),
            ("incelt", true, true),
            ("genişlet", false, true),
        ] {
            let button = app.middle(Role::Button, &format!("{name} {act}"));
            app.click(left, button);
            let now = app.shown[at];
            assert_eq!((now.is_thin(), now.is_open()), (thin, open), "{name} {act}");
            assert_eq!(place(&mut app, region).is_some(), open, "{name} {act}");
        }
        let mut keys = Modifiers::COMMAND;
        if region == Region::Details {
            keys |= Modifiers::ALT;
        }
        for open in [false, true] {
            app.press(Key::Character(letter.into()), keys, None);
            assert_eq!(app.shown[at].is_open(), open, "{name}");
        }

        // Kenar, panelin çalışma alanına bakan yanındadır; büyütmek içeriye doğru çekmektir.
        // The edge is on the side of the pane that faces the workspace; growing pulls it inward.
        let edge = |app: &mut App<_, _>| {
            let [x0, y0, x1, y1] = place(app, region).expect("panel");
            let middle = |a: f64, b: f64| f64::midpoint(a, b) as f32;
            match region {
                Region::Navigation => (Point::new(x1 as f32 + 3.0, middle(y0, y1)), [1.0, 0.0]),
                Region::Details => (Point::new(x0 as f32 - 3.0, middle(y0, y1)), [-1.0, 0.0]),
                _ => (Point::new(middle(x0, x1), y0 as f32 - 3.0), [0.0, -1.0]),
            }
        };
        let pull = |app: &mut App<_, _>, by: f32| {
            let (from, [x, y]) = edge(app);
            app.drag(from, Point::new(from.x + x * by, from.y + y * by));
        };
        let size = first[at].size();
        pull(&mut app, 40.0);
        assert_eq!(app.shown[at].size(), size + 40, "{name}");
        let to_strip = -((size + 40 - first[at].strip()) as f32);
        pull(&mut app, to_strip);
        assert!(app.shown[at].is_thin(), "{name}");
        pull(&mut app, -(first[at].strip() as f32));
        assert!(!app.shown[at].is_open(), "{name}");
        app.press(Key::Character(letter.into()), keys, None);
        let (on, _) = edge(&mut app);
        app.click(left, on);
        app.click(left, on);
        assert_eq!(app.shown[at], first[at], "{name}");
    }
}

/// Neyi: tutulan kenarın fareyi gecikmeden izlemesi. Niçin: yerleşim bir adım geride kalırsa panel
/// pencerenin dışına taşar ve düğmesi görünmez. Nasıl: hareket açıkken ayrıntı panelinin kenarı
/// çekilir; fare bırakılmadan panelin iki sınırı okunur.
/// What: a held edge following the mouse without delay. Why: if the layout stays one step behind,
/// the pane runs out of the window and its button is not seen. How: with motion on, the edge of the
/// details pane is pulled and both borders of the pane are read before the mouse is let go.
#[test]
fn a_held_edge_stays_under_the_mouse() {
    let mut app = with_panes((1200.0, 720.0));
    app.still = false;
    let [x0, y0, x1, y1] = place(&mut app, Region::Details).expect("panel");
    let from = Point::new(x0 as f32 - 3.0, f64::midpoint(y0, y1) as f32);
    let to = Point::new(from.x - 20.0, from.y);
    app.at(mouse::Event::CursorMoved { position: from }, from);
    app.at(mouse::Event::ButtonPressed(mouse::Button::Left), from);
    app.at(mouse::Event::CursorMoved { position: to }, to);
    let now = place(&mut app, Region::Details).expect("panel");
    assert_eq!(now, [x0 - 20.0, y0, x1, y1]);
}

/// Neyi: gizlenen panelde kalan odak. Niçin: odak görünmeyen düğmede kalırsa klavye kullanan nerede
/// olduğunu bilemez. Nasıl: odak ayrıntı panelindeyken panel kısayolla gizlenir, odağın üst
/// çubuktaki düğmesinde olduğuna bakılır; çalışma alanındaki odağın ise yerinde kaldığı görülür.
/// What: a focus left in a hidden pane. Why: if the focus stays on a button that is not seen, a
/// keyboard user does not know where they are. How: while the focus is in the details pane the pane
/// is hidden with its shortcut and the focus is seen to be on its button in the title bar; a focus
/// in the workspace is seen to stay in place.
#[test]
fn a_hidden_pane_gives_the_focus_back() {
    let mut app = with_panes((1200.0, 720.0));
    let keys = Modifiers::COMMAND | Modifiers::ALT;
    app.go("Paneldeki");
    app.press(Key::Character("b".into()), keys, None);
    app.settle();
    assert_eq!(app.focus(), "Ayrıntı panelini göster");
    app.go("Sayfadaki");
    app.press(Key::Character("b".into()), keys, None);
    app.settle();
    assert_eq!(app.focus(), "Sayfadaki");
}

/// Neyi: daralan pencere. Niçin: küçük ekranda paneller çalışma alanını yutmamalı, pencere büyüyünce
/// kullanıcının seçimi geri gelmeli. Nasıl: orta ende gezinme panelinin kendiliğinden inceldiğine,
/// dar ende ayrıntı panelinin sayfanın üstünde açılıp Esc ile kapandığına ve panellerin saklanan
/// hâlinin hiç değişmediğine bakılır.
/// What: a window getting narrow. Why: on a small screen the panes must not swallow the workspace,
/// and the user's choice must come back when the window grows. How: the navigation pane is seen to
/// get thin by itself at medium width, the details pane to open over the page at narrow width and
/// close with Esc, and the kept state of the panes not to change at all.
#[test]
fn a_narrow_window_lends_the_panes_the_workspace() {
    let mut app = with_panes((1000.0, 720.0));
    let before = app.shown;
    let [x0, _, x1, _] = place(&mut app, Region::Navigation).expect("gezinme");
    assert_eq!(x1 - x0, f64::from(Panel::NAVIGATION.strip()));

    app.resize((700.0, 720.0));
    assert!(place(&mut app, Region::Navigation).is_none());
    assert!(place(&mut app, Region::Details).is_none());
    app.go("Ayrıntı panelini göster");
    app.key(Named::Enter);
    assert!(place(&mut app, Region::Details).is_some());
    assert!(app.node(Role::Button, "Sayfadaki").is_none());
    app.key(Named::Escape);
    assert!(place(&mut app, Region::Details).is_none());
    assert_eq!(app.focus(), "Ayrıntı panelini göster");

    app.resize((1200.0, 720.0));
    assert!(
        Region::PANES
            .iter()
            .all(|&one| place(&mut app, one).is_some())
    );
    assert_eq!(app.shown, before);
}

/// Neyi: komut aramasından panel gizleme. Niçin: üst çubuktaki düğmeyi bilmeyen kullanıcı paneli
/// yazarak bulur. Nasıl: aramaya panelin adı yazılır, Enter'a basılır, panelin gizlendiğine bakılır.
/// What: hiding a pane from the command search. Why: a user who does not know the button in the
/// title bar finds the pane by typing. How: the name of the pane is typed in the search, Enter is
/// pressed and the pane is seen to be hidden.
#[test]
fn the_search_hides_a_pane() {
    let mut app = with_panes((1200.0, 720.0));
    app.command("k");
    app.write("alt panel");
    app.key(Named::Enter);
    assert!(!app.shown[2].is_open());
    assert!(place(&mut app, Region::Bottom).is_none());
}

/// Neyi: pencerenin üst çubuktan taşınması, kenarından boyutlanması ve çift tıkla büyümesi. Niçin:
/// çerçevesiz pencereyi bunlar olmadan kullanıcı yerinden oynatamaz; çubuktaki düğme de pencereyi
/// taşımamalıdır. Nasıl: çubuğun boş yerine, bir düğmesine, pencerenin köşesine ve sayfaya basılır.
/// What: moving the window by the top bar, resizing it by the edge and growing it with a double
/// click. Why: without these the user cannot move a window that has no frame, and a button in the
/// bar must not move the window. How: the empty part of the bar, a button of it, the corner of the
/// window and the page are pressed.
#[test]
fn the_window_is_held_by_its_bar_and_edges() {
    let mut app = open(1200.0, frame);
    let left = mouse::Button::Left;
    let bar = Point::new(160.0, 50.0);
    assert_eq!(app.click(left, bar), [Told::Work("taşı")]);
    assert_eq!(app.click(left, bar), [Told::Work("kapla")]);
    let tool = app.middle(Role::Button, "Araç");
    assert_eq!(app.click(left, tool), [Told::Did("araç")]);
    // macOS'te kenarları sistem tutar; uygulama oraya basılınca bir şey yapmaz.
    // On macOS the system holds the edges; the app does nothing when they are pressed.
    let corner = app.click(left, Point::new(1199.0, 599.0));
    if cfg!(target_os = "macos") {
        assert_eq!(corner, []);
    } else {
        assert_eq!(corner, [Told::Work("boyutla")]);
    }
    assert_eq!(app.click(left, Point::new(700.0, 400.0)), []);
    // Soru açıkken de pencere taşınır, arkadaki düğmeye basılamaz.
    // The window is moved while a question is open too, and a button behind cannot be pressed.
    app.shown.asks = true;
    app.settle();
    assert_eq!(app.click(left, bar), [Told::Work("taşı")]);
    assert_eq!(app.click(left, Point::new(700.0, 100.0)), []);
}

/// Neyi: sekmelerin oklarla değişmesi ve başladığı kenar. Niçin: sağdan sola dilde ok ters çalışırsa
/// kullanıcı yanlış sekmeye gider; sekmeler sol kenarda kalırsa başlıktan kopuk durur. Nasıl: aynı
/// ok Türkçede ve Arapçada basılır, Home ve End de denenir; ilk sekmenin iki dilde karşılıklı
/// kenarlara aynı uzaklıkta durduğuna bakılır.
/// What: the tabs changing with the arrows and the edge they start at. Why: if the arrow works the
/// wrong way in a right-to-left language the user goes to the wrong tab; if the tabs stay at the
/// left edge they stand apart from the heading. How: the same arrow is pressed in Turkish and in
/// Arabic, Home and End are tried too; the first tab is seen to be equally far from the opposite
/// edges in the two languages.
#[test]
fn tabs_follow_the_reading_direction() {
    fn tabs(ui: &Ui, shown: &Shown) -> Element<'static, Told> {
        let names = ["Genel", "Notlar", "Geçmiş"].map(str::to_owned);
        let inside = ui.text(names[shown.tab].clone());
        let all = names.into_iter().enumerate();
        Tabs::new(ui, "Kayıt", all, &shown.tab, Told::Tab, inside).into()
    }
    let mut app = open(600.0, tabs);
    let left = app.middle(Role::Tab, "Genel").x;
    app.go("Genel");
    app.key(Named::ArrowRight);
    assert_eq!((app.shown.tab, app.focus()), (1, "Notlar".to_owned()));
    app.key(Named::End);
    assert_eq!(app.shown.tab, 2);
    app.key(Named::ArrowRight);
    assert_eq!(app.shown.tab, 0);

    app.locale = Locale::ARABIC;
    app.key(Named::ArrowLeft);
    assert_eq!((app.shown.tab, app.focus()), (1, "Notlar".to_owned()));
    app.key(Named::Home);
    assert_eq!(app.shown.tab, 0);
    let right = 600.0 - app.middle(Role::Tab, "Genel").x;
    assert!(left < 100.0 && (left - right).abs() < 1.0, "{left} {right}");
}

/// Neyi: içeriğin menüsü. Niçin: yalnız sağ tıkla açılırsa klavye kullanan menüye ulaşamaz.
/// Nasıl: sağ tıklanır ve bir iş seçilir; sonra odaktaki düğmede Shift+F10 basılır, Esc'ten sonra
/// odağın aynı düğmede olduğuna bakılır.
/// What: the menu of the content. Why: if it opens only with a right click a keyboard user cannot
/// reach it. How: it is right-clicked and an action is chosen; then Shift+F10 is pressed on the
/// focused button, and the focus is seen to be on the same button after Esc.
#[test]
fn the_context_menu_opens_with_mouse_and_keyboard() {
    fn file(ui: &Ui, _: &Shown) -> Element<'static, Told> {
        let button = |name| Button::new(ui, name).on_press(Told::Did("düğme")).into();
        let content = ui.column(vec![button("Bir"), button("İki")]);
        let items = vec![
            MenuItem::new("Aç").on_press(Told::Did("aç")),
            MenuItem::new("Sil").on_press(Told::Did("sil")),
        ];
        ContextMenu::new(ui, "Dosya", items, content).into()
    }
    let mut app = open(600.0, file);
    app.click(mouse::Button::Right, Point::new(300.0, 20.0));
    assert_eq!(app.focus(), "Dosya");
    app.key(Named::ArrowDown);
    assert_eq!(app.key(Named::Enter), [Told::Did("sil")]);

    app.go("İki");
    app.press(Key::Named(Named::F10), Modifiers::SHIFT, None);
    assert!(app.node(Role::Menu, "Dosya").is_some());
    app.key(Named::Escape);
    assert!(app.node(Role::Menu, "Dosya").is_none());
    assert_eq!(app.focus(), "İki");
}

/// Neyi: ikili düğme. Niçin: ok, asıl işi yaparsa kullanıcı istemediği işi başlatır. Nasıl: iki
/// durak sırayla kullanılır.
/// What: the split button. Why: if the arrow does the main action the user starts something they did
/// not want. How: the two stops are used one after the other.
#[test]
fn a_split_button_has_two_actions() {
    fn save(ui: &Ui, _: &Shown) -> Element<'static, Told> {
        let main = Button::new(ui, "Kaydet").on_press(Told::Did("kaydet"));
        let others = vec![MenuItem::new("Kaydet ve kapat").on_press(Told::Did("kapat"))];
        SplitButton::new(ui, main, others).into()
    }
    let mut app = open(600.0, save);
    app.go("Kaydet");
    assert_eq!(app.key(Named::Enter), [Told::Did("kaydet")]);
    app.go("Daha fazla");
    assert_eq!(app.key(Named::Enter), []);
    assert_eq!(app.key(Named::Enter), [Told::Did("kapat")]);
}

/// Neyi: panelin kenarının klavye ve fareyle boyutlanması. Niçin: yalnız sürüklenirse klavye
/// kullanan paneli büyütemez; dar pencerede panel sayfanın altına inmelidir. Nasıl: oka basılır,
/// kenar sürüklenir, çift tıklanır, Enter ile kapatılır; sonra pencere daraltılır.
/// What: resizing the edge of the panel with the keyboard and the mouse. Why: if it is only dragged
/// a keyboard user cannot make the panel larger; in a narrow window the panel must go below the
/// page. How: an arrow is pressed, the edge is dragged and double-clicked, and it is closed with
/// Enter; then the window is made narrow.
#[test]
fn the_edge_of_a_panel_is_moved() {
    fn panel(ui: &Ui, shown: &Shown) -> Element<'static, Told> {
        let page = Button::new(ui, "Sayfa").on_press(Told::Did("sayfa"));
        let inside = ui.text("Ayrıntı");
        PanelView::new(ui, "Ayrıntılar", shown.panel, Told::Panel, page, inside).into()
    }
    let mut app = open(1000.0, panel);
    app.go("Panel boyutu");
    app.key(Named::ArrowLeft);
    assert_eq!(app.shown.panel.size(), 316);

    let from = app.middle(Role::Splitter, "Panel boyutu");
    let to = Point::new(from.x - 84.0, from.y);
    let left = mouse::Button::Left;
    app.at(mouse::Event::ButtonPressed(left), from);
    app.at(mouse::Event::CursorMoved { position: to }, to);
    app.at(mouse::Event::ButtonReleased(left), to);
    assert_eq!(app.shown.panel.size(), 400);

    app.key(Named::Enter);
    assert!(!app.shown.panel.is_open());
    assert!(app.node(Role::Region, "Ayrıntılar").is_none());

    app.shown.panel.toggle();
    app.resize((500.0, 600.0));
    let below = app.middle(Role::Region, "Ayrıntılar");
    let page = app.middle(Role::Button, "Sayfa");
    assert!(below.y > page.y);
    assert!(app.node(Role::Splitter, "Panel boyutu").is_none());
}

/// Neyi: açılıp kapanan bölüm ve kişi menüsü. Niçin: kapalı bölümün içi Tab sırasında kalırsa odak
/// görünmez; baş harflerden oluşan düğmenin adı okunmalıdır. Nasıl: bölüm klavyeyle açılıp kapanır,
/// menünün adı okunur.
/// What: the section that opens and closes, and the menu of a person. Why: if the inside of a closed
/// section stays in the Tab order the focus is not seen; the name of a button made of initials must
/// be read. How: the section is opened and closed with the keyboard and the name of the menu is
/// read.
#[test]
fn a_closed_section_is_not_reached() {
    fn page(ui: &Ui, _: &Shown) -> Element<'static, Told> {
        let inside = Button::new(ui, "İçerideki").on_press(Told::Did("iç"));
        let items = vec![MenuItem::new("Çıkış").on_press(Told::Did("çıkış"))];
        ui.column(vec![
            Collapse::new(ui, "Ayrıntılar", inside).into(),
            MenuButton::person(ui, "Ada Brook", items).into(),
        ])
        .into()
    }
    let mut app = open(600.0, page);
    assert!(app.node(Role::Button, "İçerideki").is_none());
    app.go("Ayrıntılar");
    app.key(Named::Space);
    app.go("İçerideki");
    app.go("Ayrıntılar");
    app.key(Named::Enter);
    assert!(app.node(Role::Button, "İçerideki").is_none());
    app.go("Ada Brook");
    app.key(Named::Enter);
    assert_eq!(app.key(Named::Enter), [Told::Did("çıkış")]);
}

/// Neyi: adın yanındaki seçim menüsünün klavyeyle çalışması ve yeri daralınca simgeye inmesi.
/// Niçin: menü dar yerde aramanın üstüne taşarsa çubuk okunmaz; simgeye inince basılamaz olursa
/// kullanıcı kurum değiştiremez. Nasıl: geniş pencerede menü Enter ile açılıp satırı seçilir; pencere
/// daraltılır, düğmenin daraldığı ölçülür ve yine çalıştığına bakılır.
/// What: the choice menu beside the name works with the keyboard and shrinks to its icon when its
/// room gets small. Why: if the menu spills over the search in a small room the bar cannot be read;
/// if it cannot be pressed once it is an icon the user cannot change the organization. How: in a
/// wide window the menu is opened with Enter and its row is chosen; the window is made narrower,
/// the button is measured to have shrunk and is seen to still work.
#[test]
fn the_switcher_works_and_shrinks_to_its_icon() {
    fn branches(ui: &Ui, shown: &Shown) -> Element<'static, Told> {
        let rows = vec![MenuItem::new("Kuzey Şube").on_press(Told::Did("kuzey"))];
        let menu = MenuButton::new(ui, "Merkez Şube", rows).icon(Icon::Home);
        let page = Button::new(ui, "Sayfadaki").on_press(Told::Did("sayfa"));
        let items = vec![NavItem::new("home", "Pano")];
        let tool = |name| Button::new(ui, name).on_press(Told::Did("araç"));
        let current = shown.current.clone();
        AppFrame::new(ui, "Deneme", items, current, |_| Icon::Home, Told::Go, page)
            .switcher(menu)
            .tool(tool("Birinci uzun araç"))
            .tool(tool("İkinci uzun araç"))
            .tool(tool("Üçüncü uzun araç"))
            .into()
    }
    let width = |app: &mut App<Shown, Told>| {
        let menu = app.node(Role::Button, "Merkez Şube").expect("menü");
        let place = menu.bounds().expect("yer");
        place.x1 - place.x0
    };
    let mut app = open(1400.0, branches);
    let wide = width(&mut app);
    app.go("Merkez Şube");
    app.key(Named::Enter);
    assert_eq!(app.key(Named::Enter), [Told::Did("kuzey")]);
    app.resize((960.0, 600.0));
    assert!(width(&mut app) < wide / 2.0);
    app.go("Merkez Şube");
    app.key(Named::Enter);
    assert_eq!(app.key(Named::Enter), [Told::Did("kuzey")]);
}

/// Neyi: üst çubuktakilerin alttaki bölgelere hizalanması ve yer daralınca davranışı. Niçin: çubuk
/// kendi başına dizilirse dağınık görünür; daralan pencerede bir düğme kaybolursa kullanıcı o işe
/// ulaşamaz, düğmeler üst üste binerse yanlışına basar. Nasıl: geniş pencerede seçim menüsünün,
/// araçların ve kapatma düğmesinin yeri bölgelerin kenarıyla iki yönde karşılaştırılır; panel
/// sürüklenince menünün onunla kaydığına bakılır; sonra pencere adım adım daraltılır, her adımda
/// düğmelerin hepsinin pencerede ve birbirinden ayrı durduğu ölçülür.
/// What: what is in the title bar being aligned to the regions below, and how it behaves when the
/// room shrinks. Why: a bar laid out on its own looks scattered; if a button is lost in a window
/// getting narrower the user cannot reach that action, and if buttons overlap the wrong one is
/// pressed. How: in a wide window the places of the choice menu, the tools and the close button are
/// compared with the edges of the regions in both directions; when a pane is dragged the menu is
/// seen to slide with it; then the window is made narrower step by step, and at each step all the
/// buttons are measured to be in the window and apart from each other.
#[test]
fn the_title_bar_follows_the_regions_and_keeps_its_buttons() {
    let first = [Panel::NAVIGATION, Panel::DETAILS, Panel::BOTTOM];
    let mut app = App::new(
        (1600.0, 720.0),
        first,
        |ui, &[navigation, details, bottom]| {
            let rows = vec![MenuItem::new("Kuzey Şube").on_press((1, details))];
            let menu = MenuButton::new(ui, "Merkez Şube", rows).icon(Icon::Home);
            let items = vec![NavItem::new("home", "Pano")];
            let page = Button::new(ui, "Sayfadaki").on_press((1, details));
            let go = move |_| (0, navigation);
            let tool = Button::only_icon(ui, Icon::Star, "Araç").on_press((1, details));
            AppFrame::new(ui, "Deneme", items, "home", |_| Icon::Home, go, page)
                .switcher(menu)
                .navigation(navigation, |panel| (0, panel))
                .details(details, |panel| (1, panel), ui.text("Ayrıntı"))
                .bottom(bottom, |panel| (2, panel), ui.text("Sonuç"))
                .window(false, move |_| (1, details))
                .tool(tool)
                .into()
        },
        |panels, &(at, panel)| panels[at] = panel,
    );
    let sides = |app: &mut App<_, _>, name: &str| {
        let bounds = app.node(Role::Button, name).and_then(|node| node.bounds());
        bounds.map(|bounds| [bounds.x0, bounds.x1])
    };
    // Düğmenin çevresindeki zemin iki piksel dışarı taşar.
    // The ground around the button goes out by two pixels.
    let near = |a: f64, b: f64| (a - b).abs() <= 3.0;
    for rtl in [false, true] {
        let page = place(&mut app, Region::Workspace).expect("sayfa");
        let menu = sides(&mut app, "Merkez Şube").expect("menü");
        let tool = sides(&mut app, "Araç").expect("araç");
        let start = if rtl {
            page[2] - menu[1]
        } else {
            menu[0] - page[0]
        };
        // macOS'te pencere düğmelerini sistem hep solda çizer: araçlar pencerenin sonuna, Arapçada
        // sistemin düğmelerine dayanır.
        // On macOS the system draws the window buttons, always on the left: the tools lean on the
        // end of the window, and in Arabic on the buttons of the system.
        let (end, wanted) = match (cfg!(target_os = "macos"), rtl) {
            (true, true) => (tool[0], 76.0),
            (true, false) => (1600.0 - tool[1], 17.0),
            (false, true) => (tool[0] - page[0], 25.0),
            (false, false) => (page[2] - tool[1], 25.0),
        };
        assert!(near(start, 25.0) && near(end, wanted), "{start} {end}");
        if !rtl && !cfg!(target_os = "macos") {
            let close = app.middle(Role::Button, "Kapat").x;
            let shrink = app.middle(Role::Button, "Ayrıntı panelini incelt").x;
            assert!((close - shrink).abs() < 1.0, "{close} {shrink}");
        }
        app.locale = if rtl { Locale::TURKISH } else { Locale::ARABIC };
        app.settle();
    }

    let before = sides(&mut app, "Merkez Şube").expect("menü")[0];
    let nav = place(&mut app, Region::Navigation).expect("panel");
    let from = Point::new(nav[2] as f32 + 3.0, 400.0);
    app.drag(from, Point::new(from.x + 40.0, from.y));
    let after = sides(&mut app, "Merkez Şube").expect("menü")[0];
    assert!(near(after - before, 40.0), "{before} {after}");

    for width in (420..=1600).rev().step_by(20) {
        app.resize((width as f32, 720.0));
        let mut names = vec!["Merkez Şube", "Ara veya komut yaz", "Araç"];
        if width > 560 {
            names.push("Ayrıntı paneli");
            names.push("Alt panel");
        }
        let tree = app.read();
        let nodes = tree.nodes.iter().map(|(_, node)| node);
        let mut bar: Vec<_> = nodes
            .filter(|node| node.role() == Role::Button)
            .filter_map(|node| Some((node.label()?.to_owned(), node.bounds()?)))
            .filter(|(name, _)| name != "İçeriğe geç")
            .filter(|(_, bounds)| bounds.y1 <= 64.0 && bounds.x1 > bounds.x0)
            .collect();
        for name in names {
            let found = bar.iter().any(|(own, _)| own.starts_with(name));
            assert!(found, "{width}: {name} yok: {bar:?}");
        }
        bar.sort_by(|a, b| a.1.x0.total_cmp(&b.1.x0));
        assert!(bar[0].1.x0 >= 0.0, "{width}: {bar:?}");
        let last = bar.last().expect("düğme").1.x1;
        assert!(last <= f64::from(width), "{width}: {bar:?}");
        for pair in bar.windows(2) {
            assert!(pair[0].1.x1 <= pair[1].1.x0, "{width}: {pair:?}");
        }
    }
}

/// Neyi: giriş bilgisinin hata ayıklama çıktısı. Niçin: parola günlüğe yazılırsa sızar. Nasıl:
/// çıktıda parola aranır.
/// What: the debug output of the sign-in data. Why: a password written to a log leaks. How: the
/// password is looked for in the output.
#[test]
fn the_password_is_not_in_debug_output() {
    let own = SignIn {
        email: "ada@example.com".to_owned(),
        password: "gizli-parola".to_owned(),
        stay: true,
    };
    assert!(!format!("{own:?}").contains("gizli-parola"));
}

/// Zorunlu alanlar boş gönderilir. Hata yazıları sonraki öğeye değmemeli, giriş düğmeleri
/// yazı kutuları kadar yüksek olmalı ve tek satırlık hatalar düğmelerin yerini değiştirmemeli.
/// The required fields are submitted empty. Error text must clear the next item, the sign-in
/// buttons must be as tall as the text boxes, and one-line errors must leave the buttons in place.
#[test]
fn sign_in_errors_fit_and_the_buttons_are_full_height() {
    let form = SignIn::form(Locale::TURKISH);
    let mut app = App::new(
        (360.0, 600.0),
        form,
        |ui, form: &Form| {
            let company = Button::new(ui, "Kurum hesabıyla gir").icon(Icon::User);
            SignInForm::new(ui, form, |_| ())
                .other(company.on_press(()))
                .into()
        },
        |_, ()| {},
    );
    let buttons = |app: &mut App<Form, ()>| {
        ["Giriş yap", "Kurum hesabıyla gir"].map(|name| {
            app.node(Role::Button, name)
                .and_then(|node| node.bounds())
                .expect(name)
        })
    };
    let before = buttons(&mut app);
    assert!(matches!(app.shown.submit(), Submit::Wrong("email")));
    let tree = app.read();
    let area = |role: Role| {
        tree.nodes
            .iter()
            .find(|(_, node)| node.role() == role)
            .and_then(|(_, node)| node.bounds())
            .expect("öğenin yeri")
    };
    let errors: Vec<_> = tree
        .nodes
        .iter()
        .filter(|(_, node)| node.role() == Role::Status)
        .map(|(_, node)| node.bounds().expect("hatanın yeri"))
        .collect();
    assert_eq!(errors.len(), 2);
    assert!(errors[0].y1 + f64::from(size::GAP / 2.0) <= area(Role::PasswordInput).y0);
    assert!(errors[1].y1 + f64::from(size::GAP / 2.0) <= area(Role::CheckBox).y0);
    assert_eq!(before, buttons(&mut app));
    assert!(
        before
            .iter()
            .all(|button| button.height() == f64::from(size::FIELD))
    );
}

/// Neyi: pencerenin boyutlanmasını. Niçin: Iced boyut değişince ekranı yeniden istemez, elindekini
/// ikinci kez kurar; içeriği bir kez veren parça burada çökerdi. Nasıl: çerçeve kurulur, aynı
/// ekrana yeni boyut verilir ve sayfanın hâlâ okunduğuna bakılır.
/// What: resizing the window. Why: when the size changes Iced does not ask for the screen again, it
/// sets up the one it has a second time; a part that gives its content once would crash here. How:
/// the frame is set up, the same screen is given a new size and the page must still be read.
#[test]
fn the_screen_stays_while_the_window_is_resized() {
    let mut app = open(1200.0, frame);
    let page = app.relayout((500.0, 600.0));
    assert!(page.nodes.iter().any(|(_, node)| node.role() == Role::Main));
}

/// Neyi: kodun yolunun değişmesini, kodun yeniden istenmesini, karekodun adını ve açık oturumun kapatılmasını.
/// Niçin: kişi koda ulaşamazsa hesabına giremez, tanımadığı cihazı çıkaramazsa hesabı açıkta kalır. Nasıl: kartlar
/// çizilir, düğmelere basılır ve uygulamaya ne söylendiğine bakılır.
/// What: the way of the code is changed, the code is asked for again, the QR code has a name and an open session is
/// closed. Why: a person who cannot reach the code cannot enter the account, and if a device that is not recognized
/// cannot be signed out the account stays exposed. How: the cards are drawn, the buttons are pressed and what the app
/// is told is looked at.
#[test]
fn the_steps_of_signing_in_tell_the_app() {
    #[derive(Debug, Clone)]
    enum Did {
        Form(FormEvent),
        Way(CodeWay),
        Close(String),
        Others,
    }
    struct Steps(Form, CodeWay, Vec<SignedDevice>);

    let device = |id: &str, is_own: bool| SignedDevice {
        id: id.to_owned(),
        name: "Chrome, Android".to_owned(),
        is_phone: !is_own,
        address: String::new(),
        seen: None,
        is_own,
    };
    let steps = Steps(
        code_form(Locale::TURKISH),
        CodeWay::Sms,
        vec![device("1", true), device("2", false)],
    );
    let mut app = App::new(
        (420.0, 1200.0),
        steps,
        |ui, Steps(form, way, devices): &Steps| {
            let link = "otpauth://totp/Deneme?secret=JBSWY3DP";
            ui.column(vec![
                CodeForm::new(ui, form, *way, Did::Form)
                    .ways([CodeWay::App, CodeWay::Sms], Did::Way)
                    .into(),
                AuthenticatorSetup::new(ui, form, link, "JBSWY3DP", Did::Form).into(),
                DeviceList::new(ui, devices, Did::Close, Did::Others).into(),
            ])
            .into()
        },
        |steps, did| match did {
            Did::Form(event) => drop(event.clone().apply::<()>(&mut steps.0)),
            Did::Way(way) => steps.1 = *way,
            Did::Close(id) => steps.2.retain(|one| one.id != *id),
            Did::Others => steps.2.retain(|one| one.is_own),
        },
    );
    assert!(app.has(Role::Image, "Karekod"));
    let again = app.press_on(Role::Button, "Kodu yeniden gönder");
    assert!(matches!(again[..], [Did::Way(CodeWay::Sms)]));
    app.press_on(Role::Button, "Doğrulama uygulamasını kullan");
    assert_eq!(app.shown.1, CodeWay::App);
    assert!(!app.has(Role::Button, "Kodu yeniden gönder"));
    app.press_on(Role::Button, "Oturumu kapat: Chrome, Android");
    assert_eq!(app.shown.2.len(), 1);
    assert!(!app.has(Role::Button, "Öteki oturumları kapat"));
}
