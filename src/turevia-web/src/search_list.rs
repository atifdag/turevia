use leptos::ev::{FocusEvent, KeyboardEvent};
use leptos::html::Input as InputTag;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use turevia_form::{Key, Pick, Picker};
use turevia_locale::fill;
use turevia_messages::Words;
use turevia_theme::{ButtonKind, Icon};
use web_sys::{Element, Node, ScrollIntoViewOptions, ScrollLogicalPosition};

use crate::choice::Options;
use crate::frame::Naming;
use crate::popup::Popup;
use crate::{Button, IconButton, IconView, text, use_locale};

/// Bir kerede çizilen satır sayısı; aşağı kaydıkça artar.\
/// How many rows are drawn at once; it grows while scrolling down.
const ROWS: usize = 60;

/// Listede iş gören tuş. Yazı kutusunda imleci taşıyan tuşlar listeye verilmez.\
/// The key that works in the list. Keys that move the caret in the text box are not given to it.
fn list_key(event: &KeyboardEvent) -> Option<Key> {
    Some(match event.key().as_str() {
        "ArrowUp" => Key::Up,
        "ArrowDown" => Key::Down,
        "PageUp" => Key::PageUp,
        "PageDown" => Key::PageDown,
        "Enter" => Key::Enter,
        "Escape" => Key::Escape,
        _ => return None,
    })
}

/// Odak, olayı dinleyen öğenin içinden dışına mı çıktı?\
/// Did the focus go out of the item that listens to the event?
pub(crate) fn left(event: &FocusEvent) -> bool {
    let inside = event
        .current_target()
        .and_then(|one| one.dyn_into::<Node>().ok());
    let next = event
        .related_target()
        .and_then(|one| one.dyn_into::<Node>().ok());
    !inside.is_some_and(|inside| inside.contains(next.as_ref()) && next.is_some())
}

/// Yazınca daralan listeden tek seçim.\
/// A single choice from a list that narrows while typing.
#[component]
pub fn SearchSelect(
    /// Parçanın sayfada tek olan kimliği.\
    /// The identity of the part, unique on the page.
    #[prop(into)]
    id: String,
    /// Çerçeve dışında kullanılınca ekran okuyucuda okunan adı.\
    /// The name read by the screen reader when used outside a frame.
    #[prop(optional, into)]
    label: MaybeProp<String>,
    /// Seçenekler.\
    /// The options.
    #[prop(into)]
    options: Signal<Options>,
    /// Seçili seçeneğin kısa adı.\
    /// The short name of the chosen option.
    #[prop(into)]
    selected: Signal<Option<String>>,
    /// Seçim değişince yapılacak iş; temizlenince `None` verir.\
    /// What to do when the choice changes; gives `None` when it is cleared.
    #[prop(into)]
    on_select: Callback<Option<String>>,
    /// Okunur ama değiştirilemez mi?\
    /// Can it be read but not changed?
    #[prop(optional, into)]
    locked: Signal<bool>,
) -> impl IntoView {
    let all = Signal::derive(move || selected.get().into_iter().collect::<Vec<_>>());
    let pick = Callback::new(move |id: String| on_select.run(Some(id)));
    let clear = Callback::new(move |_: String| on_select.run(None));
    view! { <SearchList id label options selected=all on_pick=pick on_remove=clear many=false locked /> }
}

