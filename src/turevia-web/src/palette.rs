use leptos::ev::KeyboardEvent;
use leptos::html::Dialog as DialogTag;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use turevia_messages::Words;
use turevia_shell::{Command, MenuKey, Palette, Shortcut};
use turevia_theme::Icon;
use web_sys::{Element, HtmlElement};

use crate::menu::is_apple;
use crate::{IconView, text};

/// Sayfanın kısayollarını dinler; parça sayfadan kalkınca bırakır. Pencere açıkken kısayollar
/// çalışmaz; tek harfli kısayol yazı yazılırken de çalışmaz.\
/// Listens to the shortcuts of the page and lets go when the part leaves the page. The shortcuts do
/// not work while a window is open, and one with a single letter does not work while typing.
///
/// ```
/// use leptos::prelude::*;
/// use turevia_shell::Shortcut;
/// use turevia_web::use_shortcuts;
///
/// #[component]
/// fn Notes() -> impl IntoView {
///     let count = RwSignal::new(0);
///     use_shortcuts([(Shortcut::new("n"), Callback::new(move |()| count.set(count.get() + 1)))]);
///     view! { <p>{count}</p> }
/// }
/// ```
pub fn use_shortcuts(shortcuts: impl IntoIterator<Item = (Shortcut, Callback<()>)>) {
    let shortcuts = StoredValue::new(shortcuts.into_iter().collect::<Vec<_>>());
    Effect::new(move |_| {
        let listener = window_event_listener(leptos::ev::keydown, move |event| {
            if event.default_prevented() || event.is_composing() {
                return;
            }
            let command = if is_apple() {
                event.meta_key()
            } else {
                event.ctrl_key()
            };
            let (mut key, shift, alt) = (event.key(), event.shift_key(), event.alt_key());
            // Option ve AltGr harfi başka bir işarete çevirebilir; o zaman basılan tuşa bakılır.
            // Option and AltGr may turn the letter into another sign; the pressed key is looked at
            // then.
            if alt
                && !key.is_ascii()
                && let Some(letter) = event.code().strip_prefix("Key")
            {
                key = letter.to_ascii_lowercase();
            }
            let found = shortcuts.with_value(|all| {
                let mut all = all.iter();
                all.find(|(one, _)| one.is(&key, command, shift, alt))
                    .copied()
            });
            let Some((shortcut, run)) = found else { return };
            let busy = |place: &str| document().query_selector(place).ok().flatten().is_some();
            let typing = event.target().and_then(|at| at.dyn_into::<Element>().ok());
            let typing = typing.is_some_and(|at| {
                at.matches("input, select, textarea, [contenteditable]")
                    .unwrap_or_default()
            });
            if !busy("dialog[open]") && (!typing || shortcut.works_in_text()) {
                event.prevent_default();
                run.run(());
            }
        });
        on_cleanup(move || listener.remove());
    });
}

/// Bir kerede gösterilen en çok iş.\
/// The most actions shown at once.
const MOST: usize = 50;

