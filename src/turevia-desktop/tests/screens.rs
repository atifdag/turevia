//! Hazır ekranların klavye, fare ve ekran okuyucuyla davranışı.
//! How the ready screens behave with a keyboard, a mouse and a screen reader.

mod common;

use common::app::App;
use iced::keyboard::{Key, Modifiers, key::Named};
use iced::{Element, Point};
use turevia_desktop::{
    AgendaView, Carousel, ChatView, CodeEditor, ConsoleView, FlowEditor, LogView, MailView,
    NotesView, PeopleFilter, Role, TaskBoardView, Timeline, Ui,
};
use turevia_locale::{Date, DateTime, Locale, Time};
use turevia_screens::{
    Chat, ChatMessage, Console, ConsoleKind, Delivery, Event, Flow, FlowStep, Folder, Language,
    Log, LogLevel, Mail, MailAct, Moment, Note, NoteAct, StepKind, TaskBoard, TaskCard,
};
use turevia_theme::Icon;

const WIDE: (f32, f32) = (1200.0, 700.0);
const NARROW: (f32, f32) = (420.0, 700.0);

fn day(day: u8) -> Date {
    Date::new(2026, 12, day).expect("gün")
}

fn at(on: u8, hour: u8) -> DateTime {
    DateTime::new(day(on), Time::new(hour, 0).expect("saat"))
}

/// Panodaki kartların sütun sütun kısa adları.
/// The short names of the cards of the board, column by column.
fn cards(board: &TaskBoard) -> Vec<Vec<&str>> {
    let columns = board.columns().iter();
    let cards = columns.map(|column| column.cards.iter().map(|card| &**card).collect());
    cards.collect()
}

fn board(ui: &Ui, board: &TaskBoard) -> Element<'static, TaskBoard> {
    let title = |id: &str| id.to_uppercase();
    let card = |id: &str| TaskCard {
        title: id.to_owned(),
        ..TaskCard::default()
    };
    TaskBoardView::new(ui, "İşler", board, title, card, |board| board)
        .filter(|id| id != "gizli")
        .into()
}

fn sample_board() -> App<TaskBoard, TaskBoard> {
    let own = TaskBoard::new([
        ("a", vec!["teklif", "gizli", "rapor"]),
        ("b", vec!["fatura"]),
    ]);
    App::new(WIDE, own, board, |own, new| own.clone_from(new))
}

/// Neyi: iş panosunda klavyeyle gezme ve kart taşıma. Niçin: yalnız sürüklenen panoyu klavye
/// kullanan kullanamaz; taşınan kartın odağı kaybolursa nerede olduğunu bilemez. Nasıl: oklarla
/// karttan karta geçilir, Ctrl ile kart taşınır, sonra sağdan sola dilde aynı ok denenir.
/// What: walking and moving cards on the task board with the keyboard. Why: a board that is only
/// dragged cannot be used with a keyboard, and if a moved card loses the focus the user does not
/// know where they are. How: the arrows go from card to card, Ctrl moves the card, and then the
/// same arrow is tried in a right-to-left language.
#[test]
fn a_task_is_moved_with_the_keyboard() {
    let mut app = sample_board();
    app.go("teklif");
    app.key(Named::ArrowDown);
    assert_eq!(app.focus(), "rapor");
    app.press(Key::Named(Named::ArrowRight), Modifiers::COMMAND, None);
    assert_eq!(app.focus(), "rapor");
    let moved = cards(&app.shown).concat();
    assert_eq!(moved.iter().filter(|card| **card == "rapor").count(), 1);
    assert_eq!(app.shown.place("rapor").map(|place| place.0), Some(1));
    assert_eq!(cards(&app.shown)[0], ["teklif", "gizli"]);

    app.locale = Locale::ARABIC;
    app.press(Key::Named(Named::ArrowRight), Modifiers::COMMAND, None);
    assert_eq!(app.shown.place("rapor").map(|place| place.0), Some(0));
}

