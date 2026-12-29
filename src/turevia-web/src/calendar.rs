use leptos::ev::KeyboardEvent;
use leptos::html::{Div, Span};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use turevia_form::{Calendar as Days, Key};
use turevia_locale::{Date, Direction};
use turevia_messages::{CalendarWords, Words};
use turevia_theme::Icon;
use web_sys::HtmlElement;

use crate::search_list::left;
use crate::{IconButton, text, use_locale};

/// Seçilebilen ilk ve son gün.
/// The first and last day that can be chosen.
pub type DayLimits = (Option<Date>, Option<Date>);

fn calendar_key(event: &KeyboardEvent) -> Option<Key> {
    Some(match event.key().as_str() {
        "ArrowUp" => Key::Up,
        "ArrowDown" => Key::Down,
        "ArrowLeft" => Key::Left,
        "ArrowRight" => Key::Right,
        "Home" => Key::Home,
        "End" => Key::End,
        "PageUp" => Key::PageUp,
        "PageDown" => Key::PageDown,
        _ => return None,
    })
}

/// Tarayıcının saatine göre bugün. Sunucuda `None`.
/// Today by the browser's clock. `None` on the server.
fn today() -> Option<Date> {
    if !cfg!(target_arch = "wasm32") {
        return None;
    }
    let now = js_sys::Date::new_0();
    let year = i32::try_from(now.get_full_year()).ok()?;
    let month = u8::try_from(now.get_month() + 1).ok()?;
    Date::new(year, month, u8::try_from(now.get_date()).ok()?)
}

/// Gün seçilen takvim. Tab bir kez durur, oklar günleri gezer.
/// The calendar for choosing a day. Tab stops once and the arrows walk the days.
#[component]
pub fn Calendar(
    /// Seçili gün.
    /// The chosen day.
    #[prop(into)]
    selected: Signal<Option<Date>>,
    /// Seçilebilen ilk ve son gün.
    /// The first and last day that can be chosen.
    #[prop(optional)]
    limits: DayLimits,
    /// Gün seçilince yapılacak iş.
    /// What to do when a day is chosen.
    #[prop(into)]
    on_select: Callback<Date>,
    /// Açılınca odağı alsın mı?
    /// Should it take the focus when it opens?
    #[prop(optional)]
    focus: bool,
) -> impl IntoView {
    let locale = use_locale();
    let node = NodeRef::<Div>::new();
    let now = today();
    let start = move |day: Option<Date>| {
        let day = day.or(now).or(limits.0).or(limits.1);
        let day = day.unwrap_or_else(|| Date::new(2000, 1, 1).expect("takvimde olan bir gün"));
        Days::new(day, limits, locale.get_untracked().week_start)
    };
    let days = RwSignal::new(start(selected.get_untracked()));
    // Dil değişince hafta yeni dilin ilk gününden başlar; durulan gün aynı kalır.
    // When the language changes the week starts from its first day; the day stays the same.
    Effect::new(move |_| {
        let week = locale.get().week_start;
        days.update(|days| *days = Days::new(days.day(), limits, week));
    });
    let focus_day = move || {
        request_animation_frame(move || {
            let Some(Some(node)) = node.try_get_untracked() else {
                return;
            };
            let day = node.query_selector("[tabindex='0']").ok().flatten();
            if let Some(day) = day.and_then(|day| day.dyn_into::<HtmlElement>().ok()) {
                let _ = day.focus();
            }
        });
    };
    if focus {
        Effect::new(move |_| focus_day());
    }
    let press = move |event: KeyboardEvent| {
        let Some(key) = calendar_key(&event) else {
            return;
        };
        let rtl = locale.get_untracked().direction == Direction::RightToLeft;
        event.prevent_default();
        days.update(|days| {
            days.press(key, rtl);
        });
        focus_day();
    };
    let words = move || CalendarWords::of(&locale.get());
    let turn = move |months: i32| {
        view! {
            <IconButton
                icon=if months < 0 { Icon::ChevronStart } else { Icon::ChevronEnd }
                label=if months < 0 {
                    text(|w: &Words| w.previous_month)
                } else {
                    text(|w: &Words| w.next_month)
                }
                disabled=Signal::derive(move || !days.with(|days| days.can_turn(months)))
                on_press=move || days.update(|days| days.turn(months))
            />
        }
    };
    let cell = move |day: Option<Date>| {
        let Some(day) = day else {
            return view! { <td></td> }.into_any();
        };
        let chosen = selected.get() == Some(day);
        let shown = days.with(Days::day);
        let here = (shown.year(), shown.month()) == (day.year(), day.month());
        view! {
            <td role="gridcell" aria-selected=if chosen { "true" } else { "false" }>
                <button
                    type="button"
                    class=if here { "tv-day" } else { "tv-day tv-other-month" }
                    tabindex=if shown == day { "0" } else { "-1" }
                    disabled=!days.with(|days| days.allows(day))
                    aria-label=words().full_day(day)
                    aria-current=(now == Some(day)).then_some("date")
                    on:click=move |_| on_select.run(day)
                >
                    {day.day().to_string()}
                </button>
            </td>
        }
        .into_any()
    };
    view! {
        <div class="tv-calendar" node_ref=node>
            <div class="tv-month">
                {turn(-1)}
                <span aria-live="polite">{move || days.with(|days| words().month(days.day()))}</span>
                {turn(1)}
            </div>
            <table
                role="grid"
                aria-label=move || days.with(|days| words().month(days.day()))
                on:keydown=press
            >
                <thead>
                    <tr>
                        {move || {
                            let words = words();
                            days.with(Days::weekdays)
                                .map(|day| {
                                    view! {
                                        <th scope="col" abbr=words.day(day)>
                                            {words.short_day(day)}
                                        </th>
                                    }
                                })
                                .collect_view()
                        }}
                    </tr>
                </thead>
                <tbody>
                    {move || {
                        days.with(Days::weeks)
                            .into_iter()
                            .map(|week| view! { <tr>{week.map(cell).collect_view()}</tr> })
                            .collect_view()
                    }}
                </tbody>
            </table>
        </div>
    }
}

