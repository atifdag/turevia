use leptos::ev::{ClipboardEvent, KeyboardEvent, PointerEvent};
use leptos::html::Table as TableTag;
use leptos::prelude::*;
use leptos::task::{spawn_local, tick};
use leptos::wasm_bindgen::JsCast;
use turevia_data::{Cell, Sheet, SheetChanges, SheetKey, SheetKind, SheetPlace};
use turevia_form::Keyboard;
use turevia_locale::{Direction, Locale, fill};
use turevia_messages::{Messages, Words};
use turevia_theme::{ButtonKind, Icon};
use turevia_validation::Input;
use web_sys::{Element, Event, EventInit, HtmlInputElement};

use crate::popup::focus_first;
use crate::search_list::left;
use crate::{Button, CalendarButton, IconView, SearchSelect, TextBox, text, use_locale};

/// Hücrenin ekrandaki hâli.
/// How a cell looks on the screen.
#[derive(Clone, PartialEq, Eq, Default)]
struct Look {
    text: String,
    on: bool,
    wrong: bool,
    changed: bool,
    chosen: bool,
    current: bool,
    open: bool,
    locked: bool,
}

/// Hücreleri yerinde düzenlenen, değişiklikleri topluca kaydedilen tablo.
/// A table whose cells are edited in place and whose changes are saved together.
#[component]
pub fn SheetView(
    /// Tablonun ekran okuyucuda okunan adı.
    /// The name of the table read by the screen reader.
    #[prop(into)]
    label: Signal<String>,
    /// Tablonun durumu.
    /// The state of the table.
    sheet: RwSignal<Sheet>,
    /// Sütunun başlığı.
    /// The heading of the column.
    #[prop(into)]
    heading: Callback<&'static str, String>,
    /// Kaydet düğmesinin işi. Hatalı hücre varken çalışmaz, o hücreye gidilir. Kaydettikten sonra
    /// kayıtlar `Sheet::set_rows` ile yenilenir.
    /// What the save button does. While a cell has an error it does not run and that cell is shown.
    /// After saving, the records are renewed with `Sheet::set_rows`.
    #[prop(into)]
    on_save: Callback<SheetChanges>,
    /// Kaydediliyor mu?
    /// Is it being saved?
    #[prop(optional, into)]
    busy: Signal<bool>,
    /// Tablonun üstündeki düğmeler.
    /// The buttons above the table.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let locale = use_locale();
    let node = NodeRef::<TableTag>::new();
    // Yapıştırılamayan hücrelerin sayısı; sonraki işte silinir.
    // The number of cells that could not be pasted; it is cleared by the next action.
    let skipped = RwSignal::new(0_usize);
    let act = Callback::new(move |work: Box<dyn FnOnce(&mut Sheet) + Send + Sync>| {
        skipped.set(0);
        sheet.update(|sheet| work(sheet));
        // Hücre çizilir çizilmez, sıradaki tuş gelmeden odaklanır; yoksa hızlı yazılan harf
        // kaybolurdu.
        // The focus moves as soon as the cell is drawn, before the next key comes; otherwise a
        // letter typed quickly would be lost.
        spawn_local(async move {
            tick().await;
            let open =
                sheet.try_with_untracked(|sheet| sheet.open().map(|input| input.text.clone()));
            if let (Some(open), Some(node)) = (open, node.try_get_untracked().flatten()) {
                focus_cell(&node, open.as_deref());
            }
        });
    });
    let pending = Memo::new(move |_| sheet.with(|sheet| sheet.changes().count()));
    // Kaydedilmemiş değişiklik varken sayfadan çıkmadan önce tarayıcı sorar.
    // While there are unsaved changes, the browser asks before leaving the page.
    Effect::new(move |_| {
        let listener = window_event_listener(leptos::ev::beforeunload, move |event| {
            if pending.get_untracked() > 0 {
                event.prevent_default();
            }
        });
        on_cleanup(move || listener.remove());
    });
    let on_key = move |event: KeyboardEvent| {
        if event.default_prevented() || event.is_composing() {
            return;
        }
        if let Some(work) = work_of(&event, sheet, locale.get_untracked().direction) {
            event.prevent_default();
            let locale = locale.get_untracked();
            act.run(Box::new(move |sheet| work(sheet, &locale)));
        }
    };
    let closed = move || sheet.with_untracked(|sheet| sheet.open().is_none());
    let on_copy = move |event: ClipboardEvent| {
        let text = sheet.with_untracked(|sheet| sheet.copy(&locale.get_untracked()));
        if let (true, Some(text), Some(board)) = (closed(), text, event.clipboard_data()) {
            event.prevent_default();
            let _ = board.set_data("text/plain", &text);
        }
    };
    let on_paste = move |event: ClipboardEvent| {
        let text = event
            .clipboard_data()
            .and_then(|board| board.get_data("text/plain").ok());
        let text = text.filter(|text| !text.is_empty());
        if let (true, Some(text)) = (closed(), text) {
            event.prevent_default();
            act.run(Box::new(|_| ()));
            sheet.update(|sheet| skipped.set(sheet.paste(&text, &locale.get_untracked())));
        }
    };
    let count = Memo::new(move |_| sheet.with(Sheet::len));
    let headings = move || {
        let columns = sheet.with_untracked(|sheet| sheet.columns().to_vec());
        let head = |column: turevia_data::SheetColumn| {
            let id = column.id();
            view! {
                <th scope="col" class=align(column.kind())>
                    <bdi>{move || heading.run(id)}</bdi>
                </th>
            }
        };
        columns.into_iter().map(head).collect_view()
    };
    let error = move || {
        let locale = locale.get();
        let own = sheet.with(|sheet| sheet.error(sheet.place()));
        if let Some(error) = own {
            return Messages::of(&locale).text(&error, &locale);
        }
        // Üzerinde durulan hücre doğruysa ilk hatalı hücre, yeriyle birlikte yazar.
        // If the current cell is right, the first cell with an error is written with its place.
        let (row, column, error) = sheet.with(|sheet| {
            let (row, column) = sheet.first_error()?;
            let error = sheet.error((row, column))?;
            Some((row + 1, sheet.columns()[column].id(), error))
        })?;
        let text = Messages::of(&locale).text(&error, &locale)?;
        Some(format!("{}, {row}: {text}", heading.run(column)))
    };
    let note = move || {
        let locale = locale.get();
        let words = Words::of(&locale);
        let count = |text: &str, count: usize| {
            let count = i64::try_from(count).unwrap_or(i64::MAX);
            fill(text, &locale, &[("count", count.into())])
        };
        let (skipped, pending) = (skipped.get(), pending.get());
        let before = sheet.with(|sheet| sheet.before(sheet.place(), &locale));
        let before = before.map(|text| {
            let text = if text.is_empty() { words.empty } else { &text };
            fill(words.old_value, &locale, &[("value", text.into())])
        });
        let parts = [
            (skipped > 0).then(|| count(words.not_pasted, skipped)),
            before,
            (pending > 0).then(|| count(words.changed_rows, pending)),
        ];
        parts.into_iter().flatten().collect::<Vec<_>>().join(" · ")
    };
    let save = move || {
        let locale = locale.get_untracked();
        act.run(Box::new(move |sheet| {
            sheet.close(&locale);
            if let Some(place) = sheet.first_error() {
                sheet.select(place, &locale);
            }
        }));
        let changes = sheet.with_untracked(|sheet| {
            let fine = sheet.first_error().is_none();
            fine.then(|| sheet.changes())
                .filter(|changes| changes.count() > 0)
        });
        if let Some(changes) = changes {
            on_save.run(changes);
        }
    };
    let row = move || sheet.with(|sheet| sheet.place().0);
    let removed = Memo::new(move |_| sheet.with(|sheet| sheet.is_removed(sheet.place().0)));
    view! {
        <div class="tv-card tv-data tv-sheet">
            {children.map(|children| view! { <div class="tv-table-bar">{children()}</div> })}
            <div class="tv-table-scroll">
                <table
                    node_ref=node
                    class="tv-table"
                    role="grid"
                    aria-label=move || label.get()
                    aria-multiselectable="true"
                    on:keydown=on_key
                    on:copy=on_copy
                    on:paste=on_paste
                    on:focusout=move |event| {
                        if left(&event) && !closed() {
                            sheet.update(|sheet| sheet.close(&locale.get_untracked()));
                        }
                    }
                >
                    <thead>
                        <tr>
                            <td class="tv-sheet-number"></td>
                            {headings()}
                        </tr>
                    </thead>
                    <tbody>
                        <For
                            each=move || 0..count.get()
                            key=|row| *row
                            children=move |row| view! { <SheetRow sheet act heading row /> }
                        />
                    </tbody>
                </table>
            </div>
            <div class="tv-sheet-foot">
                <div class="tv-sheet-note" role="status">
                    {move || {
                        error()
                            .map(|error| {
                                view! {
                                    <span class="tv-sheet-error">
                                        <IconView icon=Icon::Warning />
                                        {error}
                                    </span>
                                }
                            })
                    }}
                    {move || Some(note()).filter(|note| !note.is_empty()).map(|note| view! { <span>{note}</span> })}
                </div>
                <div class="tv-sheet-actions">
                    <Button
                        label=text(|w: &Words| w.edit)
                        icon=Icon::Edit
                        kind=ButtonKind::Quiet
                        disabled=Signal::derive(move || {
                            sheet.with(|sheet| !sheet.can_edit(sheet.place()))
                        })
                        on_press=move || {
                            let locale = locale.get_untracked();
                            act.run(Box::new(move |sheet| sheet.start(None, &locale)));
                        }
                    />
                    <Button
                        label=Signal::derive(move || {
                            let words = Words::of(&locale.get());
                            let word = if removed.get() { words.keep_row } else { words.remove_row };
                            word.to_owned()
                        })
                        icon=Icon::Delete
                        kind=ButtonKind::Quiet
                        disabled=Signal::derive(move || sheet.with(|s| s.is_empty() || s.is_blank(row())))
                        on_press=move || {
                            let locale = locale.get_untracked();
                            act.run(Box::new(move |sheet| sheet.remove(sheet.place().0, &locale)));
                        }
                    />
                    <Button
                        label=text(|w: &Words| w.undo)
                        icon=Icon::Undo
                        kind=ButtonKind::Quiet
                        disabled=Signal::derive(move || sheet.with(|sheet| !sheet.can_undo()))
                        on_press=move || act.run(Box::new(Sheet::undo))
                    />
                    <span class="tv-sheet-gap"></span>
                    <Button
                        label=text(|w: &Words| w.drop_changes)
                        kind=ButtonKind::Secondary
                        disabled=Signal::derive(move || pending.get() == 0 || busy.get())
                        on_press=move || act.run(Box::new(Sheet::discard))
                    />
                    <Button
                        label=text(|w: &Words| w.save)
                        icon=Icon::Save
                        kind=ButtonKind::Primary
                        disabled=Signal::derive(move || pending.get() == 0)
                        busy
                        on_press=save
                    />
                </div>
            </div>
        </div>
    }
    .into_any()
}