/// Neyi: kartın fareyle sürüklenmesi. Niçin: süzülen panoda gizli kart yerini kaybederse
/// kullanıcı görmediği bir işi bozar. Nasıl: kart öteki sütuna sürüklenir; bir kez de sürerken Esc
/// basılır ve panonun değişmediğine bakılır.
/// What: dragging a card with the mouse. Why: if a hidden card loses its place on a filtered board
/// the user breaks a task they do not see. How: the card is dragged to the other column; once more
/// Esc is pressed while dragging and the board is seen not to change.
#[test]
fn a_task_is_dragged_to_another_column() {
    let mut app = sample_board();
    let from = app.middle(Role::Button, "teklif");
    let to = app.middle(Role::Button, "fatura");
    let told = app.drag(from, Point::new(to.x, to.y - 40.0));
    assert_eq!(told.len(), 1);
    assert_eq!(
        cards(&app.shown),
        [vec!["gizli", "rapor"], vec!["teklif", "fatura"]]
    );

    let before = app.shown.clone();
    let from = app.middle(Role::Button, "teklif");
    app.at(iced::mouse::Event::CursorMoved { position: from }, from);
    let press = iced::mouse::Event::ButtonPressed(iced::mouse::Button::Left);
    app.at(press, from);
    let to = Point::new(60.0, from.y);
    app.at(iced::mouse::Event::CursorMoved { position: to }, to);
    app.key(Named::Escape);
    let release = iced::mouse::Event::ButtonReleased(iced::mouse::Button::Left);
    assert!(app.at(release, to).is_empty());
    assert!(app.shown == before);
}

/// Neyi: takvimde klavyeyle günden güne geçme ve olayı açma. Niçin: gün hücresi yalnız fareyle
/// açılırsa klavye kullanan olaylara ulaşamaz; sağdan sola dilde ok ters çalışırsa yanlış güne
/// gider. Nasıl: oklarla ve PageDown ile gezilir, başlık okunur, Enter ile günün listesi açılıp
/// olaya basılır.
/// What: going from day to day and opening an event in the calendar with the keyboard. Why: if a
/// day is only opened with the mouse a keyboard user cannot reach the events; if the arrow works
/// the wrong way in a right-to-left language the wrong day is reached. How: the arrows and PageDown
/// walk the days, the heading is read, and Enter opens the list of the day where the event is
/// pressed.
#[test]
fn the_calendar_is_walked_and_a_day_opens() {
    fn calendar(ui: &Ui, _: &()) -> Element<'static, String> {
        let events = [
            Event::at("call", "Arama", at(26, 10), at(26, 11)),
            Event::days("fair", "Fuar", day(10), day(15)),
        ];
        AgendaView::new(ui, &events, day(25))
            .today(day(25))
            .on_open(ToOwned::to_owned)
            .into()
    }
    let mut app = App::new((1200.0, 900.0), (), calendar, |(), _| ());
    app.go("Aralık 2026");
    app.key(Named::ArrowRight);
    app.key(Named::Enter);
    app.go("Arama, 10:00 - 11:00");
    assert_eq!(app.key(Named::Enter), ["call"]);
    app.key(Named::Escape);
    app.go("Aralık 2026");
    app.key(Named::PageDown);
    assert!(app.node(Role::Heading, "Ocak 2027").is_some());

    app.locale = Locale::ARABIC;
    app.settle();
    let first = |app: &mut App<(), String>| {
        let tree = app.read();
        let mut nodes = tree.nodes.iter();
        let found = nodes
            .find(|(_, node)| node.role() == Role::GridCell && node.is_selected() == Some(true));
        found.and_then(|(_, node)| node.bounds()).expect("gün").x0
    };
    let before = first(&mut app);
    app.key(Named::ArrowLeft);
    assert!(first(&mut app) < before);
}

#[derive(Debug, Clone, PartialEq)]
enum Said {
    Open(String),
    Send(String, String),
    Retry(String),
}

fn chats(ui: &Ui, chats: &[Chat]) -> Element<'static, Said> {
    ChatView::new(ui, chats, Said::Open, Said::Send, |_, message| {
        Said::Retry(message)
    })
    .today(day(25))
    .into()
}

