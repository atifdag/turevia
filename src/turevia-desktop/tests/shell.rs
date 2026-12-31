//! Uygulama çerçevesinin ve sayfa parçalarının klavye, fare ve ekran okuyucuyla davranışı.
//! How the frame of the app and the parts of a page behave with a keyboard, a mouse and a screen
//! reader.

mod common;

use common::app::{App, Draw};
use iced::keyboard::{Key, Modifiers, key::Named};
use iced::{Element, Point, mouse};
use turevia_desktop::{
    AppFrame, Button, Collapse, ContextMenu, Dialog, MenuButton, MenuItem, PanelView, Role, SignIn,
    SignInForm, SplitButton, Tabs, Ui, WindowWork,
};
use turevia_form::{Form, Submit};
use turevia_locale::Locale;
use turevia_shell::{Command, NavItem, NavWidth, Panel};
use turevia_theme::{Icon, size};

#[derive(Debug, Clone, PartialEq)]
enum Told {
    Go(String),
    Run(String),
    Width(NavWidth),
    Work(&'static str),
    Panel(Panel),
    Tab(usize),
    Did(&'static str),
}

/// Uygulamanın tuttuğu durum.
/// The state kept by the app.
struct Shown {
    current: String,
    width: NavWidth,
    panel: Panel,
    tab: usize,
    asks: bool,
}

fn open(width: f32, draw: Draw<Shown, Told>) -> App<Shown, Told> {
    let shown = Shown {
        current: "home".to_owned(),
        width: NavWidth::Wide,
        panel: Panel::new(300, 200, 500),
        tab: 0,
        asks: false,
    };
    App::new((width, 600.0), shown, draw, |shown, told| match told {
        Told::Go(id) => shown.current.clone_from(id),
        Told::Width(width) => shown.width = *width,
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
    .nav_width(shown.width, Told::Width)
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

/// Neyi: Ctrl+B ile menünün hâlleri ve ince menüde bölümün yanda açılması. Niçin: ince menüde
/// yalnız simge kalır; bölümün yerlerine başka yol yoktur. Nasıl: kısayola basılır, bölümün
/// menüsünden bir yer seçilir, iki kez daha basınca menünün geri geldiğine bakılır.
/// What: the states of the menu with Ctrl+B, and a section opening beside the slim menu. Why: only
/// icons remain in the slim menu and there is no other way to the places of a section. How: the
/// shortcut is pressed, a place is chosen from the menu of the section, and the menu is seen to
/// come back after two more presses.
#[test]
fn the_slim_menu_still_reaches_every_place() {
    let mut app = open(1200.0, frame);
    assert_eq!(app.command("b"), [Told::Width(NavWidth::Slim)]);
    app.go("Satış");
    app.key(Named::Enter);
    assert_eq!(app.key(Named::Enter), [Told::Go("orders".to_owned())]);
    app.command("b");
    assert!(app.node(Role::Button, "Satış").is_none());
    assert_eq!(app.command("b"), [Told::Width(NavWidth::Wide)]);
    assert!(app.node(Role::Button, "Satış").is_some());
}

/// Neyi: dar pencerede menünün sayfanın üstünde açılması. Niçin: örtülen sayfa klavyeyle
/// kullanılabilirse odak görünmeyen yerde kalır. Nasıl: menü düğmesine basılır, sayfanın
/// okunmadığına ve Esc'in odağı düğmeye döndürdüğüne bakılır; sonra bir yere gidilir.
/// What: the menu opening over the page in a narrow window. Why: if the covered page can be used
/// with the keyboard the focus stays in a place that is not seen. How: the menu button is pressed,
/// the page is seen not to be read and Esc to return the focus to the button; then a place is gone
/// to.
#[test]
fn the_menu_covers_a_narrow_page() {
    let mut app = open(500.0, frame);
    assert!(app.node(Role::Navigation, "Menü").is_none());
    app.go("Menü");
    app.key(Named::Enter);
    assert_eq!(app.focus(), "Menüde ara");
    assert!(app.node(Role::Button, "Sayfadaki").is_none());
    app.key(Named::Escape);
    assert_eq!(app.focus(), "Menü");
    assert!(app.node(Role::Button, "Sayfadaki").is_some());

    app.key(Named::Enter);
    let place = app.middle(Role::Link, "Ayarlar");
    let told = app.click(mouse::Button::Left, place);
    assert_eq!(told, [Told::Go("settings".to_owned())]);
    assert!(app.node(Role::Navigation, "Menü").is_none());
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

/// Neyi: sekmelerin oklarla değişmesi. Niçin: sağdan sola dilde ok ters çalışırsa kullanıcı yanlış
/// sekmeye gider. Nasıl: aynı ok Türkçede ve Arapçada basılır; Home ve End de denenir.
/// What: the tabs changing with the arrows. Why: if the arrow works the wrong way in a right-to-left
/// language the user goes to the wrong tab. How: the same arrow is pressed in Turkish and in
/// Arabic; Home and End are tried too.
#[test]
fn tabs_follow_the_reading_direction() {
    fn tabs(ui: &Ui, shown: &Shown) -> Element<'static, Told> {
        let names = ["Genel", "Notlar", "Geçmiş"].map(str::to_owned);
        let inside = ui.text(names[shown.tab].clone());
        let all = names.into_iter().enumerate();
        Tabs::new(ui, "Kayıt", all, &shown.tab, Told::Tab, inside).into()
    }
    let mut app = open(600.0, tabs);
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
