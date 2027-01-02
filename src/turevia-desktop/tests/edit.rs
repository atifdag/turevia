//! Yazı kutusunun sağ tık menüsü, boyu ve ekran okuyucudan yazılması.
//! The right-click menu of a text box, its height and writing to it from the screen reader.

use std::time::Instant;

use accesskit::{Action, ActionData, ActionRequest, Node, NodeId, Role, TreeId, TreeUpdate};
use iced::advanced::clipboard::{self, Clipboard};
use iced::advanced::renderer::{self, Headless};
use iced::futures::executor::block_on;
use iced::keyboard::{Key, key::Named};
use iced::{Element, Event, Font, Pixels, Point, Size, mouse, window};
use iced_test::runtime::{UserInterface, user_interface};
use turevia_desktop::{
    Button, Checkbox, CodeEditor, LongText, Naming, Part, PasswordBox, Select, TextBox, Ui, answer,
    read,
};
use turevia_locale::Locale;
use turevia_screens::Language;
use turevia_theme::Theme;
use turevia_validation::Input;

const WINDOW: Size = Size::new(600.0, 500.0);

/// Testin panosu.
/// The clipboard of the test.
#[derive(Default)]
struct Board(Option<String>);

impl Clipboard for Board {
    fn read(&self, _kind: clipboard::Kind) -> Option<String> {
        self.0.clone()
    }

    fn write(&mut self, _kind: clipboard::Kind, text: String) {
        self.0 = Some(text);
    }
}

type View = fn(&Ui, &str) -> Element<'static, String>;

/// Tek yazıyı tutan uygulama.
/// An app that holds a single text.
struct App {
    view: View,
    text: String,
    board: Board,
    cursor: mouse::Cursor,
    renderer: iced::Renderer,
    cache: Option<user_interface::Cache>,
}

impl App {
    fn new(view: View, text: &str) -> Self {
        let renderer =
            <iced::Renderer as Headless>::new(Font::DEFAULT, Pixels(14.0), Some("tiny-skia"));
        let mut app = Self {
            view,
            text: text.to_owned(),
            board: Board::default(),
            cursor: mouse::Cursor::Unavailable,
            renderer: block_on(renderer).expect("çizici"),
            cache: Some(user_interface::Cache::default()),
        };
        app.settle();
        app
    }

    fn build<T>(
        &mut self,
        act: impl FnOnce(
            &mut UserInterface<'_, String, iced::Theme, iced::Renderer>,
            &mut iced::Renderer,
            &mut Board,
        ) -> T,
    ) -> T {
        let ui = Ui {
            locale: Locale::TURKISH,
            ..Ui::new(Theme::TUREVIA, false)
        };
        let page = (self.view)(&ui, &self.text);
        let cache = self.cache.take().expect("önceki durum");
        let mut built = UserInterface::build(page, WINDOW, cache, &mut self.renderer);
        let result = act(&mut built, &mut self.renderer, &mut self.board);
        self.cache = Some(built.into_cache());
        result
    }

    /// Olayı gönderir; ekranın yeniden kurulması gerekiyorsa `true` döner.
    /// Sends the event; returns `true` if the screen has to be built again.
    fn update(&mut self, event: Event) -> bool {
        let cursor = self.cursor;
        let (messages, again) = self.build(|ui, renderer, board| {
            let mut messages = Vec::new();
            let (state, _) = ui.update(&[event], cursor, renderer, board, &mut messages);
            (messages, matches!(state, user_interface::State::Outdated))
        });
        let changed = !messages.is_empty();
        if let Some(text) = messages.into_iter().next_back() {
            self.text = text;
        }
        again || changed
    }

    fn settle(&mut self) {
        for _ in 0..10 {
            let now = window::Event::RedrawRequested(Instant::now());
            if !self.update(Event::Window(now)) {
                return;
            }
        }
        panic!("ekran durulmadı");
    }

    fn send(&mut self, event: Event) {
        self.update(event);
        self.settle();
    }

    fn key(&mut self, key: Named) {
        self.send(iced_test::simulator::press_key(Key::Named(key), None));
    }

    /// Kutunun başına, verilen düğmeyle basar.
    /// Presses near the start of the box with the given button.
    fn press(&mut self, button: mouse::Button) {
        let (_, node) = self.find(|node| BOXES.contains(&node.role()));
        let bounds = node.bounds().expect("kutunun yeri");
        self.press_at(bounds.x0 as f32 + 16.0, button);
    }

    /// Ekranın tepesindeki kutunun ilk satırına basar.
    /// Presses the first line of the box at the top of the screen.
    fn press_at(&mut self, x: f32, button: mouse::Button) {
        let (_, node) = self.find(|node| BOXES.contains(&node.role()));
        let bounds = node.bounds().expect("kutunun yeri");
        let at = Point::new(x, bounds.y0 as f32 + 14.0);
        self.cursor = mouse::Cursor::Available(at);
        for event in [
            mouse::Event::ButtonPressed(button),
            mouse::Event::ButtonReleased(button),
        ] {
            self.send(Event::Mouse(event));
        }
    }

