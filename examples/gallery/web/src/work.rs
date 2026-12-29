//! İşler sayfası: iş panosu, takvim ve akış. Bugün, örnekler hep aynı görünsün diye sabittir.
//! The work page: the task board, the calendar and the timeline. Today is fixed so that the
//! examples always look the same.

use gallery_common::GalleryTexts;
use leptos::prelude::*;
use turevia::locale::{Date, DateTime, Time};
use turevia::screens::{Event, TaskBoard};
use turevia::theme::Icon;
use turevia::web::{
    AgendaView, Card, Moment, Notice, Tabs, Tag, TaskBoardView, TaskCard, Timeline, text,
    use_locale, use_notices,
};

/// Örneklerin bugünü.
/// Today in the examples.
pub const TODAY: Date = day(25);

const fn day(day: u8) -> Date {
    match Date::new(2026, 12, day) {
        Some(day) => day,
        None => panic!("geçerli gün"),
    }
}

/// Ayın verilen günü ve saati.
/// The given day of the month and the hour.
pub const fn at(on: u8, hour: u8, minute: u8) -> DateTime {
    match Time::new(hour, minute) {
        Some(time) => DateTime::new(day(on), time),
        None => panic!("geçerli saat"),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Part {
    Board,
    Agenda,
    Stream,
}

/// Aynı işlerin üç görünümü.
/// Three views of the same work.
#[component]
pub fn Work() -> impl IntoView {
    let locale = use_locale();
    let part = RwSignal::new(Part::Board);
    let board = RwSignal::new(TaskBoard::new([
        ("todo", vec!["offer", "contract"]),
        ("doing", vec!["server"]),
        ("done", vec!["training"]),
    ]));
    let parts = Signal::derive(move || {
        let texts = GalleryTexts::of(&locale.get());
        vec![
            (Part::Board, texts.cards.to_owned()),
            (Part::Agenda, texts.calendar.to_owned()),
            (Part::Stream, texts.stream.to_owned()),
        ]
    });
    view! {
        <Tabs
            id="work"
            label=text(|t: &GalleryTexts| t.work)
            options=parts
            selected=part
            on_select=move |chosen| part.set(chosen)
        >
            {move || match part.get() {
                Part::Board => view! { <Tasks board /> }.into_any(),
                Part::Agenda => view! { <Calendar /> }.into_any(),
                Part::Stream => view! { <Stream /> }.into_any(),
            }}
        </Tabs>
    }
}

#[component]
fn Tasks(board: RwSignal<TaskBoard>) -> impl IntoView {
    let locale = use_locale();
    let notices = use_notices();
    let title = move |id: String| {
        let texts = GalleryTexts::of(&locale.get());
        let title = match id.as_str() {
            "todo" => texts.column_todo,
            "doing" => texts.column_doing,
            _ => texts.column_done,
        };
        title.to_owned()
    };
    let card = move |id: String| {
        let texts = GalleryTexts::of(&locale.get());
        let sales = Tag::new("sales", texts.label_sales, 0);
        let legal = Tag::new("legal", texts.legal, 4);
        let (title, tags, due, people): (_, _, _, &[&str]) = match id.as_str() {
            "offer" => (texts.task_offer, vec![sales], 28, &["Ada Brook"]),
            "contract" => (
                texts.task_contract,
                vec![legal, sales],
                30,
                &["Omar Salim", "Deniz Kaya"],
            ),
            "server" => (
                texts.task_server,
                vec![Tag::new("it", texts.computing, 2)],
                26,
                &["Deniz Kaya", "Ada Brook", "Omar Salim", "Grace Field"],
            ),
            _ => (texts.task_training, Vec::new(), 22, &["Grace Field"]),
        };
        TaskCard {
            title: title.to_owned(),
            tags,
            due: Some(day(due)),
            people: people.iter().map(|&name| name.to_owned()).collect(),
        }
    };
    let open = move |id: String| {
        notices.show(Notice::success(card(id).title));
    };
    view! {
        <TaskBoardView label=text(|t: &GalleryTexts| t.work) board title card on_open=open />
    }
}

#[component]
fn Calendar() -> impl IntoView {
    let locale = use_locale();
    let events = Signal::derive(move || {
        let texts = GalleryTexts::of(&locale.get());
        let meeting = |id: &str, on, hour| {
            Event::at(
                id,
                texts.event_meeting,
                at(on, hour, 0),
                at(on, hour + 1, 0),
            )
        };
        vec![
            Event::days("fair", texts.event_fair, day(10), day(15)),
            Event::days("leave", texts.event_leave, day(24), day(25)),
            meeting("first", 1, 10),
            meeting("second", 8, 10),
            meeting("third", 25, 10),
            Event::at("visit", texts.event_visit, at(25, 13, 0), at(25, 14, 30)),
            Event::at("call", texts.event_call, at(25, 15, 0), at(25, 15, 30)),
            Event::at("offer", texts.task_offer, at(25, 16, 0), at(25, 17, 0)),
        ]
    });
    let color = |id: String| match id.as_str() {
        "fair" => 2,
        "leave" => 3,
        "visit" | "call" => 1,
        _ => 0,
    };
    view! { <AgendaView events day=TODAY today=TODAY color /> }
}

#[component]
pub fn Stream() -> impl IntoView {
    let locale = use_locale();
    let records = Signal::derive(move || {
        let texts = GalleryTexts::of(&locale.get());
        let moment = |icon, title: &str, detail: Option<&str>, at| Moment {
            icon,
            title: title.to_owned(),
            detail: detail.map(ToOwned::to_owned),
            at,
        };
        vec![
            moment(Icon::Check, texts.moment_order, None, at(25, 14, 20)),
            moment(
                Icon::File,
                texts.moment_file,
                Some("teklif-2026.pdf"),
                at(25, 9, 5),
            ),
            moment(
                Icon::User,
                texts.moment_person,
                Some("Grace Field"),
                at(24, 16, 40),
            ),
            moment(
                Icon::Edit,
                texts.moment_edit,
                Some(texts.task_contract),
                at(21, 11, 0),
            ),
        ]
    });
    view! {
        <Card>
            <Timeline records today=TODAY />
        </Card>
    }
}
