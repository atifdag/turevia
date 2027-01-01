use leptos::ev::{KeyboardEvent, MouseEvent};
use leptos::html::Select as SelectTag;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use turevia_locale::{Direction, Locale};
use turevia_messages::Words;
use web_sys::{Element, EventTarget, HtmlElement};

use crate::frame::Naming;
use crate::{text, use_locale};

/// Seçeneklerin kısa adı ve ekrandaki yazısı.\
/// The short name of each option and its text on the screen.
pub type Options = Vec<(String, String)>;

/// Kilitliyken seçimi eski hâline döndürür; öğe pasif yapılsaydı klavye odağı kaybolurdu.\
/// Returns the choice to its old state while locked; if the item were disabled the keyboard focus
/// would be lost.
fn keep(event: &MouseEvent, locked: Signal<bool>) {
    if locked.get_untracked() {
        event.prevent_default();
    }
}

/// Sağdan sola dilde sol ok sonraki, sağ ok önceki seçeneğe gider. Safari okları kendisi çevirmez.\
/// In a right-to-left language the left arrow goes to the next option and the right arrow to the
/// previous one. Safari does not turn the arrows around itself.
pub(crate) fn mirror_arrows(event: &KeyboardEvent, locale: Locale) {
    let forward = match event.key().as_str() {
        "ArrowLeft" => true,
        "ArrowRight" => false,
        _ => return,
    };
    let held = event.ctrl_key() || event.alt_key() || event.meta_key();
    if locale.direction != Direction::RightToLeft || held {
        return;
    }
    let element = |one: EventTarget| one.dyn_into::<Element>().ok();
    let (Some(group), Some(target)) = (
        event.current_target().and_then(element),
        event.target().and_then(element),
    ) else {
        return;
    };
    let all = group.get_elements_by_tag_name("input");
    let count = all.length();
    let same = |at: &u32| all.item(*at).is_some_and(|one| one == target);
    let Some(at) = (0..count).find(same) else {
        return;
    };
    let next = (at + if forward { 1 } else { count - 1 }) % count;
    let next = all
        .item(next)
        .and_then(|one| one.dyn_into::<HtmlElement>().ok());
    if let Some(next) = next {
        event.prevent_default();
        let _ = next.focus();
        next.click();
    }
}

fn label_of(options: Signal<Options>, index: usize) -> impl Fn() -> Option<String> + Copy {
    move || options.with(|all| all.get(index).map(|(_, label)| label.clone()))
}

fn id_of(options: Signal<Options>, index: usize) -> Option<String> {
    options.with(|all| all.get(index).map(|(id, _)| id.clone()))
}

/// Onay kutusu veya açma kapama.\
/// Checkbox or switch.
#[component]
pub fn Checkbox(
    /// Yanındaki yazı.\
    /// The text next to it.
    #[prop(into)]
    label: Signal<String>,
    /// İşaretli mi?\
    /// Is it ticked?
    #[prop(into)]
    checked: Signal<bool>,
    /// Değişince yapılacak iş; yeni durumu alır.\
    /// What to do when it changes; takes the new state.
    #[prop(into)]
    on_change: Callback<bool>,
    /// Açma kapama olarak mı görünür?\
    /// Does it look like a switch?
    #[prop(optional)]
    switch: bool,
    /// Okunur ama değiştirilemez mi?\
    /// Can it be read but not changed?
    #[prop(optional, into)]
    locked: Signal<bool>,
) -> impl IntoView {
    let naming = Naming::new(MaybeProp::default());
    view! {
        <label class="tv-check">
            <input
                type="checkbox"
                role=switch.then_some("switch")
                class=if switch { "tv-switch" } else { "tv-tick" }
                id=naming.id()
                checked=checked.get_untracked()
                prop:checked=move || checked.get()
                aria-describedby=move || naming.described_by()
                aria-invalid=move || naming.invalid()
                aria-required=move || naming.required()
                on:click=move |event| keep(&event, locked)
                on:change=move |event| on_change.run(event_target_checked(&event))
            />
            <span dir="auto">{move || label.get()}</span>
        </label>
    }
}

/// Hepsi görünen seçeneklerden birini seçtirir.\
/// Lets one of the options be chosen, all of which are visible.
#[component]
pub fn Radios(
    /// Seçeneklerin sayfada tek olan ortak adı.\
    /// The name shared by the options, unique on the page.
    #[prop(into)]
    name: String,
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
    /// Seçilince yapılacak iş.\
    /// What to do when one is chosen.
    #[prop(into)]
    on_select: Callback<String>,
    /// Okunur ama değiştirilemez mi?\
    /// Can it be read but not changed?
    #[prop(optional, into)]
    locked: Signal<bool>,
) -> impl IntoView {
    let naming = Naming::new(label);
    let locale = use_locale();
    let option = move |index: usize| {
        let checked = move || {
            let id = id_of(options, index);
            id.is_some() && selected.get() == id
        };
        view! {
            <label class="tv-check">
                <input
                    type="radio"
                    name=name.clone()
                    checked=checked
                    prop:checked=checked
                    on:click=move |event| keep(&event, locked)
                    on:change=move |_| {
                        if let Some(id) = untrack(|| id_of(options, index)) {
                            on_select.run(id);
                        }
                    }
                />
                <span dir="auto">{label_of(options, index)}</span>
            </label>
        }
    };
    view! {
        <div
            class="tv-options"
            role="radiogroup"
            on:keydown=move |event| mirror_arrows(&event, locale.get_untracked())
            id=naming.id()
            aria-label=move || naming.label()
            aria-labelledby=move || naming.labelled_by()
            aria-describedby=move || naming.described_by()
            aria-invalid=move || naming.invalid()
            aria-required=move || naming.required()
        >
            <For each=move || 0..options.with(Vec::len) key=|index| *index children=option />
        </div>
    }
}

