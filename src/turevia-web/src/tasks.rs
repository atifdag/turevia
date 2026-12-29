//! İş panosu ve akış.
//! The task board and the timeline.

use leptos::ev::{DragEvent, KeyboardEvent};
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use turevia_locale::{Date, DateTime, Direction, fill};
use turevia_messages::Words;
use turevia_screens::{Priority, TaskBoard, TaskStep, by_day};
use turevia_theme::{Icon, Tone};
use web_sys::Element;

use crate::people::day_text;
use crate::popup::focus_soon;
use crate::{
    Button, IconButton, IconView, MenuButton, MenuItem, People, Person, Tag, Tags, text, use_locale,
};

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
    pub people: Vec<Person>,
    /// Kullanıcının gördüğü numarası, örneğin `İŞ-104`.
    /// The number the user sees, for example `TASK-104`.
    pub code: Option<String>,
    /// Önceliği.
    /// Its priority.
    pub priority: Option<Priority>,
    /// İşin adımlarından bitenlerin ve hepsinin sayısı.
    /// The number of the finished steps of the task and of all of them.
    pub steps: Option<(u32, u32)>,
    /// Yorumların sayısı.
    /// The number of comments.
    pub comments: u32,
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
    /// Kartın görünmesi için uyması gereken koşul; kısa adını alır. Süzülmüş panoda taşınan kart,
    /// gizli kartların yerini değiştirmez.
    /// The condition a card has to meet to be seen; takes its short name. A card moved in a
    /// filtered board does not change the places of the hidden cards.
    #[prop(optional, into)]
    filter: Option<Callback<String, bool>>,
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
    let shown = Memo::new(move |_| {
        board.with(|board| match filter {
            Some(filter) => board.only(|card| filter.run(card.to_owned())),
            None => board.clone(),
        })
    });
    // Taşıma görünen kartlar arasında yapılır, sonra asıl panoya işlenir.
    // The move is made among the seen cards and then carried over to the real board.
    let change = move |id: String, change: &dyn Fn(&mut TaskBoard) -> bool| {
        let mut seen = shown.get_untracked();
        let did = change(&mut seen);
        if did {
            board.update(|board| {
                board.follow(&seen, &id);
            });
        }
        moved(id, did);
    };
    let put = move |id: String, column: &str, at: usize| {
        let card = id.clone();
        change(id, &|board| board.move_to(&card, column, at));
    };
    let step = move |id: String, step: TaskStep| {
        let card = id.clone();
        change(id, &|board| board.step(&card, step));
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
            shown.with(|board| {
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
                let own = cards.with_untracked(|cards| cards.iter().position(|one| *one == card));
                let shift = own.is_some_and(|own| own < at);
                put(
                    card,
                    &id.get_value(),
                    if shift { at.saturating_sub(1) } else { at },
                );
            }
        };
        let one = move |card_id: String| {
            view! { <TaskView id=card_id board=shown card title on_open dragged over node put step /> }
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
fn TaskView<P, S>(
    id: String,
    board: Memo<TaskBoard>,
    card: Callback<String, TaskCard>,
    title: Callback<String, String>,
    on_open: Option<Callback<String>>,
    dragged: RwSignal<Option<String>>,
    over: RwSignal<Option<(String, usize)>>,
    node: NodeRef<Div>,
    put: P,
    step: S,
) -> impl IntoView
where
    P: Fn(String, &str, usize) + Copy + Send + Sync + 'static,
    S: Fn(String, TaskStep) + Copy + Send + Sync + 'static,
{
    let locale = use_locale();
    let id = StoredValue::new(id);
    let own = Memo::new(move |_| card.run(id.get_value()));
    let step = move |to: TaskStep| step(id.get_value(), to);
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
    let counts = move || {
        let own = own.get();
        let locale = locale.get();
        let words = Words::of(&locale);
        let steps = own.steps.map(|(done, all)| {
            let values = [("done", i64::from(done).into()), ("all", i64::from(all).into())];
            let label = fill(words.steps_done, &locale, &values);
            view! {
                <span class=if done == all { "tv-task-steps tv-all-done" } else { "tv-task-steps" } role="img" aria-label=label.clone() title=label>
                    <IconView icon=Icon::Success />
                    {format!("{done}/{all}")}
                </span>
            }
        });
        let comments = (own.comments > 0).then(|| {
            let count = i64::from(own.comments);
            let label = fill(words.comment_count, &locale, &[("count", count.into())]);
            view! {
                <span role="img" aria-label=label.clone() title=label>
                    <IconView icon=Icon::Comment />
                    {count}
                </span>
            }
        });
        view! {
            {steps}
            {comments}
        }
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
                {move || {
                    let own = own.get();
                    view! {
                        <span class="tv-task-code">
                            {own.priority.map(|priority| view! { <PriorityMark priority /> })}
                            {own.code}
                        </span>
                    }
                }}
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
            {move || {
                let tags = own.get().tags;
                (!tags.is_empty()).then(|| view! { <Tags tags /> })
            }}
            <div class="tv-task-end">
                {move || view! { <People people=own.get().people /> }} {due}
                <span class="tv-task-counts">{counts}</span>
            </div>
        </li>
    }
    .into_any()
}

/// Önceliğin rengi.
/// The color of a priority.
fn priority_tone(priority: Priority) -> Tone {
    match priority {
        Priority::Low => Tone::Success,
        Priority::Normal => Tone::Info,
        Priority::High => Tone::Warning,
        Priority::Urgent => Tone::Danger,
    }
}

/// Önceliğin renkli noktası; adı ekran okuyucuda ve fareyle üstünde durunca okunur.
/// The colored dot of a priority; its name is read by the screen reader and when the mouse rests
/// on it.
#[component]
fn PriorityMark(priority: Priority) -> impl IntoView {
    let label = text(match priority {
        Priority::Low => |w: &Words| w.priority_low,
        Priority::Normal => |w: &Words| w.priority_normal,
        Priority::High => |w: &Words| w.priority_high,
        Priority::Urgent => |w: &Words| w.priority_urgent,
    });
    view! {
        <span
            class=format!("tv-priority tv-tone-{}", priority_tone(priority).id())
            role="img"
            aria-label=move || label.get()
            title=move || label.get()
        ></span>
    }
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

/// Kayıtta değişen bir değer.
/// A value that changed in a record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// Neyin değiştiği.
    /// What changed.
    pub label: String,
    /// Eski değer. Boşsa yalnız yenisi yazar.
    /// The old value. If it is empty only the new one is written.
    pub before: String,
    /// Yeni değer.
    /// The new value.
    pub after: String,
}

/// Akıştaki bir kayıt.
/// A record in the timeline.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Moment {
    /// Simgesi.
    /// Its icon.
    pub icon: Icon,
    /// Simgenin rengi.
    /// The color of the icon.
    pub tone: Tone,
    /// Ne olduğu.
    /// What happened.
    pub title: String,
    /// Olduğu an.
    /// The moment it happened.
    pub at: DateTime,
    /// Yapan kişi; resmi ve adı yazar.
    /// The person who did it; the picture and the name are shown.
    pub person: Option<Person>,
    /// İlgili kaydın kısa adı ve başlığı. Akışın `on_open` işlevi varsa düğme olur.
    /// The short name and the title of the related record. It is a button if the timeline has
    /// `on_open`.
    pub record: Option<(String, String)>,
    /// Kişinin yazdığı yorum.
    /// The comment the person wrote.
    pub comment: Option<String>,
    /// Değişen değerler.
    /// The values that changed.
    pub changes: Vec<Change>,
}

impl Moment {
    /// Kaydı kurar.
    /// Builds the record.
    pub fn new(icon: Icon, title: impl Into<String>, at: DateTime) -> Self {
        Self {
            icon,
            tone: Tone::Plain,
            title: title.into(),
            at,
            person: None,
            record: None,
            comment: None,
            changes: Vec::new(),
        }
    }

    /// Simgenin rengini verir.
    /// Gives the color of the icon.
    #[must_use]
    pub fn tone(self, tone: Tone) -> Self {
        Self { tone, ..self }
    }

    /// Yapan kişiyi verir.
    /// Gives the person who did it.
    #[must_use]
    pub fn person(self, person: impl Into<Person>) -> Self {
        Self {
            person: Some(person.into()),
            ..self
        }
    }

    /// İlgili kaydın kısa adını ve başlığını verir.
    /// Gives the short name and the title of the related record.
    #[must_use]
    pub fn record(self, id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            record: Some((id.into(), title.into())),
            ..self
        }
    }

    /// Kişinin yorumunu verir.
    /// Gives the comment of the person.
    #[must_use]
    pub fn comment(self, comment: impl Into<String>) -> Self {
        Self {
            comment: Some(comment.into()),
            ..self
        }
    }

    /// Değişen bir değer ekler.
    /// Adds a value that changed.
    #[must_use]
    pub fn change(
        mut self,
        label: impl Into<String>,
        before: impl Into<String>,
        after: impl Into<String>,
    ) -> Self {
        self.changes.push(Change {
            label: label.into(),
            before: before.into(),
            after: after.into(),
        });
        self
    }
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
    /// İlgili kayda basılınca yapılacak iş; kaydın kısa adını alır.
    /// What to do when the related record is pressed; takes the short name of the record.
    #[prop(optional, into)]
    on_open: Option<Callback<String>>,
    /// Eski kayıtları getiren iş. Verilirse sonda “Daha fazla göster” düğmesi durur.
    /// The work that brings older records. If given, a “Show more” button is at the end.
    #[prop(optional, into)]
    on_more: Option<Callback<()>>,
    /// Getirilecek eski kayıt var mı?
    /// Are there older records to bring?
    #[prop(default = Signal::stored(true), into)]
    more: Signal<bool>,
    /// Eski kayıtlar getiriliyor mu?
    /// Are older records being brought?
    #[prop(optional, into)]
    busy: Signal<bool>,
) -> impl IntoView {
    let locale = use_locale();
    let today = use_today(today);
    let one = move |moment: &Moment| moment_view(moment, on_open);
    let days = move || {
        let locale = locale.get();
        records.with(|records| {
            if records.is_empty() {
                let empty = Words::of(&locale).no_records;
                return view! { <p class="tv-muted">{empty}</p> }.into_any();
            }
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
                .into_any()
        })
    };
    let more = move || {
        on_more.filter(|_| more.get()).map(|on_more| {
            view! {
                <Button
                    label=text(|w: &Words| w.show_more)
                    busy
                    on_press=move || on_more.run(())
                />
            }
        })
    };
    view! { <div class="tv-timeline">{days} {more}</div> }.into_any()
}

