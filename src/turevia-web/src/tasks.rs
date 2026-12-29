//! İş panosu ve akış.
//! The task board and the timeline.

use leptos::ev::{DragEvent, KeyboardEvent};
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use turevia_locale::{Date, DateTime, Direction, fill};
use turevia_messages::Words;
use turevia_screens::{TaskBoard, TaskStep, by_day};
use turevia_theme::Icon;
use web_sys::Element;

use crate::people::day_text;
use crate::popup::focus_soon;
use crate::{IconButton, IconView, MenuButton, MenuItem, People, Tag, Tags, text, use_locale};

/// İş kartında yazanlar.
/// What is written on a task card.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TaskCard {
    /// Başlığı.
    /// Its title.
    pub title: String,
    /// Etiketleri.
    /// Its labels.
    pub tags: Vec<Tag>,
    /// Bitiş günü.
    /// The day it is due.
    pub due: Option<Date>,
    /// Üstlenen kişiler.
    /// The people who took it on.
    pub people: Vec<String>,
}

/// İş panosu. Kart sürüklenir; odaktayken oklarla gezilir, Ctrl veya Cmd ile birlikte oklarla
/// taşınır. Kartın menüsü onu başka sütuna taşır.
/// The task board. A card is dragged; with the focus on it the arrows walk between the cards and
/// move the card together with Ctrl or Cmd. The menu of a card moves it to another column.
#[component]
pub fn TaskBoardView(
    /// Ekran okuyucuda okunan adı.
    /// The name read by the screen reader.
    #[prop(into)]
    label: Signal<String>,
    /// Sütunlar ve kartların yeri.
    /// The columns and the places of the cards.
    board: RwSignal<TaskBoard>,
    /// Sütunun başlığı; kısa adını alır.
    /// The heading of a column; takes its short name.
    #[prop(into)]
    title: Callback<String, String>,
    /// Kartta yazanlar; kısa adını alır.
    /// What is written on a card; takes its short name.
    #[prop(into)]
    card: Callback<String, TaskCard>,
    /// Karta basılınca yapılacak iş.
    /// What to do when a card is pressed.
    #[prop(optional, into)]
    on_open: Option<Callback<String>>,
    /// Sütuna kart ekleme; sütunun kısa adını alır.
    /// Adding a card to a column; takes the short name of the column.
    #[prop(optional, into)]
    on_add: Option<Callback<String>>,
    /// Kart yer değiştirince kısa adını alır.
    /// Takes the short name of a card when it moved.
    #[prop(optional, into)]
    on_move: Option<Callback<String>>,
) -> impl IntoView {
    let node = NodeRef::<Div>::new();
    let dragged = RwSignal::new(None::<String>);
    let over = RwSignal::new(None::<(String, usize)>);
    let moved = move |id: String, did: bool| {
        if did {
            focus_soon(node, format!("[data-card='{id}'] .tv-task-title"));
            if let Some(on_move) = on_move {
                on_move.run(id);
            }
        }
    };
    let put = move |id: String, column: &str, at: usize| {
        let did = board.try_update(|board| board.move_to(&id, column, at));
        moved(id, did.unwrap_or(false));
    };
    let ids = Memo::new(move |_| {
        board.with(|board| {
            board
                .columns()
                .iter()
                .map(|one| one.id.clone())
                .collect::<Vec<_>>()
        })
    });
    let column = move |column: String| {
        let id = StoredValue::new(column);
        let name = Signal::derive(move || title.run(id.get_value()));
        let cards = Memo::new(move |_| {
            board.with(|board| {
                let own = board
                    .columns()
                    .iter()
                    .find(|one| id.with_value(|id| *id == one.id));
                own.map(|own| own.cards.clone()).unwrap_or_default()
            })
        });
        let drop = move |event: DragEvent| {
            event.prevent_default();
            let place = over.get_untracked().map(|over| over.1);
            over.set(None);
            if let Some(card) = dragged.get_untracked() {
                dragged.set(None);
                let at = place.unwrap_or(usize::MAX);
                // Aynı sütunda aşağı inen kart, kalktığı yer kadar kayar.
                // A card moving down in its own column shifts by the place it left.
                let from = board.with_untracked(|board| board.place(&card));
                let own = cards.with_untracked(|cards| cards.iter().position(|one| *one == card));
                let shift = from.is_some() && own.is_some_and(|own| own < at);
                put(
                    card,
                    &id.get_value(),
                    if shift { at.saturating_sub(1) } else { at },
                );
            }
        };
        let one = move |card_id: String| {
            view! { <TaskView id=card_id board card title on_open dragged over node put moved /> }
        };
        view! {
            <section
                class="tv-task-column"
                class:tv-over=move || {
                    over.with(|over| over.as_ref().is_some_and(|over| over.0 == id.get_value()))
                }
                aria-label=move || name.get()
                data-column=id.get_value()
                on:dragover=move |event| {
                    if dragged.with_untracked(Option::is_some) {
                        event.prevent_default();
                        let at = place_at(&event, cards.with_untracked(Vec::len));
                        over.set(Some((id.get_value(), at)));
                    }
                }
                on:drop=drop
            >
                <header>
                    <h3 dir="auto">{move || name.get()}</h3>
                    <span class="tv-muted">{move || cards.with(Vec::len)}</span>
                    {on_add
                        .map(|on_add| {
                            view! {
                                <IconButton
                                    icon=Icon::Add
                                    label=text(|w: &Words| w.add)
                                    on_press=move || on_add.run(id.get_value())
                                />
                            }
                        })}
                </header>
                <ul>
                    <For each=move || cards.get() key=Clone::clone children=one />
                </ul>
            </section>
        }
        .into_any()
    };
    view! {
        <div class="tv-task-board" role="group" aria-label=move || label.get() node_ref=node>
            <For each=move || ids.get() key=Clone::clone children=column />
        </div>
    }
    .into_any()
}