/// Hepsi görünen seçeneklerden birkaçını seçtirir.\
/// Lets several of the options be chosen, all of which are visible.
#[component]
pub fn Checks(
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
    let naming = Naming::new(label);
    let option = move |index: usize| {
        let checked =
            move || id_of(options, index).is_some_and(|id| selected.with(|all| all.contains(&id)));
        view! {
            <label class="tv-check">
                <input
                    type="checkbox"
                    class="tv-tick"
                    checked=checked
                    prop:checked=checked
                    on:click=move |event| keep(&event, locked)
                    on:change=move |_| {
                        if let Some(id) = untrack(|| id_of(options, index)) {
                            on_toggle.run(id);
                        }
                    }
                />
                <span dir="auto">{label_of(options, index)}</span>
            </label>
        }
    };
    view! {
        <div
            class="tv-options"
            role="group"
            id=naming.id()
            aria-label=move || naming.label()
            aria-labelledby=move || naming.labelled_by()
            aria-describedby=move || naming.described_by()
        >
            <For each=move || 0..options.with(Vec::len) key=|index| *index children=option />
        </div>
    }
}

/// Tarayıcının açılan seçim listesi.\
/// The browser's drop-down list.
#[component]
pub fn Select(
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
    /// Seçim değişince yapılacak iş; boş satır `None` verir.\
    /// What to do when the choice changes; the empty row gives `None`.
    #[prop(into)]
    on_select: Callback<Option<String>>,
    /// Listenin başında seçimi kaldıran boş satır bulunsun mu? Bulunmazsa boş metin yalnız seçim
    /// yokken kapalı kutuda görünür.\
    /// Should the list start with an empty row that removes the choice? If not, the empty text is
    /// only seen in the closed box while nothing is chosen.
    #[prop(default = true)]
    empty_row: bool,
    /// Seçim yokken görünen metin ve boş satırın yazısı. Verilmezse “Seçin” yazar.\
    /// The text shown while nothing is chosen, also written on the empty row. “Choose” if it is not
    /// given.
    #[prop(optional, into)]
    empty_text: MaybeProp<String>,
    /// Okunur ama değiştirilemez mi?\
    /// Can it be read but not changed?
    #[prop(optional, into)]
    locked: Signal<bool>,
) -> impl IntoView {
    let naming = Naming::new(label);
    let choose = text(|w: &Words| w.choose);
    let empty = move || empty_text.get().unwrap_or_else(|| choose.get());
    let none_chosen = selected.with_untracked(Option::is_none);
    let node = NodeRef::<SelectTag>::new();
    let put = move |value: Option<String>| {
        if let Some(node) = node.get_untracked() {
            node.set_value(&value.unwrap_or_default());
        }
    };
    // Seçenekler sonradan gelirse seçili olan yeniden yazılır.
    // If the options come later, the chosen one is written again.
    Effect::new(move |_| {
        options.track();
        put(selected.get());
    });
    view! {
        <div class="tv-box">
            <select
                node_ref=node
                id=naming.id()
                aria-label=move || naming.label()
                aria-describedby=move || naming.described_by()
                aria-invalid=move || naming.invalid()
                aria-required=move || naming.required()
                on:change=move |event| {
                    if !locked.get_untracked() {
                        let value = event_target_value(&event);
                        on_select.run((!value.is_empty()).then_some(value));
                    }
                    put(selected.get_untracked());
                }
            >
                // Gizli satır listede görünmez ama seçim yokken kutuda yazar; olmasaydı tarayıcı ilk
                // seçeneği seçilmiş gibi gösterirdi.
                // A hidden row is not seen in the list but is written in the box while nothing is
                // chosen; without it the browser would show the first option as if it were chosen.
                <option value="" selected=none_chosen disabled=!empty_row hidden=!empty_row>
                    {empty}
                </option>
                {move || {
                    let now = selected.get_untracked();
                    options
                        .get()
                        .into_iter()
                        .map(|(id, label)| {
                            let chosen = now.as_ref() == Some(&id);
                            view! {
                                <option value=id selected=chosen>
                                    {label}
                                </option>
                            }
                        })
                        .collect_view()
                }}
            </select>
        </div>
    }
}
