//! Kartları sütunlar arasında taşınan iş panosu.\
//! The task board whose cards move between columns.

use turevia_locale::Date;
use turevia_messages::Words;
use turevia_theme::Tone;

use crate::{Person, Tag};

/// Panonun sütunu.\
/// A column of the board.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TaskColumn {
    /// Değişmeyen kısa adı.\
    /// Its short name that never changes.
    pub id: String,
    /// Kartların kısa adları, yukarıdan aşağıya.\
    /// The short names of the cards, from top to bottom.
    pub cards: Vec<String>,
}

/// İşin önceliği, düşükten yükseğe sıralı.\
/// The priority of a task, ordered from low to high.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Priority {
    /// Düşük.\
    /// Low.
    Low,
    /// Orta.\
    /// Normal.
    Normal,
    /// Yüksek.\
    /// High.
    High,
    /// Acil.\
    /// Urgent.
    Urgent,
}

impl Priority {
    /// Hepsi, düşükten yükseğe.\
    /// All of them, from low to high.
    pub const ALL: [Self; 4] = [Self::Low, Self::Normal, Self::High, Self::Urgent];

    /// Değişmeyen kısa adı.\
    /// Its short name that never changes.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Normal => "normal",
            Self::High => "high",
            Self::Urgent => "urgent",
        }
    }

    /// Kullanıcının gördüğü adı.\
    /// The name the user sees.
    #[must_use]
    pub const fn name(self, words: &Words) -> &'static str {
        match self {
            Self::Low => words.priority_low,
            Self::Normal => words.priority_normal,
            Self::High => words.priority_high,
            Self::Urgent => words.priority_urgent,
        }
    }

    /// Noktasının rengi.\
    /// The color of its dot.
    #[must_use]
    pub const fn tone(self) -> Tone {
        match self {
            Self::Low => Tone::Success,
            Self::Normal => Tone::Info,
            Self::High => Tone::Warning,
            Self::Urgent => Tone::Danger,
        }
    }
}

/// İş kartında yazanlar.\
/// What is written on a task card.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TaskCard {
    /// Başlığı.\
    /// Its title.
    pub title: String,
    /// Etiketleri.\
    /// Its labels.
    pub tags: Vec<Tag>,
    /// Bitiş günü.\
    /// The day it is due.
    pub due: Option<Date>,
    /// Üstlenen kişiler.\
    /// The people who took it on.
    pub people: Vec<Person>,
    /// Kullanıcının gördüğü numarası, örneğin `İŞ-104`.\
    /// The number the user sees, for example `TASK-104`.
    pub code: Option<String>,
    /// Önceliği.\
    /// Its priority.
    pub priority: Option<Priority>,
    /// İşin adımlarından bitenlerin ve hepsinin sayısı.\
    /// The number of the finished steps of the task and of all of them.
    pub steps: Option<(u32, u32)>,
    /// Yorumların sayısı.\
    /// The number of comments.
    pub comments: u32,
}

/// Kartın klavyeyle bir adımı.\
/// One step of a card with the keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskStep {
    /// Yukarı.\
    /// Up.
    Up,
    /// Aşağı.\
    /// Down.
    Down,
    /// Önceki sütun.\
    /// The previous column.
    Back,
    /// Sonraki sütun.\
    /// The next column.
    Forward,
}

/// Kartların sütunu ve sırası.\
/// The columns and the order of the cards.
///
/// ```
/// use turevia_screens::{TaskBoard, TaskStep};
///
/// let mut board = TaskBoard::new([("todo", vec!["backup", "contract"]), ("doing", vec!["setup"])]);
/// board.step("contract", TaskStep::Forward);
/// assert_eq!(board.place("contract"), Some((1, 1)));
/// board.move_to("backup", "doing", 0);
/// assert_eq!(board.columns()[1].cards, ["backup", "setup", "contract"]);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TaskBoard {
    columns: Vec<TaskColumn>,
}

impl TaskBoard {
    /// Sütunları ve kartlarıyla kurar.\
    /// Builds it with its columns and their cards.
    pub fn new<I: Into<String>, C: Into<String>>(
        columns: impl IntoIterator<Item = (I, Vec<C>)>,
    ) -> Self {
        let column = |(id, cards): (I, Vec<C>)| TaskColumn {
            id: id.into(),
            cards: cards.into_iter().map(Into::into).collect(),
        };
        Self {
            columns: columns.into_iter().map(column).collect(),
        }
    }

    /// Sütunlar.\
    /// The columns.
    #[must_use]
    pub fn columns(&self) -> &[TaskColumn] {
        &self.columns
    }

