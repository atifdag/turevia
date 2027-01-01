use leptos::html::Input as InputTag;
use leptos::prelude::*;
use turevia_form::{File, FileState};
use turevia_locale::Locale;
use turevia_messages::Words;
use turevia_theme::Icon;
use web_sys::{DragEvent, FileList};

use crate::frame::Naming;
use crate::status::{Line, percent};
use crate::{IconButton, IconView, text, use_locale};

/// Dosya seçme düğmesi, bırakma alanı ve seçilenlerin listesi. Dosyaları uygulama gönderir.\
/// The button for choosing files, the drop area and the list of the chosen ones. The app sends the
/// files.
#[component]
pub fn FilePicker(
    /// Çerçeve dışında kullanılınca ekran okuyucuda okunan adı.\
    /// The name read by the screen reader when used outside a frame.
    #[prop(optional, into)]
    label: MaybeProp<String>,
    /// Seçilen dosyalar.\
    /// The chosen files.
    #[prop(into)]
    files: Signal<Vec<File>>,
    /// Kabul edilen uzantılar; boşsa hepsi.\
    /// The extensions accepted; all if it is empty.
    #[prop(optional)]
    kinds: &'static [&'static str],
    /// Birden çok dosya seçilebilir mi?\
    /// Can more than one file be chosen?
    #[prop(optional)]
    many: bool,
    /// Dosyalar seçilince veya bırakılınca yapılacak iş.\
    /// What to do when files are chosen or dropped.
    #[prop(into)]
    on_add: Callback<Vec<web_sys::File>>,
    /// Dosya kaldırılınca yapılacak iş.\
    /// What to do when a file is removed.
    #[prop(into)]
    on_remove: Callback<u64>,
    /// Gönderilemeyen dosya yeniden denenince yapılacak iş. Verilmezse düğmesi görünmez.\
    /// What to do when a file that could not be sent is tried again. Its button is not shown if
    /// this is not given.
    #[prop(optional, into)]
    on_retry: Option<Callback<u64>>,
    /// Okunur ama değiştirilemez mi?\
    /// Can it be read but not changed?
    #[prop(optional, into)]
    locked: Signal<bool>,
) -> impl IntoView {
    let naming = Naming::new(label);
    let locale = use_locale();
    let node = NodeRef::<InputTag>::new();
    let over = RwSignal::new(false);
    let (choose, drop) = (
        text(|w: &Words| w.choose_files),
        text(|w: &Words| w.drop_files),
    );
    let accept: Vec<_> = kinds.iter().map(|kind| format!(".{kind}")).collect();
    let add = move |list: Option<FileList>| {
        let Some(list) = list else { return };
        let mut all: Vec<_> = (0..list.length()).filter_map(|at| list.item(at)).collect();
        if !many {
            all.truncate(1);
        }
        if !all.is_empty() && !locked.get_untracked() {
            on_add.run(all);
        }
    };
    let row = move |id: u64| {
        let file =
            Memo::new(move |_| files.with(|all| all.iter().find(|file| file.id == id).cloned()));
        let named = move |pick: fn(&Words) -> &'static str| {
            let word = text(pick);
            Signal::derive(move || {
                let name = file.with(|file| file.as_ref().map(|file| file.name.clone()));
                format!("{}: {}", word.get(), name.unwrap_or_default())
            })
        };
        let state = move || file.with(|file| file.as_ref().map(|file| file.state));
        view! {
            <li
                class="tv-file"
                class:tv-failed=move || state() == Some(FileState::Failed)
                class:tv-done=move || state() == Some(FileState::Done)
            >
                {move || {
                    let icon = match state() {
                        Some(FileState::Done) => Icon::Success,
                        Some(FileState::Failed) => Icon::Error,
                        _ => Icon::File,
                    };
                    view! { <IconView icon /> }
                }}
                <span class="tv-file-name">
                    <bdi>{move || file.with(|file| file.as_ref().map(|file| file.name.clone()))}</bdi>
                    <small>
                        {move || {
                            let locale = locale.get();
                            let size = file.with(|file| file.as_ref().map(|file| file.size));
                            size.map(|size| locale.numbers.format_bytes(size))
                        }}
                    </small>
                </span>
                <span class="tv-file-state">
                    {move || state().map(|state| told(state, &locale.get()))}
                </span>
                {move || {
                    let failed = state() == Some(FileState::Failed);
                    on_retry
                        .filter(|_| failed)
                        .map(|retry| {
                            view! {
                                <IconButton
                                    icon=Icon::Refresh
                                    label=named(|w| w.retry)
                                    on_press=move || retry.run(id)
                                />
                            }
                        })
                }}
                <IconButton
                    icon=Icon::Close
                    label=named(|w| w.remove)
                    on_press=move || {
                        if !locked.get_untracked() {
                            on_remove.run(id);
                            if let Some(node) = node.get_untracked() {
                                let _ = node.focus();
                            }
                        }
                    }
                />
                {move || match state() {
                    Some(FileState::Sending(part)) => {
                        Some(
                            view! {
                                <Line label=named(|w| w.upload) value=Some(part) />
                            },
                        )
                    }
                    _ => None,
                }}
            </li>
        }
    };
    view! {
        <div
            class="tv-files"
            class:tv-over=move || over.get()
            on:dragover=move |event| {
                event.prevent_default();
                over.set(!locked.get_untracked());
            }
            on:dragleave=move |_| over.set(false)
            on:drop=move |event: DragEvent| {
                event.prevent_default();
                over.set(false);
                add(event.data_transfer().and_then(|data| data.files()));
            }
        >
            <div class="tv-files-top">
                <IconView icon=Icon::Upload />
                <span class="tv-drop">{move || drop.get()}</span>
                <label class="tv-button tv-secondary">
                    <input
                        node_ref=node
                        type="file"
                        id=naming.id()
                        multiple=many
                        accept=(!accept.is_empty()).then(|| accept.join(","))
                        aria-label=move || {
                            let words = [naming.label(), Some(choose.get())];
                            naming
                                .labelled_by()
                                .is_none()
                                .then(|| words.into_iter().flatten().collect::<Vec<_>>().join(", "))
                        }
                        aria-labelledby=move || {
                            let (label, id) = (naming.labelled_by()?, naming.id()?);
                            Some(format!("{label} {id}-choose"))
                        }
                        aria-describedby=move || naming.described_by()
                        aria-invalid=move || naming.invalid()
                        aria-required=move || naming.required()
                        on:click=move |event| {
                            if locked.get_untracked() {
                                event.prevent_default();
                            }
                        }
                        on:change=move |event| {
                            let input = event_target::<web_sys::HtmlInputElement>(&event);
                            add(input.files());
                            // Boşaltılmazsa aynı dosya ikinci kez seçilemez.
                            // If it is not emptied the same file cannot be chosen again.
                            input.set_value("");
                        }
                    />
                    <span id=naming.id().map(|id| format!("{id}-choose"))>{move || choose.get()}</span>
                </label>
            </div>
            <ul class="tv-file-list" aria-label=text(|w: &Words| w.chosen)>
                <For
                    each=move || files.with(|all| all.iter().map(|file| file.id).collect::<Vec<_>>())
                    key=|id| *id
                    children=row
                />
            </ul>
        </div>
    }
}

fn told(state: FileState, locale: &Locale) -> String {
    let words = Words::of(locale);
    match state {
        FileState::Waiting => words.waiting.to_owned(),
        FileState::Sending(part) => percent(part, locale),
        FileState::Done => words.uploaded.to_owned(),
        FileState::Failed => words.failed.to_owned(),
    }
}