fn sample_chats(size: (f32, f32)) -> App<Vec<Chat>, Said> {
    let message = |id: &str, from: Option<&str>, delivery| ChatMessage {
        id: id.to_owned(),
        from: from.map(ToOwned::to_owned),
        text: format!("yazı {id}"),
        at: at(25, 9),
        delivery,
    };
    let chat = |id: &str, name: &str, unread, messages| Chat {
        id: id.to_owned(),
        name: name.to_owned(),
        messages,
        unread,
    };
    let own = vec![
        chat(
            "grace",
            "Grace",
            2,
            vec![
                message("1", Some("Grace"), Delivery::Read),
                message("2", None, Delivery::Failed),
            ],
        ),
        chat("omar", "Omar", 0, Vec::new()),
    ];
    App::new(
        size,
        own,
        |ui, own| chats(ui, own),
        |chats, said| {
            if let Said::Open(id) = said {
                let chat = chats.iter_mut().find(|chat| chat.id == *id);
                chat.expect("sohbet").unread = 0;
            }
        },
    )
}

/// Adı verilen sözle başlayan ilk düğme.
/// The first button whose name starts with the given words.
fn button<S, T: Clone + 'static>(app: &mut App<S, T>, start: &str) -> String {
    let tree = app.read();
    let mut names = tree.nodes.iter().filter_map(|(_, node)| node.label());
    let name = names.find(|name| name.starts_with(start));
    name.unwrap_or_else(|| panic!("{start} bulunamadı"))
        .to_owned()
}

/// Neyi: ileti yazıp gönderme. Niçin: Enter satır açarsa ileti gitmez, Shift+Enter gönderirse
/// yarım ileti gider; başka sohbete geçince yazılan kaybolmamalıdır. Nasıl: sohbet klavyeyle açılır,
/// iki satır yazılır, başka sohbete gidip dönülür ve Enter ile gönderilir.
/// What: writing and sending a message. Why: if Enter opens a line the message does not go, and if
/// Shift+Enter sends, half a message goes; what is typed must not be lost when another chat is
/// opened. How: the chat is opened with the keyboard, two lines are typed, another chat is opened
/// and left, and Enter sends.
#[test]
fn a_message_is_written_and_sent() {
    let mut app = sample_chats(WIDE);
    let grace = button(&mut app, "Grace,");
    assert!(grace.contains("2 Okunmamış"), "{grace}");
    app.go(&grace);
    assert_eq!(app.key(Named::Enter), [Said::Open("grace".to_owned())]);
    assert_eq!(app.focus(), "İleti yazın");
    app.write("bir");
    let enter = Key::Named(Named::Enter);
    assert!(app.press(enter, Modifiers::SHIFT, None).is_empty());
    app.write("iki");

    let omar = button(&mut app, "Omar");
    let omar = app.middle(Role::Button, &omar);
    app.click(iced::mouse::Button::Left, omar);
    assert!(app.key(Named::Enter).is_empty());
    let grace = button(&mut app, "Grace,");
    let grace = app.middle(Role::Button, &grace);
    app.click(iced::mouse::Button::Left, grace);
    let sent = Said::Send("grace".to_owned(), "bir\niki".to_owned());
    assert_eq!(app.key(Named::Enter), [sent]);
    assert!(app.key(Named::Enter).is_empty());

    app.go("Yeniden dene");
    assert_eq!(app.key(Named::Enter), [Said::Retry("2".to_owned())]);
}

/// Neyi: dar pencerede listeden sohbete gidip dönme. Niçin: liste görünmeyince odak kaybolursa
/// klavye kullanan baştan başlar. Nasıl: sohbet açılır, listenin okunmadığına bakılır, Geri ile
/// dönülür ve odağın aynı satırda olduğu görülür.
/// What: going from the list to a chat and back in a narrow window. Why: if the focus is lost when
/// the list is not seen a keyboard user starts over. How: a chat is opened, the list is seen not to
/// be read, Back returns and the focus is seen to be on the same row.
#[test]
fn a_narrow_chat_goes_back_to_its_row() {
    let mut app = sample_chats(NARROW);
    let grace = button(&mut app, "Grace,");
    app.go(&grace);
    app.key(Named::Enter);
    let tree = app.read();
    let names = tree.nodes.iter().filter_map(|(_, node)| node.label());
    assert!(names.into_iter().all(|name| !name.starts_with("Omar")));
    app.go("Geri");
    app.key(Named::Enter);
    assert!(app.focus().starts_with("Grace"));
}