/// Üzerinde durulan hücreye, hücre açıksa kutusunun sonuna odaklanır; seçenekli hücrenin listesi
/// de açılır.
/// Focuses the current cell or, if the cell is open, the end of its box; the list of a cell with
/// options opens too.
fn focus_cell(table: &Element, open: Option<&str>) {
    let place = "tbody [tabindex='0']";
    let Some(typed) = open else {
        focus_first(Some(table), place);
        return;
    };
    let found = table
        .query_selector(&format!("{place} input"))
        .ok()
        .flatten();
    let Some(field) = found.and_then(|field| field.dyn_into::<HtmlInputElement>().ok()) else {
        return;
    };
    if document().active_element().as_ref() == Some(field.as_ref()) {
        return;
    }
    let _ = field.focus();
    if field.get_attribute("role").as_deref() == Some("combobox") {
        field.click();
        if !typed.is_empty() {
            field.set_value(typed);
            let about = EventInit::new();
            about.set_bubbles(true);
            if let Ok(event) = Event::new_with_event_init_dict("input", &about) {
                let _ = field.dispatch_event(&event);
            }
        }
    } else {
        let end = u32::try_from(field.value().encode_utf16().count()).unwrap_or(u32::MAX);
        let _ = field.set_selection_range(end, end);
    }
}

