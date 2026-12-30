//! Ağacı ve konum yolunu telefonun ekranına açar.
//! Opens the tree and the path bar to the phone's screen.

use std::sync::{Mutex, MutexGuard, PoisonError};

use turevia_data::{Below, Tree, TreeItem, hidden_steps, path};

use crate::chart::number;

/// Ağacın görünen bir satırı.
/// A row of the tree that is seen.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct TreeLine {
    /// Kısa adı.
    /// The short name.
    pub id: String,
    /// Ekrandaki yazısı.
    /// The text on the screen.
    pub label: String,
    /// Kaçıncı düzeyde; kök birdir.
    /// Its level; the root is one.
    pub level: i32,
    /// Dal açıksa `true`, kapalıysa `false`; dal değilse yok.
    /// `true` if the branch is open, `false` if it is closed; nothing if it is not a branch.
    pub open: Option<bool>,
    /// Açık dalın içeriği bekleniyor mu?
    /// Is the content of the open branch being waited for?
    pub waiting: bool,
    /// Seçili mi?
    /// Is it chosen?
    pub chosen: bool,
}

/// Konum yolunun bir adımı.
/// A step of the path bar.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PathStep {
    /// Kısa adı.
    /// The short name.
    pub id: String,
    /// Ekrandaki yazısı.
    /// The text on the screen.
    pub label: String,
    /// Yer yetmediği için menüde mi duruyor?
    /// Is it in the menu because there is no room?
    pub hidden: bool,
}

/// Telefondaki ağaç: satırları, açık dalları ve seçili satırı. Uygulamanın Rust bölümü kurar, ekran
/// çizer.
/// The tree on the phone: its rows, its open branches and the chosen row. The Rust part of the app
/// builds it and the screen draws it.
#[derive(Debug, uniffi::Object)]
pub struct PhoneTree {
    inner: Mutex<(Tree, Vec<TreeItem>)>,
}

impl PhoneTree {
    /// Verilen satırlarla ağaç kurar.
    /// Builds a tree with the given rows.
    #[must_use]
    pub const fn new(tree: Tree, items: Vec<TreeItem>) -> Self {
        Self {
            inner: Mutex::new((tree, items)),
        }
    }

    /// Satırları değiştirir; açık dallar ve seçili satır yerinde kalır.
    /// Changes the rows; the open branches and the chosen row stay as they are.
    pub fn fill(&self, items: Vec<TreeItem>) {
        self.lock().1 = items;
    }

    /// Rust'ta ağaca ve satırlarına doğrudan ulaşır.
    /// Reaches the tree and its rows directly in Rust.
    pub fn with<T>(&self, act: impl FnOnce(&mut Tree, &mut Vec<TreeItem>) -> T) -> T {
        let (tree, items) = &mut *self.lock();
        act(tree, items)
    }

    fn lock(&self) -> MutexGuard<'_, (Tree, Vec<TreeItem>)> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[uniffi::export]
impl PhoneTree {
    /// Görünen satırlar, ekrandaki sırayla.
    /// The rows that are seen, in the order on the screen.
    pub fn lines(&self) -> Vec<TreeLine> {
        self.with(|tree, items| {
            let line = |row: &turevia_data::TreeRow<'_>| {
                let open = tree.is_open(&row.item.id);
                TreeLine {
                    id: row.item.id.clone(),
                    label: row.item.label.clone(),
                    level: number(row.level),
                    open: row.item.is_branch().then_some(open),
                    waiting: open && row.item.below == Below::Later,
                    chosen: tree.chosen() == Some(row.item.id.as_str()),
                }
            };
            tree.rows(items).iter().map(line).collect()
        })
    }

    /// Dalı açar veya kapatır. Açılan dalın içeriği daha yüklenmediyse `true` döner.
    /// Opens or closes the branch. Returns `true` if the content of the opened branch is not loaded
    /// yet.
    pub fn toggle(&self, id: &str) -> bool {
        self.with(|tree, items| {
            tree.toggle(id, items);
            let rows = tree.rows(items);
            let row = rows.iter().find(|row| row.item.id == id);
            row.is_some_and(|row| tree.is_open(id) && row.item.below == Below::Later)
        })
    }