/// Neyi: e-postayı okuma ve silme. Niçin: silinenlerdeki ileti geri gelmez, bu yüzden sorulmadan
/// silinmemelidir; gelen kutusundaki ise yalnız taşınır. Nasıl: dar pencerede ileti açılır ve
/// odağın yazıda olduğuna bakılır; silinir, silinenlerde bir daha silinirken önce soru görülür.
/// What: reading and deleting an email. Why: a message in the deleted folder does not come back, so
/// it must not be deleted without asking, while one in the inbox is only moved. How: a message is
/// opened in a narrow window and the focus is seen to be on its text; it is deleted, and when it is
/// deleted again in the deleted folder a question comes first.
#[test]
fn an_email_is_read_and_deleted() {
    fn mails(ui: &Ui, mails: &[Mail]) -> Element<'static, MailAct> {
        MailView::new(ui, mails, |act| act).today(day(25)).into()
    }
    let own = vec![Mail {
        id: "offer".to_owned(),
        folder: Folder::Inbox,
        person: "Omar".to_owned(),
        subject: "Teklif".to_owned(),
        text: "Merhaba".to_owned(),
        at: at(25, 10),
        unread: true,
        starred: false,
        files: Vec::new(),
    }];
    let mut app = App::new(
        NARROW,
        own,
        |ui, own| mails(ui, own),
        |mails, act| act.apply(mails),
    );
    let row = button(&mut app, "Omar");
    app.go(&row);
    let opened = MailAct::Open("offer".to_owned());
    assert_eq!(app.key(Named::Enter), [opened]);
    assert_eq!(app.focus(), "Teklif");
    let deleted = MailAct::Delete("offer".to_owned());
    app.go("Sil");
    assert_eq!(app.key(Named::Enter), std::slice::from_ref(&deleted));

    let trash = app.middle(Role::RadioButton, "Silinen");
    app.click(iced::mouse::Button::Left, trash);
    let row = button(&mut app, "Omar");
    app.go(&row);
    app.key(Named::Enter);
    app.go("Sil");
    assert!(app.key(Named::Enter).is_empty());
    assert!(app.node(Role::Dialog, "Teklif silinsin mi?").is_some());
    app.go("Sil");
    assert_eq!(app.key(Named::Enter), [deleted]);
    assert!(app.shown.is_empty());
}

/// Neyi: not yazma. Niçin: boş not kaydedilirse listede adsız kartlar birikir. Nasıl: yeni not
/// açılır, boşken Kaydet'in kapalı olduğuna bakılır; başlık yazılınca kaydedilir.
/// What: writing a note. Why: if an empty note is saved, nameless cards gather in the list. How: a
/// new note is opened, Save is seen to be disabled while it is empty, and it is saved once a title
/// is typed.
#[test]
fn an_empty_note_is_not_saved() {
    fn notes(ui: &Ui, notes: &[Note]) -> Element<'static, NoteAct> {
        NotesView::new(ui, notes, || "yeni".to_owned(), |act| act).into()
    }
    let mut app = App::new(
        WIDE,
        Vec::new(),
        |ui, own| notes(ui, own),
        |notes, act| {
            act.clone().apply(notes);
        },
    );
    app.go("Not ekle");
    app.key(Named::Enter);
    let save = app.node(Role::Button, "Kaydet").expect("Kaydet");
    assert!(save.is_disabled());
    app.go("Başlık");
    app.write("Süt al");
    app.go("Kaydet");
    app.key(Named::Enter);
    assert_eq!(app.shown.len(), 1);
    assert_eq!(
        (&*app.shown[0].id, &*app.shown[0].title),
        ("yeni", "Süt al")
    );
    assert!(app.node(Role::ListItem, "Süt al").is_some());
}

