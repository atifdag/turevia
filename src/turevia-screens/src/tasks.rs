//! Kartları sütunlar arasında taşınan iş panosu.
//! The task board whose cards move between columns.

/// Panonun sütunu.
/// A column of the board.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TaskColumn {
    /// Değişmeyen kısa adı.
    /// Its short name that never changes.
    pub id: String,
    /// Kartların kısa adları, yukarıdan aşağıya.
    /// The short names of the cards, from top to bottom.
    pub cards: Vec<String>,
}

/// Kartın klavyeyle bir adımı.
/// One step of a card with the keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskStep {
    /// Yukarı.
    /// Up.
    Up,
    /// Aşağı.
    /// Down.
    Down,
    /// Önceki sütun.
    /// The previous column.
    Back,
    /// Sonraki sütun.
    /// The next column.
    Forward,
}

/// Kartların sütunu ve sırası.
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
    /// Sütunları ve kartlarıyla kurar.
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

    /// Sütunlar.
    /// The columns.
    #[must_use]
    pub fn columns(&self) -> &[TaskColumn] {
        &self.columns
    }

    /// Kartın sütunu ve o sütundaki sırası.
    /// The column of the card and its place in that column.
    #[must_use]
    pub fn place(&self, card: &str) -> Option<(usize, usize)> {
        self.columns.iter().enumerate().find_map(|(at, column)| {
            let row = column.cards.iter().position(|one| one == card)?;
            Some((at, row))
        })
    }

    /// Kartı sütunun verilen sırasına koyar; yer değiştiyse `true`. Bilinmeyen ad bir şey yapmaz.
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

    /// Kartı bir adım taşır; yer değiştiyse `true`. Komşu sütunda aynı sıraya, yoksa sona gider.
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
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
