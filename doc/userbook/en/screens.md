# Ready screens

The `screens` feature holds the behavior of the task board, the calendar, the timeline, chat, email, notes and sliding cards. It draws nothing; your app keeps the records.

`ShopTexts` in the examples is the text set of the application; it is declared once, as shown in [Language, numbers and dates](locale.md#texts-and-translations).

## Behavior

```rust
use shop::ShopTexts;
use turevia::locale::{Date, Locale, Weekday};
use turevia::screens::{Agenda, Event, Note, NoteAct, NoteList, TaskBoard, TaskCard, TaskStep};

// The app's own texts in the language of the interface.
let texts = ShopTexts::of(&Locale::TURKISH);

// The columns and the tasks in them, by their short names.
let mut board = TaskBoard::new([("todo", vec!["offer", "contract"]), ("done", vec![])]);
// Moves the task to the next column; it is used for moving with the keyboard.
board.step("offer", TaskStep::Forward);
// The position of the column and of the task; counting starts at zero.
assert_eq!(board.place("offer"), Some((1, 0)));

let day = |day| Date::new(2026, 12, day).unwrap();
// An event that lasts from the 10th to the 15th of the month.
let events = [Event::days("fair", texts.event_fair, day(10), day(15))];
// A calendar that shows the month of that day; the week starts on Monday.
let agenda = Agenda::new(day(10), Weekday::Monday);
// The weeks of the month. At most three events show on a day and the rest are counted.
let weeks = agenda.weeks(&events, 3);
assert_eq!(weeks[1].strips.len(), 1);
// The events of that day.
assert_eq!(Agenda::on(&events, day(12)).len(), 1);

// Your app keeps the notes.
let mut notes = Vec::new();
let note = Note { id: "1".to_owned(), title: texts.note_week.to_owned(), ..Note::default() };
// Applies what the user did to the list: first saves the note, then pins it to the top.
NoteAct::Save(note).apply(&mut notes);
NoteAct::Pin("1".to_owned()).apply(&mut notes);
// Pinned notes come apart from the others.
let (pinned, _) = NoteList::default().found(&notes);
assert_eq!(pinned[0].title, texts.note_week);
```

- `TaskBoard` holds the places of the cards. `step` and `move_to` return `true` if something changed.
- `Agenda::weeks` gives the weeks of the month, the strips of events that last several days and the number of events that do not fit.
- `CodeLines` divides code into the parts to be colored; `Console` and `Log` keep their lines and remove the old ones. The parts that draw them are on the [desktop](desktop.md#ready-screens).
- `MailAct` and `NoteAct` say what the user did. `apply` applies it to the list in memory; if your records are on a server, you send the request.

## Screens on the web

```rust
use leptos::prelude::*;
use turevia::messages::Words;
use turevia::screens::{Mail, MailAct, Note, NoteAct, TaskBoard, TaskCard};
use turevia::web::{MailView, NotesView, TaskBoardView, text, use_locale};

#[component]
fn Office() -> impl IntoView {
    // The current language of the interface.
    let locale = use_locale();
    // The columns of the board and the tasks in them.
    let board = RwSignal::new(TaskBoard::new([("todo", vec!["offer"]), ("done", vec![])]));
    // Turns the short name of a column into its title.
    let title = move |column: String| {
        let words = Words::of(&locale.get());
        if column == "done" { words.done } else { words.waiting }.to_owned()
    };
    // What shows on the card of a task. If you give nothing else, only the title is drawn.
    let card = |id: String| TaskCard { title: id, ..TaskCard::default() };
    // Your app keeps the records; they start empty here.
    let mails = RwSignal::new(Vec::<Mail>::new());
    let notes = RwSignal::new(Vec::<Note>::new());
    view! {
        <TaskBoardView label=text(|w: &Words| w.todos) board title card />
        // `apply` applies what the user did to the list. This is also where you tell the server.
        <MailView id="mail" mails on_act=move |act: MailAct| mails.update(|all| act.apply(all)) />
        <NotesView
            id="notes"
            notes
            // The short name for a new note; it must differ for every note.
            new_id=move |()| format!("note-{}", notes.with(Vec::len))
            // Saving, deleting and pinning arrive here.
            on_act=move |act: NoteAct| notes.update(|all| act.apply(all))
        />
    }
}
```

- On the board a card is dragged, moved with the arrows together with Ctrl or Cmd, or sent to another column from its menu. `on_move` tells which card moved and `on_open` which card was pressed; with `on_add` the heading of a column shows an add button.
- `TaskCard` also shows a number, a priority, the finished steps and the number of comments; all are optional. `filter` shows only the cards that meet a condition. `PeopleFilter` lets the user choose from the pictures of people and gives the chosen names with `on_change`; you can use the same choice in the board, a list and the timeline.
- `Person::pictured(name, address)` builds a person with a picture; a name alone is enough too, then the initials are written.
- `AgendaView` shows events in a month and `Timeline` shows what happened divided into days. `Moment::new(icon, what_happened, moment)` builds a record; `person`, `record`, `comment`, `change` and `tone` add details. `on_open` reports that the related record was pressed, `on_more` that older records are wanted. Without `today` the user's day is used.
- `FlowEditor` draws and edits the steps a document goes through; a change is applied to the `Flow` value you give. `start` starts the flow, `approve` and `reject` take the answer of a person and return `false` if no answer is expected from them. Passed steps do not change. Give `locked` to only show it.
- `ChatView` tells about a message with `on_send` and about trying again with `on_retry`. Adding the message to the list and changing its `Delivery` is the work of your app.
- `MailView` tells that the user wants to write, reply or forward; you open that screen.
- For `NotesView` give the labels that can be used with `tags`.
- `Carousel` draws sliding cards, `PersonCard` and `People` draw people and `Tags` draws colored labels. Do not leave important information only on a sliding card.
- With `beside` as many sliding cards as fit in the width stand side by side. With `every` they move by themselves; they wait while the user is on them or in them, and a button stops them. They start stopped for a user who wants less motion.