    fn read(&mut self) -> TreeUpdate {
        self.build(|ui, renderer, _| {
            read("Deneme", WINDOW, 1.0, |operation| {
                ui.operate(renderer, operation);
            })
        })
    }

    fn find(&mut self, wanted: impl Fn(&Node) -> bool) -> (NodeId, Node) {
        let nodes = self.read().nodes;
        let found = nodes.into_iter().find(|(_, node)| wanted(node));
        found.expect("aranan öğe")
    }

    /// Açık menünün basılabilen satırları.
    /// The rows of the open menu that can be pressed.
    fn rows(&mut self) -> Vec<String> {
        let nodes = self.read().nodes;
        let rows = nodes.iter().map(|(_, node)| node);
        let rows = rows.filter(|node| node.role() == Role::MenuItem && !node.is_disabled());
        rows.filter_map(|node| node.label().map(str::to_owned))
            .collect()
    }

    /// Menüden adı verilen satırı, ilk harfiyle bulup seçer.
    /// Finds the named row of the menu by its first letter and chooses it.
    fn choose(&mut self, letter: &str) {
        let letter = Key::Character(letter.into());
        self.send(iced_test::simulator::press_key(letter, None));
        self.key(Named::Enter);
    }
}

const BOXES: [Role; 4] = [
    Role::TextInput,
    Role::PasswordInput,
    Role::MultilineTextInput,
    Role::ComboBox,
];

fn text_box(ui: &Ui, text: &str) -> Element<'static, String> {
    TextBox::new(ui, &Naming::new("Ad"), Input::at_end(text), |input| {
        input.text
    })
    .into()
}

fn long_text(ui: &Ui, text: &str) -> Element<'static, String> {
    LongText::new(ui, &Naming::new("Not"), text, |input| input.text).into()
}

fn code(ui: &Ui, text: &str) -> Element<'static, String> {
    CodeEditor::new(ui, "Kod", Language::Plain, text, |text| text).into()
}

fn locked(ui: &Ui, text: &str) -> Element<'static, String> {
    let naming = Naming::new("Ad").locked(true);
    TextBox::new(ui, &naming, Input::at_end(text), |input| input.text).into()
}

fn password(ui: &Ui, text: &str) -> Element<'static, String> {
    PasswordBox::new(ui, &Naming::new("Parola"), Input::at_end(text), |input| {
        input.text
    })
    .into()
}

/// Neyi: yazı kutularının sağ tık menüsü. Niçin: fareyle çalışan kişi yazıyı buradan kesip
/// yapıştırır; seçili yazı menü açılınca kaybolursa menü işe yaramaz. Nasıl: tek satırlık kutuda,
/// uzun metinde ve kod kutusunda sağ tıklanır; yazının tümü seçilir, kesilir ve geri yapıştırılır.
/// What: the right-click menu of the text boxes. Why: a person working with the mouse cuts and
/// pastes from here, and the menu is of no use if the selected text is lost when it opens. How: a
/// box of one line, a long text and a code box are right-clicked; the whole text is selected, cut
/// and pasted back.
#[test]
fn the_menu_of_a_box_cuts_and_pastes() {
    for view in [text_box as View, long_text, code] {
        let mut app = App::new(view, "Ada");
        app.press(mouse::Button::Right);
        assert_eq!(app.rows(), ["Yapıştır", "Tümünü seç"]);
        app.choose("t");
        assert!(app.rows().is_empty());
        app.press(mouse::Button::Right);
        assert_eq!(app.rows(), ["Kes", "Kopyala", "Yapıştır", "Tümünü seç"]);
        app.key(Named::Enter);
        assert_eq!(
            (app.text.as_str(), app.board.0.as_deref()),
            ("", Some("Ada"))
        );
        app.press(mouse::Button::Right);
        app.choose("y");
        assert_eq!(app.text, "Ada");
    }
}

