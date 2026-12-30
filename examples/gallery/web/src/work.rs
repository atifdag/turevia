//! İşler sayfası: iş panosu, takvim ve akış. Bugün, örnekler hep aynı görünsün diye sabittir.
//! The work page: the task board, the calendar and the timeline. Today is fixed so that the
//! examples always look the same.

use gallery_common::{GalleryTexts, TODAY, event_color, events, moments, team};
use leptos::prelude::*;
use turevia::messages::Words;
use turevia::web::{
    AgendaView, Card, Notice, PeopleFilter, Segments, Tabs, Timeline, text, use_locale, use_notices,
};

use crate::tasks::Tasks;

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
    let events = Signal::derive(move || events(GalleryTexts::of(&locale.get())));
    let color = |id: String| event_color(&id);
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
            (Shown::All, Words::of(&locale.get()).all.to_owned()),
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
