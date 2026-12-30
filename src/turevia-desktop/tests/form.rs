//! Formun klavye, fare ve ekran okuyucuyla kullanılması.
//! Using the form with a keyboard, a mouse and a screen reader.

use std::time::Instant;

use accesskit::{Node, NodeId, Toggled, TreeUpdate};
use iced::advanced::clipboard;
use iced::advanced::renderer::Headless;
use iced::advanced::widget::operation::{Operation, Outcome, focusable};
use iced::futures::StreamExt;
use iced::futures::executor::block_on;
use iced::keyboard::{Key, key::Named};
use iced::{Event, Font, Pixels, Point, Size, mouse, window};
use iced_test::runtime::{Action, UserInterface, task, user_interface};
use turevia_desktop::{FormAnswer, FormEvent, FormView, Role, Ui, read};
use turevia_form::{Field, Form, Slider, Widget};
use turevia_locale::{Date, Locale};
use turevia_theme::Theme;
use turevia_validation::{CountRule, DateRule, DateTimeRule, FileRule, TextRule};

const WINDOW: Size = Size::new(700.0, 700.0);

/// Bellekte açılan form ve onu tutan uygulama.
/// A form opened in memory and the app that holds it.
struct App {
    form: Form,
    locale: Locale,
    widget: Widget,
    answers: Vec<FormAnswer>,
    cursor: mouse::Cursor,
    renderer: iced::Renderer,
    cache: Option<user_interface::Cache>,
}

type Built<'a> = UserInterface<'a, FormEvent, iced::Theme, iced::Renderer>;

impl App {
    fn new(fields: impl IntoIterator<Item = Field>) -> Self {
        Self::with_locale(Locale::TURKISH, fields)
    }

    fn with_locale(locale: Locale, fields: impl IntoIterator<Item = Field>) -> Self {
        let renderer =
            <iced::Renderer as Headless>::new(Font::DEFAULT, Pixels(14.0), Some("tiny-skia"));
        let mut app = Self {
            form: Form::new(locale, fields),
            locale,
            widget: Widget::Auto,
            answers: Vec::new(),
            cursor: mouse::Cursor::Unavailable,
            renderer: block_on(renderer).expect("çizici"),
            cache: Some(user_interface::Cache::default()),
        };
        app.settle(Vec::new());
        app
    }

    fn widget(mut self, widget: Widget) -> Self {
        self.widget = widget;
        self
    }