    /// Satırı seçer; üstündeki dallar açılır.
    /// Chooses the row; the branches above it are opened.
    pub fn choose(&self, id: &str) {
        self.with(|tree, items| tree.choose(id, items));
    }

    /// Kökten seçili satıra kadar olan yol. `room`, bir satıra sığan harf sayısıdır; sığmayan
    /// ortadaki adımlar menüye ayrılır.
    /// The path from the root to the chosen row. `room` is the number of letters that fit on one
    /// line; the steps in the middle that do not fit are set apart for the menu.
    pub fn path(&self, room: f64) -> Vec<PathStep> {
        self.with(|tree, items| {
            let found = tree.chosen().and_then(|id| path(items, id));
            let found = found.unwrap_or_default().into_iter();
            let steps = found.map(|item| (item.id.clone(), item.label.clone()));
            shorten(steps.collect(), room)
        })
    }
}

fn shorten(steps: Vec<(String, String)>, room: f64) -> Vec<PathStep> {
    let labels: Vec<_> = steps.iter().map(|step| step.1.clone()).collect();
    let menu = hidden_steps(&labels, room);
    let steps = steps.into_iter().enumerate();
    steps
        .map(|(at, (id, label))| PathStep {
            id,
            label,
            hidden: menu.contains(&at),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(tree: &PhoneTree) -> Vec<String> {
        tree.lines().into_iter().map(|line| line.label).collect()
    }

    /// Neyi: içeriği sonra gelen dalın ne zaman isteneceği. Niçin: istek hiç yapılmazsa dönen simge
    /// sonsuza kadar kalır, her açılışta yapılırsa yüklenen içerik boşuna yeniden istenir. Nasıl:
    /// dal açılır, içeriği verilir, kapatılıp yeniden açılır.
    /// What: when a branch whose content comes later is asked for. Why: if it were never asked for,
    /// the spinning icon would stay forever; if it were asked for on every opening, content that is
    /// already loaded would be asked for again for nothing. How: the branch is opened, its content
    /// is given, then it is closed and opened again.
    #[test]
    fn a_branch_is_asked_for_only_until_it_is_loaded() {
        let tree = PhoneTree::new(Tree::default(), vec![TreeItem::later("old", "Yedekler")]);
        assert!(tree.toggle("old"));
        assert!(tree.lines()[0].waiting);
        tree.fill(vec![TreeItem::branch(
            "old",
            "Yedekler",
            [TreeItem::leaf("one", "1.pdf")],
        )]);
        assert_eq!(labels(&tree), ["Yedekler", "1.pdf"]);
        assert!(!tree.lines()[0].waiting);
        assert!(!tree.toggle("old") && !tree.toggle("old"));
        assert_eq!(tree.lines()[1].level, 2);
    }

    /// Neyi: seçilen satırın yolu ve dar ekranda gizlenen adımlar. Niçin: telefonda uzun yol sığmaz;
    /// nereden gelindiği ve nerede olunduğu yine de görünmelidir. Nasıl: üç adımlı yol bir geniş, bir
    /// dar yere istenir.
    /// What: the path of the chosen row and the steps hidden on a narrow screen. Why: a long path does
    /// not fit on a phone; where one came from and where one is must still be seen. How: a path of
    /// three steps is asked for a wide and for a narrow room.
    #[test]
    fn a_narrow_screen_hides_the_steps_in_the_middle() {
        let file = TreeItem::leaf("file", "Fatura-1042.pdf");
        let month = TreeItem::branch("month", "Aralık", [file]);
        let items = vec![TreeItem::branch("year", "2026", [month])];
        let tree = PhoneTree::new(Tree::default(), items);
        assert!(tree.path(80.0).is_empty());
        tree.choose("file");
        let hidden = |room| -> Vec<bool> { tree.path(room).iter().map(|one| one.hidden).collect() };
        assert_eq!(hidden(80.0), [false, false, false]);
        assert_eq!(hidden(30.0), [false, true, false]);
        assert_eq!(labels(&tree), ["2026", "Aralık", "Fatura-1042.pdf"]);
    }
}