type Act = Callback<Box<dyn FnOnce(&mut Sheet) + Send + Sync>>;
type Work = Box<dyn FnOnce(&mut Sheet, &Locale) + Send + Sync>;

const fn align(kind: &SheetKind) -> &'static str {
    match kind {
        SheetKind::Number(_) | SheetKind::Money(_) => "tv-number",
        SheetKind::Switch => "tv-middle",
        _ => "tv-words",
    }
}

/// Basılan tuşun tabloda yaptığı iş; `None` ise tuş tarayıcıya kalır.
/// What the pressed key does in the table; if it is `None`, the key is left to the browser.
fn work_of(event: &KeyboardEvent, sheet: RwSignal<Sheet>, direction: Direction) -> Option<Work> {
    let (key, shift) = (event.key(), event.shift_key());
    let command = event.ctrl_key() || event.meta_key();
    let open = sheet.with_untracked(|sheet| sheet.open().is_some());
    let go = |key: SheetKey, extend: bool| -> Option<Work> {
        Some(Box::new(move |sheet: &mut Sheet, locale: &Locale| {
            sheet.press(key, extend, locale)
        }))
    };
    if open {
        // Kutunun yanındaki düğme ve açtığı takvim tuşlarını kendisi kullanır.
        // The button next to the box and the calendar it opens use their keys themselves.
        let target = event.target().and_then(|at| at.dyn_into::<Element>().ok());
        if key != "Escape" && !target.is_some_and(|at| at.matches("input").unwrap_or_default()) {
            return None;
        }
        return match key.as_str() {
            "Enter" => go(SheetKey::Down, false),
            "Tab" if shift => go(SheetKey::Previous, false),
            "Tab" => go(SheetKey::Next, false),
            "Escape" => Some(Box::new(|sheet, _| sheet.cancel())),
            _ => None,
        };
    }
    if command {
        return match key.to_ascii_lowercase().as_str() {
            "a" => Some(Box::new(|sheet, locale| sheet.select_all(locale))),
            "z" if !shift => Some(Box::new(|sheet, _| sheet.undo())),
            _ => None,
        };
    }
    let rtl = direction == Direction::RightToLeft;
    let is_switch = sheet.with_untracked(|sheet| {
        let column = sheet.columns().get(sheet.place().1);
        column.is_some_and(|column| *column.kind() == SheetKind::Switch)
    });
    match key.as_str() {
        "ArrowUp" => go(SheetKey::Up, shift),
        "ArrowDown" => go(SheetKey::Down, shift),
        "ArrowLeft" if rtl => go(SheetKey::Forward, shift),
        "ArrowRight" if rtl => go(SheetKey::Back, shift),
        "ArrowLeft" => go(SheetKey::Back, shift),
        "ArrowRight" => go(SheetKey::Forward, shift),
        "Home" => go(SheetKey::First, shift),
        "End" => go(SheetKey::Last, shift),
        "Enter" | "F2" => Some(Box::new(|sheet, locale| sheet.start(None, locale))),
        "Delete" | "Backspace" => Some(Box::new(|sheet, _| sheet.clear())),
        " " if is_switch => Some(Box::new(|sheet, _| sheet.turn())),
        _ if event.alt_key() || is_switch || key.chars().count() != 1 => None,
        _ => Some(Box::new(move |sheet, locale| {
            sheet.start(Some(&key), locale)
        })),
    }
}