/// Neyi: onay akışında geçilen noktanın korunması, nokta taşıma ve silme. Niçin: geçilen nokta
/// değişirse verilmiş onay anlamını yitirir. Nasıl: başlamış bir akışta ilk nokta taşınmak istenir,
/// sonra sırası gelmeyen nokta Ctrl ve okla taşınır ve paneldeki düğmeyle silinir.
/// What: a passed step being kept, and moving and removing a step in an approval flow. Why: if a
/// passed step changes, an approval already given loses its meaning. How: moving the first step of
/// a started flow is tried, then a step whose turn has not come is moved with Ctrl and an arrow and
/// removed with the button in the panel.
#[test]
fn only_the_waiting_steps_change() {
    fn flow(ui: &Ui, flow: &Flow) -> Element<'static, Flow> {
        FlowEditor::new(ui, "Akış", flow, &["Ada".into()], |flow| flow).into()
    }
    let step = |id: &str| FlowStep {
        title: id.to_owned(),
        ..FlowStep::new(id, StepKind::Approve, ["Ada"])
    };
    let mut own = Flow::new([step("bir"), step("iki"), step("üç"), step("dört")]);
    own.start();
    own.approve("Ada");
    let mut app = App::new((1200.0, 900.0), own, flow, |own, new| own.clone_from(new));
    let order = |flow: &Flow| {
        let steps = flow.steps().iter();
        steps.map(|step| step.id.clone()).collect::<Vec<_>>()
    };
    let down = Key::Named(Named::ArrowDown);
    let first = button(&mut app, "bir");
    app.go(&first);
    assert!(app.press(down.clone(), Modifiers::COMMAND, None).is_empty());

    let third = button(&mut app, "üç");
    app.go(&third);
    app.press(down, Modifiers::COMMAND, None);
    assert_eq!(order(&app.shown), ["bir", "iki", "dört", "üç"]);
    assert!(app.focus().starts_with("üç"));
    app.key(Named::Enter);
    app.go("Sil");
    app.key(Named::Enter);
    assert_eq!(order(&app.shown), ["bir", "iki", "dört"]);
}

/// Neyi: kayan kartların okları. Niçin: sağdan sola dilde ok ters çalışırsa kullanıcı istediği
/// karta gidemez. Nasıl: aynı kart Türkçede sağ, Arapçada sol okla ilerletilir.
/// What: the arrows of the sliding cards. Why: if the arrow works the wrong way in a right-to-left
/// language the user cannot reach the wanted card. How: the same card goes on with the right arrow
/// in Turkish and with the left one in Arabic.
#[test]
fn cards_slide_in_the_reading_direction() {
    fn slides(ui: &Ui, _: &()) -> Element<'static, ()> {
        let own = *ui;
        let card = move |at: usize| own.text(format!("kart {at}")).into();
        Carousel::new(ui, "Duyurular", 3, card).into()
    }
    let mut app = App::new((600.0, 400.0), (), slides, |(), ()| ());
    app.go("3 karttan 1.");
    app.key(Named::ArrowRight);
    assert!(app.node(Role::Group, "3 karttan 2.").is_some());
    app.locale = Locale::ARABIC;
    app.settle();
    app.key(Named::ArrowLeft);
    let shown = app.focus();
    app.locale = Locale::TURKISH;
    app.settle();
    assert!(app.node(Role::Group, "3 karttan 3.").is_some(), "{shown}");
}

/// Neyi: zaman çizelgesindeki bağlantı ve "daha fazla" düğmesi. Niçin: kayda yalnız fareyle
/// gidilirse klavye kullanan ulaşamaz. Nasıl: ikisi de klavyeyle kullanılır.
/// What: the link and the "show more" button of the timeline. Why: if a record is reached only with
/// the mouse a keyboard user cannot get there. How: both are used with the keyboard.
#[test]
fn a_record_opens_from_the_timeline() {
    fn timeline(ui: &Ui, _: &()) -> Element<'static, String> {
        let one = Moment::new(Icon::Check, "onayladı", at(25, 9));
        let one = one.person("Ada").record("order", "SIP-1");
        Timeline::new(ui, &[one])
            .today(day(25))
            .on_open(ToOwned::to_owned)
            .more("eski".to_owned(), false)
            .into()
    }
    let mut app = App::new(WIDE, (), timeline, |(), _| ());
    app.go("SIP-1");
    assert_eq!(app.key(Named::Enter), ["order"]);
    app.go("Daha fazla göster");
    assert_eq!(app.key(Named::Enter), ["eski"]);
}

