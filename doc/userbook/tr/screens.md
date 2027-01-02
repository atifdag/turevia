# Hazır ekranlar

`screens` özelliği iş panosunun, takvimin, akışın, sohbetin, e-postanın, notların ve kayan kartların davranışını tutar. Ekran çizmez; kayıtları uygulamanız saklar.

Örneklerdeki `ShopTexts` uygulamanın yazı takımıdır; [Dil, sayı ve tarih](locale.md#yazılar-ve-çeviriler) sayfasındaki gibi bir kez tanımlanır.

## Davranış

```rust
use shop::ShopTexts;
use turevia::locale::{Date, Locale, Weekday};
use turevia::screens::{Agenda, Event, Note, NoteAct, NoteList, TaskBoard, TaskCard, TaskStep};

// Uygulamanın kendi yazıları, arayüzün dilinde.
let texts = ShopTexts::of(&Locale::TURKISH);

// Sütunlar ve içlerindeki işler, kısa adlarıyla.
let mut board = TaskBoard::new([("todo", vec!["offer", "contract"]), ("done", vec![])]);
// İşi sonraki sütuna taşır; klavyeyle taşımak için kullanılır.
board.step("offer", TaskStep::Forward);
// Sütunun ve işin sırası; saymaya sıfırdan başlanır.
assert_eq!(board.place("offer"), Some((1, 0)));

let day = |day| Date::new(2026, 12, day).unwrap();
// Ayın 10'undan 15'ine kadar süren bir olay.
let events = [Event::days("fair", texts.event_fair, day(10), day(15))];
// O günün ayını gösteren takvim; hafta pazartesi başlar.
let agenda = Agenda::new(day(10), Weekday::Monday);
// Ayın haftaları. Bir günde en çok üç olay görünür, kalanlar sayılır.
let weeks = agenda.weeks(&events, 3);
assert_eq!(weeks[1].strips.len(), 1);
// O gün süren olaylar.
assert_eq!(Agenda::on(&events, day(12)).len(), 1);

// Notları uygulamanız saklar.
let mut notes = Vec::new();
let note = Note { id: "1".to_owned(), title: texts.note_week.to_owned(), ..Note::default() };
// Kullanıcının yaptığını listeye işler: önce kaydeder, sonra başa tutturur.
NoteAct::Save(note).apply(&mut notes);
NoteAct::Pin("1".to_owned()).apply(&mut notes);
// Tutturulan notlar ötekilerden ayrı gelir.
let (pinned, _) = NoteList::default().found(&notes);
assert_eq!(pinned[0].title, texts.note_week);
```

- `TaskBoard` kartların yerini tutar. `step` ve `move_to` bir şey değiştiyse `true` döner.
- `Agenda::weeks` ayın haftalarını, birkaç gün süren olayların çizgilerini ve sığmayan olay sayısını verir.
- `CodeLines` kodu renklendirilecek bölümlere ayırır; `Console` ve `Log` satırlarını saklar ve eskilerini siler. Çizen parçaları [masaüstündedir](desktop.md#hazır-ekranlar).
- `MailAct` ve `NoteAct` kullanıcının ne yaptığını söyler. `apply` bunu bellekteki listeye uygular; kayıtlarınız sunucudaysa isteği siz gönderirsiniz.

## Web'de ekranlar

```rust
use leptos::prelude::*;
use turevia::messages::Words;
use turevia::screens::{Mail, MailAct, Note, NoteAct, TaskBoard, TaskCard};
use turevia::web::{MailView, NotesView, TaskBoardView, text, use_locale};

#[component]
fn Office() -> impl IntoView {
    // Arayüzün o anki dili.
    let locale = use_locale();
    // Panonun sütunları ve içlerindeki işler.
    let board = RwSignal::new(TaskBoard::new([("todo", vec!["offer"]), ("done", vec![])]));
    // Sütunun kısa adını başlığa çevirir.
    let title = move |column: String| {
        let words = Words::of(&locale.get());
        if column == "done" { words.done } else { words.waiting }.to_owned()
    };
    // İşin kartında görünenler. Başka bilgi vermezseniz yalnız başlık çizilir.
    let card = |id: String| TaskCard { title: id, ..TaskCard::default() };
    // Kayıtları uygulamanız tutar; burada boş başlar.
    let mails = RwSignal::new(Vec::<Mail>::new());
    let notes = RwSignal::new(Vec::<Note>::new());
    view! {
        <TaskBoardView label=text(|w: &Words| w.todos) board title card />
        // `apply`, kullanıcının yaptığını listeye işler. Sunucuya da burada bildirirsiniz.
        <MailView id="mail" mails on_act=move |act: MailAct| mails.update(|all| act.apply(all)) />
        <NotesView
            id="notes"
            notes
            // Yeni nota verilecek kısa ad; her notta ayrı olmalıdır.
            new_id=move |()| format!("note-{}", notes.with(Vec::len))
            // Kaydetme, silme ve tutturma buraya gelir.
            on_act=move |act: NoteAct| notes.update(|all| act.apply(all))
        />
    }
}
```

- Panoda kart sürüklenir, Ctrl veya Cmd ile oklarla taşınır, menüsünden başka sütuna gönderilir. `on_move` taşınan kartı, `on_open` basılan kartı bildirir; `on_add` verirseniz sütun başlığında ekleme düğmesi çıkar.
- `TaskCard` numara, öncelik, biten adım ve yorum sayısını da gösterir; hepsi isteğe bağlıdır. `filter` yalnız koşula uyan kartları gösterir. `PeopleFilter` kişilerin resimlerinden seçtirir, seçilen adları `on_change` ile verir; aynı seçimi panoda, listede ve akışta kullanabilirsiniz.
- Resimli kişi `Person::pictured(ad, adres)` ile kurulur; yalnız ad da yeter, o zaman baş harfleri yazar.
- `AgendaView` olayları ayda, `Timeline` olan biteni günlere bölerek gösterir. Kaydı `Moment::new(simge, ne_oldu, an)` kurar; `person`, `record`, `comment`, `change` ve `tone` ayrıntı ekler. `on_open` ilgili kayda basıldığını, `on_more` eski kayıtların istendiğini bildirir. `today` verilmezse kullanıcının günü kullanılır.
- `FlowEditor` belgenin geçtiği noktaları çizer ve düzenler; değişiklik verdiğiniz `Flow` değerine işlenir. Akışı `start` başlatır, `approve` ve `reject` kişinin yanıtını işler; o kişiden yanıt beklenmiyorsa `false` döner. Geçilen noktalar değişmez. Yalnız göstermek için `locked` verin.
- `ChatView` iletiyi `on_send` ile, yeniden denemeyi `on_retry` ile bildirir. İletiyi listeye eklemek ve gidişini (`Delivery`) değiştirmek uygulamanızın işidir.
- `MailView` yazma, yanıtlama ve iletme isteğini bildirir; o ekranı siz açarsınız.
- `NotesView` için kullanılabilen etiketleri `tags` ile verin.
- `Carousel` kayan kartları, `PersonCard` ve `People` kişileri, `Tags` renkli etiketleri çizer. Önemli bilgiyi yalnız kayan kartta bırakmayın.
- Kayan kartlara `beside` verince genişliğe sığdığı kadarı yan yana durur. `every` verince kendiliğinden geçerler; kullanıcı üstündeyken veya içindeyken bekler, bir düğmeyle durdurulur. Az hareket isteyen kullanıcıda durmuş başlarlar.