/// Tablonun bir satırı.
/// A row of the table.
#[component]
fn SheetRow(
    sheet: RwSignal<Sheet>,
    act: Act,
    heading: Callback<&'static str, String>,
    row: usize,
) -> impl IntoView {
    let locale = use_locale();
    let looks = Memo::new(move |_| {
        let locale = locale.get();
        sheet.with(|sheet| {
            let look = |column: usize| {
                let place = (row, column);
                let current = sheet.place() == place;
                Look {
                    text: sheet.text(place, &locale),
                    on: *sheet.value(place) == Cell::On,
                    wrong: sheet.error(place).is_some(),
                    changed: sheet.before(place, &locale).is_some(),
                    chosen: sheet.is_chosen(place),
                    current,
                    open: current && sheet.open().is_some(),
                    locked: !sheet.can_edit(place),
                }
            };
            (0..sheet.columns().len()).map(look).collect::<Vec<_>>()
        })
    });
    let class = Memo::new(move |_| {
        sheet.with(|sheet| match () {
            () if sheet.is_removed(row) => "tv-record tv-removed",
            () if sheet.is_new(row) => "tv-record tv-new",
            () if sheet.is_blank(row) => "tv-record tv-blank",
            () => "tv-record",
        })
    });
    let columns = sheet.with_untracked(|sheet| sheet.columns().to_vec());
    let cell = move |(column, own): (usize, turevia_data::SheetColumn)| {
        let look =
            Memo::new(move |_| looks.with(|looks| looks.get(column).cloned().unwrap_or_default()));
        let id = own.id();
        let name = Signal::derive(move || heading.run(id));
        let kind = own.kind().clone();
        view! { <SheetCell sheet act look name kind place=(row, column) /> }
    };
    view! {
        <tr class=move || class.get()>
            <th scope="row" class="tv-sheet-number">
                {move || {
                    if class.get() == "tv-record tv-blank" {
                        view! {
                            <IconView icon=Icon::Add />
                            <span class="tv-hidden">{text(|w: &Words| w.new_record)}</span>
                        }
                            .into_any()
                    } else {
                        (row + 1).to_string().into_any()
                    }
                }}
            </th>
            {columns.into_iter().enumerate().map(cell).collect_view()}
        </tr>
    }
    .into_any()
}