/// Tarih kutusunun yanındaki, takvimi açan düğme. Gün seçilince odak kutuya döner.
/// The button next to a date box that opens the calendar. When a day is chosen the focus returns to
/// the box.
#[component]
pub fn CalendarButton(
    /// Kutudaki gün.
    /// The day in the box.
    #[prop(into)]
    selected: Signal<Option<Date>>,
    /// Seçilebilen ilk ve son gün.
    /// The first and last day that can be chosen.
    #[prop(optional)]
    limits: DayLimits,
    /// Gün seçilince yapılacak iş.
    /// What to do when a day is chosen.
    #[prop(into)]
    on_select: Callback<Date>,
    /// Basılamaz mı?
    /// Can it not be pressed?
    #[prop(optional, into)]
    disabled: Signal<bool>,
) -> impl IntoView {
    let open = RwSignal::new(false);
    let node = NodeRef::<Span>::new();
    // Kapanınca odak, kutuya veya takvimi açan düğmeye döner.
    // On closing, the focus returns to the box or to the button that opened the calendar.
    let back = move |place: &str| {
        open.set(false);
        let host = node
            .get_untracked()
            .and_then(|node| node.closest(".tv-box").ok().flatten());
        let next = host.and_then(|host| host.query_selector(place).ok().flatten());
        if let Some(next) = next.and_then(|next| next.dyn_into::<HtmlElement>().ok()) {
            let _ = next.focus();
        }
    };
    view! {
        <span
            class="tv-opener"
            node_ref=node
            on:focusout=move |event| {
                if left(&event) {
                    open.set(false);
                }
            }
            on:keydown=move |event| {
                if event.key() == "Escape" && open.get_untracked() {
                    event.stop_propagation();
                    back(".tv-opener > button");
                }
            }
        >
            <IconButton
                icon=Icon::Calendar
                label=text(|w: &Words| w.choose_date)
                disabled
                on_press=move || open.update(|open| *open = !*open)
            />
            {move || {
                open.get()
                    .then(|| {
                        view! {
                            <div
                                class="tv-popup"
                                role="dialog"
                                aria-label=text(|w: &Words| w.choose_date)
                                // Boş yere basmak takvimi kapatmaz.
                                // Pressing an empty place does not close the calendar.
                                tabindex="-1"
                            >
                                <Calendar
                                    selected
                                    limits
                                    focus=true
                                    on_select=move |day| {
                                        on_select.run(day);
                                        back("input");
                                    }
                                />
                            </div>
                        }
                    })
            }}
        </span>
    }
}
