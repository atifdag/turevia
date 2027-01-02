# الشاشات الجاهزة

تحفظ الميزة `screens` سلوك لوحة المهام والتقويم والنشاط والمحادثة والبريد والملاحظات والبطاقات المتحركة. لا ترسم شيئًا، وتطبيقك هو من يحفظ السجلات.

`ShopTexts` في الأمثلة هي مجموعة نصوص التطبيق؛ تُعرَّف مرة واحدة كما في صفحة [اللغة والأرقام والتواريخ](locale.md#النصوص-والترجمات).

## السلوك

```rust
use shop::ShopTexts;
use turevia::locale::{Date, Locale, Weekday};
use turevia::screens::{Agenda, Event, Note, NoteAct, NoteList, TaskBoard, TaskCard, TaskStep};

// نصوص التطبيق بلغة الواجهة.
let texts = ShopTexts::of(&Locale::TURKISH);

// الأعمدة والمهام التي فيها بأسمائها المختصرة.
let mut board = TaskBoard::new([("todo", vec!["offer", "contract"]), ("done", vec![])]);
// ينقل المهمة إلى العمود التالي؛ يُستخدم للنقل بلوحة المفاتيح.
board.step("offer", TaskStep::Forward);
// موضع العمود والمهمة؛ يبدأ العدّ من الصفر.
assert_eq!(board.place("offer"), Some((1, 0)));

let day = |day| Date::new(2026, 12, day).unwrap();
// حدث يمتد من العاشر إلى الخامس عشر من الشهر.
let events = [Event::days("fair", texts.event_fair, day(10), day(15))];
// تقويم يعرض شهر ذلك اليوم؛ يبدأ الأسبوع يوم الاثنين.
let agenda = Agenda::new(day(10), Weekday::Monday);
// أسابيع الشهر. تظهر ثلاثة أحداث على الأكثر في اليوم ويُحسب الباقي.
let weeks = agenda.weeks(&events, 3);
assert_eq!(weeks[1].strips.len(), 1);
// أحداث ذلك اليوم.
assert_eq!(Agenda::on(&events, day(12)).len(), 1);

// يحتفظ تطبيقك بالملاحظات.
let mut notes = Vec::new();
let note = Note { id: "1".to_owned(), title: texts.note_week.to_owned(), ..Note::default() };
// يطبّق ما فعله المستخدم على القائمة: يحفظ الملاحظة ثم يثبّتها في الأعلى.
NoteAct::Save(note).apply(&mut notes);
NoteAct::Pin("1".to_owned()).apply(&mut notes);
// تأتي الملاحظات المثبّتة منفصلة عن غيرها.
let (pinned, _) = NoteList::default().found(&notes);
assert_eq!(pinned[0].title, texts.note_week);
```

- يحفظ `TaskBoard` أماكن البطاقات. تعيد `step` و `move_to` القيمة `true` إذا تغيّر شيء.
- تعطي `Agenda::weeks` أسابيع الشهر وأشرطة الأحداث التي تمتد عدة أيام وعدد الأحداث التي لم تتسع.
- يقسم `CodeLines` الشيفرة إلى الأجزاء التي تُلوَّن؛ ويحفظ `Console` و`Log` أسطرهما ويحذفان القديم. العناصر التي ترسمها على [سطح المكتب](desktop.md#الشاشات-الجاهزة).
- يخبرك `MailAct` و `NoteAct` بما فعله المستخدم. تطبّقه `apply` على القائمة في الذاكرة، وإذا كانت سجلاتك على خادم فأنت من يرسل الطلب.

## الشاشات على الويب

```rust
use leptos::prelude::*;
use turevia::messages::Words;
use turevia::screens::{Mail, MailAct, Note, NoteAct, TaskBoard, TaskCard};
use turevia::web::{MailView, NotesView, TaskBoardView, text, use_locale};

#[component]
fn Office() -> impl IntoView {
    // لغة الواجهة الحالية.
    let locale = use_locale();
    // أعمدة اللوحة والمهام التي فيها.
    let board = RwSignal::new(TaskBoard::new([("todo", vec!["offer"]), ("done", vec![])]));
    // يحوّل الاسم المختصر للعمود إلى عنوانه.
    let title = move |column: String| {
        let words = Words::of(&locale.get());
        if column == "done" { words.done } else { words.waiting }.to_owned()
    };
    // ما يظهر على بطاقة المهمة. إن لم تعطِ شيئًا آخر يُرسم العنوان فقط.
    let card = |id: String| TaskCard { title: id, ..TaskCard::default() };
    // يحتفظ تطبيقك بالسجلات؛ تبدأ هنا فارغة.
    let mails = RwSignal::new(Vec::<Mail>::new());
    let notes = RwSignal::new(Vec::<Note>::new());
    view! {
        <TaskBoardView label=text(|w: &Words| w.todos) board title card />
        // يطبّق `apply` ما فعله المستخدم على القائمة. ومن هنا أيضًا تُبلغ الخادم.
        <MailView id="mail" mails on_act=move |act: MailAct| mails.update(|all| act.apply(all)) />
        <NotesView
            id="notes"
            notes
            // الاسم المختصر للملاحظة الجديدة؛ يجب أن يختلف لكل ملاحظة.
            new_id=move |()| format!("note-{}", notes.with(Vec::len))
            // يصل الحفظ والحذف والتثبيت إلى هنا.
            on_act=move |act: NoteAct| notes.update(|all| act.apply(all))
        />
    }
}
```

- تُسحب البطاقة في اللوحة، أو تُنقل بالأسهم مع Ctrl أو Cmd، أو تُرسل إلى عمود آخر من قائمتها. يخبرك `on_move` بالبطاقة المنقولة و `on_open` بالبطاقة المضغوطة، ومع `on_add` يظهر زر الإضافة في عنوان العمود.
- يعرض `TaskCard` أيضًا رقمًا وأولوية والخطوات المنجزة وعدد التعليقات، وكلها اختيارية. ويعرض `filter` البطاقات المطابقة للشرط فقط. ويتيح `PeopleFilter` الاختيار من صور الأشخاص ويعطي الأسماء المختارة عبر `on_change`؛ ويمكنك استخدام الاختيار نفسه في اللوحة والقائمة والنشاط.
- ينشئ `Person::pictured(name, address)` شخصًا له صورة؛ والاسم وحده يكفي أيضًا، وعندها تُكتب الأحرف الأولى.
- يعرض `AgendaView` الأحداث في شهر، ويعرض `Timeline` ما حدث مقسمًا على الأيام. من دون `today` يُستخدم يوم المستخدم. ينشئ `Moment::new(icon, what_happened, moment)` السجل، وتضيف `person` و`record` و`comment` و`change` و`tone` التفاصيل. ويبلغ `on_open` بالضغط على السجل المرتبط، و`on_more` بطلب السجلات الأقدم.
- يرسم `FlowEditor` الخطوات التي يمر بها المستند ويعدّلها، ويُطبَّق التغيير على قيمة `Flow` التي تعطيها. تبدأ `start` المسار، وتأخذ `approve` و`reject` رد الشخص وتعيدان `false` إذا لم يكن رده منتظرًا. لا تتغير الخطوات التي تم اجتيازها. أعطِ `locked` للعرض فقط.
- يخبرك `ChatView` بالرسالة عبر `on_send` وبإعادة المحاولة عبر `on_retry`. إضافة الرسالة إلى القائمة وتغيير حالة `Delivery` من عمل تطبيقك.
- يخبرك `MailView` بأن المستخدم يريد الكتابة أو الرد أو إعادة التوجيه، وأنت من يفتح تلك الشاشة.
- أعطِ `NotesView` التصنيفات المتاحة عبر `tags`.
- يرسم `Carousel` البطاقات المتحركة، ويرسم `PersonCard` و `People` الأشخاص، ويرسم `Tags` التصنيفات الملوّنة. لا تترك معلومة مهمة في بطاقة متحركة وحدها.
- مع `beside` تقف البطاقات المتحركة جنبًا إلى جنب بقدر ما يتسع العرض. ومع `every` تنتقل من تلقاء نفسها، وتنتظر ما دام المستخدم عليها أو فيها، ويوقفها زر. وتبدأ متوقفة لمن يطلب حركة أقل.