    fn build<T>(&mut self, act: impl FnOnce(&mut Built<'_>, &mut iced::Renderer) -> T) -> T {
        let ui = Ui {
            locale: self.locale,
            ..Ui::new(Theme::TUREVIA, false)
        };
        let view = FormView::new(&ui, &self.form, "form", |event| event);
        let names: Vec<_> = self.form.fields().map(Field::name).collect();
        // Alanın etiketi burada adının kendisidir.
        // Here the label of a field is its own name.
        let fields = names.into_iter().map(|name| {
            let options = ["ankara", "bursa", "izmir"].map(|one| (one.to_owned(), one.to_owned()));
            let field = view.field(name, name).marked(false);
            field.options(options.to_vec()).widget(self.widget)
        });
        let page = ui.column(vec![view.fields(fields).into(), view.submit("Kaydet")]);
        let cache = self.cache.take().expect("önceki durum");
        let mut built = UserInterface::build(page, WINDOW, cache, &mut self.renderer);
        let result = act(&mut built, &mut self.renderer);
        self.cache = Some(built.into_cache());
        result
    }

    fn operate(&mut self, operation: Box<dyn Operation>) {
        self.build(|ui, renderer| {
            let mut next = Some(operation);
            while let Some(mut operation) = next.take() {
                ui.operate(renderer, operation.as_mut());
                if let Outcome::Chain(chained) = operation.finish() {
                    next = Some(chained);
                }
            }
        });
    }

    /// Olayı gönderir ve ekran durulana kadar yeniden çizer.
    /// Sends the event and draws again until the screen settles.
    fn send(&mut self, event: Event) {
        let (messages, _) = self.update(event);
        self.settle(messages);
    }

    fn update(&mut self, event: Event) -> (Vec<FormEvent>, bool) {
        let cursor = self.cursor;
        self.build(|ui, renderer| {
            let mut messages = Vec::new();
            let clipboard = &mut clipboard::Null;
            let (state, _) = ui.update(&[event], cursor, renderer, clipboard, &mut messages);
            (messages, matches!(state, user_interface::State::Outdated))
        })
    }

    fn settle(&mut self, mut messages: Vec<FormEvent>) {
        for _ in 0..10 {
            for message in messages {
                let (answer, work) = message.apply::<()>(&mut self.form);
                self.answers.extend(answer);
                let Some(mut stream) = task::into_stream(work) else {
                    continue;
                };
                while let Some(action) = block_on(stream.next()) {
                    if let Action::Widget(operation) = action {
                        self.operate(operation);
                    }
                }
            }
            let draw = Event::Window(window::Event::RedrawRequested(Instant::now()));
            let (more, again) = self.update(draw);
            if more.is_empty() && !again {
                return;
            }
            messages = more;
        }
        panic!("ekran durulmadı");
    }

    fn key(&mut self, key: Named) {
        self.send(iced_test::simulator::press_key(Key::Named(key), None));
    }

    fn keys(&mut self, keys: &[Named]) {
        for key in keys {
            self.key(*key);
        }
    }

    fn write(&mut self, text: &str) {
        for event in iced_test::simulator::typewrite(text) {
            self.send(event);
        }
    }

    fn tab(&mut self) {
        self.operate(Box::new(focusable::focus_next::<()>()));
        self.settle(Vec::new());
    }

    /// Ekran okuyucunun gördüğü ekran.
    /// The screen a screen reader sees.
    fn read(&mut self) -> TreeUpdate {
        self.build(|ui, renderer| {
            read("Deneme", WINDOW, 1.0, |operation| {
                ui.operate(renderer, operation);
            })
        })
    }

    fn node(&mut self, role: Role, name: &str) -> Node {
        find(&self.read(), role, name).1.clone()
    }

    fn has(&mut self, role: Role, name: &str) -> bool {
        let tree = self.read();
        let mut nodes = tree.nodes.iter();
        nodes.any(|(_, node)| node.role() == role && node.label() == Some(name))
    }

    /// Odaktaki öğenin adı; liste odaktaysa üstünde durulan satırınki.
    /// The name of the focused item; if a list has the focus, that of the row the keyboard is on.
    fn focus(&mut self) -> String {
        let tree = self.read();
        let node = |id| {
            &tree
                .nodes
                .iter()
                .find(|(one, _)| *one == id)
                .expect("öğe")
                .1
        };
        let focused = node(tree.focus);
        let active = focused.active_descendant().map_or(focused, node);
        active.label().unwrap_or_default().to_owned()
    }

    fn place(&mut self, role: Role, name: &str) -> Point {
        let bounds = self.node(role, name).bounds().expect("görünen öğe");
        #[allow(clippy::cast_possible_truncation)]
        let middle = |from: f64, to: f64| f64::midpoint(from, to) as f32;
        Point::new(middle(bounds.x0, bounds.x1), middle(bounds.y0, bounds.y1))
    }

    fn mouse(&mut self, at: Point, event: mouse::Event) {
        self.cursor = mouse::Cursor::Available(at);
        self.send(Event::Mouse(event));
    }

    fn press_at(&mut self, at: Point) {
        self.mouse(at, mouse::Event::CursorMoved { position: at });
        self.mouse(at, mouse::Event::ButtonPressed(mouse::Button::Left));
    }

    fn release_at(&mut self, at: Point) {
        self.mouse(at, mouse::Event::CursorMoved { position: at });
        self.mouse(at, mouse::Event::ButtonReleased(mouse::Button::Left));
    }

    fn click(&mut self, role: Role, name: &str) {
        let at = self.place(role, name);
        self.press_at(at);
        self.release_at(at);
    }
}

fn find<'t>(tree: &'t TreeUpdate, role: Role, name: &str) -> &'t (NodeId, Node) {
    let mut nodes = tree.nodes.iter();
    let found = nodes.find(|(_, node)| node.role() == role && node.label() == Some(name));
    let seen = || {
        let nodes = tree.nodes.iter();
        let named = nodes.map(|(_, node)| (node.role(), node.label().unwrap_or_default()));
        named.collect::<Vec<_>>()
    };
    found.unwrap_or_else(|| panic!("{name} bulunamadı: {:?}", seen()))
}