/// Neyi: menünün yapılamayan işi sunmaması ve klavyeyle açılması. Niçin: parola panoya düşmemeli,
/// kilitli kutu değişmemelidir; fare kullanmayan da menüye ulaşmalıdır. Nasıl: iki kutuda da bütün
/// yazı seçilir, menü klavyeyle açılır, satırlarına bakılır ve Esc ile kapatılır; kilitli kutuda
/// Delete'e basılır.
/// What: the menu does not offer what cannot be done and opens from the keyboard. Why: a password
/// must not reach the clipboard and a locked box must not change; a person without a mouse must
/// reach the menu too. How: the whole text of both boxes is selected, the menu is opened from the
/// keyboard, its rows are looked at and it is closed with Esc; Delete is pressed in the locked box.
#[test]
fn the_menu_offers_only_what_can_be_done() {
    for (view, expected) in [
        (password as View, vec!["Yapıştır", "Tümünü seç"]),
        (locked, vec!["Kopyala", "Tümünü seç"]),
    ] {
        let mut app = App::new(view, "Ada");
        app.press(mouse::Button::Right);
        app.choose("t");
        app.key(Named::ContextMenu);
        assert_eq!(app.rows(), expected);
        app.key(Named::Escape);
        assert!(app.rows().is_empty());
        assert_eq!(app.text, "Ada");
    }
    let mut app = App::new(locked, "Ada");
    app.press(mouse::Button::Left);
    app.key(Named::Delete);
    assert_eq!(app.text, "Ada");
}

/// Neyi: ekran okuyucunun kutuya ve uygulamanın çizdiği öğeye yazması. Niçin: dikte ve ekran
/// okuyucu yazıyı tuşla değil bu istekle gönderir. Nasıl: her kutuya bir yazı isteği yollanır;
/// kilitli kutunun bu isteği sunmadığına bakılır.
/// What: the screen reader writes to a box and to an item drawn by the app. Why: dictation and
/// screen readers send a text with this request and not with keys. How: a request with a text is
/// sent to each box, and the locked box is seen not to offer the request.
#[test]
fn a_screen_reader_writes_to_a_box() {
    let own: View = |ui, text| {
        Part::new(Role::TextInput, "Hücre", ui.text(text.to_owned()))
            .value(text)
            .on_write(|text| text)
            .into()
    };
    for view in [text_box as View, long_text, code, password, own] {
        let mut app = App::new(view, "Ada");
        let (id, node) = app.find(|node| BOXES.contains(&node.role()));
        assert!(node.supports_action(Action::SetValue));
        let request = ActionRequest {
            action: Action::SetValue,
            target_tree: TreeId::ROOT,
            target_node: id,
            data: Some(ActionData::Value("Grace".into())),
        };
        app.build(|ui, renderer, _| {
            answer(&request, WINDOW, |operation| {
                ui.operate(renderer, operation);
            });
        });
        app.settle();
        assert_eq!(app.text, "Grace");
    }
    let (_, node) = App::new(locked, "Ada").find(|node| node.role() == Role::TextInput);
    assert!(node.is_read_only() && !node.supports_action(Action::SetValue));
}

/// Neyi: uygulamanın çizdiği öğenin durumu. Niçin: seçili ve kullanılamayan öğe ekran okuyucuda
/// ötekilerden ayırt edilmelidir. Nasıl: durumları verilen bir satır ve bir onay kutusu okunur.
/// What: the state of an item drawn by the app. Why: an item that is chosen or cannot be used must
/// be told apart in the screen reader. How: a row and a checkbox with their states are read.
#[test]
fn an_item_of_the_app_tells_its_state() {
    let view: View = |ui, _| {
        let row = Part::new(Role::TreeItem, "Belgeler", ui.text("Belgeler"))
            .selected(ui, true)
            .expanded(ui, false)
            .level(2, 1, 3)
            .on_press("basıldı".to_owned())
            .disabled(true);
        let tick = Part::new(Role::CheckBox, "Onay", ui.text("Onay")).checked(ui, true);
        ui.column(vec![row.into(), tick.into()]).into()
    };
    let mut app = App::new(view, "");
    let (_, row) = app.find(|node| node.role() == Role::TreeItem);
    assert_eq!(
        (row.is_selected(), row.is_expanded()),
        (Some(true), Some(false))
    );
    let place = (row.level(), row.position_in_set(), row.size_of_set());
    assert_eq!(place, (Some(2), Some(1), Some(3)));
    assert!(row.is_disabled() && !row.supports_action(Action::Click));
    let (_, tick) = app.find(|node| node.role() == Role::CheckBox);
    assert_eq!(tick.toggled(), Some(true.into()));
}

