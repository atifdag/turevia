//! İş panosunu telefonun ekranına açar.
//! Opens the task board to the phone's screen.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use turevia_locale::{Locale, fill};
use turevia_messages::Words;
use turevia_screens::{TaskBoard, TaskCard, TaskStep};

use crate::chart::number;
use crate::people::{counted, told};
use crate::{Language, PhonePerson, PhoneTag, StateMark};

/// Panonun görünen bir sütunu.
/// A column of the board that is seen.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BoardColumn {
    /// Kısa adı.
    /// The short name.
    pub id: String,
    /// Başlığı.
    /// Its title.
    pub title: String,
    /// Kartları, yukarıdan aşağıya.
    /// Its cards, from top to bottom.
    pub cards: Vec<BoardCard>,
}

/// Görünen bir kart.
/// A card that is seen.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BoardCard {
    /// Kısa adı.
    /// The short name.
    pub id: String,
    /// Başlığı.
    /// Its title.
    pub title: String,
    /// Kullanıcının gördüğü numarası.
    /// The number the user sees.
    pub code: Option<String>,
    /// Önceliği.
    /// Its priority.
    pub priority: Option<StateMark>,
    /// Etiketleri.
    /// Its labels.
    pub tags: Vec<PhoneTag>,
    /// Üstlenen kişiler.
    /// The people who took it on.
    pub people: Vec<PhonePerson>,
    /// Bitiş günü.
    /// The day it is due.
    pub due: Option<String>,
    /// Biten adımların ve hepsinin sayısı, örneğin `2/4`.
    /// The number of the finished steps and of all of them, for example `2/4`.
    pub steps: Option<String>,
    /// Bütün adımlar bitti mi?
    /// Are all the steps finished?
    pub complete: bool,
    /// Yorum sayısı; yoksa boştur.
    /// The number of comments; nothing if there are none.
    pub comments: Option<String>,
    /// Ekran okuyucunun okuduğu.
    /// What the screen reader reads.
    pub told: String,
}

/// Kartın bir adımlık taşınması.
/// Moving a card by one step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BoardStep {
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

impl From<BoardStep> for TaskStep {
    fn from(step: BoardStep) -> Self {
        match step {
            BoardStep::Up => Self::Up,
            BoardStep::Down => Self::Down,
            BoardStep::Back => Self::Back,
            BoardStep::Forward => Self::Forward,
        }
    }
}

#[derive(Debug, Default)]
struct State {
    board: TaskBoard,
    titles: HashMap<String, String>,
    cards: HashMap<String, TaskCard>,
    people: Vec<String>,
}

impl State {
    /// Süzgece uyan kartların panosu.
    /// The board of the cards that pass the filter.
    fn shown(&self) -> TaskBoard {
        self.board.only(|id| {
            let card = self.cards.get(id);
            card.is_some_and(|card| {
                let mut own = card.people.iter();
                self.people.is_empty() || own.any(|person| self.people.contains(&person.name))
            })
        })
    }

    fn card(&self, id: &str, locale: &Locale) -> Option<BoardCard> {
        let own = self.cards.get(id)?;
        let words = Words::of(locale);
        let priority = own.priority;
        let due = own.due.map(|due| locale.dates.format(due));
        let steps = own.steps.map(|(done, all)| {
            let values = [
                ("done", i64::from(done).into()),
                ("all", i64::from(all).into()),
            ];
            fill(words.steps_done, locale, &values)
        });
        let comments = usize::try_from(own.comments).unwrap_or(usize::MAX);
        let names = own.people.iter().map(|person| person.name.clone());
        let tags = own.tags.iter().map(|tag| tag.label.clone());
        let mut parts = vec![own.title.clone(), own.code.clone().unwrap_or_default()];
        parts.extend(priority.map(|one| one.name(words).to_owned()));
        parts.extend(tags.chain(names));
        parts.extend(due.iter().cloned().chain(steps));
        if comments > 0 {
            parts.push(counted(words.comment_count, locale, comments));
        }
        Some(BoardCard {
            id: id.to_owned(),
            title: own.title.clone(),
            code: own.code.clone(),
            priority: priority.map(|one| StateMark::new(one.name(words), one.tone())),
            tags: own.tags.iter().map(Into::into).collect(),
            people: own.people.iter().map(Into::into).collect(),
            due,
            steps: own.steps.map(|(done, all)| format!("{done}/{all}")),
            complete: own.steps.is_some_and(|(done, all)| done == all),
            comments: (comments > 0).then(|| comments.to_string()),
            told: told(parts),
        })
    }

    /// Görünen panodaki taşımayı asıl panoya işler.
    /// Carries a move on the seen board over to the real one.
    fn change(&mut self, card: &str, act: impl FnOnce(&mut TaskBoard) -> bool) -> bool {
        let mut shown = self.shown();
        act(&mut shown) && self.board.follow(&shown, card)
    }
}

/// Telefondaki iş panosu: sütunları, kartları ve kişilere göre süzgeci. Uygulamanın Rust bölümü
/// kurar, ekran çizer.
/// The task board on the phone: its columns, its cards and its filter by people. The Rust part of the
/// app builds it and the screen draws it.
#[derive(Debug, uniffi::Object)]
pub struct PhoneBoard {
    inner: Mutex<State>,
}

impl PhoneBoard {
    /// Sütun başlıkları ve kartlarla pano kurar.
    /// Builds a board with the titles of the columns and the cards.
    pub fn new(
        board: TaskBoard,
        titles: impl IntoIterator<Item = (String, String)>,
        cards: impl IntoIterator<Item = (String, TaskCard)>,
    ) -> Self {
        let own = Self {
            inner: Mutex::new(State {
                board,
                ..State::default()
            }),
        };
        own.fill(titles, cards);
        own
    }

