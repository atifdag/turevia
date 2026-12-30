//! Ağaç, konum yolu ve bilgi listesi.
//! The tree, the path bar and the detail list.

use std::time::Duration;

use gallery_common::{GalleryTexts, documents};
use leptos::prelude::*;
use turevia::data::{Tree, path};
use turevia::web::{Card, Details, PathBar, TreeView, text, use_locale};

/// Belgelerin ağacı ve seçilen belgenin yeri. Yedeklerin yüklenmesi taklittir.
/// The tree of documents and the place of the chosen one. Loading the backups is imitated.
#[component]
pub fn Documents() -> impl IntoView {
    let locale = use_locale();
    let loaded = RwSignal::new(false);
    let items = Memo::new(move |_| documents(&locale.get(), loaded.get()));
    let start = items.with_untracked(|items| {
        let mut tree = Tree::default();
        tree.choose("file-1042", items);
        tree
    });
    let tree = RwSignal::new(start);
    let steps = Memo::new(move |_| {
        items.with(|items| {
            let found = tree.with(|tree| tree.chosen().and_then(|id| path(items, id)));
            let step = |item: &&turevia::data::TreeItem| (item.id.clone(), item.label.clone());
            found.iter().flatten().map(step).collect::<Vec<_>>()
        })
    });
    let about = Signal::derive(move || {
        let texts = GalleryTexts::of(&locale.get());
        let steps = steps.get();
        let place = steps.iter().rev().nth(1).map(|step| step.1.clone());
        let name = steps.last().map(|step| step.1.clone());
        vec![
            (texts.file_name.to_owned(), name.unwrap_or_default()),
            (texts.folder.to_owned(), place.unwrap_or_default()),
        ]
    });
    let go = move |id: String| items.with_untracked(|items| tree.update(|t| t.choose(&id, items)));
    view! {
        <Card>
            <section class="stack" id="documents" aria-labelledby="documents-title">
                <h2 id="documents-title" class="tv-hidden">{text(|t: &GalleryTexts| t.documents)}</h2>
                <div class="sides">
                    <TreeView
                        label=text(|t: &GalleryTexts| t.documents)
                        items
                        tree
                        on_load=move |_| {
                            set_timeout(move || loaded.set(true), Duration::from_millis(800));
                        }
                    />
                    <div class="stack">
                        <PathBar steps on_go=go />
                        <Details rows=about />
                    </div>
                </div>
            </section>
        </Card>
    }
}
