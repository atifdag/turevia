use leptos::attr::custom::custom_attribute;
use leptos::ev::KeyboardEvent;
use leptos::html::Div;
use leptos::prelude::*;
use turevia_data::{Below, Tree, TreeItem, TreeKey, hidden_steps};
use turevia_locale::Direction;
use turevia_messages::Words;
use turevia_theme::Icon;

use crate::measure::Probe;
use crate::popup::focus_first;
use crate::{Button, IconView, Loading, PopupButton, text, use_locale};

/// Ağacın çizilen satırı.
/// A drawn row of the tree.
#[derive(Clone, PartialEq, Eq, Hash)]
struct Line {
    id: String,
    label: String,
    level: usize,
    place: usize,
    count: usize,
    branch: bool,
    later: bool,
}

/// Dalları açılıp kapanan ağaç: klasörler ve dosyalar gibi.
/// A tree whose branches open and close, such as folders and files.
#[component]
pub fn TreeView(
    /// Ağacın ekran okuyucuda okunan adı.
    /// The name of the tree read by the screen reader.
    #[prop(into)]
    label: Signal<String>,
    /// Satırları.
    /// Its rows.
    #[prop(into)]
    items: Signal<Vec<TreeItem>>,
    /// Açık dallar ve seçili satır.
    /// The open branches and the chosen row.
    tree: RwSignal<Tree>,
    /// Satırın simgesi; kısa adını alır. Verilmezse dalda klasör, ötekilerde dosya görünür.
    /// The icon of a row; takes its short name. If it is not given, a branch shows a folder and
    /// the others a file.
    #[prop(optional, into)]
    icon: Option<Callback<String, Icon>>,
    /// Satır seçilince yapılacak iş.
    /// What to do when a row is chosen.
    #[prop(optional, into)]
    on_choose: Option<Callback<String>>,
    /// İçeriği henüz yüklenmemiş dal açılınca yapılacak iş; yüklenenler `items` ile verilir.
    /// What to do when a branch whose content is not loaded yet is opened; what is loaded is given
    /// with `items`.
    #[prop(optional, into)]
    on_load: Option<Callback<String>>,
) -> impl IntoView {
    let locale = use_locale();
    let node = NodeRef::<Div>::new();
    let lines = Memo::new(move |_| {
        items.with(|items| {
            let line = |row: &turevia_data::TreeRow| Line {
                id: row.item.id.clone(),
                label: row.item.label.clone(),
                level: row.level,
                place: row.place,
                count: row.count,
                branch: row.item.is_branch(),
                later: row.item.below == Below::Later,
            };
            tree.with(|tree| tree.rows(items).iter().map(line).collect::<Vec<_>>())
        })
    });
    let focus = Memo::new(move |_| {
        items.with(|items| tree.with(|tree| tree.focus(items).map(str::to_owned)))
    });
    // Dal her açılışta değil, kapalıyken açılınca yüklenir.
    // A branch is loaded when it goes from closed to open, not at every change.
    let change = move |id: &str, act: &dyn Fn(&mut Tree, &[TreeItem])| {
        let open = |tree: &Tree| tree.is_open(id);
        let before = tree.with_untracked(open);
        items.with_untracked(|items| tree.update(|tree| act(tree, items)));
        let later = |line: &Line| line.id == id && line.later;
        let later = lines.with_untracked(|lines| lines.iter().any(later));
        if let (Some(on_load), true) = (on_load, later && !before && tree.with_untracked(open)) {
            on_load.run(id.to_owned());
        }
    };
    let choose = move |id: &str| {
        change(id, &|tree, items| tree.choose(id, items));
        if let Some(on_choose) = on_choose {
            on_choose.run(id.to_owned());
        }
    };
    let on_key = move |event: KeyboardEvent| {
        let Some(id) = focus.get_untracked() else {
            return;
        };
        let back = locale.get_untracked().direction == Direction::RightToLeft;
        let key = match event.key().as_str() {
            "ArrowUp" => TreeKey::Up,
            "ArrowDown" => TreeKey::Down,
            "ArrowRight" if back => TreeKey::Out,
            "ArrowLeft" if back => TreeKey::In,
            "ArrowRight" => TreeKey::In,
            "ArrowLeft" => TreeKey::Out,
            "Home" => TreeKey::First,
            "End" => TreeKey::Last,
            "Enter" | " " => {
                event.prevent_default();
                choose(&id);
                return;
            }
            _ => return,
        };
        event.prevent_default();
        change(&id, &|tree, items| tree.press(key, items));
        request_animation_frame(move || {
            focus_first(node.get_untracked().as_deref(), "[tabindex='0']");
        });
    };
    let row = move |line: Line| {
        let Line {
            id,
            label,
            level,
            place,
            count,
            branch,
            later,
        } = line;
        let id = StoredValue::new(id);
        let open = Memo::new(move |_| branch && id.with_value(|id| tree.with(|t| t.is_open(id))));
        let toggle = move || {
            id.with_value(|id| change(id, &|tree, items| tree.toggle(id, items)));
        };
        let own = icon.map_or(if branch { Icon::Folder } else { Icon::File }, |icon| {
            icon.run(id.get_value())
        });
        let is = move |other: Option<&str>| id.with_value(|id| Some(id.as_str()) == other);
        let arrow = branch.then_some(move || {
            let icon = if open.get() {
                Icon::ChevronDown
            } else {
                Icon::ChevronEnd
            };
            view! { <IconView icon /> }
        });
        view! {
            <div
                class="tv-branch"
                role="treeitem"
                {..custom_attribute("aria-level", level.to_string())}
                aria-posinset=place.to_string()
                aria-setsize=count.to_string()
                aria-expanded=move || branch.then(|| if open.get() { "true" } else { "false" })
                aria-selected=move || if tree.with(|tree| is(tree.chosen())) { "true" } else { "false" }
                tabindex=move || if focus.with(|focus| is(focus.as_deref())) { "0" } else { "-1" }
                style=format!("--level:{}", level - 1)
                on:click=move |_| id.with_value(|id| choose(id))
                on:dblclick=move |_| {
                    if branch {
                        toggle();
                    }
                }
            >
                <div class="tv-row">
                    <span
                        class="tv-branch-arrow"
                        aria-hidden="true"
                        on:click=move |event| {
                            if branch {
                                event.stop_propagation();
                                toggle();
                            }
                        }
                        on:dblclick=|event| event.stop_propagation()
                    >
                        {arrow}
                    </span>
                    <IconView icon=own />
                    <span class="tv-cell-text" title=label.clone()>
                        <bdi>{label.clone()}</bdi>
                    </span>
                </div>
                {move || (later && open.get()).then(|| view! { <Loading /> })}
            </div>
        }
    };
    view! {
        <div node_ref=node class="tv-tree" role="tree" aria-label=move || label.get() on:keydown=on_key>
            <For each=move || lines.get() key=Line::clone children=row />
        </div>
    }
    .into_any()
}