/// Farenin altındaki kartın sırası; kartın alt yarısındaysa sonraki.
/// The place of the card under the mouse, or the next one in the lower half of the card.
fn place_at(event: &DragEvent, count: usize) -> usize {
    let target = event
        .target()
        .and_then(|target| target.dyn_into::<Element>().ok());
    let card = target.and_then(|target| target.closest("[data-card]").ok().flatten());
    let Some(card) = card else {
        return count;
    };
    let own = card.get_bounding_client_rect();
    let mut at = 0;
    let mut before = card.previous_element_sibling();
    while let Some(one) = before {
        at += 1;
        before = one.previous_element_sibling();
    }
    at + usize::from(f64::from(event.client_y()) > own.top() + own.height() / 2.0)
}

#[component]
fn TaskView<P, M>(
    id: String,
    board: RwSignal<TaskBoard>,
    card: Callback<String, TaskCard>,
    title: Callback<String, String>,
    on_open: Option<Callback<String>>,
    dragged: RwSignal<Option<String>>,
    over: RwSignal<Option<(String, usize)>>,
    node: NodeRef<Div>,
    put: P,
    moved: M,
) -> impl IntoView
where
    P: Fn(String, &str, usize) + Copy + Send + Sync + 'static,
    M: Fn(String, bool) + Copy + Send + Sync + 'static,
{
    let locale = use_locale();
    let id = StoredValue::new(id);
    let own = Memo::new(move |_| card.run(id.get_value()));
    let step = move |step: TaskStep| {
        let did = board.try_update(|board| board.step(&id.get_value(), step));
        moved(id.get_value(), did.unwrap_or(false));
    };
    let press = move |event: KeyboardEvent| {
        let rtl = locale.get_untracked().direction == Direction::RightToLeft;
        let to = match event.key().as_str() {
            "ArrowUp" => TaskStep::Up,
            "ArrowDown" => TaskStep::Down,
            "ArrowLeft" if rtl => TaskStep::Forward,
            "ArrowRight" if rtl => TaskStep::Back,
            "ArrowLeft" => TaskStep::Back,
            "ArrowRight" => TaskStep::Forward,
            _ => return,
        };
        event.prevent_default();
        if event.ctrl_key() || event.meta_key() {
            step(to);
            return;
        }
        let next = board.with_untracked(|board| neighbor(board, &id.get_value(), to));
        if let Some(next) = next {
            focus_soon(node, format!("[data-card='{next}'] .tv-task-title"));
        }
    };
    let items = Signal::derive(move || {
        let words = Words::of(&locale.get());
        let columns = board.with(|board| {
            let at = board.place(&id.get_value()).map(|place| place.0);
            let all = board.columns().iter().enumerate();
            let others = all.filter(|(place, _)| Some(*place) != at);
            others
                .map(|(_, column)| column.id.clone())
                .collect::<Vec<_>>()
        });
        let to = |column: String| {
            let name = fill(
                words.move_to,
                &locale.get(),
                &[("name", title.run(column.clone()).as_str().into())],
            );
            MenuItem::new(name, move || put(id.get_value(), &column, 0))
        };
        let mut items = vec![
            MenuItem::new(words.move_up, move || step(TaskStep::Up)).icon(Icon::ArrowUp),
            MenuItem::new(words.move_down, move || step(TaskStep::Down)).icon(Icon::ArrowDown),
        ];
        let mut others: Vec<_> = columns.into_iter().map(to).collect();
        if !others.is_empty() {
            let first = others.remove(0).separated();
            items.push(first);
            items.append(&mut others);
        }
        items
    });
    let due = move || {
        own.get().due.map(|due| {
            view! {
                <span class="tv-task-due">
                    <IconView icon=Icon::Calendar />
                    {move || locale.get().dates.format(due)}
                </span>
            }
        })
    };
    let menu = Signal::derive(move || {
        let locale = locale.get();
        let name = own.get().title;
        fill(
            Words::of(&locale).options_of,
            &locale,
            &[("name", name.as_str().into())],
        )
    });
    view! {
        <li
            class="tv-task"
            class:tv-dragged=move || dragged.with(|one| *one == Some(id.get_value()))
            data-card=id.get_value()
            draggable="true"
            on:dragstart=move |event| {
                // Firefox, taşınan bir yazı olmadan sürüklemeyi başlatmaz.
                // Firefox does not start dragging without some text to carry.
                if let Some(data) = event.data_transfer() {
                    let _ = data.set_data("text/plain", &own.get_untracked().title);
                }
                dragged.set(Some(id.get_value()));
            }
            on:dragend=move |_| {
                dragged.set(None);
                over.set(None);
            }
        >
            <div class="tv-task-top">
                {move || view! { <Tags tags=own.get().tags /> }}
                <MenuButton label=menu items icon=Icon::More only_icon=true />
            </div>
            <button
                type="button"
                class="tv-task-title"
                dir="auto"
                aria-keyshortcuts="Control+ArrowUp Control+ArrowDown Control+ArrowLeft Control+ArrowRight"
                on:keydown=press
                on:click=move |_| {
                    if let Some(on_open) = on_open {
                        on_open.run(id.get_value());
                    }
                }
            >
                {move || own.get().title}
            </button>
            <div class="tv-task-end">
                {due} {move || view! { <People names=own.get().people /> }}
            </div>
        </li>
    }
    .into_any()
}

