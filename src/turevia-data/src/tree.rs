use std::collections::BTreeSet;

/// Ağacın bir satırı ve altındakiler.\
/// A row of the tree and the ones below it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeItem {
    /// Değişmeyen tek adı.\
    /// Its unique name, which never changes.
    pub id: String,
    /// Görünen adı.\
    /// Its name on the screen.
    pub label: String,
    /// Altındakiler.\
    /// The ones below it.
    pub below: Below,
}

/// Ağaç satırının altındakiler.\
/// The ones below a tree row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Below {
    /// Altında bir şey olamaz.\
    /// It can have nothing below it.
    Nothing,
    /// Dal açılınca yüklenecek.\
    /// To be loaded when the branch is opened.
    Later,
    /// Altındaki satırlar.\
    /// The rows below it.
    Items(Vec<TreeItem>),
}

impl TreeItem {
    /// Altında bir şey olmayan satır.\
    /// A row with nothing below it.
    pub fn leaf(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            below: Below::Nothing,
        }
    }

    /// Altında satırlar olan dal.\
    /// A branch with rows below it.
    pub fn branch(
        id: impl Into<String>,
        label: impl Into<String>,
        items: impl IntoIterator<Item = Self>,
    ) -> Self {
        Self {
            below: Below::Items(items.into_iter().collect()),
            ..Self::leaf(id, label)
        }
    }

    /// İçeriği, açılınca yüklenecek dal.\
    /// A branch whose content is loaded when it is opened.
    pub fn later(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            below: Below::Later,
            ..Self::leaf(id, label)
        }
    }

    /// Açılıp kapanan bir dal mı?\
    /// Is it a branch that opens and closes?
    #[must_use]
    pub fn is_branch(&self) -> bool {
        self.below != Below::Nothing
    }
}

/// Ağacın görünen bir satırı.\
/// A visible row of the tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TreeRow<'a> {
    /// Satırın kendisi.\
    /// The row itself.
    pub item: &'a TreeItem,
    /// Derinliği, 1'den başlar.\
    /// Its depth, starting from 1.
    pub level: usize,
    /// Kardeşleri arasındaki yeri, 1'den başlar.\
    /// Its place among its siblings, starting from 1.
    pub place: usize,
    /// Kendisiyle birlikte kardeşlerinin sayısı.\
    /// The number of its siblings together with itself.
    pub count: usize,
}

/// Ağaçta basılan gezinme tuşu. Sağdan sola dilde sağ ok `Out`, sol ok `In` olur.\
/// The walking key pressed in the tree. In a right-to-left language the right arrow is `Out` and
/// the left arrow is `In`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TreeKey {
    /// Üst satır.\
    /// The row above.
    Up,
    /// Alt satır.\
    /// The row below.
    Down,
    /// Dalı açar, açıksa içine girer.\
    /// Opens the branch, or goes into it if it is open.
    In,
    /// Dalı kapatır, kapalıysa üst dala çıkar.\
    /// Closes the branch, or goes to the branch above if it is closed.
    Out,
    /// İlk satır.\
    /// The first row.
    First,
    /// Görünen son satır.\
    /// The last visible row.
    Last,
}

/// Ağacın açık dalları, odaktaki ve seçili satırı. Satırlar uygulamadadır.\
/// The open branches, the focused and the chosen row of the tree. The rows are in the app.
///
/// ```
/// use turevia_data::{Tree, TreeItem, path};
///
/// let items = [TreeItem::branch("2026", "2026", [TreeItem::leaf("bill", "bill.pdf")])];
/// let mut tree = Tree::default();
/// assert_eq!(tree.rows(&items).len(), 1);
///
/// tree.toggle("2026", &items);
/// assert_eq!(tree.rows(&items).len(), 2);
///
/// let steps = path(&items, "bill").unwrap();
/// assert_eq!(steps[0].label, "2026");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Tree {
    open: BTreeSet<String>,
    focus: Option<String>,
    chosen: Option<String>,
}

impl Tree {
    /// Verilen dalları açık ağaç.\
    /// A tree whose given branches are open.
    #[must_use]
    pub fn opened<Id: Into<String>>(open: impl IntoIterator<Item = Id>) -> Self {
        Self {
            open: open.into_iter().map(Into::into).collect(),
            ..Self::default()
        }
    }

    /// Dal açık mı?\
    /// Is the branch open?
    #[must_use]
    pub fn is_open(&self, id: &str) -> bool {
        self.open.contains(id)
    }

    /// Dalı açar veya kapatır. Odak kapanan dalın içindeyse dala geçer.\
    /// Opens or closes a branch. If the focus is inside the closed branch, it moves to the branch.
    pub fn toggle(&mut self, id: &str, items: &[TreeItem]) {
        if self.open.remove(id) {
            let rows = self.rows(items);
            let seen = |focus: &String| rows.iter().any(|row| row.item.id == *focus);
            if !self.focus.as_ref().is_some_and(seen) {
                self.focus = Some(id.to_owned());
            }
        } else {
            self.open.insert(id.to_owned());
        }
    }

