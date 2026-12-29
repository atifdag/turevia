//! Ağaç, konum yolu ve bilgi listesi.
//! The tree, the path bar and the detail list.

use std::time::Duration;

use gallery_common::{GalleryTexts, documents};
use iced::{Element, Length, Task};
use turevia::data::{Tree, path};
use turevia::desktop::{Grid, TreeView, Ui};
use turevia::locale::Locale;
use turevia::theme::size;

/// Belgelerin ağacı ve seçilen belgenin yeri. Yedeklerin yüklenmesi taklittir.
/// The tree of documents and the place of the chosen one. Loading the backups is imitated.
pub struct Documents {
    tree: Tree,
    loaded: bool,
}

#[derive(Debug, Clone)]
pub enum Event {
    Tree(Tree),
    Go(String),
    Load,
    Loaded,
}

impl Documents {
    pub fn new(locale: &Locale) -> Self {
        let mut tree = Tree::default();
        tree.choose("file-1042", &documents(locale, false));
        Self {
            tree,
            loaded: false,
        }
    }

    pub fn update(&mut self, event: Event, locale: &Locale) -> Task<Event> {
        match event {
            Event::Tree(tree) => self.tree = tree,
            Event::Go(id) => self.tree.choose(&id, &documents(locale, self.loaded)),
            Event::Loaded => self.loaded = true,
            Event::Load => {
                let wait = || std::thread::sleep(Duration::from_millis(800));
                return Task::perform(async move { wait() }, |()| Event::Loaded);
            }
        }
        Task::none()
    }

    pub fn view<'a>(&self, ui: &Ui) -> Element<'a, Event> {
        let texts = GalleryTexts::of(&ui.locale);
        let items = documents(&ui.locale, self.loaded);
        let found = self.tree.chosen().and_then(|id| path(&items, id));
        let steps = found.iter().flatten();
        let steps: Vec<_> = steps
            .map(|item| (item.id.clone(), item.label.clone()))
            .collect();
        let label = |at: usize| steps.iter().rev().nth(at).map(|step| step.1.clone());
        let about = [
            (texts.file_name.to_owned(), label(0).unwrap_or_default()),
            (texts.folder.to_owned(), label(1).unwrap_or_default()),
        ];
        let tree = TreeView::new(ui, texts.documents, items, &self.tree, Event::Tree)
            .on_load(|_| Event::Load)
            .max_height(320.0);
        let place = ui.column(vec![
            ui.path(steps, |id| Event::Go(id.to_owned())),
            ui.details(about),
        ]);
        let gap = size::GAP * 2.0;
        let sides = Grid::new(ui, vec![tree.into(), place.into()]).most(2);
        ui.card(ui.column(vec![
            ui.strong_text(texts.documents).width(Length::Shrink).into(),
            sides.spacing(gap, gap).into(),
        ]))
    }
}
