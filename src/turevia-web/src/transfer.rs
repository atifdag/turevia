use leptos::ev::{DragEvent, KeyboardEvent};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use turevia_locale::search;
use turevia_messages::Words;
use turevia_theme::{ButtonKind, Icon};
use web_sys::{Element, HtmlElement};

use crate::choice::Options;
use crate::frame::Naming;
use crate::{IconButton, IconView, text};

/// Seçenekleri iki liste arasında taşır. Seçilenlerin sırası da değiştirilir.
/// Moves options between two lists. The order of the chosen ones can be changed too.
#[component]
pub fn Transfer(
    /// Çerçeve dışında kullanılınca ekran okuyucuda okunan adı.
    /// The name read by the screen reader when used outside a frame.
    #[prop(optional, into)]
    label: MaybeProp<String>,
    /// Seçenekler.
    /// The options.
    #[prop(into)]
    options: Signal<Options>,
    /// Seçili olanların kısa adları, sırasıyla.
    /// The short names of the chosen ones, in order.
    #[prop(into)]
    selected: Signal<Vec<String>>,
    /// Seçilenler veya sıraları değişince yapılacak iş; hepsini alır.
    /// What to do when the chosen ones or their order change; takes all of them.
    #[prop(into)]
    on_change: Callback<Vec<String>>,
    /// Okunur ama değiştirilemez mi?
    /// Can it be read but not changed?
    #[prop(optional, into)]
    locked: Signal<bool>,
) -> impl IntoView {
    let naming = Naming::new(label);
    let dragged = RwSignal::new(Vec::new());
    let change = Callback::new(move |all: Vec<String>| {
        if !locked.get_untracked() && all != selected.get_untracked() {
            on_change.run(all);
        }
    });
    let side = |chosen: bool| Side {
        chosen,
        options,
        selected,
        change,
        marked: RwSignal::new(Vec::new()),
        dragged,
    };
    let (from, to) = (side(false), side(true));
    let carry = move |side: Side| {
        side.carry(side.marked.get_untracked());
        side.marked.set(Vec::new());
    };
    view! {
        <div
            class="tv-transfer"
            role="group"
            id=naming.id()
            aria-label=move || naming.label()
            aria-labelledby=move || naming.labelled_by()
            aria-describedby=move || naming.described_by()
        >
            <SideView side=from />
            <div class="tv-moves">
                <IconButton
                    icon=Icon::ChevronEnd
                    label=text(|w: &Words| w.add)
                    kind=ButtonKind::Secondary
                    on_press=move || carry(from)
                />
                <IconButton
                    icon=Icon::ChevronStart
                    label=text(|w: &Words| w.remove)
                    kind=ButtonKind::Secondary
                    on_press=move || carry(to)
                />
            </div>
            <SideView side=to />
        </div>
    }
}

/// İki listeden biri.
/// One of the two lists.
#[derive(Clone, Copy)]
struct Side {
    chosen: bool,
    options: Signal<Options>,
    selected: Signal<Vec<String>>,
    change: Callback<Vec<String>>,
    marked: RwSignal<Vec<String>>,
    dragged: RwSignal<Vec<String>>,
}

impl Side {
    /// Listedekiler; seçilenler kendi sırasında durur.
    /// What is in the list; the chosen ones keep their own order.
    fn all(self) -> Options {
        let selected = self.selected.get();
        self.options.with(|options| {
            if self.chosen {
                let named = |id: &String| options.iter().find(|(one, _)| one == id).cloned();
                return selected.iter().filter_map(named).collect();
            }
            let free = options.iter().filter(|(id, _)| !selected.contains(id));
            free.cloned().collect()
        })
    }

    /// Verilenleri öteki listeye geçirir.
    /// Takes the given ones to the other list.
    fn carry(self, ids: Vec<String>) {
        let now = self.selected.get_untracked();
        let next = if self.chosen {
            now.into_iter().filter(|id| !ids.contains(id)).collect()
        } else {
            place(now, &ids, None)
        };
        self.change.run(next);
    }

    fn mark(self, id: &str) {
        self.marked
            .update(|all| match all.iter().position(|one| one == id) {
                Some(at) => {
                    all.remove(at);
                }
                None => all.push(id.to_owned()),
            });
    }

    /// Sürüklenenler bu listeye bırakıldı; `before`, üstüne bırakıldıkları satırdır.
    /// The dragged ones were dropped on this list; `before` is the row they were dropped on.
    fn drop(self, event: &DragEvent, before: Option<&str>) {
        let ids = self.dragged.get_untracked();
        if ids.is_empty() {
            return;
        }
        event.prevent_default();
        event.stop_propagation();
        self.dragged.set(Vec::new());
        let now = self.selected.get_untracked();
        self.change.run(if self.chosen {
            place(now, &ids, before)
        } else {
            now.into_iter().filter(|id| !ids.contains(id)).collect()
        });
    }
}