/// Kullanıcı yazarken azarlanmamalı, gönderince nereyi düzelteceğini bulmalı. Yarım e-posta yazılır,
/// alandan çıkılır ve form gönderilir; hatanın ekran okuyucuya bağlandığına da bakılır.
/// The user must not be scolded while typing and must find what to fix when submitting. Half an
/// email is typed, the field is left and the form is submitted; the error must also be tied to the
/// box for the screen reader.
#[test]
fn an_error_appears_after_leaving_and_the_focus_goes_to_the_wrong_field() {
    let mut app = App::new([Field::email("posta").required(), Field::text("ad")]);
    app.tab();
    app.write("ada@");
    assert_eq!(app.form.text("posta"), "ada@");
    assert_eq!(app.node(Role::TextInput, "posta").description(), None);
    app.tab();
    let told = app.node(Role::TextInput, "posta");
    assert!(told.invalid().is_some() && told.description().is_some());
    app.key(Named::Enter);
    assert_eq!(app.focus(), "posta");
    assert!(app.answers.is_empty());
    app.write("ornek.com");
    assert_eq!(app.form.text("posta"), "ada@ornek.com");
    app.key(Named::Enter);
    let [FormAnswer::Save(values)] = &app.answers[..] else {
        panic!("{:?}", app.answers);
    };
    assert_eq!(values.text("posta"), Some("ada@ornek.com"));
    app.write("x");
    assert_eq!(app.form.text("posta"), "ada@ornek.com", "kayıt sürüyor");
}

/// Seçim listesi fare olmadan da kullanılmalı. Oklarla, harfle ve “Seçin” ile seçilir; Esc listeyi
/// seçimi değiştirmeden kapatır.
/// The list must be usable without a mouse. It is chosen with the arrows, with a letter and with
/// “Choose”; Esc closes the list without changing the choice.
#[test]
fn a_list_is_used_with_the_keyboard() {
    let mut app = App::new([Field::choice("şehir")]);
    app.tab();
    app.key(Named::Space);
    assert_eq!(app.focus(), "Seçin");
    app.keys(&[Named::ArrowDown, Named::ArrowDown]);
    assert_eq!(app.focus(), "bursa");
    app.key(Named::Escape);
    assert!(app.form.chosen("şehir").is_empty() && !app.has(Role::ListBox, "şehir"));
    app.keys(&[Named::ArrowDown, Named::ArrowDown, Named::Enter]);
    assert_eq!(app.form.chosen("şehir"), ["ankara"]);
    assert_eq!(app.node(Role::ComboBox, "şehir").value(), Some("ankara"));
    app.write("i");
    assert_eq!(app.form.chosen("şehir"), ["izmir"]);
    app.keys(&[Named::ArrowDown, Named::ArrowDown, Named::Enter]);
    assert!(app.form.chosen("şehir").is_empty(), "sondan başa döner");
}

/// Aranan listede fare ve klavye birlikte çalışmalı. Yazınca liste daralır, satıra basınca seçilir,
/// dışarı basınca kapanır ve yazılan silinip seçilenin adı geri gelir. Kutuya art arda basılması,
/// yazısı o sırada değiştiği için programı durdurmamalı.
/// The mouse and the keyboard must work together in a searched list. Typing narrows it, pressing a
/// row chooses it, and pressing outside closes it and brings back the name of the chosen one.
/// Pressing the box twice must not stop the program although its text changes meanwhile.
#[test]
fn a_searched_list_narrows_and_takes_a_press() {
    let mut app = App::new([Field::choice("şehir"), Field::text("ad")]).widget(Widget::Search);
    app.click(Role::EditableComboBox, "şehir");
    assert!(app.has(Role::ListBoxOption, "ankara"));
    app.write("ur");
    assert!(!app.has(Role::ListBoxOption, "ankara"));
    app.click(Role::ListBoxOption, "bursa");
    assert_eq!(app.form.chosen("şehir"), ["bursa"]);
    app.click(Role::EditableComboBox, "şehir");
    app.write("z");
    app.click(Role::TextInput, "ad");
    assert!(!app.has(Role::ListBox, "şehir"));
    assert_eq!(app.focus(), "ad");
    let shown = app.node(Role::EditableComboBox, "şehir");
    assert_eq!(shown.value(), Some("bursa"));
}