    /// Başlıkları ve kartları değiştirir; kartların yeri aynı kalır.
    /// Changes the titles and the cards; the places of the cards stay the same.
    pub fn fill(
        &self,
        titles: impl IntoIterator<Item = (String, String)>,
        cards: impl IntoIterator<Item = (String, TaskCard)>,
    ) {
        let mut state = self.lock();
        state.titles = titles.into_iter().collect();
        state.cards = cards.into_iter().collect();
    }

    /// Rust'ta kartların yerine ve kartlara doğrudan ulaşır.
    /// Reaches the places of the cards and the cards directly in Rust.
    pub fn with<T>(
        &self,
        act: impl FnOnce(&mut TaskBoard, &mut HashMap<String, TaskCard>) -> T,
    ) -> T {
        let state = &mut *self.lock();
        act(&mut state.board, &mut state.cards)
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[uniffi::export]
impl PhoneBoard {
    /// Sütunlar ve görünen kartları.
    /// The columns and their cards that are seen.
    pub fn columns(&self, language: &Language) -> Vec<BoardColumn> {
        let (state, locale) = (self.lock(), language.locale());
        let shown = state.shown();
        let columns = shown.columns().iter().map(|column| BoardColumn {
            id: column.id.clone(),
            title: state.titles.get(&column.id).cloned().unwrap_or_default(),
            cards: column
                .cards
                .iter()
                .filter_map(|id| state.card(id, &locale))
                .collect(),
        });
        columns.collect()
    }

    /// Yalnız bu kişilerin kartlarını gösterir; kimse verilmezse hepsini.
    /// Shows only the cards of these people; all of them if nobody is given.
    pub fn show_people(&self, people: Vec<String>) {
        self.lock().people = people;
    }

    /// Kartları süzen kişiler.
    /// The people the cards are filtered by.
    pub fn shown_people(&self) -> Vec<String> {
        self.lock().people.clone()
    }

    /// Kartı sütunun görünen kartları arasında verilen sıraya koyar; yer değiştiyse `true`.
    /// Puts the card at the given place among the seen cards of the column; `true` if it moved.
    pub fn move_to(&self, card: &str, column: &str, at: i32) -> bool {
        let at = usize::try_from(at).unwrap_or(0);
        self.lock()
            .change(card, |board| board.move_to(card, column, at))
    }

    /// Kartı bir adım taşır; yer değiştiyse `true`.
    /// Moves the card one step; `true` if it moved.
    pub fn step(&self, card: &str, step: BoardStep) -> bool {
        self.lock()
            .change(card, |board| board.step(card, step.into()))
    }

    /// Kartın görünen yeri, ekran okuyucu için: “Sürüyor, 2 / 3”.
    /// The seen place of the card, for the screen reader: “In progress, 2 / 3”.
    pub fn place_text(&self, card: &str) -> String {
        let state = self.lock();
        let shown = state.shown();
        let Some((column, row)) = shown.place(card) else {
            return String::new();
        };
        let column = &shown.columns()[column];
        let title = state.titles.get(&column.id).cloned().unwrap_or_default();
        let count = number(column.cards.len());
        format!("{title}, {} / {count}", number(row + 1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(title: &str, person: &str) -> (String, TaskCard) {
        let card = TaskCard {
            title: title.to_uppercase(),
            people: vec![person.into()],
            steps: Some((1, 4)),
            comments: 2,
            ..TaskCard::default()
        };
        (title.to_owned(), card)
    }

    /// Neyi: süzülmüş panoda yapılan taşımanın bütün panoya işlenmesi. Niçin: süzgeç kalkınca kart
    /// başka yerde çıkarsa kullanıcı onu kaybeder. Nasıl: bir kişinin kartları gösterilir, kart
    /// taşınır ve süzgeç kaldırılıp sıraya bakılır.
    /// What: a move on the filtered board is carried over to the whole board. Why: if the card came up
    /// somewhere else when the filter is removed, the user would lose it. How: the cards of one person
    /// are shown, a card is moved, and the order is looked at after the filter is removed.
    #[test]
    fn a_move_on_the_filtered_board_reaches_the_whole_board() {
        let board = TaskBoard::new([("todo", vec!["a", "b"]), ("done", vec!["c", "d"])]);
        let titles = [("todo", "Yapılacak"), ("done", "Bitti")];
        let titles = titles.map(|(id, title)| (id.to_owned(), title.to_owned()));
        let cards = [
            card("a", "Ada"),
            card("b", "Omar"),
            card("c", "Omar"),
            card("d", "Ada"),
        ];
        let board = PhoneBoard::new(board, titles, cards);
        let turkish = crate::choose_language("tr");
        let ids = || -> Vec<Vec<String>> {
            let columns = board.columns(&turkish).into_iter();
            let ids = |one: BoardColumn| one.cards.into_iter().map(|card| card.id).collect();
            columns.map(ids).collect()
        };
        board.show_people(vec!["Ada".to_owned()]);
        assert_eq!(ids(), [["a"], ["d"]]);
        assert!(board.step("a", BoardStep::Forward));
        assert_eq!(board.place_text("a"), "Bitti, 1 / 2");
        assert!(!board.move_to("b", "done", 0));
        board.show_people(Vec::new());
        assert_eq!(ids(), [vec!["b"], vec!["c", "a", "d"]]);
        let told = &board.columns(&turkish)[0].cards[0].told;
        assert_eq!(told, "B, Omar, Yapılanlar: 1/4, Yorum: 2");
    }
}