/// Neyi: kişilere göre süzme. Niçin: baş harflerden oluşan düğmenin adı ve seçili olduğu
/// okunmazsa kimin seçildiği anlaşılmaz. Nasıl: bir kişi seçilir, bir daha basılınca bırakılır.
/// What: filtering by person. Why: if the name of a button made of initials and its being chosen
/// are not read, it is not clear who was chosen. How: a person is chosen and let go with a second
/// press.
#[test]
fn a_person_is_chosen_by_name() {
    fn people(ui: &Ui, chosen: &[String]) -> Element<'static, Vec<String>> {
        let all = ["Ada".into(), "Omar".into()];
        PeopleFilter::new(ui, "Sorumlular", &all, chosen, |chosen| chosen).into()
    }
    let mut app = App::new(
        WIDE,
        Vec::new(),
        |ui, own| people(ui, own),
        |own, new| own.clone_from(new),
    );
    app.go("Omar");
    app.key(Named::Space);
    assert_eq!(app.shown, ["Omar"]);
    let omar = app.node(Role::Button, "Omar").expect("Omar");
    assert_eq!(omar.toggled(), Some(accesskit::Toggled::True));
    app.key(Named::Space);
    assert!(app.shown.is_empty());
}

fn code(ui: &Ui, text: &String) -> Element<'static, String> {
    CodeEditor::new(ui, "Sorgu", Language::Sql, text, |text| text).into()
}

fn editor(text: &str) -> App<String, String> {
    App::new(WIDE, text.to_owned(), code, |own, new| own.clone_from(new))
}

/// Neyi: kodda geri alma, yineleme ve girinti. Niçin: her harf ayrı geri alınırsa kullanıcı çok
/// basar, hepsi birden alınırsa işini kaybeder. Nasıl: girintili satırdan sonra Enter'a basılıp söz
/// yazılır; geri alma sözü, bir daha basınca satırı geri alır, yineleme ikisini de getirir.
/// What: undo, redo and indentation in the code. Why: if each letter is undone alone the user
/// presses many times, and if all are undone at once they lose their work. How: Enter is pressed
/// after an indented line and a word is typed; undo takes back the word, a second one the line, and
/// redo brings both back.
#[test]
fn code_is_undone_step_by_step() {
    let mut app = editor("  a");
    app.go("Sorgu");
    app.key(Named::End);
    app.key(Named::Enter);
    app.write("bcd");
    assert_eq!(app.shown, "  a\n  bcd");
    app.command("z");
    assert_eq!(app.shown, "  a\n  ");
    app.command("z");
    assert_eq!(app.shown, "  a");
    assert!(app.command("z").is_empty());
    let again = Modifiers::COMMAND | Modifiers::SHIFT;
    app.press(Key::Character("z".into()), again, None);
    app.press(Key::Character("z".into()), again, None);
    assert_eq!(app.shown, "  a\n  bcd");
}

/// Neyi: düzenleyicinin uygulamadan gelen koda uyması ve Tab. Niçin: uygulama başka bir dosya
/// açınca eski kod kalmamalı; Tab koda yazılırsa klavye kullanan düzenleyiciden çıkamaz. Nasıl: kod
/// dışarıdan değiştirilir ve okunur, Tab'dan sonra kodun aynı, odağın başka yerde olduğuna bakılır.
/// What: the editor following the code that comes from the app, and Tab. Why: the old code must not
/// stay when the app opens another file, and if Tab is typed into the code a keyboard user cannot
/// leave the editor. How: the code is changed from outside and read; after Tab the code is seen to
/// be the same and the focus to be elsewhere.
#[test]
fn the_editor_follows_the_app_and_lets_tab_go() {
    fn page(ui: &Ui, text: &String) -> Element<'static, String> {
        let after = turevia_desktop::Button::new(ui, "Sonraki").on_press("x".to_owned());
        ui.column(vec![code(ui, text), after.into()]).into()
    }
    let mut app = App::new(WIDE, "eski".to_owned(), page, |own, new| {
        own.clone_from(new)
    });
    "yeni".clone_into(&mut app.shown);
    app.settle();
    let node = app.node(Role::MultilineTextInput, "Sorgu").expect("kod");
    assert_eq!(node.value(), Some("yeni"));
    app.go("Sorgu");
    app.key(Named::Tab);
    app.tab();
    assert_eq!(app.focus(), "Sonraki");
    assert_eq!(app.shown, "yeni");
}