#[component]
fn SheetCell(
    sheet: RwSignal<Sheet>,
    act: Act,
    look: Memo<Look>,
    name: Signal<String>,
    kind: SheetKind,
    place: SheetPlace,
) -> impl IntoView {
    let locale = use_locale();
    let is_open = Memo::new(move |_| look.with(|look| look.open));
    let class = {
        let align = align(&kind);
        move || {
            look.with(|look| {
                let marks = [
                    (look.wrong, " tv-wrong"),
                    (look.changed, " tv-changed"),
                    (look.chosen, " tv-chosen"),
                    (look.open, " tv-open"),
                ];
                let marks = marks.into_iter().filter(|mark| mark.0).map(|mark| mark.1);
                align.to_owned() + &marks.collect::<String>()
            })
        }
    };
    let yes = |on: bool| if on { "true" } else { "false" };
    let press = move |event: PointerEvent| {
        if is_open.get_untracked() || event.button() != 0 {
            return;
        }
        let (extend, locale) = (event.shift_key(), locale.get_untracked());
        if extend {
            // Shift ile basınca tarayıcı yazıları seçmesin.
            // So that the browser does not select the texts on a press with Shift.
            event.prevent_default();
        }
        act.run(Box::new(move |sheet| {
            if extend {
                sheet.extend(place, &locale);
            } else {
                sheet.select(place, &locale);
            }
        }));
    };
    let drag = move |event: PointerEvent| {
        let held = event.buttons() == 1 && event.pointer_type() != "touch";
        let own = sheet.with_untracked(|sheet| sheet.open().is_some() || sheet.place() == place);
        if held && !own {
            sheet.update(|sheet| sheet.extend(place, &locale.get_untracked()));
        }
    };
    // Dokunmada fare girişi basılan hücreye bağlı kalmasın.
    // So that the pointer does not stay bound to the pressed cell.
    let release = move |event: PointerEvent| {
        let target = event_target::<Element>(&event);
        if target.has_pointer_capture(event.pointer_id()) {
            let _ = target.release_pointer_capture(event.pointer_id());
        }
    };
    let open = move |_| {
        let locale = locale.get_untracked();
        act.run(Box::new(move |sheet| {
            if !matches!(sheet.columns()[place.1].kind(), SheetKind::Switch) {
                sheet.start(None, &locale);
            }
        }));
    };
    let inside = if kind == SheetKind::Switch {
        let turn = move |_| {
            let locale = locale.get_untracked();
            act.run(Box::new(move |sheet| {
                sheet.select(place, &locale);
                sheet.turn();
            }));
        };
        view! {
            <input
                type="checkbox"
                role="switch"
                class="tv-switch"
                tabindex="-1"
                aria-label=move || name.get()
                checked=look.with_untracked(|look| look.on)
                prop:checked=move || look.with(|look| look.on)
                disabled=move || look.with(|look| look.locked)
                on:change=turn
            />
        }
        .into_any()
    } else {
        let kind = StoredValue::new(kind);
        (move || {
            if is_open.get() {
                view! { <Editor sheet act name kind=kind.get_value() place /> }.into_any()
            } else {
                view! {
                    <span class="tv-cell-text">
                        {move || {
                            let text = look.with(|look| look.text.clone());
                            (!text.is_empty()).then(|| view! { <bdi>{text}</bdi> })
                        }}
                    </span>
                }
                .into_any()
            }
        })
        .into_any()
    };
    view! {
        <td
            role="gridcell"
            class=class
            tabindex=move || if look.with(|look| look.current) { "0" } else { "-1" }
            aria-selected=move || yes(look.with(|look| look.chosen))
            aria-invalid=move || look.with(|look| look.wrong).then_some("true")
            aria-readonly=move || look.with(|look| look.locked).then_some("true")
            on:pointerdown=move |event| {
                release(event.clone());
                press(event);
            }
            on:pointerenter=drag
            on:dblclick=open
        >
            {inside}
        </td>
    }
    .into_any()
}

