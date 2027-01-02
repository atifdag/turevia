use leptos::ev::{KeyboardEvent, PointerEvent};
use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use turevia_data::{Cell, Column, Order, Remote, Row, Table, Total};
use turevia_locale::{Direction, fill};
use turevia_messages::Words;
use turevia_theme::Icon;
use web_sys::Element;

use crate::css::{Css, css};
use crate::keep::keep;
use crate::{
    Button, Checkbox, EmptyState, FaultView, IconButton, IconView, PopupButton, Records, Skeleton,
    text, use_locale,
};

/// Satırın sonunda duran düğme.\
/// A button at the end of a row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowAction {
    /// İşin değişmeyen kısa adı.\
    /// The short name of the action, which never changes.
    pub id: &'static str,
    /// Ekran okuyucuda ve ipucunda görünen adı.\
    /// Its name in the screen reader and in the tooltip.
    pub label: String,
    /// Simgesi.\
    /// Its icon.
    pub icon: Icon,
}

/// Hücreyi uygulamanın çizmesi: sütunun adını ve satırı alır, `None` verirse değer yazıyla
/// görünür.\
/// Drawing a cell by the app: it takes the name of the column and the row; if it gives `None`, the
/// value is seen as text.
pub type DrawCell = Callback<(&'static str, Row), Option<AnyView>>;

/// Sütunları sıralanan, gizlenen ve genişliği değişen, satırları seçilen ve sayfalara bölünen
/// tablo.\
/// A table whose columns are sorted, hidden and resized, and whose rows are chosen and split into
/// pages.
///
/// Dar ekranda satırlar kendiliğinden alt alta yazılan bir listeye dönüşür.\
/// On a narrow screen the rows turn into a list by themselves.
///
/// ```
/// use leptos::prelude::*;
/// use turevia_data::{Cell, Column, Row, Table};
/// use turevia_messages::Words;
/// use turevia_web::{TableView, text, use_locale};
///
/// #[component]
/// fn Folders() -> impl IntoView {
///     let locale = use_locale();
///     let table = RwSignal::new(Table::new([Column::text("title"), Column::number("messages", 0)]));
///     let rows = RwSignal::new(vec![
///         Row::new("1", [Cell::from("2026"), Cell::from(12)]),
///     ]);
///     let heading = move |column| {
///         let words = Words::of(&locale.get());
///         if column == "messages" { words.messages } else { words.title }.to_owned()
///     };
///     view! { <TableView label=text(|w: &Words| w.folders) table rows heading pickable=true /> }
/// }
/// ```
#[component]
pub fn TableView(
    /// Tablonun ekran okuyucuda okunan adı.\
    /// The name of the table read by the screen reader.
    #[prop(into)]
    label: Signal<String>,
    /// Tablonun durumu.\
    /// The state of the table.
    table: RwSignal<Table>,
    /// Kayıtlar. `total` verilirse yalnız açık sayfanın kayıtları; `records` verilirse gerekmez.\
    /// The records. If `total` is given, only the ones on the open page; not needed if `records` is
    /// given.
    #[prop(optional, into)]
    rows: Signal<Vec<Row>>,
    /// Kayıtları sunucuda duran tablonun bağı. Kayıtları, sayıyı, beklemeyi ve hatayı kendisi
    /// verir.\
    /// The link of a table whose records are on a server. It gives the records, the number, the
    /// waiting and the fault itself.
    #[prop(optional)]
    records: Option<Records>,
    /// Sütunun başlığı.\
    /// The heading of the column.
    #[prop(into)]
    heading: Callback<&'static str, String>,
    /// Kayıtlar sunucudan sayfa sayfa geliyorsa hepsinin sayısı. Verilirse tablo süzmez ve
    /// sıralamaz.\
    /// The number of all records, if they come from a server page by page. If it is given, the
    /// table does not filter or sort.
    #[prop(optional, into)]
    total: Option<Signal<usize>>,
    /// Rozet veya bağlantı gibi, uygulamanın çizdiği hücreler.\
    /// Cells drawn by the app, such as a badge or a link.
    #[prop(optional, into)]
    draw: Option<DrawCell>,
    /// Satırlar seçilebilir mi?\
    /// Can rows be chosen?
    #[prop(optional)]
    pickable: bool,
    /// Sıralama menüsünü sütun menüsünden önce gösterir.\
    /// Shows the sort menu before the column menu.
    #[prop(optional)]
    sort_menu_first: bool,
    /// Satırın sonundaki düğmeler.\
    /// The buttons at the end of a row.
    #[prop(optional, into)]
    actions: Signal<Vec<RowAction>>,
    /// Satır düğmesine basılınca yapılacak iş; işin ve satırın kısa adını alır.\
    /// What to do when a row button is pressed; takes the short names of the action and the row.
    #[prop(optional, into)]
    on_action: Option<Callback<(&'static str, String)>>,
    /// Satırın adına basılınca veya satıra çift tıklanınca yapılacak iş.\
    /// What to do when the name of a row is pressed or the row is double-clicked.
    #[prop(optional, into)]
    on_open: Option<Callback<String>>,
    /// Satır taşınınca yapılacak iş; taşınanın ve yerine geçtiği satırın kısa adını alır.\
    /// What to do when a row is moved; takes the short names of the moved row and of the row whose
    /// place it takes.
    #[prop(optional, into)]
    on_move: Option<Callback<(String, String)>>,
    /// Kayıtlar bekleniyor mu?\
    /// Are the records awaited?
    #[prop(optional, into)]
    busy: Signal<bool>,
    /// Sütun ayarlarının tarayıcıda saklanacağı ad.\
    /// The name under which the browser keeps the column settings.
    #[prop(optional, into)]
    remember: Option<String>,
    /// Kayıt yokken görünen yazı.\
    /// The text seen when there is no record.
    #[prop(optional, into)]
    empty: MaybeProp<String>,
    /// Tablonun üstündeki düğmeler; ekleme düğmesi en sona yazılır.\
    /// The buttons above the table; the adding button is written last.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let locale = use_locale();
    if let Some(name) = remember {
        keep(name, table, Table::layout, Table::set_layout);
    }
    let (rows, total, busy) = match records {
        Some(Records { state, .. }) => (
            Signal::derive(move || state.with(|state| state.rows().to_vec())),
            Some(Signal::derive(move || state.with(Remote::count))),
            Signal::derive(move || state.with(Remote::is_busy)),
        ),
        None => (rows, total, busy),
    };
    let fault = Memo::new(move |_| {
        let state = records.map(|records| records.state);
        state.and_then(|state| state.with(|state| state.fault().cloned()))
    });
    // Seçim ve sayfa değişince kayıtlar yeniden süzülmez.
    // The records are not filtered again when the selection or the page changes.
    let asked = Memo::new(move |_| {
        let mut query = table.with(Table::query);
        (query.skip, query.size) = (0, 0);
        query
    });
    let found = Memo::new(move |_| {
        // Okunmayan hesap hiç kurulmaz ve değişimi bildirmez.
        // A value that is not read is never computed and does not tell of its change.
        asked.with(|_| ());
        let locale = locale.get();
        let search = |rows: &Vec<Row>| table.with_untracked(|table| table.found(rows, &locale));
        if total.is_none() {
            rows.with(search)
        } else {
            Vec::new()
        }
    });
    let count = Memo::new(move |_| total.map_or_else(|| found.with(Vec::len), |total| total.get()));
    let range = Memo::new(move |_| table.with(|table| table.range(count.get())));
    let open = Memo::new(move |_| {
        if total.is_some() {
            return rows.get();
        }
        let range = range.get();
        let found = found.with(|found| found.get(range).unwrap_or_default().to_vec());
        rows.with(|rows| {
            let own = |at: &usize| rows.get(*at).cloned();
            found.iter().filter_map(own).collect()
        })
    });
    let columns = Memo::new(move |_| {
        table.with(|table| {
            let visible = table.visible();
            visible
                .map(|(at, column)| (at, *column))
                .collect::<Vec<_>>()
        })
    });
    let shared = Shared {
        table,
        open,
        columns,
        heading,
        draw,
        actions,
        on_action,
        on_open,
        on_move,
        pickable,
        dragged: RwSignal::new(None),
        moves: Signal::derive(move || {
            on_move.is_some() && table.with(|table| table.query().sort.is_empty())
        }),
    };
    let width = move || {
        columns.with(Vec::len)
            + usize::from(pickable)
            + usize::from(on_move.is_some())
            + usize::from(!actions.with(Vec::is_empty))
    };
    let nothing = move || {
        let narrowed = table.with(Table::is_filtered);
        let words = Words::of(&locale.get());
        let title = if narrowed {
            words.no_results.to_owned()
        } else {
            empty.get().unwrap_or_else(|| words.no_records.to_owned())
        };
        view! {
            <EmptyState title icon=Icon::Search>
                {narrowed
                    .then(|| {
                        view! {
                            <Button
                                label=text(|w: &Words| w.clear)
                                on_press=move || table.update(Table::clear_filters)
                            />
                        }
                    })}
            </EmptyState>
        }
    };
    view! {
        <div
            class="tv-card tv-data"
            class:tv-busy=move || busy.get()
            aria-busy=move || busy.get().then_some("true")
        >
            <TopBar shared sort_menu_first>{children.map(|children| children())}</TopBar>
            <div class="tv-line tv-moving tv-table-wait" aria-hidden="true">
                <div></div>
            </div>
            <div class="tv-table-scroll">
                <table class="tv-table tv-records" role="table" aria-label=move || label.get()>
                    <Heads shared />
                    <tbody>
                        <For
                            each=move || open.get()
                            key=Clone::clone
                            children=move |row| view! { <TableRow shared row /> }
                        />
                        <Show when=move || open.with(Vec::is_empty) && fault.with(Option::is_none)>
                            <tr class="tv-table-empty">
                                <td colspan=move || width().to_string()>
                                    {move || {
                                        if busy.get() {
                                            view! { <Skeleton rows=5 /> }.into_any()
                                        } else {
                                            nothing().into_any()
                                        }
                                    }}
                                </td>
                            </tr>
                        </Show>
                    </tbody>
                </table>
            </div>
            {move || {
                let retry = move || records.into_iter().for_each(Records::retry);
                fault.get().map(|fault| view! { <FaultView fault on_retry=retry /> })
            }}
            <Pages table count=count busy records />
        </div>
    }
    .into_any()
}

/// Tablonun parçalarının paylaştığı bilgiler.\
/// What the parts of the table share.
#[derive(Clone, Copy)]
struct Shared {
    table: RwSignal<Table>,
    open: Memo<Vec<Row>>,
    columns: Memo<Vec<(usize, Column)>>,
    heading: Callback<&'static str, String>,
    draw: Option<DrawCell>,
    actions: Signal<Vec<RowAction>>,
    on_action: Option<Callback<(&'static str, String)>>,
    on_open: Option<Callback<String>>,
    on_move: Option<Callback<(String, String)>>,
    pickable: bool,
    dragged: RwSignal<Option<String>>,
    /// Satır şimdi taşınabilir mi?\
    /// Can a row be moved now?
    moves: Signal<bool>,
}

impl Shared {
    /// Açık sayfadaki satırların kısa adlarıyla bir iş yapar.\
    /// Does something with the short names of the rows on the open page.
    fn with_open<T>(self, work: impl FnOnce(&[&str]) -> T) -> T {
        self.open.with(|rows| {
            let ids: Vec<&str> = rows.iter().map(|row| row.id.as_str()).collect();
            work(&ids)
        })
    }
}

/// Seçim sayısı, sütun ve sıralama menüleri, uygulamanın düğmeleri.\
/// The number of chosen rows, the column and sorting menus and the buttons of the app.
#[component]
fn TopBar(shared: Shared, sort_menu_first: bool, children: Children) -> impl IntoView {
    let Shared {
        table,
        heading,
        pickable,
        ..
    } = shared;
    let locale = use_locale();
    let picked = Memo::new(move |_| table.with(|table| table.picked().len()));
    let sorts = table.with_untracked(|table| table.columns().any(Column::is_sortable));
    let sort_menu = || {
        view! {
            <PopupButton label=text(|w: &Words| w.sort) icon=Icon::Sort only_icon=true>
                <SortMenu table heading />
            </PopupButton>
        }
    };
    view! {
        <div class="tv-table-bar">
            <div class="tv-table-picked" role="status">
                {move || {
                    let count = picked.get();
                    (pickable && count > 0)
                        .then(|| {
                            let count = i64::try_from(count).unwrap_or(i64::MAX);
                            let locale = locale.get();
                            let label = fill(
                                Words::of(&locale).picked,
                                &locale,
                                &[("count", count.into())],
                            );
                            view! {
                                <span>{label}</span>
                                <IconButton
                                    icon=Icon::Close
                                    label=text(|w: &Words| w.clear)
                                    on_press=move || table.update(Table::clear_picked)
                                />
                            }
                        })
                }}
            </div>
            {(sorts && sort_menu_first).then(sort_menu)}
            <PopupButton label=text(|w: &Words| w.columns) icon=Icon::Columns only_icon=true>
                <ColumnMenu table heading />
            </PopupButton>
            {(sorts && !sort_menu_first).then(sort_menu)}
            {children()}
        </div>
    }
    .into_any()
}

/// Sütunları gizleme ve sıralarını değiştirme.\
/// Hiding the columns and changing their order.
#[component]
fn ColumnMenu(table: RwSignal<Table>, heading: Callback<&'static str, String>) -> impl IntoView {
    let locale = use_locale();
    let ids =
        Memo::new(move |_| table.with(|table| table.columns().map(Column::id).collect::<Vec<_>>()));
    let note = move || {
        let locale = locale.get();
        let name = ids.with(|ids| heading.run(ids[0]));
        let values = [("name", name.as_str().into())];
        fill(Words::of(&locale).always_shown, &locale, &values)
    };
    let row = move |id: &'static str| {
        let shift = move |by: isize| table.update(|table| table.move_column(id, by));
        let named = move |word: Signal<String>| {
            Signal::derive(move || format!("{}: {}", heading.run(id), word.get()))
        };
        let at = move || ids.with(|ids| ids.iter().position(|one| *one == id));
        view! {
            <div class="tv-column-row">
                <Checkbox
                    label=Signal::derive(move || heading.run(id))
                    checked=Signal::derive(move || table.with(|table| table.is_visible(id)))
                    on_change=move |on| table.update(|table| table.show_column(id, on))
                />
                <IconButton
                    icon=Icon::ChevronUp
                    label=named(text(|w: &Words| w.move_up))
                    disabled=Signal::derive(move || at() == Some(1))
                    on_press=move || shift(-1)
                />
                <IconButton
                    icon=Icon::ChevronDown
                    label=named(text(|w: &Words| w.move_down))
                    disabled=Signal::derive(move || at().map(|at| at + 1) == Some(ids.with(Vec::len)))
                    on_press=move || shift(1)
                />
            </div>
        }
    };
    view! {
        <strong class="tv-window-title">{text(|w: &Words| w.columns)}</strong>
        <p class="tv-note">{note}</p>
        <For
            each=move || { ids.get().into_iter().skip(1) }
            key=|id| *id
            children=row
        />
    }
    .into_any()
}

/// Birden çok sütuna göre sıralama.\
/// Sorting by more than one column.
#[component]
fn SortMenu(table: RwSignal<Table>, heading: Callback<&'static str, String>) -> impl IntoView {
    let sortable = table.with_untracked(|table| {
        let all = table.columns().filter(|column| column.is_sortable());
        all.map(Column::id).collect::<Vec<_>>()
    });
    let row = move |id: &'static str| {
        view! {
            <button
                type="button"
                class="tv-row"
                aria-pressed=move || {
                    if table.with(|table| table.order(id)).is_some() { "true" } else { "false" }
                }
                on:click=move |_| table.update(|table| table.press_heading(id, true))
            >
                <span dir="auto">{move || heading.run(id)}</span>
                <SortMark table id />
            </button>
        }
    };
    view! {
        <strong class="tv-window-title">{text(|w: &Words| w.sort)}</strong>
        {sortable.into_iter().map(row).collect_view()}
    }
    .into_any()
}

/// Sıralamanın yönü ve önceliği.\
/// The direction and the priority of sorting.
#[component]
fn SortMark(table: RwSignal<Table>, id: &'static str) -> impl IntoView {
    let locale = use_locale();
    move || {
        let (order, rank) = table.with(|table| (table.order(id), table.rank(id)));
        order.map(|order| {
            let icon = match order {
                Order::Up => Icon::ArrowUp,
                Order::Down => Icon::ArrowDown,
            };
            let rank = rank.and_then(|rank| i64::try_from(rank).ok());
            view! {
                <span class="tv-sort-mark">
                    <IconView icon />
                    {rank.map(|rank| locale.get().numbers.format(rank, 0))}
                </span>
            }
        })
    }
}

/// Hücrenin hizası.\
/// The alignment of a cell.
const fn align(number: bool) -> &'static str {
    if number { "tv-number" } else { "tv-words" }
}