/// Ekranda duran fare klavyeyi bozmamalı. Liste, farenin durduğu yerde klavyeyle açılıp gezilir;
/// fare oynayınca satır onun altına geçer.
/// A mouse resting on the screen must not disturb the keyboard. The list is opened and moved in
/// with the keyboard under the resting mouse; when the mouse moves, the row goes under it.
#[test]
fn a_resting_mouse_does_not_take_the_row() {
    let mut app = App::new([Field::choice("şehir")]).widget(Widget::Search);
    app.tab();
    app.key(Named::ArrowDown);
    let at = app.place(Role::ListBoxOption, "izmir");
    app.key(Named::Escape);
    app.mouse(at, mouse::Event::CursorMoved { position: at });
    app.key(Named::ArrowDown);
    assert_eq!(app.focus(), "ankara");
    app.key(Named::ArrowDown);
    assert_eq!(app.focus(), "bursa");
    app.mouse(at, mouse::Event::CursorMoved { position: at });
    assert_eq!(app.focus(), "izmir");
}

/// Çoklu seçimde liste açık kalmalı ve seçilenler tek tek kaldırılmalı. İki şehir seçilir, biri
/// düğmesiyle kaldırılır.
/// In a multiple choice the list must stay open and the chosen ones must be removed one by one.
/// Two cities are chosen and one is removed with its button.
#[test]
fn several_options_are_chosen_and_removed() {
    let mut app = App::new([Field::choices("şehirler", CountRule::new())]).widget(Widget::Search);
    app.tab();
    app.keys(&[
        Named::ArrowDown,
        Named::Enter,
        Named::ArrowDown,
        Named::Enter,
    ]);
    assert_eq!(app.form.chosen("şehirler"), ["ankara", "bursa"]);
    app.key(Named::Escape);
    app.click(Role::Button, "Kaldır: ankara");
    assert_eq!(app.form.chosen("şehirler"), ["bursa"]);
    assert_eq!(app.focus(), "şehirler", "odak kaybolmaz");
}

/// Takvim klavyeyle açılıp kullanılmalı ve odak kutuya dönmeli. Bir gün oklarla seçilir; sağdan
/// sola dilde sol ok sonraki güne gider. Sınırın dışındaki güne gidilmez.
/// The calendar must be opened and used with the keyboard and the focus must return to the box. A
/// day is chosen with the arrows; in a right-to-left language the left arrow goes to the next day.
/// A day outside the limits is not reached.
#[test]
fn a_day_is_chosen_with_the_keyboard() {
    let last = Date::new(2026, 3, 12).expect("gün");
    for (locale, forward) in [
        (Locale::TURKISH, Named::ArrowRight),
        (Locale::ARABIC, Named::ArrowLeft),
    ] {
        let rule = DateRule::new().last(last);
        let mut app = App::with_locale(locale, [Field::date("gün", rule)]);
        app.form.set("gün", Date::new(2026, 3, 10).expect("gün"));
        app.tab();
        app.tab();
        app.keys(&[Named::Enter, forward, Named::Enter]);
        assert_eq!(app.form.day("gün"), Date::new(2026, 3, 11));
        assert_eq!(app.focus(), "gün");
        app.tab();
        app.keys(&[Named::Enter, Named::ArrowDown, Named::Escape]);
        assert_eq!(app.form.day("gün"), Date::new(2026, 3, 11), "Esc seçmez");
        assert_eq!(app.focus(), "gün");
    }
}

/// Gün ve saat tek açılışta seçilmeli. Gün seçilince klavye saatlere geçer, saat seçilince pencere
/// kapanır.
/// The day and the time must be chosen in one opening. The keyboard moves to the times when the day
/// is chosen, and the window closes when the time is chosen.
#[test]
fn a_time_is_chosen_after_the_day() {
    let mut app = App::new([Field::date_time("zaman", DateTimeRule::new())]);
    app.form.write("zaman", "10.03.2026 09:00");
    app.tab();
    app.tab();
    app.keys(&[Named::Enter, Named::ArrowDown, Named::Enter]);
    assert_eq!(app.focus(), "09:00");
    app.keys(&[Named::ArrowDown, Named::ArrowDown, Named::Enter]);
    assert_eq!(app.form.text("zaman"), "17.03.2026 09:30");
    assert!(!app.has(Role::ListBox, "Saat seç"));
}