/// Yazınca daralan listeden çoklu seçim. Seçilenler kutunun üstünde durur.\
/// A multiple choice from a list that narrows while typing. The chosen ones stand above the box.
#[component]
pub fn SearchChecks(
    /// Parçanın sayfada tek olan kimliği.\
    /// The identity of the part, unique on the page.
    #[prop(into)]
    id: String,
    /// Çerçeve dışında kullanılınca ekran okuyucuda okunan adı.\
    /// The name read by the screen reader when used outside a frame.
    #[prop(optional, into)]
    label: MaybeProp<String>,
    /// Seçenekler.\
    /// The options.
    #[prop(into)]
    options: Signal<Options>,
    /// Seçili olanların kısa adları.\
    /// The short names of the chosen ones.
    #[prop(into)]
    selected: Signal<Vec<String>>,
    /// Bir seçenek eklenince veya çıkarılınca yapılacak iş.\
    /// What to do when an option is added or removed.
    #[prop(into)]
    on_toggle: Callback<String>,
    /// Okunur ama değiştirilemez mi?\
    /// Can it be read but not changed?
    #[prop(optional, into)]
    locked: Signal<bool>,
) -> impl IntoView {
    view! {
        <SearchList
            id
            label
            options
            selected
            on_pick=on_toggle
            on_remove=on_toggle
            many=true
            locked
        />
    }
}

