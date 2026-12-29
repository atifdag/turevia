//! İşler sayfası: iş panosu, takvim ve akış. Bugün, örnekler hep aynı görünsün diye sabittir.
//! The work page: the task board, the calendar and the timeline. Today is fixed so that the
//! examples always look the same.

use gallery_common::GalleryTexts;
use leptos::prelude::*;
use turevia::locale::{Currency, Date, DateTime, Locale, Time};
use turevia::screens::Event;
use turevia::theme::{Icon, Tone};
use turevia::web::{
    AgendaView, Card, Moment, Notice, PeopleFilter, Segments, Tabs, Timeline, text, use_locale,
    use_notices,
};

use crate::tasks::{Tasks, person, team};

/// Örneklerin bugünü.
/// Today in the examples.
pub const TODAY: Date = day(25);

/// Ayın verilen günü.
/// The given day of the month.
pub const fn day(day: u8) -> Date {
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
                Part::Board => view! { <Tasks /> }.into_any(),
                Part::Agenda => view! { <Calendar /> }.into_any(),
                Part::Stream => view! { <Stream /> }.into_any(),
            }}
        </Tabs>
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

/// Akışta gösterilenler.
/// What is shown in the timeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Shown {
    All,
    Comments,
    Changes,
}

/// Kişiye ve türe göre süzülen akış.
/// The timeline filtered by person and kind.
#[component]
pub fn Stream() -> impl IntoView {
    let (locale, notices) = (use_locale(), use_notices());
    let chosen = RwSignal::new(Vec::<String>::new());
    let shown = RwSignal::new(Shown::All);
    let older = RwSignal::new(false);
    let kinds = Signal::derive(move || {
        let texts = GalleryTexts::of(&locale.get());
        vec![
            (Shown::All, texts.stream_all.to_owned()),
            (Shown::Comments, texts.comments.to_owned()),
            (Shown::Changes, texts.stream_changes.to_owned()),
        ]
    });
    let records = Signal::derive(move || {
        let mut all = moments(&locale.get(), older.get());
        all.retain(|one| match shown.get() {
            Shown::All => true,
            Shown::Comments => one.comment.is_some(),
            Shown::Changes => !one.changes.is_empty(),
        });
        chosen.with(|chosen| {
            all.retain(|one| {
                let person = one.person.as_ref();
                chosen.is_empty() || person.is_some_and(|who| chosen.contains(&who.name))
            });
        });
        all
    });
    let open = move |id: String| {
        let all = moments(&locale.get_untracked(), true);
        let title = all
            .into_iter()
            .filter_map(|one| one.record)
            .find(|one| one.0 == id);
        if let Some((_, title)) = title {
            notices.show(Notice::success(title));
        }
    };
    view! {
        <div class="stack">
            <div class="work-bar">
                <Segments
                    name="stream-kind"
                    label=text(|t: &GalleryTexts| t.stream)
                    options=kinds
                    selected=shown
                    on_select=move |kind| shown.set(kind)
                />
                <PeopleFilter
                    label=text(|t: &GalleryTexts| t.persons)
                    people=Signal::stored(team())
                    chosen
                    on_change=move |names| chosen.set(names)
                />
            </div>
            <Card>
                <Timeline
                    records
                    today=TODAY
                    on_open=open
                    on_more=move |()| older.set(true)
                    more=Signal::derive(move || !older.get())
                />
            </Card>
        </div>
    }
    .into_any()
}

/// Akışın kayıtları; `older` eski olanları da ekler.
/// The records of the timeline; `older` adds the old ones too.
fn moments(locale: &Locale, older: bool) -> Vec<Moment> {
    let texts = GalleryTexts::of(locale);
    let money = |amount| Currency::LIRA.format(amount, locale.numbers);
    let mut all = vec![
        Moment::new(Icon::Check, texts.did_approve, at(25, 14, 20))
            .tone(Tone::Success)
            .person(person("Grace Field"))
            .record("order", "SIP-2026-118"),
        Moment::new(Icon::Comment, texts.did_comment, at(25, 11, 45))
            .tone(Tone::Info)
            .person(person("Omar Salim"))
            .record("contract", texts.task_contract)
            .comment(texts.comment_fine),
        Moment::new(Icon::Attach, texts.did_attach, at(25, 9, 5))
            .person(person("Ada Brook"))
            .record("file", "teklif-2026.pdf"),
        Moment::new(Icon::Warning, texts.did_fail, at(25, 3, 0))
            .tone(Tone::Danger)
            .record("backup", texts.task_backup),
        Moment::new(Icon::Edit, texts.did_change, at(24, 16, 40))
            .tone(Tone::Warning)
            .person(person("Deniz Kaya"))
            .record("offer", texts.task_offer)
            .change(texts.state, texts.column_todo, texts.column_doing)
            .change(texts.total, money(1_250_000), money(1_425_000)),
        Moment::new(Icon::Comment, texts.did_comment, at(24, 16, 10))
            .tone(Tone::Info)
            .person(person("Ada Brook"))
            .record("offer", texts.task_offer)
            .comment(texts.comment_ready),
    ];
    if older {
        all.push(
            Moment::new(Icon::Edit, texts.did_change, at(21, 11, 0))
                .tone(Tone::Warning)
                .person(person("Lina Noor"))
                .record("site", texts.task_site)
                .change(texts.owner, "Ada Brook", "Lina Noor"),
        );
        all.push(
            Moment::new(Icon::User, texts.did_join, at(18, 10, 30))
                .tone(Tone::Success)
                .person(person("Lina Noor")),
        );
    }
    all
}