/// Okun gösterdiği komşu kart.
/// The neighbor card the arrow points to.
fn neighbor(board: &TaskBoard, card: &str, step: TaskStep) -> Option<String> {
    let (column, row) = board.place(card)?;
    let columns = board.columns();
    let (column, row) = match step {
        TaskStep::Up => (column, row.checked_sub(1)?),
        TaskStep::Down => (column, row + 1),
        // Boş sütunlar atlanır.
        // Empty columns are skipped.
        TaskStep::Back => {
            let next = (0..column)
                .rev()
                .find(|at| !columns[*at].cards.is_empty())?;
            (next, row.min(columns[next].cards.len() - 1))
        }
        TaskStep::Forward => {
            let next = (column + 1..columns.len()).find(|at| !columns[*at].cards.is_empty())?;
            (next, row.min(columns[next].cards.len() - 1))
        }
    };
    columns[column].cards.get(row).cloned()
}

/// Akıştaki bir kayıt.
/// A record in the timeline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Moment {
    /// Simgesi.
    /// Its icon.
    pub icon: Icon,
    /// Ne olduğu.
    /// What happened.
    pub title: String,
    /// Kaydın adı veya açıklaması.
    /// The name of the record or an explanation.
    pub detail: Option<String>,
    /// Olduğu an.
    /// The moment it happened.
    pub at: DateTime,
}

/// Olan bitenin akışı: günlere bölünür, yeni olan üsttedir.
/// The stream of what happened: divided into days with the new one on top.
#[component]
pub fn Timeline(
    /// Kayıtlar, sıraları önemsiz.
    /// The records in any order.
    #[prop(into)]
    records: Signal<Vec<Moment>>,
    /// Bugün; verilmezse tarayıcının günüdür.
    /// Today; the day of the browser if not given.
    #[prop(optional, into)]
    today: Option<Date>,
) -> impl IntoView {
    let locale = use_locale();
    let today = use_today(today);
    let one = move |moment: &Moment| {
        let at = moment.at.time;
        view! {
            <li>
                <span class="tv-moment-icon">
                    <IconView icon=moment.icon />
                </span>
                <div>
                    <span dir="auto">{moment.title.clone()}</span>
                    <small>{move || locale.get().times.format(at)}</small>
                    {moment
                        .detail
                        .clone()
                        .map(|detail| view! { <p dir="auto">{detail}</p> })}
                </div>
            </li>
        }
    };
    let days = move || {
        let locale = locale.get();
        records.with(|records| {
            // Bugün bilinene kadar her günün tarihi yazar.
            // Until today is known every day shows its date.
            let today = today.get().unwrap_or(FAR);
            let day = |(day, own): (_, Vec<&Moment>)| {
                view! {
                    <section>
                        <h3>{day_text(day, &locale)}</h3>
                        <ol>{own.into_iter().map(one).collect_view()}</ol>
                    </section>
                }
            };
            by_day(records, |one| one.at, today)
                .into_iter()
                .map(day)
                .collect_view()
        })
    };
    view! { <div class="tv-timeline">{days}</div> }.into_any()
}

/// Hiçbir kaydın günü olmayan uzak gün.
/// A far day that is not the day of any record.
const FAR: Date = match Date::new(9999, 12, 31) {
    Some(day) => day,
    None => panic!("geçerli gün"),
};

/// Verilen gün; yoksa sayfa açıldıktan sonra tarayıcının günü.
/// The given day, or the day of the browser after the page has opened.
pub(crate) fn use_today(given: Option<Date>) -> Signal<Option<Date>> {
    let today = RwSignal::new(given);
    Effect::new(move |_| {
        if given.is_none() {
            today.set(crate::calendar::today());
        }
    });
    today.into()
}
