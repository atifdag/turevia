//! İki liste arasında taşıma ve seçilenleri sıralama.\
//! Moving between two lists and ordering the chosen ones.

/// Verilenleri `before` satırının önüne, o yoksa sona yerleştirir.\
/// Places the given ones before the row `before`, or at the end if there is none.
#[must_use]
pub fn place(now: Vec<String>, ids: &[String], before: Option<&str>) -> Vec<String> {
    // Kendi üstüne bırakılan yerinde kalır.
    // One dropped on itself stays where it is.
    if before.is_some_and(|before| ids.iter().any(|id| id == before)) {
        return now;
    }
    let mut next: Vec<String> = now.into_iter().filter(|id| !ids.contains(id)).collect();
    let at = before.and_then(|before| next.iter().position(|id| id == before));
    let at = at.unwrap_or(next.len());
    next.splice(at..at, ids.iter().cloned());
    next
}

/// İşaretlileri bir sıra yukarı veya aşağı taşır; uçtakiler ve arkalarındakiler yerinde kalır.\
/// Moves the marked ones one place up or down; the ones at the end and those behind them stay.
#[must_use]
pub fn move_marked(mut all: Vec<String>, marked: &[String], up: bool) -> Vec<String> {
    let count = all.len();
    for step in 1..count {
        let (at, to) = if up {
            (step, step - 1)
        } else {
            (count - 1 - step, count - step)
        };
        if marked.contains(&all[at]) && !marked.contains(&all[to]) {
            all.swap(at, to);
        }
    }
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(text: &str) -> Vec<String> {
        text.split(' ').map(str::to_owned).collect()
    }

    /// Yukarı ve aşağı düğmesi uçtaki satırları birbirine karıştırmamalı. Başta, ortada ve sonda
    /// işaretli satırlar iki yöne taşınır.
    /// The up and down buttons must not mix up the rows at the ends. Rows marked at the start, in
    /// the middle and at the end are moved both ways.
    #[test]
    fn marked_rows_move_together_and_stop_at_the_ends() {
        assert_eq!(
            move_marked(list("a b c d"), &list("c d"), true),
            list("a c d b")
        );
        assert_eq!(
            move_marked(list("a c d b"), &list("a c"), true),
            list("a c d b")
        );
        assert_eq!(
            move_marked(list("a b c d"), &list("a c"), false),
            list("b a d c")
        );
        assert_eq!(
            move_marked(list("a b c d"), &list("d"), false),
            list("a b c d")
        );
    }

    /// Sürüklenen satır bırakıldığı yere girmeli, kendi üstüne bırakılan kaybolmamalı. Listeden,
    /// öteki listeden, boş yere ve kendi üstüne bırakma sınanır.
    /// A dragged row must land where it is dropped, and one dropped on itself must not be lost.
    /// Drops from the same list, from the other list, on an empty place and on itself are tried.
    #[test]
    fn dropped_rows_go_before_the_row_under_them() {
        assert_eq!(place(list("a b c"), &list("c"), Some("a")), list("c a b"));
        assert_eq!(place(list("a b"), &list("x y"), Some("b")), list("a x y b"));
        assert_eq!(place(list("a b"), &list("a"), None), list("b a"));
        assert_eq!(place(list("a b"), &list("a"), Some("a")), list("a b"));
    }
}