/// Neyi: alçak kutunun boyu ve gizli etiketin onay kutusunda da çizilmemesi. Niçin: araç çubuğunda
/// kutular düğmelerle aynı boyda durmalı, yanında yazan etiket ikinci kez görünmemelidir. Nasıl:
/// kutular ölçülür; adların ekran okuyucuda kaldığına bakılır.
/// What: the height of a compact box, and a hidden label not drawn by a checkbox either. Why: boxes
/// in a toolbar must be as tall as the buttons, and a label written beside must not be seen twice.
/// How: the boxes are measured, and the names are seen to stay in the screen reader.
#[test]
fn a_compact_box_is_as_tall_as_a_button_and_a_hidden_label_is_not_drawn() {
    let view: View = |ui, text| {
        let compact = Naming::new("Şube").compact();
        let options = vec![("06".to_owned(), "Ankara".to_owned())];
        let tick = |naming: &Naming| Checkbox::new(ui, naming, true, |_| String::new());
        ui.column(vec![
            TextBox::new(ui, &compact, Input::at_end(text), |input| input.text).into(),
            Select::new(ui, &compact, options, None, Option::unwrap_or_default).into(),
            Button::new(ui, "Kaydet").on_press(String::new()).into(),
            tick(&Naming::new("Uzun bir ad")).into(),
            tick(&Naming::new("Uzun bir ad").bare()).switch().into(),
        ])
        .into()
    };
    let mut app = App::new(view, "Ada");
    let mut size = |role| {
        let (_, node) = app.find(|node| node.role() == role);
        assert!(node.label().is_some_and(|name| !name.is_empty()));
        let bounds = node.bounds().expect("öğenin yeri");
        (bounds.width(), bounds.height())
    };
    assert_eq!(size(Role::TextInput).1, 36.0);
    assert_eq!(size(Role::ComboBox).1, 36.0);
    assert_eq!(size(Role::Button).1, 36.0);
    assert!(size(Role::CheckBox).0 > 80.0);
    assert!(size(Role::Switch).0 < 50.0);
}

/// Neyi: Arapça kutularda imleç. Niçin: imleç yazının ters ucunda çizilirse veya ok ters yöne
/// giderse kişi nereye yazdığını göremez. Nasıl: tek satırlık kutuda sol oktan sonra, uzun metinde
/// sağa dayanan Latin sözün başına basınca bir harf yazılır; çizilen imlecin sağda olduğuna bakılır.
/// What: the caret in Arabic boxes. Why: if the caret is drawn at the wrong end of the text or an
/// arrow goes the wrong way, a person cannot see where they write. How: a letter is written in the
/// one-line box after the left arrow, and in the long text after pressing at the start of a Latin
/// word aligned to the right; the drawn caret is seen to be on the right.
#[test]
fn the_caret_follows_arabic_text() {
    const ARABIC: fn(&Ui) -> Ui = |ui| Ui {
        locale: Locale::ARABIC,
        ..*ui
    };
    let mut app = App::new(|ui, text| text_box(&ARABIC(ui), text), "مرحبا");
    app.press(mouse::Button::Left);
    for key in [Named::Home, Named::ArrowLeft] {
        app.key(key);
    }
    app.send(iced_test::simulator::press_key(
        Key::Character("x".into()),
        Some("x".into()),
    ));
    assert_eq!(app.text, "مxرحبا");

    let view: View = |ui, text| long_text(&ARABIC(ui), text);
    let mut app = App::new(view, "Ada");
    app.press_at(WINDOW.width - 34.0, mouse::Button::Left);
    app.send(iced_test::simulator::press_key(
        Key::Character("x".into()),
        Some("x".into()),
    ));
    assert_eq!(app.text, "xAda");

    let mut app = App::new(view, "");
    app.press(mouse::Button::Left);
    let size = Size::new(WINDOW.width as u32, 60);
    let pixels = app.build(|ui, renderer, _| {
        let style = renderer::Style::default();
        ui.draw(
            renderer,
            &iced::Theme::Light,
            &style,
            mouse::Cursor::Unavailable,
        );
        renderer.screenshot(size, 1.0, iced::Color::WHITE)
    });
    let dark = |x: u32| pixels[((33 * size.width + x) * 4) as usize] < 90;
    assert!((5..20).all(|x| !dark(x)));
    assert!((size.width - 20..size.width - 5).any(dark));
}

/// Neyi: açık listede Home ve End. Niçin: uzun listede ilk ve son seçeneğe tek tuşla gidilir.
/// Nasıl: liste klavyeyle açılır, iki tuştan sonra Enter ile seçilir.
/// What: Home and End in an open list. Why: in a long list the first and the last option are one
/// key away. How: the list is opened from the keyboard and an option is chosen with Enter after
/// each key.
#[test]
fn home_and_end_go_to_the_ends_of_a_list() {
    let view: View = |ui, text| {
        let options = ["ankara", "bursa", "izmir"].map(|one| (one.to_owned(), one.to_owned()));
        let naming = Naming::new("Şehir");
        let pick = Option::unwrap_or_default;
        let list = Select::new(ui, &naming, options.to_vec(), Some(text), pick);
        list.empty_row(false).into()
    };
    let mut app = App::new(view, "bursa");
    app.press(mouse::Button::Left);
    for (key, expected) in [(Named::End, "izmir"), (Named::Home, "ankara")] {
        app.key(key);
        app.key(Named::Enter);
        assert_eq!(app.text, expected);
        app.key(Named::Enter);
    }
}