#[component]
fn SideView(side: Side) -> impl IntoView {
    let title = if side.chosen {
        text(|w: &Words| w.chosen)
    } else {
        text(|w: &Words| w.options)
    };
    let (search, none) = (text(|w: &Words| w.search), text(|w: &Words| w.no_results));
    let every = text(|w: &Words| w.select_all);
    let query = RwSignal::new(String::new());
    let rows = Memo::new(move |_| {
        let query = query.get();
        let mut rows = side.all();
        if !query.trim().is_empty() {
            rows.retain(|(_, label)| search::find(label, &query).is_some());
        }
        rows
    });
    // Tab listede bir kez durur; oklarla gelinen satır akılda kalır.
    // Tab stops once in the list; the row reached with the arrows is remembered.
    let current = RwSignal::new(None::<String>);
    let stop = Memo::new(move |_| {
        let current = current.get();
        rows.with(|rows| {
            let kept = rows.iter().find(|(id, _)| Some(id) == current.as_ref());
            kept.or(rows.first()).map(|(id, _)| id.clone())
        })
    });
    let count = Memo::new(move |_| {
        rows.with(|rows| {
            side.marked
                .with(|marked| rows.iter().filter(|(id, _)| marked.contains(id)).count())
        })
    });
    let some = move || count.get() > 0;
    let full = move || some() && count.get() == rows.with(Vec::len);
    let mark_all = move |on: bool| {
        let ids = rows.with_untracked(|rows| rows.iter().map(|(id, _)| id.clone()).collect());
        side.marked.set(if on { ids } else { Vec::new() });
    };
    let shift = move |up: bool| {
        let now = side.selected.get_untracked();
        side.change
            .run(side.marked.with_untracked(|marked| moved(now, marked, up)));
    };
    let press = move |event: KeyboardEvent| {
        let Some(row) = event
            .target()
            .and_then(|one| one.dyn_into::<Element>().ok())
        else {
            return;
        };
        let list = row.parent_element();
        let next = match event.key().as_str() {
            "ArrowDown" => row.next_element_sibling(),
            "ArrowUp" => row.previous_element_sibling(),
            "Home" => list.and_then(|list| list.first_element_child()),
            "End" => list.and_then(|list| list.last_element_child()),
            " " => {
                event.prevent_default();
                if let Some(id) = current.get_untracked() {
                    side.mark(&id);
                }
                return;
            }
            _ => return,
        };
        event.prevent_default();
        if let Some(next) = next.and_then(|next| next.dyn_into::<HtmlElement>().ok()) {
            let _ = next.focus();
        }
    };
    let row = move |(id, label): (String, String)| {
        let id = StoredValue::new(id);
        let named = move || id.get_value();
        let marked = Memo::new(move |_| side.marked.with(|all| all.contains(&named())));
        let over = RwSignal::new(false);
        view! {
            <li
                class="tv-row"
                class:tv-over=move || over.get()
                role="option"
                aria-selected=move || if marked.get() { "true" } else { "false" }
                tabindex=move || if stop.get() == Some(named()) { "0" } else { "-1" }
                draggable="true"
                on:focus=move |_| current.set(Some(named()))
                on:click=move |_| side.mark(&named())
                on:dblclick=move |_| {
                    side.carry(vec![named()]);
                    side.marked.update(|all| all.retain(|one| *one != named()));
                }
                on:dragstart=move |event| {
                    // Firefox, taşınan bir bilgi yoksa sürüklemeyi başlatmaz.
                    // Firefox does not start dragging without some data to carry.
                    if let Some(data) = event.data_transfer() {
                        let _ = data.set_data("text/plain", &named());
                    }
                    let together = marked.get_untracked();
                    side.dragged
                        .set(if together { side.marked.get_untracked() } else { vec![named()] });
                }
                on:dragend=move |_| side.dragged.set(Vec::new())
                on:dragover=move |_| over.set(side.chosen && side.dragged.with(|all| !all.is_empty()))
                on:dragleave=move |_| over.set(false)
                on:drop=move |event| {
                    over.set(false);
                    side.drop(&event, Some(&named()));
                    side.marked.set(Vec::new());
                }
            >
                <span class="tv-mark" aria-hidden="true"></span>
                <span class="tv-row-text" dir="auto">{label}</span>
                <IconView icon=Icon::Grip />
            </li>
        }
    };
    view! {
        <div class="tv-side">
            <div class="tv-side-head">
                <input
                    type="checkbox"
                    class="tv-tick"
                    aria-label=move || format!("{}: {}", title.get(), every.get())
                    prop:checked=full
                    prop:indeterminate=move || some() && !full()
                    on:change=move |event| mark_all(event_target_checked(&event))
                />
                <strong>{move || title.get()}</strong>
                <span class="tv-count" dir="ltr">
                    {move || {
                        let all = rows.with(Vec::len);
                        match count.get() {
                            0 => all.to_string(),
                            marked => format!("{marked} / {all}"),
                        }
                    }}
                </span>
                {side
                    .chosen
                    .then(|| {
                        view! {
                            <IconButton
                                icon=Icon::ChevronUp
                                label=text(|w: &Words| w.move_up)
                                on_press=move || shift(true)
                            />
                            <IconButton
                                icon=Icon::ChevronDown
                                label=text(|w: &Words| w.move_down)
                                on_press=move || shift(false)
                            />
                        }
                    })}
            </div>
            <div class="tv-box">
                <IconView icon=Icon::Search />
                <input
                    type="search"
                    dir="auto"
                    placeholder=move || search.get()
                    aria-label=move || format!("{}: {}", title.get(), search.get())
                    on:input=move |event| query.set(event_target_value(&event))
                    // Enter formu göndermez.
                    // Enter does not submit the form.
                    on:keydown=|event| {
                        if event.key() == "Enter" {
                            event.prevent_default();
                        }
                    }
                />
            </div>
            <ul
                class="tv-side-list"
                class:tv-target=move || side.dragged.with(|all| !all.is_empty())
                role="listbox"
                aria-multiselectable="true"
                aria-label=move || title.get()
                on:keydown=press
                on:dragover=move |event| {
                    if side.dragged.with_untracked(|all| !all.is_empty()) {
                        event.prevent_default();
                    }
                }
                on:drop=move |event| {
                    side.drop(&event, None);
                    side.marked.set(Vec::new());
                }
            >
                <For each=move || rows.get() key=Clone::clone children=row />
            </ul>
            <p class="tv-none" role="status">
                {move || {
                    let searched = !query.with(|query| query.trim().is_empty());
                    (searched && rows.with(Vec::is_empty)).then(|| none.get())
                }}
            </p>
        </div>
    }
}