    /// Seçili satır.\
    /// The chosen row.
    #[must_use]
    pub fn chosen(&self) -> Option<&str> {
        self.chosen.as_deref()
    }

    /// Satırı seçer, odağı ona verir ve üstündeki dalları açar.\
    /// Chooses a row, gives it the focus and opens the branches above it.
    pub fn choose(&mut self, id: &str, items: &[TreeItem]) {
        let Some((_, above)) = path(items, id).and_then(|path| path.split_last().map(own)) else {
            return;
        };
        self.open.extend(above);
        self.focus = Some(id.to_owned());
        self.chosen = Some(id.to_owned());
    }

    /// Tab ile gelinince odağı alacak satır: son gezilen, yoksa seçili, o da yoksa ilk satır.\
    /// The row that takes the focus on Tab: the last one walked to, or the chosen one, or the
    /// first row.
    #[must_use]
    pub fn focus<'a>(&self, items: &'a [TreeItem]) -> Option<&'a str> {
        let rows = self.rows(items);
        let find = |id: &Option<String>| {
            let id = id.as_ref()?;
            rows.iter().find(|row| row.item.id == *id)
        };
        let found = find(&self.focus).or_else(|| find(&self.chosen));
        found.or(rows.first()).map(|row| row.item.id.as_str())
    }

    /// Gezinme tuşunu uygular.\
    /// Applies a walking key.
    pub fn press(&mut self, key: TreeKey, items: &[TreeItem]) {
        let rows = self.rows(items);
        let focus = self.focus(items);
        let Some(at) = rows
            .iter()
            .position(|row| Some(row.item.id.as_str()) == focus)
        else {
            return;
        };
        let row = rows[at];
        let open = row.item.is_branch() && self.is_open(&row.item.id);
        let next = match key {
            TreeKey::Up => at.checked_sub(1),
            TreeKey::Down => Some(at + 1),
            TreeKey::First => Some(0),
            TreeKey::Last => rows.len().checked_sub(1),
            TreeKey::In if row.item.is_branch() && !open => {
                self.open.insert(row.item.id.clone());
                None
            }
            // Açık dalın altındaki ilk satır, boşsa kardeşidir; ona geçilmez.
            // The row after an open branch is its first child, or a sibling if it is empty; the
            // focus does not go to a sibling.
            TreeKey::In => Some(at + 1).filter(|next| {
                let below = rows.get(*next);
                below.is_some_and(|below| below.level > row.level)
            }),
            TreeKey::Out if open => {
                self.open.remove(&row.item.id);
                None
            }
            TreeKey::Out => rows[..at].iter().rposition(|above| above.level < row.level),
        };
        let next = next.and_then(|next| rows.get(next)).unwrap_or(&row);
        self.focus = Some(next.item.id.clone());
    }

    /// Görünen satırlar, yukarıdan aşağıya.\
    /// The visible rows, from top to bottom.
    #[must_use]
    pub fn rows<'a>(&self, items: &'a [TreeItem]) -> Vec<TreeRow<'a>> {
        let mut rows = Vec::new();
        self.collect(items, 1, &mut rows);
        rows
    }

    fn collect<'a>(&self, items: &'a [TreeItem], level: usize, rows: &mut Vec<TreeRow<'a>>) {
        for (at, item) in items.iter().enumerate() {
            rows.push(TreeRow {
                item,
                level,
                place: at + 1,
                count: items.len(),
            });
            if let Below::Items(below) = &item.below
                && self.is_open(&item.id)
            {
                self.collect(below, level + 1, rows);
            }
        }
    }
}

fn own<'a>((last, above): (&&'a TreeItem, &[&'a TreeItem])) -> (&'a TreeItem, Vec<String>) {
    (*last, above.iter().map(|item| item.id.clone()).collect())
}

/// Kökten satıra kadar olan satırlar; konum yolunun adımlarıdır.\
/// The rows from the root to the row; they are the steps of the path bar.
#[must_use]
pub fn path<'a>(items: &'a [TreeItem], id: &str) -> Option<Vec<&'a TreeItem>> {
    items.iter().find_map(|item| {
        if item.id == id {
            return Some(vec![item]);
        }
        let Below::Items(below) = &item.below else {
            return None;
        };
        let mut found = path(below, id)?;
        found.insert(0, item);
        Some(found)
    })
}