/// Açık hücrenin kutusu, takvimi veya listesi.
/// The box, the calendar or the list of the open cell.
#[component]
fn Editor(
    sheet: RwSignal<Sheet>,
    act: Act,
    name: Signal<String>,
    kind: SheetKind,
    place: SheetPlace,
) -> impl IntoView {
    let locale = use_locale();
    let own = sheet.with_untracked(|sheet| sheet.value(place).clone());
    let put = move |value: Cell| act.run(Box::new(move |sheet| sheet.put(value)));
    if let SheetKind::Choice(options) = kind {
        let labels = StoredValue::new(options.clone());
        let selected = match own {
            Cell::Choice(id, _) => Some(id),
            _ => None,
        };
        let choose = move |id: Option<String>| {
            let label = |id: String| {
                labels.with_value(|labels| {
                    let label = labels.iter().find(|label| label.0 == id)?.1.clone();
                    Some(Cell::Choice(id, label))
                })
            };
            put(id.and_then(label).unwrap_or_default());
        };
        return view! {
            <SearchSelect
                id=format!("tv-cell-{}-{}", place.0, place.1)
                label=name
                options=Signal::stored(options)
                selected=Signal::stored(selected)
                on_select=choose
            />
        }
        .into_any();
    }
    let value = Signal::derive(move || {
        sheet.with(|sheet| {
            sheet
                .open()
                .map(|input| input.text.clone())
                .unwrap_or_default()
        })
    });
    let edit = move |input: Input| {
        sheet.update(|sheet| sheet.input(input.clone(), &locale.get_untracked()));
        sheet
            .with_untracked(|sheet| sheet.open().cloned())
            .unwrap_or(input)
    };
    let keyboard = match kind {
        SheetKind::Number(_) | SheetKind::Money(_) => Keyboard::Decimal,
        SheetKind::Date(_) | SheetKind::Time(_) => Keyboard::Digits,
        _ => Keyboard::Text,
    };
    let button = match (kind, own) {
        (SheetKind::Date(rule), own) => {
            let day = if let Cell::Date(day) = own {
                Some(day)
            } else {
                None
            };
            let button = view! {
                <CalendarButton
                    selected=Signal::stored(day)
                    limits=rule.days()
                    on_select=move |day| put(Cell::Date(day))
                    on_clear=move |()| put(Cell::Empty)
                />
            };
            Some(button.into_any())
        }
        (SheetKind::Time(_), own) => {
            let time = if let Cell::Time(time) = own {
                Some(time)
            } else {
                None
            };
            let button = view! {
                <CalendarButton
                    time=Signal::stored(time)
                    on_time=move |time| put(Cell::Time(time))
                    on_clear=move |()| put(Cell::Empty)
                />
            };
            Some(button.into_any())
        }
        _ => None,
    };
    view! {
        <TextBox value on_edit=edit label=name keyboard>
            {button}
        </TextBox>
    }
    .into_any()
}