/// Başlık satırı.\
/// The heading row.
#[component]
fn Heads(shared: Shared) -> impl IntoView {
    let Shared {
        table,
        columns,
        pickable,
        actions,
        on_move,
        ..
    } = shared;
    let page =
        Memo::new(move |_| shared.with_open(|ids| table.with(|table| table.is_page_picked(ids))));
    view! {
        <thead>
            <tr>
                {on_move.map(|_| view! { <td class="tv-narrow"></td> })}
                {pickable
                    .then(|| {
                        view! {
                            <td class="tv-narrow tv-pick" role="cell">
                                <label class="tv-pick-area">
                                <input
                                    type="checkbox"
                                    class="tv-tick"
                                    aria-label=text(|w: &Words| w.pick_page)
                                    prop:checked=move || page.get() == Some(true)
                                    prop:indeterminate=move || page.get().is_none()
                                    on:change=move |_| {
                                        shared
                                            .with_open(|ids| {
                                                table.update(|table| table.pick_page(ids));
                                            });
                                    }
                                /></label>
                            </td>
                        }
                    })}
                <For
                    each=move || columns.get()
                    key=|(at, _)| *at
                    children=move |(_, column)| view! { <Head shared column /> }
                />
                <Show when=move || !actions.with(Vec::is_empty)>
                    <td class="tv-row-actions"></td>
                </Show>
            </tr>
        </thead>
    }
    .into_any()
}