/// Uygulamanın bütün sayfalarını ve işlerini arayan pencere.\
/// The window that searches all pages and actions of the app.
#[component]
pub fn CommandPalette(
    /// Açık mı?\
    /// Is it open?
    open: RwSignal<bool>,
    /// Aranacak işler.\
    /// The actions to search.
    #[prop(into)]
    commands: Signal<Vec<Command>>,
    /// Seçilen işin kısa adını alır.\
    /// Takes the short name of the chosen action.
    #[prop(into)]
    on_run: Callback<String>,
) -> impl IntoView {
    let node = NodeRef::<DialogTag>::new();
    let palette = RwSignal::new(Palette::default());
    let from = StoredValue::new_local(None::<HtmlElement>);
    let label = text(|w: &Words| w.search_commands);
    let found = Memo::new(move |_| {
        commands.with(|commands| {
            palette.with(|palette| {
                let found = palette.found(commands);
                found.into_iter().take(MOST).cloned().collect::<Vec<_>>()
            })
        })
    });
    let at = Memo::new(move |_| palette.with(Palette::at));
    Effect::new(move |before: Option<bool>| {
        let open = open.get();
        let Some(node) = node.get() else { return open };
        if open && !node.open() {
            let active = document().active_element();
            from.set_value(active.and_then(|one| one.dyn_into().ok()));
            palette.update(|palette| palette.search(""));
            let _ = node.show_modal();
        } else if !open && before == Some(true) && node.open() {
            node.close();
        }
        open
    });
    Effect::new(move |_| {
        let at = at.get();
        let row = document().get_element_by_id(&format!("tv-command-{at}"));
        if let Some(row) = row {
            let quietly = web_sys::ScrollIntoViewOptions::new();
            quietly.set_block(web_sys::ScrollLogicalPosition::Nearest);
            row.scroll_into_view_with_scroll_into_view_options(&quietly);
        }
    });
    let choose = move |id: String| {
        palette.update(|palette| palette.choose(&id));
        open.set(false);
        if let Some(from) = from.get_value() {
            let _ = from.focus();
        }
        on_run.run(id);
    };
    let press = move |event: KeyboardEvent| {
        if event.is_composing() {
            return;
        }
        let key = match event.key().as_str() {
            "ArrowUp" => MenuKey::Up,
            "ArrowDown" => MenuKey::Down,
            "Enter" => {
                event.prevent_default();
                let id = found.with_untracked(|found| {
                    found
                        .get(at.get_untracked())
                        .map(|command| command.id.clone())
                });
                if let Some(id) = id {
                    choose(id);
                }
                return;
            }
            _ => return,
        };
        event.prevent_default();
        let count = found.with_untracked(Vec::len);
        palette.update(|palette| palette.press(key, count));
    };
    let row = move |index: usize| {
        let command = Memo::new(move |_| found.with(|found| found.get(index).cloned()));
        let shortcut = move || {
            let shortcut = command.get()?.shortcut?;
            Some(view! { <kbd dir="ltr">{shortcut.label(is_apple())}</kbd> })
        };
        let group = move || {
            let group = command.get()?.group;
            (!group.is_empty()).then(|| view! { <span class="tv-command-group">{group}</span> })
        };
        view! {
            <div
                id=format!("tv-command-{index}")
                class=move || if at.get() == index { "tv-row tv-current" } else { "tv-row" }
                role="option"
                aria-selected=move || if at.get() == index { "true" } else { "false" }
                on:pointermove=move |_| {
                    if at.get_untracked() != index {
                        palette.update(|palette| palette.point(index));
                    }
                }
                on:click=move |_| {
                    if let Some(command) = command.get_untracked() {
                        choose(command.id);
                    }
                }
            >
                <span class="tv-row-text" dir="auto">
                    {move || command.get().map(|command| command.label)}
                </span>
                {group}
                {shortcut}
            </div>
        }
    };
    view! {
        <dialog
            node_ref=node
            class="tv-dialog tv-palette"
            aria-label=move || label.get()
            on:close=move |_| open.set(false)
            on:click=move |event| {
                // Pencerenin dışındaki karartıya basmak kapatır.
                // Pressing the dimmed ground outside the window closes it.
                if event.target() == event.current_target() {
                    open.set(false);
                }
            }
        >
            <div class="tv-palette-box">
                <IconView icon=Icon::Search />
                <input
                    type="text"
                    role="combobox"
                    autocomplete="off"
                    dir="auto"
                    aria-expanded="true"
                    aria-controls="tv-commands"
                    aria-autocomplete="list"
                    aria-activedescendant=move || {
                        (found.with(Vec::len) > at.get()).then(|| format!("tv-command-{}", at.get()))
                    }
                    aria-label=move || label.get()
                    placeholder=move || label.get()
                    prop:value=move || palette.with(|palette| palette.query().to_owned())
                    on:input=move |event| {
                        palette.update(|palette| palette.search(event_target_value(&event)));
                    }
                    on:keydown=press
                />
            </div>
            <div class="tv-list" id="tv-commands" role="listbox" aria-label=move || label.get()>
                <For
                    each=move || 0..if open.get() { found.with(Vec::len) } else { 0 }
                    key=|index| *index
                    children=row
                />
            </div>
            <p class="tv-none" role="status">
                {move || {
                    found.with(Vec::is_empty).then(|| text(|w: &Words| w.no_results).get())
                }}
            </p>
        </dialog>
    }
    .into_any()
}