/// Verilenleri `before` satırının önüne, o yoksa sona yerleştirir.
/// Places the given ones before the row `before`, or at the end if there is none.
fn place(now: Vec<String>, ids: &[String], before: Option<&str>) -> Vec<String> {
    // Kendi üstüne bırakılan yerinde kalır.
    // One dropped on itself stays where it is.
    if before.is_some_and(|before| ids.iter().any(|id| id == before)) {
        return now;
    }
    let mut next: Vec<String> = now.into_iter().filter(|id| !ids.contains(id)).collect();
    let at = before.and_then(|before| next.iter().position(|id| id == before));
    let at = at.unwrap_or(next.len());
    next.splice(at..at, ids.iter().cloned());
    next
}

/// İşaretlileri bir sıra yukarı veya aşağı taşır; uçtakiler ve arkalarındakiler yerinde kalır.
/// Moves the marked ones one place up or down; the ones at the end and those behind them stay.
fn moved(mut all: Vec<String>, marked: &[String], up: bool) -> Vec<String> {
    let count = all.len();
    for step in 1..count {
        let (at, to) = if up {
            (step, step - 1)
        } else {
            (count - 1 - step, count - step)
        };
        if marked.contains(&all[at]) && !marked.contains(&all[to]) {
            all.swap(at, to);
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(text: &str) -> Vec<String> {
        text.split(' ').map(str::to_owned).collect()
    }

    #[test]
    fn marked_rows_move_together_and_stop_at_the_ends() {
        assert_eq!(moved(list("a b c d"), &list("c d"), true), list("a c d b"));
        assert_eq!(moved(list("a c d b"), &list("a c"), true), list("a c d b"));
        assert_eq!(moved(list("a b c d"), &list("a c"), false), list("b a d c"));
        assert_eq!(moved(list("a b c d"), &list("d"), false), list("a b c d"));
    }

    #[test]
    fn dropped_rows_go_before_the_row_under_them() {
        assert_eq!(place(list("a b c"), &list("c"), Some("a")), list("c a b"));
        assert_eq!(place(list("a b"), &list("x y"), Some("b")), list("a x y b"));
        assert_eq!(place(list("a b"), &list("a"), None), list("b a"));
        assert_eq!(place(list("a b"), &list("a"), Some("a")), list("a b"));
    }
}