/// Bir sütunun başlığı: basınca sıralar, sonundaki tutamaç genişliğini değiştirir.\
/// The heading of a column: pressing it sorts, and the handle at its end changes the width.
#[component]
fn Head(shared: Shared, column: Column) -> impl IntoView {
    let Shared { table, heading, .. } = shared;
    let locale = use_locale();
    let id = column.id();
    let label = move || heading.run(id);
    let order = move || table.with(|table| table.order(id));
    let node = NodeRef::<leptos::html::Th>::new();
    // Basılan yer ve o andaki genişlik.
    // The pressed place and the width at that moment.
    let from = StoredValue::new(None::<(i32, i32)>);
    let back = move || locale.with_untracked(|one| one.direction == Direction::RightToLeft);
    let now = move || node.get_untracked().map_or(0, |node| node.offset_width());
    let resize = move |width: i32| {
        let width = u32::try_from(width.max(64)).unwrap_or(64);
        table.update(|table| table.set_width(id, Some(width)));
    };
    let grab = move |event: PointerEvent| {
        event.prevent_default();
        from.set_value(Some((event.client_x(), now())));
        let handle = event_target::<Element>(&event);
        let _ = handle.set_pointer_capture(event.pointer_id());
    };
    let drag = move |event: PointerEvent| {
        if let Some((x, width)) = from.get_value() {
            let by = event.client_x() - x;
            resize(width + if back() { -by } else { by });
        }
    };
    let press = move |event: KeyboardEvent| {
        let by = match event.key().as_str() {
            "ArrowLeft" => -16,
            "ArrowRight" => 16,
            "Enter" => {
                event.prevent_default();
                table.update(|table| table.set_width(id, None));
                return;
            }
            _ => return,
        };
        event.prevent_default();
        resize(now() + if back() { -by } else { by });
    };
    let width_name = move || {
        let locale = locale.get();
        let values = [("name", label().as_str().into())];
        fill(Words::of(&locale).column_width, &locale, &values)
    };
    view! {
        <th
            node_ref=node
            scope="col"
            class=align(column.kind().is_number())
            style=move || width_style(table, id)
            aria-sort=move || match order() {
                Some(Order::Up) => Some("ascending"),
                Some(Order::Down) => Some("descending"),
                None => None,
            }
        >
            {if column.is_sortable() {
                view! {
                    <button
                        type="button"
                        class="tv-heading"
                        on:click=move |event| {
                            let add = event.shift_key();
                            table.update(|table| table.press_heading(id, add));
                        }
                    >
                        <span><bdi>{label}</bdi></span>
                        <SortMark table id />
                    </button>
                }
                    .into_any()
            } else {
                view! {
                    <span class="tv-heading" dir="auto">
                        {label}
                    </span>
                }
                    .into_any()
            }}
            <span
                class="tv-resizer"
                role="separator"
                tabindex="0"
                aria-orientation="vertical"
                aria-label=width_name
                aria-valuenow=move || {
                    table.with(|table| table.width(id)).unwrap_or_default().to_string()
                }
                on:pointerdown=grab
                on:pointermove=drag
                on:pointerup=move |_| from.set_value(None)
                on:pointercancel=move |_| from.set_value(None)
                on:dblclick=move |_| table.update(|table| table.set_width(id, None))
                on:keydown=press
            ></span>
        </th>
    }
    .into_any()
}

