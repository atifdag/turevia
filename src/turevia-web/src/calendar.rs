use leptos::ev::KeyboardEvent;
use leptos::html::{Div, Span};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use turevia_form::{Calendar as Days, Key};
use turevia_locale::{Date, Direction, Time};
use turevia_messages::{CalendarWords, Words};
use turevia_theme::{ButtonKind, Icon};
use web_sys::HtmlElement;

use crate::popup::Popup;
use crate::search_list::left;
use crate::{Button, IconButton, text, use_locale};

/// Listedeki saatlerin arası, dakika.
/// Minutes between the times in the list.
const STEP: u16 = 15;
/// Sayfa tuşlarının atladığı saat sayısı.
/// How many times the page keys jump over.
const PAGE: usize = 8;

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
pub(crate) fn today() -> Option<Date> {
    if !cfg!(target_arch = "wasm32") {
        return None;
    }
    let now = js_sys::Date::new_0();
    let year = i32::try_from(now.get_full_year()).ok()?;
    let month = u8::try_from(now.get_month() + 1).ok()?;
    Date::new(year, month, u8::try_from(now.get_date()).ok()?)
}

/// Tarayıcının saati. Sunucuda `None`.
/// The browser's clock. `None` on the server.
fn now() -> Option<Time> {
    if !cfg!(target_arch = "wasm32") {
        return None;
    }
    let now = js_sys::Date::new_0();
    let part = |value: u32| u8::try_from(value).ok();
    Time::new(part(now.get_hours())?, part(now.get_minutes())?)
}

