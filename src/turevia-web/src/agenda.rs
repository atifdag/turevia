//! Olay takvimi.
//! The event calendar.

use leptos::ev::KeyboardEvent;
use leptos::html::Div;
use leptos::prelude::*;
use turevia_locale::{Date, Direction, fill};
use turevia_messages::{CalendarWords, Words};
use turevia_screens::{Agenda, DayName, Event, Week};
use turevia_theme::{ButtonKind, Icon};

use crate::people::{day_text, tint};
use crate::popup::focus_soon;
use crate::status::number;
use crate::tasks::use_today;
use crate::{Button, Dialog, EmptyState, IconButton, text, use_locale};

/// Bir günde görünen en çok olay.
/// The most events seen on a day.
const MOST: usize = 3;

/// Bir ayın olayları. Birkaç gün süren olay günlerin üstünde tek çizgidir; sığmayanlar sayılır ve
/// güne basınca hepsi pencerede görünür. Dar yerde olaylar seçili günün altında listelenir.
/// The events of a month. An event of several days is one strip over the days; the ones that do
/// not fit are counted, and pressing a day shows all of them in a window. In a narrow place the
/// events of the chosen day are listed below.
#[component]
pub fn AgendaView(
    /// Olaylar.
    /// The events.
    #[prop(into)]
    events: Signal<Vec<Event>>,
    /// İlk açılan gün.
    /// The day it opens on.
    day: Date,
    /// Bugün; verilmezse tarayıcının günüdür.
    /// Today; the day of the browser if not given.
    #[prop(optional, into)]
    today: Option<Date>,
    /// Olayın rengi, 0 ile 5 arasında bir sıra; kısa adını alır.
    /// The color of an event, a place from 0 to 5; takes its short name.
    #[prop(optional, into)]
    color: Option<Callback<String, u8>>,
    /// Olaya basılınca yapılacak iş; kısa adını alır.
    /// What to do when an event is pressed; takes its short name.
    #[prop(optional, into)]
    on_open: Option<Callback<String>>,
) -> impl IntoView {
    let locale = use_locale();
    let node = NodeRef::<Div>::new();
    let today = use_today(today);
    let agenda = RwSignal::new(Agenda::new(day, locale.get_untracked().week_start));
    // Dil değişince haftanın ilk günü de değişir.
    // When the language changes so does the first day of the week.
    Effect::new(move |_| {
        let start = locale.get().week_start;
        agenda.update(|agenda| *agenda = Agenda::new(agenda.day(), start));
    });
    let shown = RwSignal::new(None::<Date>);
    let go = move |work: &dyn Fn(&mut Agenda), focus: bool| {
        agenda.update(work);
        if focus {
            focus_soon(node, "[tabindex='0']");
        }
    };
    let press = move |event: KeyboardEvent| {
        let locale = locale.get_untracked();
        let side = if locale.direction == Direction::RightToLeft {
            -1
        } else {
            1
        };
        let present = today.get_untracked();
        let work: Box<dyn Fn(&mut Agenda)> = match event.key().as_str() {
            "ArrowLeft" => Box::new(move |agenda| agenda.step(-side)),
            "ArrowRight" => Box::new(move |agenda| agenda.step(side)),
            "ArrowUp" => Box::new(|agenda| agenda.step(-7)),
            "ArrowDown" => Box::new(|agenda| agenda.step(7)),
            "PageUp" => Box::new(|agenda| agenda.turn(-1)),
            "PageDown" => Box::new(|agenda| agenda.turn(1)),
            "Home" => Box::new(move |agenda| agenda.go(present.unwrap_or(agenda.day()))),
            _ => return,
        };
        event.prevent_default();
        go(&*work, true);
    };
    let month = move || CalendarWords::of(&locale.get()).month(agenda.get().day());
    let color_of = move |id: &str| color.map_or(0, |color| color.run(id.to_owned()));
    let item = move |event: &Event| {
        let locale = locale.get();
        let id = StoredValue::new(event.id.clone());
        let when = match event.times {
            Some((start, end)) => {
                format!(
                    "{} - {}",
                    locale.times.format(start),
                    locale.times.format(end)
                )
            }
            None => Words::of(&locale).all_day.to_owned(),
        };
        let inside = view! {
            <strong dir="auto">{event.title.clone()}</strong>
            <small>{when}</small>
        };
        let style = tint(color_of(&event.id));
        match on_open {
            Some(on_open) => {
                let press = move |_| {
                    shown.set(None);
                    on_open.run(id.get_value());
                };
                view! {
                    <li>
                        <button type="button" class="tv-event" style=style on:click=press>
                            {inside}
                        </button>
                    </li>
                }
                .into_any()
            }
            None => view! {
                <li>
                    <div class="tv-event" style=style>
                        {inside}
                    </div>
                </li>
            }
            .into_any(),
        }
    };
    let list = move |day: Date| {
        events.with(|events| {
            let own = Agenda::on(events, day);
            if own.is_empty() {
                let title = text(|w: &Words| w.no_events);
                return view! { <EmptyState title icon=Icon::Calendar /> }.into_any();
            }
            let own = own.into_iter().map(item).collect_view();
            view! { <ul class="tv-events">{own}</ul> }.into_any()
        })
    };
    let week = move |week: &Week<'_>| {
        let now = agenda.get();
        let cells = week.days.iter().enumerate().map(|(at, day)| {
            let (day, more) = (*day, week.more[at]);
            let locale = locale.get();
            let count = events.with(|events| Agenda::on(events, day).len());
            let words = Words::of(&locale);
            let name = day_text(DayName::On(day), &locale);
            let events = fill(words.event_count, &locale, &[("count", number(count))]);
            let mut class = "tv-agenda-day".to_owned();
            if !now.holds(day) {
                class.push_str(" tv-other");
            }
            view! {
                <button
                    type="button"
                    class=class
                    tabindex=if day == now.day() { "0" } else { "-1" }
                    aria-label=format!("{name}, {events}")
                    aria-current=move || (today.get() == Some(day)).then_some("date")
                    aria-pressed=if day == now.day() { "true" } else { "false" }
                    style=format!("--at:{}", at + 1)
                    on:click=move |_| {
                        agenda.update(|agenda| agenda.go(day));
                        shown.set(Some(day));
                    }
                >
                    <span class="tv-agenda-number">{day.day()}</span>
                    {(more > 0)
                        .then(|| {
                            let more = fill(
                                words.more_events,
                                &locale,
                                &[("count", number(more))],
                            );
                            view! { <span class="tv-agenda-more">{more}</span> }
                        })}
                </button>
            }
        });
        let cells = cells.collect_view();
        let strips = week.strips.iter().map(|strip| {
            let time = strip.event.times.filter(|_| strip.starts);
            let time = time.map(|(start, _)| {
                view! { <small>{locale.get().times.format(start)}</small> }
            });
            let mut class = "tv-strip".to_owned();
            if strip.starts {
                class.push_str(" tv-starts");
            }
            if strip.ends {
                class.push_str(" tv-ends");
            }
            let style = format!(
                "{};--from:{};--to:{};--lane:{}",
                tint(color_of(&strip.event.id)),
                strip.from + 1,
                strip.to + 2,
                strip.lane + 2,
            );
            view! {
                <span class=class style=style aria-hidden="true">
                    {time} <span dir="auto">{strip.event.title.clone()}</span>
                </span>
            }
        });
        let strips = strips.collect_view();
        view! { <div class="tv-agenda-week">{cells} {strips}</div> }
    };
    let weeks = move || {
        events.with(|events| {
            let weeks = agenda.get().weeks(events, MOST);
            weeks.iter().map(week).collect_view()
        })
    };
    let heads = move || {
        let names = CalendarWords::of(&locale.get());
        let day = |day| view! { <span title=names.day(day)>{names.short_day(day)}</span> };
        agenda.get().weekdays().into_iter().map(day).collect_view()
    };
    let title = Signal::derive(move || {
        let locale = locale.get();
        shown
            .get()
            .map(|day| day_text(DayName::On(day), &locale))
            .unwrap_or_default()
    });
    view! {
        <div class="tv-agenda">
            <div class="tv-agenda-head">
                <h2 aria-live="polite">{month}</h2>
                <IconButton
                    icon=Icon::ChevronStart
                    label=text(|w: &Words| w.previous_month)
                    on_press=move || go(&|agenda| agenda.turn(-1), false)
                />
                <Button
                    label=text(|w: &Words| w.today)
                    kind=ButtonKind::Secondary
                    disabled=Signal::derive(move || today.get().is_none())
                    on_press=move || {
                        if let Some(today) = today.get_untracked() {
                            go(&move |agenda| agenda.go(today), false);
                        }
                    }
                />
                <IconButton
                    icon=Icon::ChevronEnd
                    label=text(|w: &Words| w.next_month)
                    on_press=move || go(&|agenda| agenda.turn(1), false)
                />
            </div>
            <div class="tv-agenda-names" aria-hidden="true">
                {heads}
            </div>
            <div
                class="tv-agenda-weeks"
                role="group"
                aria-label=month
                node_ref=node
                on:keydown=press
            >
                {weeks}
            </div>
            <div class="tv-agenda-list">
                <h3>{move || day_text(DayName::On(agenda.get().day()), &locale.get())}</h3>
                {move || list(agenda.get().day())}
            </div>
            <Dialog
                open=Signal::derive(move || shown.with(Option::is_some))
                title
                on_close=move || shown.set(None)
            >
                {move || shown.get().map(list)}
            </Dialog>
        </div>
    }
    .into_any()
}