/// Bulunulan yerin yolu: “Arşiv › 2026 › Aralık”. Sığmayınca ortadaki adımlar menüye girer.
/// The path of the current place: “Archive › 2026 › December”. When it does not fit, the steps in
/// the middle go into a menu.
#[component]
pub fn PathBar(
    /// Adımların kısa adları ve yazıları, kökten bulunulan yere.
    /// The short names and the texts of the steps, from the root to the current place.
    #[prop(into)]
    steps: Signal<Vec<(String, String)>>,
    /// Bir adıma basılınca yapılacak iş; kısa adını alır.
    /// What to do when a step is pressed; takes its short name.
    #[prop(into)]
    on_go: Callback<String>,
) -> impl IntoView {
    // Ölçülene kadar bütün adımlar görünür.
    // All steps are seen until it is measured.
    let room = RwSignal::new(f64::MAX);
    let open = RwSignal::new(false);
    let hidden = Memo::new(move |_| {
        let labels =
            steps.with(|steps| steps.iter().map(|step| step.1.clone()).collect::<Vec<_>>());
        hidden_steps(&labels, room.get())
    });
    let menu = move || {
        let steps = steps.with(|steps| steps.get(hidden.get()).unwrap_or_default().to_vec());
        let row = |(id, label): (String, String)| {
            view! {
                <button
                    type="button"
                    class="tv-row"
                    on:click=move |_| {
                        open.set(false);
                        on_go.run(id.clone());
                    }
                >
                    <bdi>{label}</bdi>
                </button>
            }
        };
        view! { <div class="tv-options">{steps.into_iter().map(row).collect_view()}</div> }
    };
    let all = move || {
        let steps = steps.get();
        let last = steps.len().saturating_sub(1);
        let hidden = hidden.get();
        let step = |(at, (id, label)): (usize, (String, String))| {
            if hidden.contains(&at) && at != hidden.start {
                return None;
            }
            let step = if at == hidden.start && !hidden.is_empty() {
                view! {
                    <PopupButton label=text(|w: &Words| w.middle_steps) only_icon=true open>
                        {menu}
                    </PopupButton>
                }
                .into_any()
            } else if at == last {
                view! { <strong aria-current="page" title=label.clone()><bdi>{label.clone()}</bdi></strong> }
                    .into_any()
            } else {
                view! { <Button label kind=turevia_theme::ButtonKind::Quiet on_press=move || on_go.run(id.clone()) /> }
                    .into_any()
            };
            let arrow = (at != last).then(|| view! { <IconView icon=Icon::ChevronEnd /> });
            Some(view! { <li>{step}{arrow}</li> })
        };
        steps
            .into_iter()
            .enumerate()
            .filter_map(step)
            .collect_view()
    };
    view! {
        <nav class="tv-path" aria-label=text(|w: &Words| w.path)>
            <ol>{all}</ol>
            <Probe room />
        </nav>
    }
    .into_any()
}