/// Kapanan pencerenin kutusundaki bir öğeye odağı geri verir.
/// Gives the focus back to an item in the box of the window that closes.
fn focus_in_box(node: NodeRef<Span>, place: &str) {
    let host = node
        .get_untracked()
        .and_then(|node| node.closest(".tv-box").ok().flatten());
    let next = host.and_then(|host| host.query_selector(place).ok().flatten());
    if let Some(next) = next.and_then(|next| next.dyn_into::<HtmlElement>().ok()) {
        let _ = next.focus();
    }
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

/// Saat listesi: on beş dakika arayla. Tab bir kez durur, oklar gezer.
/// The list of times, fifteen minutes apart. Tab stops once and the arrows walk.
#[component]
pub fn TimeList(
    /// Seçili saat.
    /// The chosen time.
    #[prop(into)]
    selected: Signal<Option<Time>>,
    /// Saat seçilince yapılacak iş.
    /// What to do when a time is chosen.
    #[prop(into)]
    on_select: Callback<Time>,
    /// Açılınca odağı alsın mı?
    /// Should it take the focus when it opens?
    #[prop(optional)]
    focus: bool,
) -> impl IntoView {
    let locale = use_locale();
    let node = NodeRef::<Div>::new();
    let start = selected.get_untracked().or_else(now);
    let row = RwSignal::new(start.map_or(0, row_of));
    let show = move |take: bool| {
        request_animation_frame(move || {
            let Some(Some(list)) = node.try_get_untracked() else {
                return;
            };
            let one = list.query_selector("[tabindex='0']").ok().flatten();
            let Some(one) = one.and_then(|one| one.dyn_into::<HtmlElement>().ok()) else {
                return;
            };
            if take {
                let _ = one.focus();
            } else {
                let middle = (list.client_height() - one.offset_height()) / 2;
                list.set_scroll_top(one.offset_top() - list.offset_top() - middle);
            }
        });
    };
    Effect::new(move |_| {
        show(false);
        if focus {
            show(true);
        }
    });
    let press = move |event: KeyboardEvent| {
        let (now, last) = (row.get_untracked(), times().count() - 1);
        let next = match event.key().as_str() {
            "ArrowUp" => now.checked_sub(1).unwrap_or(last),
            "ArrowDown" if now == last => 0,
            "ArrowDown" => now + 1,
            "PageUp" => now.saturating_sub(PAGE),
            "PageDown" => (now + PAGE).min(last),
            "Home" => 0,
            "End" => last,
            _ => return,
        };
        event.prevent_default();
        row.set(next);
        show(true);
    };
    view! {
        <div
            class="tv-times"
            node_ref=node
            role="listbox"
            aria-label=text(|w: &Words| w.choose_time)
            on:keydown=press
        >
            {times()
                .enumerate()
                .map(|(index, time)| {
                    let chosen = move || selected.get() == Some(time);
                    view! {
                        <button
                            type="button"
                            class="tv-row"
                            role="option"
                            aria-selected=move || if chosen() { "true" } else { "false" }
                            tabindex=move || if row.get() == index { "0" } else { "-1" }
                            on:click=move |_| on_select.run(time)
                        >
                            {move || locale.get().times.format(time)}
                        </button>
                    }
                })
                .collect_view()}
        </div>
    }
}

fn times() -> impl Iterator<Item = Time> {
    let minutes = (0..24 * 60).step_by(STEP.into());
    minutes.filter_map(|minute: u16| {
        let part = |value| u8::try_from(value).ok();
        Time::new(part(minute / 60)?, part(minute % 60)?)
    })
}

/// Saatin üstünde veya hemen öncesinde duran satır.
/// The row at the time or just before it.
fn row_of(time: Time) -> usize {
    (usize::from(time.hour()) * 60 + usize::from(time.minute())) / usize::from(STEP)
}

/// Tarih ve saat kutusunun yanındaki düğme: takvimi, saat listesini veya ikisini birden açar.
/// Seçince odak kutuya döner.
/// The button next to a date and time box: it opens the calendar, the list of times or both. After
/// choosing the focus returns to the box.
#[component]
pub fn CalendarButton(
    /// Kutudaki gün.
    /// The day in the box.
    #[prop(optional, into)]
    selected: Signal<Option<Date>>,
    /// Seçilebilen ilk ve son gün.
    /// The first and last day that can be chosen.
    #[prop(optional)]
    limits: DayLimits,
    /// Gün seçilince yapılacak iş. Verilmezse takvim açılmaz.
    /// What to do when a day is chosen. If it is not given the calendar does not open.
    #[prop(optional, into)]
    on_select: Option<Callback<Date>>,
    /// Kutudaki saat.
    /// The time in the box.
    #[prop(optional, into)]
    time: Signal<Option<Time>>,
    /// Saat seçilince yapılacak iş. Verilmezse saat listesi açılmaz.
    /// What to do when a time is chosen. If it is not given the list of times does not open.
    #[prop(optional, into)]
    on_time: Option<Callback<Time>>,
    /// “Temizle” düğmesinin işi. Verilmezse düğmesi görünmez.
    /// What the “Clear” button does. If it is not given the button is not shown.
    #[prop(optional, into)]
    on_clear: Option<Callback<()>>,
    /// Basılamaz mı?
    /// Can it not be pressed?
    #[prop(optional, into)]
    disabled: Signal<bool>,
) -> impl IntoView {
    let open = RwSignal::new(false);
    let node = NodeRef::<Span>::new();
    // Kapanınca odak, kutuya veya pencereyi açan düğmeye döner.
    // On closing, the focus returns to the box or to the button that opened the window.
    let back = move |place: &str| {
        open.set(false);
        focus_in_box(node, place);
    };
    let label = if on_select.is_some() {
        text(|w: &Words| w.choose_date)
    } else {
        text(|w: &Words| w.choose_time)
    };
    let icon = if on_select.is_some() {
        Icon::Calendar
    } else {
        Icon::Clock
    };
    let allowed = |day: Date| {
        limits.0.is_none_or(|first| day >= first) && limits.1.is_none_or(|last| day <= last)
    };
    let present = today().filter(|day| allowed(*day));
    let pick_day = move |day: Date| {
        let Some(on_select) = on_select else { return };
        on_select.run(day);
        if on_time.is_none() {
            back("input");
        }
    };
    let pick_time = move |time: Time| {
        let Some(on_time) = on_time else { return };
        // Gün seçilmeden saate basılırsa bugün sayılır.
        // If a time is pressed before a day is chosen, today is meant.
        if let (Some(on_select), None, Some(day)) = (on_select, selected.get_untracked(), present) {
            on_select.run(day);
        }
        on_time.run(time);
        back("input");
    };
    let inside = move || {
        view! {
            <div class="tv-moment">
                {on_select
                    .map(|_| view! { <Calendar selected limits focus=true on_select=pick_day /> })}
                {on_time
                    .map(|_| {
                        view! {
                            <TimeList selected=time focus=on_select.is_none() on_select=pick_time />
                        }
                    })}
            </div>
            <div class="tv-foot">
                {on_clear
                    .map(|on_clear| {
                        view! {
                            <Button
                                label=text(|w: &Words| w.clear)
                                kind=ButtonKind::Quiet
                                on_press=move || {
                                    on_clear.run(());
                                    back("input");
                                }
                            />
                        }
                    })}
                {if on_select.is_some() {
                    view! {
                        <Button
                            label=text(|w: &Words| w.today)
                            kind=ButtonKind::Quiet
                            disabled=present.is_none()
                            on_press=move || {
                                if let Some(day) = present {
                                    pick_day(day);
                                }
                            }
                        />
                    }
                        .into_any()
                } else {
                    view! {
                        <Button
                            label=text(|w: &Words| w.now)
                            kind=ButtonKind::Quiet
                            on_press=move || {
                                if let Some(time) = now() {
                                    pick_time(time);
                                }
                            }
                        />
                    }
                        .into_any()
                }}
            </div>
        }
        .into_any()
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
                    event.prevent_default();
                    back(".tv-opener > button");
                }
            }
        >
            <IconButton
                icon
                label
                disabled
                on_press=move || open.update(|open| *open = !*open)
            />
            <Popup open>
                // Boş yere basmak pencereyi kapatmaz.
                // Pressing an empty place does not close the window.
                <div role="dialog" aria-label=move || label.get() tabindex="-1">
                    {move || open.get().then(inside)}
                </div>
            </Popup>
        </span>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_of_times_starts_at_the_row_of_the_time() {
        let all: Vec<_> = times().collect();
        assert_eq!(all.len(), 96);
        let at = |hour, minute| all[row_of(Time::new(hour, minute).unwrap())];
        assert_eq!(at(0, 0), all[0]);
        assert_eq!(at(9, 30), Time::new(9, 30).unwrap());
        assert_eq!(at(23, 59), Time::new(23, 45).unwrap());
    }
}