/// Konum yolunun, `room` harflik yere sığması için menüye giren ortadaki adımları. İlk ve son adım
/// hep görünür.\
/// The middle steps of a path bar that go into the menu so that it fits into `room` letters. The
/// first and the last step are always seen.
#[must_use]
pub fn hidden_steps(labels: &[String], room: f64) -> std::ops::Range<usize> {
    // Adımın iki yanındaki boşluk ve ok, dört harf kadar yer tutar.
    // The space on both sides of a step and its arrow take the room of four letters.
    const AROUND: usize = 4;
    let size = |label: &String| label.chars().count() + AROUND;
    let mut needed: usize = labels.iter().map(size).sum();
    if labels.len() < 3 || needed as f64 <= room {
        return 0..0;
    }
    needed += AROUND + 1;
    let mut end = 1;
    while end < labels.len() - 1 && needed as f64 > room {
        needed -= size(&labels[end]);
        end += 1;
    }
    1..end
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files() -> Vec<TreeItem> {
        let december = [TreeItem::leaf("a", "a.pdf"), TreeItem::leaf("b", "b.pdf")];
        vec![
            TreeItem::branch(
                "archive",
                "archive",
                [
                    TreeItem::branch("november", "november", []),
                    TreeItem::branch("december", "december", december),
                ],
            ),
            TreeItem::later("backup", "backup"),
        ]
    }

    fn seen(tree: &Tree, items: &[TreeItem]) -> Vec<String> {
        let rows = tree.rows(items);
        rows.iter().map(|row| row.item.id.clone()).collect()
    }

    /// Neyi: ağacın oklarla açılması, kapanması ve gezilmesi. Niçin: fare kullanmayan alt dallara
    /// ancak böyle ulaşır. Nasıl: tuşlar art arda basılır, her adımda odaktaki satır okunur.
    /// What: the arrows open, close and walk the tree. Why: it is the only way to the lower
    /// branches without a mouse. How: keys are pressed one after another and the row in focus is
    /// read at every step.
    #[test]
    fn arrows_open_close_and_walk() {
        let items = files();
        let mut tree = Tree::default();
        let mut press = |keys: &[TreeKey]| {
            for key in keys {
                tree.press(*key, &items);
            }
            tree.focus(&items).unwrap().to_owned()
        };
        assert_eq!(press(&[TreeKey::In]), "archive");
        assert_eq!(press(&[TreeKey::In]), "november");
        assert_eq!(press(&[TreeKey::In, TreeKey::In]), "november");
        assert_eq!(press(&[TreeKey::Down, TreeKey::In, TreeKey::In]), "a");
        assert_eq!(press(&[TreeKey::Out]), "december");
        assert_eq!(press(&[TreeKey::Last]), "backup");
        assert_eq!(press(&[TreeKey::Down]), "backup");
        assert_eq!(press(&[TreeKey::First, TreeKey::Out]), "archive");
        assert_eq!(seen(&tree, &items), ["archive", "backup"]);
    }

    /// Neyi: seçilen satırın üstündeki dalların açılması. Niçin: kapalı dalın içindeki seçim
    /// ekranda görünmez. Nasıl: derindeki satır seçilir, üstü kapatılır ve olmayan bir satır
    /// seçilmek istenir.
    /// What: choosing a row opens the branches above it. Why: a choice inside a closed branch is
    /// not seen. How: a deep row is chosen, the branch above is closed, and a row that does not
    /// exist is asked for.
    #[test]
    fn choosing_opens_the_branches_above() {
        let items = files();
        let mut tree = Tree::default();
        tree.choose("b", &items);
        assert_eq!(tree.chosen(), Some("b"));
        assert_eq!(tree.rows(&items)[4].level, 3);
        tree.toggle("archive", &items);
        assert_eq!(tree.focus(&items), Some("archive"));
        tree.choose("nowhere", &items);
        assert_eq!(tree.chosen(), Some("b"));
        let steps = path(&items, "b").unwrap();
        assert_eq!(steps.len(), 3);
    }

    /// Neyi: sığmayan konum yolunun ortasının gizlenmesi. Niçin: kullanıcı en çok başlangıcı ve
    /// bulunduğu yeri arar. Nasıl: aynı yol geniş, dar ve çok dar yerde denenir.
    /// What: the middle of a path that does not fit is hidden. Why: the user looks mostly for the
    /// start and for the present place. How: the same path is tried in a wide, a narrow and a very
    /// narrow place.
    #[test]
    fn the_middle_of_a_long_path_is_hidden() {
        let labels = ["archive", "2026", "december", "invoices", "a.pdf"].map(str::to_owned);
        assert_eq!(hidden_steps(&labels, 80.0), 0..0);
        assert_eq!(hidden_steps(&labels, 45.0), 1..3);
        assert_eq!(hidden_steps(&labels, 5.0), 1..4);
        assert_eq!(hidden_steps(&labels[..2], 5.0), 0..0);
    }
}