/// Neyi: kodda arama. Niçin: kaçıncı sonuçta olunduğu yazmazsa kullanıcı başa döndüğünü anlamaz;
/// kapanınca odak koda dönmelidir. Nasıl: Ctrl+F ile söz aranır, sonuçlar gezilir ve Esc basılır;
/// bulunan yer seçili kaldığı için yazılan harf onun yerine geçer.
/// What: searching the code. Why: if it is not told which match one is on, the user does not notice
/// going back to the start; when it closes, the focus must return to the code. How: words are
/// searched for with Ctrl+F, the matches are walked and Esc is pressed; as the match stays selected,
/// the typed letter takes its place.
#[test]
fn searching_walks_the_matches() {
    let mut app = editor("ada\nbir ada\nADA");
    let has = |app: &mut App<String, String>, words: &str| {
        let tree = app.read();
        let mut nodes = tree.nodes.iter();
        nodes.any(|(_, node)| node.value() == Some(words) || node.label() == Some(words))
    };
    app.go("Sorgu");
    app.command("f");
    assert_eq!(app.focus(), "Ara");
    app.write("ada");
    assert!(has(&mut app, "1 / 3"));
    app.key(Named::Enter);
    assert!(has(&mut app, "2 / 3"));
    app.key(Named::ArrowUp);
    app.key(Named::ArrowUp);
    assert!(has(&mut app, "3 / 3"));
    app.key(Named::Escape);
    assert_eq!(app.focus(), "Sorgu");
    app.write("x");
    assert_eq!(app.shown, "ada\nbir ada\nx");
}

/// Neyi: konsolda komut çalıştırma ve eski komutu çağırma. Niçin: çıktı elle değiştirilebilirse
/// ne yazıldığı bilinemez. Nasıl: komut yazılıp Enter'a basılır, yukarı ok onu geri getirir; sonra
/// çıktıya yazılmak istenir ve değişmediğine bakılır.
/// What: running a command in the console and calling back an old one. Why: if the output can be
/// changed by hand one cannot know what was written. How: a command is typed and Enter is pressed,
/// the up arrow brings it back; then typing in the output is tried and it is seen not to change.
#[test]
fn a_command_runs_and_comes_back() {
    fn console<'a>(ui: &Ui, console: &'a Console) -> Element<'a, String> {
        ConsoleView::new(ui, "Sunucu", console, |command| command).into()
    }
    let mut app = App::new(WIDE, Console::default(), console, |console, command| {
        console.run(command);
        console.write(ConsoleKind::Output, "tamam");
    });
    app.go("Komut yazın");
    app.write("tarih");
    assert_eq!(app.key(Named::Enter), ["tarih"]);
    assert!(app.key(Named::Enter).is_empty());
    app.key(Named::ArrowUp);
    assert_eq!(app.key(Named::Enter), ["tarih"]);

    let output = "› tarih\ntamam\n› tarih\ntamam";
    app.go("Sunucu");
    app.write("x");
    let node = app.node(Role::MultilineTextInput, "Sunucu").expect("çıktı");
    assert!(node.is_read_only());
    assert_eq!(node.value(), Some(output));
}

/// Neyi: günlüğün ekran okuyucuya söylediği. Niçin: binlerce satır okunursa son gelen duyulmaz.
/// Nasıl: otuz satır eklenir, yalnız son yirmisinin düzeyleriyle okunduğuna bakılır.
/// What: what the log tells the screen reader. Why: if thousands of lines are read the newest is
/// not heard. How: thirty lines are added and only the last twenty are seen to be read, with their
/// levels.
#[test]
fn the_last_lines_of_a_log_are_told() {
    fn log<'a>(ui: &Ui, log: &'a Log) -> Element<'a, ()> {
        LogView::new(ui, "Günlük", log).into()
    }
    let mut own = Log::new(100);
    for at in 0..30 {
        own.push("10:00", LogLevel::Warning, &format!("satır {at}"));
    }
    let mut app = App::new(WIDE, own, log, |_, ()| ());
    let node = app.node(Role::Log, "Günlük").expect("günlük");
    let value = node.value().unwrap_or_default();
    assert_eq!(value.lines().count(), 20);
    assert!(value.starts_with("10:00 Uyarı satır 10"), "{value}");
    assert!(value.ends_with("satır 29"));
}