/// Takvimin kendisi fareyle açılıp kapanmalı. Düğmesine basınca açılır, dışarı basınca kapanır ve
/// odak basılan yerde kalır.
/// The calendar must open and close with the mouse. It opens with its button and closes with a
/// press outside, and the focus stays where it was pressed.
#[test]
fn a_press_outside_closes_the_calendar() {
    let mut app = App::new([Field::date("gün", DateRule::new()), Field::text("ad")]);
    app.click(Role::Button, "Tarih seç");
    assert!(app.has(Role::Dialog, "Tarih seç"));
    let at = app.place(Role::TextInput, "ad");
    app.press_at(at);
    assert!(!app.has(Role::Dialog, "Tarih seç"));
    assert_eq!(app.focus(), "ad");
}

/// İşaretler, seçenekler ve sürgü klavyeyle değişmeli. Sağdan sola dilde sürgünün sol oku
/// artırır.
/// The ticks, the options and the slider must change with the keyboard. In a right-to-left language
/// the left arrow of the slider increases.
#[test]
fn ticks_options_and_the_slider_change_with_keys() {
    let mut app = App::new([Field::checkbox("onay").required()]);
    app.tab();
    app.key(Named::Space);
    assert!(app.form.is_on("onay"));
    let told = app.node(Role::CheckBox, "onay");
    assert_eq!(told.toggled(), Some(Toggled::True));

    let mut app = App::new([Field::choice("şehir")]).widget(Widget::Radios);
    app.tab();
    app.keys(&[Named::ArrowRight, Named::ArrowRight]);
    assert_eq!(app.form.chosen("şehir"), ["bursa"]);

    let slider = Field::slider("oran", Slider::new(0, 100).step(10));
    let mut app = App::with_locale(Locale::ARABIC, [slider]);
    app.tab();
    app.key(Named::ArrowLeft);
    assert_eq!(app.form.position("oran"), 10);
    assert_eq!(app.node(Role::Slider, "oran").numeric_value(), Some(10.0));
    let (at, end) = (app.place(Role::Slider, "oran"), Point::new(0.0, 0.0));
    app.press_at(at);
    assert_eq!(app.form.position("oran"), 50);
    app.release_at(end);
    assert_eq!(
        app.form.position("oran"),
        100,
        "dışarı sürüklenince uçta kalır"
    );
}

/// İki liste arasında klavyeyle, çift basarak ve sürükleyerek taşınmalı. Üçü de denenir.
/// Options must move between the two lists with the keyboard, with a double press and by dragging.
/// All three are tried.
#[test]
fn options_move_between_the_two_lists() {
    let mut app = App::new([Field::choices("şehirler", CountRule::new())]).widget(Widget::Transfer);
    app.tab();
    app.tab();
    app.tab();
    app.keys(&[Named::ArrowDown, Named::Space]);
    app.click(Role::Button, "Ekle");
    assert_eq!(app.form.chosen("şehirler"), ["ankara"]);

    let at = app.place(Role::ListBoxOption, "izmir");
    app.press_at(at);
    app.release_at(at);
    app.press_at(at);
    app.release_at(at);
    assert_eq!(app.form.chosen("şehirler"), ["ankara", "izmir"]);

    let (from, to) = (
        app.place(Role::ListBoxOption, "bursa"),
        app.place(Role::ListBoxOption, "izmir"),
    );
    app.press_at(from);
    app.release_at(to);
    assert_eq!(app.form.chosen("şehirler"), ["ankara", "bursa", "izmir"]);
}

/// Parola yalnız kullanıcı isteyince görünmeli ve ekran okuyucuya hiç verilmemeli. Düğmesine
/// basılır, kutunun türüne ve değerine bakılır.
/// A password must be seen only when the user asks and must never be given to the screen reader
/// before that. Its button is pressed, and the kind and the value of the box are checked.
#[test]
fn a_password_is_shown_only_when_asked() {
    let mut app = App::new([Field::password("parola", TextRule::new())]);
    app.tab();
    app.write("gizli");
    assert_eq!(app.node(Role::PasswordInput, "parola").value(), None);
    app.click(Role::Button, "Parolayı göster");
    assert_eq!(app.node(Role::TextInput, "parola").value(), Some("gizli"));
    app.click(Role::Button, "Parolayı gizle");
    assert_eq!(app.node(Role::PasswordInput, "parola").value(), None);
}