fn width_style(table: RwSignal<Table>, id: &str) -> Option<Css> {
    let width = table.with(|table| table.width(id))?;
    Some(css(format!(
        "min-width: {width}px; max-width: {width}px; width: {width}px;"
    )))
}

/// Bir kayıt.\
/// A record.
#[component]
fn TableRow(shared: Shared, row: Row) -> impl IntoView {
    let Shared {
        table,
        open,
        columns,
        heading,
        draw,
        actions,
        on_action,
        on_open,
        on_move,
        pickable,
        dragged,
        moves,
        ..
    } = shared;
    let locale = use_locale();
    let id = StoredValue::new(row.id.clone());
    let row = StoredValue::new(row);
    let name = Memo::new(move |_| {
        let kind = table.with(|table| table.columns().next().map(Column::kind));
        row.with_value(|row| match (row.cells.first(), kind) {
            (Some(cell), Some(kind)) => cell.format(kind, &locale.get()),
            _ => String::new(),
        })
    });
    let named = move |pick: fn(&Words) -> &'static str| {
        move || {
            let locale = locale.get();
            let values = [("name", name.get().as_str().into())];
            fill(pick(Words::of(&locale)), &locale, &values)
        }
    };
    let picked = Memo::new(move |_| id.with_value(|id| table.with(|table| table.is_picked(id))));
    let cell = move |(at, column): (usize, Column)| {
        let id = column.id();
        let own = draw.and_then(|draw| draw.run((id, row.get_value())));
        let written = move || {
            row.with_value(|row| {
                let cell = row.cells.get(at).unwrap_or(&Cell::Empty);
                cell.format(column.kind(), &locale.get())
            })
        };
        let content = match own {
            Some(own) => own,
            None => view! {
                            <span class="tv-cell-text" title=written>
            <bdi>
                                {move || {
                                    let text = written();
                                    if text.is_empty() { "-".to_owned() } else { text }
                                }}
                            </bdi></span>
                        }
            .into_any(),
        };
        let content = match on_open.filter(|_| at == 0) {
            Some(on_open) => view! {
                <button
                    type="button"
                    class="tv-open-row"
                    on:click=move |_| on_open.run(row.with_value(|row| row.id.clone()))
                >
                    {content}
                </button>
            }
            .into_any(),
            None => content,
        };
        let style = move || width_style(table, id);
        let number = column.kind().is_number();
        if at == 0 {
            view! {
                <th scope="row" role="rowheader" class=align(number) style=style>
                    {content}
                </th>
            }
            .into_any()
        } else {
            view! {
                <td
                    role="cell"
                    class=align(number)
                    style=style
                    data-label=move || heading.run(id)
                >
                    {content}
                </td>
            }
            .into_any()
        }
    };
    let handle = NodeRef::<leptos::html::Button>::new();
    // Taşınan satır, basılan yönde bir sonraki satırın yerine geçer.
    // The moved row takes the place of the next row in the pressed direction.
    let shift = move |event: KeyboardEvent| {
        let up = match event.key().as_str() {
            "ArrowUp" => true,
            "ArrowDown" => false,
            _ => return,
        };
        event.prevent_default();
        let own = id.get_value();
        let next = open.with_untracked(|rows| {
            let at = rows.iter().position(|row| row.id == own)?;
            let to = if up { at.checked_sub(1)? } else { at + 1 };
            rows.get(to).map(|row| row.id.clone())
        });
        if let (Some(on_move), Some(next), true) = (on_move, next, moves.get_untracked()) {
            on_move.run((own, next));
            // Yeri değişen öğe odağını kaybeder.
            // An item whose place changes loses its focus.
            request_animation_frame(move || {
                if let Some(handle) = handle.try_get_untracked().flatten() {
                    let _ = handle.focus();
                }
            });
        }
    };
    let over = RwSignal::new(false);
    let grip = move || {
        view! {
            <td class="tv-narrow" role="cell">
                <button
                    node_ref=handle
                    type="button"
                    class="tv-grip"
                    draggable="true"
                    disabled=move || !moves.get()
                    aria-label=named(|w| w.move_row)
                    on:keydown=shift
                    on:dragstart=move |event| {
                        if let Some(data) = event.data_transfer() {
                            let _ = data.set_data("text/plain", &id.get_value());
                        }
                        dragged.set(Some(id.get_value()));
                    }
                    on:dragend=move |_| dragged.set(None)
                >
                    <IconView icon=Icon::Grip />
                </button>
            </td>
        }
    };
    let action = move |action: RowAction| {
        let what = action.label.clone();
        view! {
            <IconButton
                icon=action.icon
                label=Signal::derive(move || format!("{what}: {}", name.get()))
                on_press=move || {
                    if let Some(on_action) = on_action {
                        on_action.run((action.id, id.get_value()));
                    }
                }
            />
        }
    };
    view! {
        <tr
            role="row"
            class="tv-record"
            class:tv-picked=move || picked.get()
            class:tv-over=move || over.get()
            on:dblclick=move |event| {
                let target = event_target::<Element>(&event);
                let control = target.closest("button, input, label, a").ok().flatten().is_some();
                if let (Some(on_open), false) = (on_open, control) {
                    on_open.run(id.get_value());
                }
            }
            on:dragover=move |event| {
                if dragged.with_untracked(Option::is_some) {
                    event.prevent_default();
                    over.set(true);
                }
            }
            on:dragleave=move |_| over.set(false)
            on:drop=move |event| {
                over.set(false);
                let moved = dragged.get_untracked();
                dragged.set(None);
                if let (Some(on_move), Some(moved)) = (on_move, moved) {
                    event.prevent_default();
                    if id.with_value(|id| *id != moved) {
                        on_move.run((moved, id.get_value()));
                    }
                }
            }
        >
            {on_move.map(|_| grip())}
            {pickable
                .then(|| {
                    view! {
                        <td class="tv-narrow tv-pick" role="cell">
                            <label class="tv-pick-area"><input
                                type="checkbox"
                                class="tv-tick"
                                aria-label=named(|w| w.pick_row)
                                prop:checked=move || picked.get()
                                on:click=move |event| {
                                    let range = event.shift_key();
                                    let id = id.get_value();
                                    shared
                                        .with_open(|ids| {
                                            table.update(|table| table.pick(&id, range, ids));
                                        });
                                    event
                                        .target()
                                        .and_then(|one| {
                                            one.dyn_into::<web_sys::HtmlInputElement>().ok()
                                        })
                                        .iter()
                                        .for_each(|one| one.set_checked(picked.get_untracked()));
                                }
                            /></label>
                        </td>
                    }
                })}
            <For each=move || columns.get() key=|(at, _)| *at children=cell />
            <Show when=move || !actions.with(Vec::is_empty)>
                <td class="tv-row-actions" role="cell">
                    <div>{move || actions.get().into_iter().map(action).collect_view()}</div>
                </td>
            </Show>
        </tr>
    }
    .into_any()
}