    /// Kartın sütunu ve o sütundaki sırası.\
    /// The column of the card and its place in that column.
    #[must_use]
    pub fn place(&self, card: &str) -> Option<(usize, usize)> {
        self.columns.iter().enumerate().find_map(|(at, column)| {
            let row = column.cards.iter().position(|one| one == card)?;
            Some((at, row))
        })
    }

    /// Kartı sütunun verilen sırasına koyar; yer değiştiyse `true`. Bilinmeyen ad bir şey yapmaz.\
    /// Puts the card at the given place of the column; `true` if it moved. An unknown name does
    /// nothing.
    pub fn move_to(&mut self, card: &str, column: &str, at: usize) -> bool {
        let to = self.columns.iter().position(|one| one.id == column);
        let (Some((from, row)), Some(to)) = (self.place(card), to) else {
            return false;
        };
        let own = self.columns[from].cards.remove(row);
        let at = at.min(self.columns[to].cards.len());
        self.columns[to].cards.insert(at, own);
        (from, row) != (to, at)
    }

    /// Sütunun başına yeni kart koyar. Kart panodaysa veya sütun yoksa bir şey yapmaz.\
    /// Puts a new card at the top of the column. Does nothing if the card is already on the board or
    /// there is no such column.
    pub fn add(&mut self, card: &str, column: &str) {
        let is_new = self.place(card).is_none();
        let column = self.columns.iter_mut().find(|one| one.id == column);
        if let Some(column) = column.filter(|_| is_new) {
            column.cards.insert(0, card.to_owned());
        }
    }

    /// Kartı panodan kaldırır.\
    /// Takes the card off the board.
    pub fn remove(&mut self, card: &str) {
        for column in &mut self.columns {
            column.cards.retain(|one| one != card);
        }
    }

    /// Yalnız verilen koşula uyan kartların panosu; sütunların hepsi kalır.\
    /// The board of only the cards that meet the condition; all columns stay.
    #[must_use]
    pub fn only(&self, keep: impl Fn(&str) -> bool) -> Self {
        let mut shown = self.clone();
        for column in &mut shown.columns {
            column.cards.retain(|card| keep(card));
        }
        shown
    }

    /// Süzülmüş panoda yeri değişen kartı bu panoda da taşır; yer değiştiyse `true`. Kart, orada
    /// altında duran kartın önüne, altında kart yoksa üstündekinin arkasına girer.\
    /// Moves a card that moved in the filtered board in this board too; `true` if it moved. The
    /// card goes before the card below it there, or after the one above it if there is none below.
    ///
    /// ```
    /// use turevia_screens::{TaskBoard, TaskStep};
    ///
    /// let mut board = TaskBoard::new([("todo", vec!["1", "hidden", "2"]), ("done", vec!["3"])]);
    /// let mut shown = board.only(|card| card != "hidden");
    /// shown.step("2", TaskStep::Up);
    /// board.follow(&shown, "2");
    /// assert_eq!(board.columns()[0].cards, ["2", "1", "hidden"]);
    /// ```
    pub fn follow(&mut self, shown: &Self, card: &str) -> bool {
        let (Some((to, row)), Some((from, own))) = (shown.place(card), self.place(card)) else {
            return false;
        };
        let near = &shown.columns[to].cards;
        let (below, above) = (near.get(row + 1), row.checked_sub(1).map(|row| &near[row]));
        let column = shown.columns[to].id.clone();
        let Some(goal) = self.columns.iter().position(|one| one.id == column) else {
            return false;
        };
        let mut cards = self.columns[goal].cards.clone();
        if goal == from {
            cards.remove(own);
        }
        let find = |one: Option<&String>| cards.iter().position(|card| Some(card) == one);
        let at = find(below)
            .or_else(|| find(above).map(|at| at + 1))
            .unwrap_or(cards.len());
        self.move_to(card, &column, at)
    }

    /// Kartı bir adım taşır; yer değiştiyse `true`. Komşu sütunda aynı sıraya, yoksa sona gider.\
    /// Moves the card one step; `true` if it moved. In the neighbor column it goes to the same
    /// place, or to the end if there is none.
    pub fn step(&mut self, card: &str, step: TaskStep) -> bool {
        let Some((column, row)) = self.place(card) else {
            return false;
        };
        let to = match step {
            TaskStep::Up => (Some(column), row.checked_sub(1)),
            TaskStep::Down => (Some(column), Some(row + 1)),
            TaskStep::Back => (column.checked_sub(1), Some(row)),
            TaskStep::Forward => (Some(column + 1), Some(row)),
        };
        let (Some(column), Some(row)) = to else {
            return false;
        };
        let Some(id) = self.columns.get(column).map(|one| one.id.clone()) else {
            return false;
        };
        self.move_to(card, &id, row)
    }