fn moment_view(moment: &Moment, on_open: Option<Callback<String>>) -> AnyView {
    let locale = use_locale();
    let at = moment.at.time;
    let mark = view! {
        <span class=format!("tv-moment-icon tv-tone-{}", moment.tone.id())>
            <IconView icon=moment.icon />
        </span>
    };
    let face = moment.person.as_ref().map(Person::face);
    let name = moment.person.as_ref().map(|person| {
        view! {
            <strong dir="auto">{person.name.clone()}</strong>
            " "
        }
    });
    let record = moment.record.clone().map(|(id, title)| match on_open {
        Some(on_open) => view! {
            <button type="button" class="tv-moment-record" on:click=move |_| on_open.run(id.clone())>
                <bdi>{title}</bdi>
            </button>
        }
        .into_any(),
        None => view! { <span class="tv-moment-record" dir="auto">{title}</span> }.into_any(),
    });
    let change = |change: &Change| {
        let before = (!change.before.is_empty()).then(|| {
            view! {
                <del dir="auto">
                    <span class="tv-hidden">{text(|w: &Words| w.changed_from)} ": "</span>
                    {change.before.clone()}
                </del>
                <IconView icon=Icon::ChevronEnd />
            }
        });
        view! {
            <div>
                <dt dir="auto">{change.label.clone()}</dt>
                <dd>
                    {before} <ins dir="auto">
                        <span class="tv-hidden">{text(|w: &Words| w.changed_to)} ": "</span>
                        {change.after.clone()}
                    </ins>
                </dd>
            </div>
        }
    };
    let changes = (!moment.changes.is_empty())
        .then(|| view! { <dl>{moment.changes.iter().map(change).collect_view()}</dl> });
    let comment = moment
        .comment
        .clone()
        .map(|comment| view! { <blockquote dir="auto">{comment}</blockquote> });
    view! {
        <li>
            <span class="tv-moment-mark">{face} {mark}</span>
            <div>
                <p>
                    <span>{name} <span dir="auto">{moment.title.clone()}</span></span>
                    <time datetime=moment.at.to_string()>
                        {move || locale.get().times.format(at)}
                    </time>
                </p>
                {record}
                {changes}
                {comment}
            </div>
        </li>
    }
    .into_any()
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