#[component]
fn SearchList(
    id: String,
    label: MaybeProp<String>,
    options: Signal<Options>,
    selected: Signal<Vec<String>>,
    on_pick: Callback<String>,
    on_remove: Callback<String>,
    many: bool,
    locked: Signal<bool>,
) -> impl IntoView {
    let naming = Naming::new(label);
    let (locale, none) = (use_locale(), text(|w: &Words| w.no_results));
    let choose = text(|w: &Words| w.choose);
    let picker = RwSignal::new(Picker::default());
    let node = NodeRef::<InputTag>::new();
    let rows = RwSignal::new(ROWS);
    let id = StoredValue::new(id);
    let row_id = move |index: usize| id.with_value(|id| format!("{id}-{index}"));
    let labels = Memo::new(move |_| {
        options.with(|all| {
            all.iter()
                .map(|(_, label)| label.clone())
                .collect::<Vec<_>>()
        })
    });
    let shown = Memo::new(move |_| labels.with(|labels| picker.with(|now| now.shown(labels))));
    let current = Memo::new(move |_| {
        labels.with(|labels| picker.with(|now| now.is_open().then(|| now.current(labels))?))
    });
    let open = Memo::new(move |_| picker.with(Picker::is_open));
    let name = move |id: &String| {
        options.with(|all| {
            all.iter()
                .find(|(one, _)| one == id)
                .map(|(_, label)| label.clone())
        })
    };
    let chosen_label = move || {
        let id = selected.with(|all| (!many).then(|| all.first().cloned())?);
        id.and_then(|id| name(&id)).unwrap_or_default()
    };
    let chosen_at = move || {
        let id = selected.with_untracked(|all| all.first().cloned())?;
        options.with_untracked(|all| all.iter().position(|(one, _)| *one == id))
    };
    let pick = move |index: usize| {
        let id = options.with_untracked(|all| all.get(index).map(|(id, _)| id.clone()));
        if let Some(id) = id
            && !locked.get_untracked()
        {
            on_pick.run(id);
        }
        if !many {
            picker.update(Picker::close);
        }
    };
    let press = move |event: KeyboardEvent| {
        let Some(key) = list_key(&event) else { return };
        // Kapalı listede Enter formu gönderir, Esc uygulamaya kalır.
        // In a closed list Enter submits the form and Esc is left to the app.
        if event.is_composing() || (!open.get_untracked() && key == Key::Enter) {
            return;
        }
        let at = chosen_at();
        let answer =
            labels.with_untracked(|labels| picker.try_update(|now| now.press(labels, key, at)));
        match answer {
            None | Some(Pick::Ignored) => return,
            Some(Pick::Moved) => {}
            Some(Pick::Chosen(index)) => pick(index),
        }
        event.prevent_default();
    };
    // Klavyenin durduğu satır çizilir ve görünür yere kayar.
    // The row the keyboard is on is drawn and scrolled into view.
    Effect::new(move |_| {
        let Some(index) = current.get() else { return };
        let place = shown.with_untracked(|shown| shown.iter().position(|one| *one == index));
        if let Some(place) = place
            && place >= rows.get_untracked()
        {
            rows.set(place + ROWS);
        }
        request_animation_frame(move || {
            if let Some(Some(id)) = id.try_with_value(|id| Some(format!("{id}-{index}")))
                && let Some(row) = document().get_element_by_id(&id)
            {
                let quietly = ScrollIntoViewOptions::new();
                quietly.set_block(ScrollLogicalPosition::Nearest);
                row.scroll_into_view_with_scroll_into_view_options(&quietly);
            }
        });
    });
    let row = move |index: usize| {
        let picked = Memo::new(move |_| {
            let id = options.with(|all| all.get(index).map(|(id, _)| id.clone()));
            id.is_some_and(|id| selected.with(|all| all.contains(&id)))
        });
        let place = move || shown.with(|shown| shown.iter().position(|one| *one == index));
        view! {
            <div
                class="tv-row"
                class:tv-current=move || current.get() == Some(index)
                role="option"
                id=row_id(index)
                aria-selected=move || if picked.get() { "true" } else { "false" }
                aria-setsize=move || shown.with(Vec::len).to_string()
                aria-posinset=move || place().map(|at| (at + 1).to_string())
                on:pointermove=move |_| {
                    if current.get_untracked() != Some(index) {
                        labels.with_untracked(|labels| picker.update(|now| now.hover(labels, index)));
                    }
                }
                on:click=move |_| pick(index)
            >
                <span dir="auto">
                    {move || labels.with(|labels| labels.get(index).cloned())}
                </span>
                {move || picked.get().then(|| view! { <IconView icon=Icon::Check /> })}
            </div>
        }
    };
    let back = move || {
        if let Some(node) = node.get_untracked() {
            let _ = node.focus();
        }
    };
    let tag = move |one: String| {
        let (key, value) = (one.clone(), one);
        let word = Signal::derive(move || name(&key).unwrap_or_else(|| key.clone()));
        let remove = Signal::derive(move || {
            let locale = locale.get();
            format!("{}: {}", Words::of(&locale).remove, word.get())
        });
        view! {
            <li class="tv-tag">
                <span dir="auto">{move || word.get()}</span>
                <IconButton
                    icon=Icon::Close
                    label=remove
                    on_press=move || {
                        if !locked.get_untracked() {
                            on_remove.run(value.clone());
                            back();
                        }
                    }
                />
            </li>
        }
    };
    let clear = move || {
        if !locked.get_untracked() {
            for one in selected.get_untracked() {
                on_remove.run(one);
            }
            back();
        }
    };
    // Arama daraltmışsa yalnız görünenler eklenir.
    // If the search narrowed the list, only the visible ones are added.
    let select_all = move || {
        if locked.get_untracked() {
            return;
        }
        let shown = shown.get_untracked();
        let ids = options.with_untracked(|all| {
            let id = |index: usize| all.get(index).map(|(id, _)| id.clone());
            shown.into_iter().filter_map(id).collect::<Vec<_>>()
        });
        let now = selected.get_untracked();
        for id in ids.into_iter().filter(|id| !now.contains(id)) {
            on_pick.run(id);
        }
        back();
    };
    let count = move || {
        // Kaç sonuç kaldığı görünmez yazıyla ekran okuyucuya söylenir.
        // How many results are left is told to the screen reader with hidden text.
        let words = Words::of(&locale.get());
        let count = shown.with(Vec::len);
        (open.get() && count > 0).then(|| {
            let count = i64::try_from(count).unwrap_or(i64::MAX);
            fill(words.results, &locale.get(), &[("count", count.into())])
        })
    };
    view! {
        <div
            class="tv-search"
            on:focusout=move |event| {
                if left(&event) {
                    picker.update(Picker::close);
                }
            }
        >
            <div class="tv-box">
                <input
                    node_ref=node
                    type="text"
                    role="combobox"
                    autocomplete="off"
                    id=naming.id()
                    dir="auto"
                    placeholder=move || {
                        let label = chosen_label();
                        if label.is_empty() { choose.get() } else { label }
                    }
                    value=untrack(chosen_label)
                    prop:value=move || {
                        if open.get() {
                            picker.with(|now| now.query().to_owned())
                        } else {
                            chosen_label()
                        }
                    }
                    readonly=move || locked.get()
                    aria-label=move || naming.label()
                    aria-describedby=move || naming.described_by()
                    aria-invalid=move || naming.invalid()
                    aria-required=move || naming.required()
                    aria-autocomplete="list"
                    aria-expanded=move || if open.get() { "true" } else { "false" }
                    aria-controls=id.with_value(|id| format!("{id}-list"))
                    aria-activedescendant=move || current.get().map(row_id)
                    on:keydown=press
                    on:click=move |_| {
                        if !open.get_untracked() && !locked.get_untracked() {
                            picker.update(|now| now.open(chosen_at()));
                        }
                    }
                    on:input=move |event| {
                        rows.set(ROWS);
                        picker.update(|now| now.search(event_target_value(&event)));
                    }
                />
                <IconView icon=Icon::ChevronDown />
                <Popup open class="tv-list-popup">
                    <div
                        class="tv-list"
                        role="listbox"
                        id=id.with_value(|id| format!("{id}-list"))
                        aria-multiselectable=many.then_some("true")
                        aria-label=move || naming.label()
                        aria-labelledby=move || naming.labelled_by()
                        // Satıra basınca odak yazı kutusunda kalır.
                        // Pressing a row keeps the focus in the text box.
                        on:pointerdown=|event| event.prevent_default()
                        on:mousedown=|event| event.prevent_default()
                        on:scroll=move |event| {
                            let list = event_target::<Element>(&event);
                            let left = list.scroll_height() - list.scroll_top() - list.client_height();
                            let more = shown.with_untracked(Vec::len) > rows.get_untracked();
                            if more && left < list.client_height() {
                                rows.update(|rows| *rows += ROWS);
                            }
                        }
                    >
                        <For
                            each=move || {
                                if open.get() {
                                    shown.with(|shown| shown.iter().copied().take(rows.get()).collect())
                                } else {
                                    Vec::new()
                                }
                            }
                            key=|index| *index
                            children=row
                        />
                    </div>
                    {move || {
                        (open.get() && shown.with(Vec::is_empty))
                            .then(|| view! { <p class="tv-none">{move || none.get()}</p> })
                    }}
                    {many
                        .then(|| {
                            view! {
                                // Safari basılan düğmeye odak vermez; kutu odakta kalmazsa liste
                                // iş yapılmadan kapanır.
                                // Safari does not focus the pressed button; if the box loses the
                                // focus the list closes before the work is done.
                                <div class="tv-foot" on:mousedown=|event| event.prevent_default()>
                                    <Button
                                        label=text(|w: &Words| w.select_all)
                                        kind=ButtonKind::Quiet
                                        on_press=select_all
                                    />
                                </div>
                            }
                        })}
                </Popup>
            </div>
            {many
                .then(|| {
                    view! {
                        <ul class="tv-tags" aria-label=text(|w: &Words| w.chosen)>
                            <For each=move || selected.get() key=Clone::clone children=tag />
                            {move || {
                                selected
                                    .with(|all| all.len() > 1)
                                    .then(|| {
                                        view! {
                                            <li>
                                                <Button
                                                    label=text(|w: &Words| w.clear)
                                                    kind=ButtonKind::Quiet
                                                    on_press=clear
                                                />
                                            </li>
                                        }
                                    })
                            }}
                        </ul>
                    }
                })}
            <span class="tv-hidden" role="status">
                {move || {
                    if open.get() && shown.with(Vec::is_empty) { Some(none.get()) } else { count() }
                }}
            </span>
        </div>
    }
}