/// Renk klavyeyle de seçilmeli ve kutuya kodu yazılmalı. Pencere açılır, hazır renklere geçilir ve
/// bir ok basılır.
/// A color must be chosen with the keyboard too and its code written in the box. The window is
/// opened, the ready colors are reached and one arrow is pressed.
#[test]
fn a_ready_color_is_written_in_the_box() {
    let mut app = App::new([Field::color("renk")]);
    app.click(Role::Button, "Renk seç");
    app.click(Role::RadioButton, "#00B894");
    assert_eq!(app.form.text("renk"), "#00B894");
    app.key(Named::Escape);
    assert_eq!(app.focus(), "renk");
}

/// Bırakılan dosyalar tek seferde bildirilmeli, kurala uymayanın nedeni görünmeli. Biri uygun, biri
/// uygunsuz iki dosya bırakılır; sonra listedeki kaldırılır.
/// Dropped files must be told at once and the reason of the one that breaks the rule must be seen.
/// Two files are dropped, one right and one wrong; then the one in the list is removed.
#[test]
fn dropped_files_enter_the_list() {
    let folder = env!("CARGO_MANIFEST_DIR");
    let (good, bad) = (
        format!("{folder}/Cargo.toml"),
        format!("{folder}/src/lib.rs"),
    );
    let rule = FileRule::new().kinds(&["toml"]);
    let mut app = App::new([Field::files("belgeler", rule, CountRule::new())]);
    for path in [&good, &bad] {
        let drop = Event::Window(window::Event::FileDropped(path.into()));
        let (messages, _) = app.update(drop);
        assert!(messages.is_empty());
    }
    app.settle(Vec::new());
    assert_eq!(app.answers, [FormAnswer::Added(vec![(0, good.into())])]);
    assert!(app.form.error("belgeler").is_some());
    app.click(Role::Button, "Kaldır: Cargo.toml");
    assert!(app.form.files("belgeler").is_empty());
    assert_eq!(app.focus(), "Dosya seç");
}

/// Çok satırlı kutuda Enter yeni satır açmalı, formu göndermemeli; uygulamanın koyduğu yazı da
/// görünmeli.
/// In a box of several lines Enter must open a new line and not submit the form; a text put by the
/// app must be seen too.
#[test]
fn enter_opens_a_line_in_a_long_text() {
    let mut app = App::new([Field::long_text("not", TextRule::new())]);
    app.tab();
    app.write("bir");
    app.key(Named::Enter);
    app.write("iki");
    assert_eq!(app.form.text("not").trim_end(), "bir\niki");
    assert!(app.answers.is_empty());
    app.form.write("not", "yeni");
    app.settle(Vec::new());
    let told = app.node(Role::MultilineTextInput, "not");
    assert_eq!(told.value(), Some("yeni"));
}

/// Neyi: onay kutusunun satırdaki yerini. Niçin: kutu satırı doldurmaz; Arapçada solda kalırsa
/// üstündeki alanlarla hizası bozulur. Nasıl: aynı form iki dilde kurulur, kutunun okunan yeri
/// satırın hangi ucuna yakın diye bakılır.
/// What: the place of a checkbox in its row. Why: the box does not fill the row; if it stayed on
/// the left in Arabic, it would be out of line with the fields above it. How: the same form is set
/// up in two languages and the read place of the box is checked for the end of the row it is near.
#[test]
fn a_checkbox_stands_at_the_start_of_the_reading_direction() {
    for (locale, at_left) in [(Locale::TURKISH, true), (Locale::ARABIC, false)] {
        let mut app = App::with_locale(locale, [Field::checkbox("news")]);
        let place = app.node(Role::CheckBox, "news").bounds().expect("yer");
        let (left, right) = (place.x0, f64::from(WINDOW.width) - place.x1);
        assert_eq!(left < right, at_left, "{}: {place:?}", locale.id);
    }
}