    /// Okun gösterdiği komşu kart.\
    /// The neighbor card the arrow points to.
    #[must_use]
    pub fn neighbor(&self, card: &str, step: TaskStep) -> Option<&str> {
        let (column, row) = self.place(card)?;
        let columns = &self.columns;
        let (column, row) = match step {
            TaskStep::Up => (column, row.checked_sub(1)?),
            TaskStep::Down => (column, row + 1),
            // Boş sütunlar atlanır.
            // Empty columns are skipped.
            TaskStep::Back => {
                let next = (0..column)
                    .rev()
                    .find(|at| !columns[*at].cards.is_empty())?;
                (next, row.min(columns[next].cards.len() - 1))
            }
            TaskStep::Forward => {
                let next = (column + 1..columns.len()).find(|at| !columns[*at].cards.is_empty())?;
                (next, row.min(columns[next].cards.len() - 1))
            }
        };
        columns[column].cards.get(row).map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Kenardaki kart taşınınca kaybolmamalı veya yanlış sütuna geçmemeli. Kart her yönde kenara
    /// itilir, olmayan kart ve sütun da denenir.
    /// A card at the edge must not be lost or go to a wrong column when moved. The card is pushed
    /// against every edge, and a missing card and column are tried too.
    #[test]
    fn card_stops_at_the_edges() {
        let mut board = TaskBoard::new([("a", vec!["1", "2"]), ("b", vec![])]);
        assert!(!board.step("1", TaskStep::Up));
        assert!(!board.step("2", TaskStep::Down));
        assert!(!board.step("1", TaskStep::Back));
        assert!(board.step("2", TaskStep::Forward));
        assert!(!board.step("2", TaskStep::Forward));
        assert_eq!(board.place("2"), Some((1, 0)));
        assert!(!board.move_to("9", "a", 0));
        assert!(!board.move_to("1", "z", 0));
        assert_eq!(board.columns()[0].cards, ["1"]);
    }

    /// Pano süzülmüşken yapılan taşıma, gizli kartların sırasını bozmamalı. Kart süzülmüş panoda
    /// taşınır, asıl panoda görünen komşusunun yanına geldiğine bakılır.
    /// A move made while the board is filtered must not disturb the order of hidden cards. A card
    /// is moved on the filtered board and seen to land beside its visible neighbor on the real one.
    #[test]
    fn card_moved_among_filtered_cards_lands_beside_its_neighbor() {
        let mut board = TaskBoard::new([("a", vec!["1", "x", "2"]), ("b", vec!["y", "3", "z"])]);
        let mut shown = board.only(|card| card.parse::<u8>().is_ok());
        assert!(shown.move_to("1", "b", 1));
        assert!(board.follow(&shown, "1"));
        assert_eq!(board.columns()[1].cards, ["y", "3", "1", "z"]);
        assert!(shown.step("1", TaskStep::Up));
        assert!(board.follow(&shown, "1"));
        assert_eq!(board.columns()[1].cards, ["y", "1", "3", "z"]);
        assert!(!board.follow(&shown, "x"));
    }

    /// Aynı kart iki kez görünürse taşınınca hangisinin geçerli olduğu bilinmez. Yeni, var olan ve
    /// sütunu olmayan kart eklenir, sonra biri silinir.
    /// If the same card is seen twice, it is unclear which one counts after a move. A new card, an
    /// existing one and one for a missing column are added, then one is removed.
    #[test]
    fn card_is_added_once_and_removed() {
        let mut board = TaskBoard::new([("a", vec!["1"])]);
        board.add("2", "a");
        board.add("1", "a");
        board.add("3", "z");
        assert_eq!(board.columns()[0].cards, ["2", "1"]);
        board.remove("1");
        assert_eq!(board.columns()[0].cards, ["2"]);
    }

    /// Süzülünce boş görünen sütuna bırakılan kart, gizli kartların önüne geçmemeli. Kart böyle bir
    /// sütuna taşınır ve asıl panoda sona geldiğine bakılır.
    /// A card dropped in a column that only looks empty because of a filter must not go before the
    /// hidden cards. The card is moved to such a column and seen to be last on the real board.
    #[test]
    fn card_goes_to_the_end_of_a_column_that_looks_empty() {
        let mut board = TaskBoard::new([("a", vec!["1"]), ("b", vec!["x"])]);
        let mut shown = board.only(|card| card == "1");
        shown.step("1", TaskStep::Forward);
        assert!(board.follow(&shown, "1"));
        assert_eq!(board.columns()[1].cards, ["x", "1"]);
    }
}