/// Sayfadaki satır sayısı ve sayfa düğmeleri.\
/// The number of rows on a page and the page buttons.
#[component]
fn Pages(
    table: RwSignal<Table>,
    #[prop(into)] count: Signal<usize>,
    busy: Signal<bool>,
    records: Option<Records>,
) -> impl IntoView {
    let state = records.map(|records| records.state);
    let grows = state.is_some_and(|state| state.with_untracked(Remote::grows));
    let locale = use_locale();
    let node = NodeRef::<Div>::new();
    let page = Memo::new(move |_| table.with(|table| table.page(count.get())));
    let last = Memo::new(move |_| table.with(|table| table.pages(count.get()) - 1));
    let size = Memo::new(move |_| table.with(Table::size));
    let sizes = table.with_untracked(|table| table.sizes().to_vec());
    let write = move |number: usize| {
        let number = i64::try_from(number).unwrap_or(i64::MAX);
        locale.get().numbers.format(number, 0)
    };
    let place = move || {
        let locale = locale.get();
        table.with(|table| match state {
            Some(state) => state.with(|state| state.place(table, &locale)),
            None => {
                let count = count.get();
                Total::Exact(count).place(&table.range(count), &locale)
            }
        })
    };
    let open = move |page: usize| table.update(|table| table.open_page(page));
    let first = Signal::derive(move || busy.get() || page.get() == 0);
    let end = Signal::derive(move || busy.get() || page.get() == last.get());
    // Toplam tam bilinmiyorsa son sayfanın yeri de bilinmez.
    // If the total is not known exactly, the place of the last page is not known either.
    let unknown = move || {
        state.is_some_and(|state| {
            state.with(|state| state.has_more() && matches!(state.total(), Total::Over(_)))
        })
    };
    let far = Signal::derive(move || end.get() || unknown());
    let more = move || {
        let has_more = state.is_some_and(|state| state.with(Remote::has_more));
        has_more.then(|| {
            let load = move || records.into_iter().for_each(Records::load_more);
            view! { <Button label=text(|w: &Words| w.show_more) busy on_press=load /> }
        })
    };
    view! {
        <div class="tv-pages" node_ref=node>
            {(sizes.len() > 1 && !grows)
                .then(|| {
                    view! {
                        <label class="tv-page-size">
                            <span>{text(|w: &Words| w.rows_per_page)}</span>
                            <span class="tv-box">
                                <select on:change=move |event| {
                                    if let Ok(size) = event_target_value(&event).parse() {
                                        table.update(|table| table.set_size(size));
                                    }
                                }>
                                    {sizes
                                        .iter()
                                        .map(|&one| {
                                            view! {
                                                <option
                                                    value=one.to_string()
                                                    selected=move || size.get() == one
                                                >
                                                    {move || write(one)}
                                                </option>
                                            }
                                        })
                                        .collect_view()}
                                </select>
                            </span>
                        </label>
                    }
                })} <span class="tv-page-place" dir="ltr" role="status">
                {place}
            </span> {more}
            <Show when=move || !grows>
                <div class="tv-page-buttons">
                    <IconButton
                        icon=Icon::First
                        label=text(|w: &Words| w.first_page)
                        disabled=first
                        on_press=move || open(0)
                    />
                    <IconButton
                        icon=Icon::ChevronStart
                        label=text(|w: &Words| w.previous_page)
                        disabled=first
                        on_press=move || open(page.get_untracked().saturating_sub(1))
                    />
                    <IconButton
                        icon=Icon::ChevronEnd
                        label=text(|w: &Words| w.next_page)
                        disabled=end
                        on_press=move || open(page.get_untracked() + 1)
                    />
                    <IconButton
                        icon=Icon::Last
                        label=text(|w: &Words| w.last_page)
                        disabled=far
                        on_press=move || open(last.get_untracked())
                    />
                </div>
            </Show>
        </div>
    }
    .into_any()
}
