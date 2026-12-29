# الشاشات الجاهزة

تحفظ الميزة `screens` سلوك لوحة المهام والتقويم والنشاط والمحادثة والبريد والملاحظات والبطاقات المتحركة. لا ترسم شيئًا، وتطبيقك هو من يحفظ السجلات.

## السلوك

```rust
use turevia::locale::{Date, Weekday};
use turevia::screens::{Agenda, Event, NoteAct, Note, NoteList, TaskBoard, TaskStep};

let mut board = TaskBoard::new([("todo", vec!["offer", "contract"]), ("done", vec![])]);
board.step("offer", TaskStep::Forward);
assert_eq!(board.place("offer"), Some((1, 0)));

let day = |day| Date::new(2026, 12, day).unwrap();
let events = [Event::days("fair", "Fuar", day(10), day(15))];
let agenda = Agenda::new(day(10), Weekday::Monday);
let weeks = agenda.weeks(&events, 3);
assert_eq!(weeks[1].strips.len(), 1);
assert_eq!(Agenda::on(&events, day(12)).len(), 1);

let mut notes = Vec::new();
let note = Note { id: "1".to_owned(), title: "Kâğıt".to_owned(), ..Note::default() };
NoteAct::Save(note).apply(&mut notes);
NoteAct::Pin("1".to_owned()).apply(&mut notes);
let (pinned, _) = NoteList::default().found(&notes);
assert_eq!(pinned[0].title, "Kâğıt");
```

- يحفظ `TaskBoard` أماكن البطاقات. تعيد `step` و `move_to` القيمة `true` إذا تغيّر شيء.
- تعطي `Agenda::weeks` أسابيع الشهر وأشرطة الأحداث التي تمتد عدة أيام وعدد الأحداث التي لم تتسع.
- يخبرك `MailAct` و `NoteAct` بما فعله المستخدم. تطبّقه `apply` على القائمة في الذاكرة، وإذا كانت سجلاتك على خادم فأنت من يرسل الطلب.

## الشاشات على الويب

```rust
use leptos::prelude::*;
use turevia::messages::Words;
use turevia::screens::{Mail, MailAct, Note, NoteAct, TaskBoard};
use turevia::web::{MailView, NotesView, TaskBoardView, TaskCard, text, use_locale};

#[component]
fn Office() -> impl IntoView {
    let locale = use_locale();
    let board = RwSignal::new(TaskBoard::new([("todo", vec!["offer"]), ("done", vec![])]));
    let title = move |column: String| {
        let words = Words::of(&locale.get());
        if column == "done" { words.done } else { words.waiting }.to_owned()
    };
    let card = |id: String| TaskCard { title: id, ..TaskCard::default() };
    let mails = RwSignal::new(Vec::<Mail>::new());
    let notes = RwSignal::new(Vec::<Note>::new());
    view! {
        <TaskBoardView label=text(|w: &Words| w.todos) board title card />
        <MailView id="mail" mails on_act=move |act: MailAct| mails.update(|all| act.apply(all)) />
        <NotesView
            id="notes"
            notes
            new_id=move |()| format!("note-{}", notes.with(Vec::len))
            on_act=move |act: NoteAct| notes.update(|all| act.apply(all))
        />
    }
}
```

- تُسحب البطاقة في اللوحة، أو تُنقل بالأسهم مع Ctrl أو Cmd، أو تُرسل إلى عمود آخر من قائمتها. يخبرك `on_move` بالبطاقة المنقولة و `on_open` بالبطاقة المضغوطة، ومع `on_add` يظهر زر الإضافة في عنوان العمود.
- يعرض `AgendaView` الأحداث في شهر، ويعرض `Timeline` ما حدث مقسمًا على الأيام. من دون `today` يُستخدم يوم المستخدم.
- يخبرك `ChatView` بالرسالة عبر `on_send` وبإعادة المحاولة عبر `on_retry`. إضافة الرسالة إلى القائمة وتغيير حالة `Delivery` من عمل تطبيقك.
- يخبرك `MailView` بأن المستخدم يريد الكتابة أو الرد أو إعادة التوجيه، وأنت من يفتح تلك الشاشة.
- أعطِ `NotesView` التصنيفات المتاحة عبر `tags`.
- يرسم `Carousel` البطاقات المتحركة، ويرسم `PersonCard` و `People` الأشخاص، ويرسم `Tags` التصنيفات الملوّنة. لا تترك معلومة مهمة في بطاقة متحركة وحدها.
