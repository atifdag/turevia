//! Notlar.\
//! Notes.

use turevia_locale::search::find;
use turevia_messages::Words;

/// Bir not.\
/// A note.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Note {
    /// Değişmeyen kısa adı.\
    /// Its short name that never changes.
    pub id: String,
    /// Başlığı; boş olabilir.\
    /// Its title, which can be empty.
    pub title: String,
    /// Metni.\
    /// Its text.
    pub text: String,
    /// Yapılacaklar ve bitip bitmedikleri.\
    /// The things to do and whether they are done.
    pub todos: Vec<(String, bool)>,
    /// Etiketlerinin kısa adları.\
    /// The short names of its labels.
    pub labels: Vec<String>,
    /// Üstte mi durur?\
    /// Does it stay on top?
    pub pinned: bool,
    /// Arşivde mi?\
    /// Is it in the archive?
    pub archived: bool,
}

impl Note {
    /// Silinirken söylenecek adı: başlığı, yoksa ilk satırı.\
    /// The name told when it is deleted: its title, or its first line if there is none.
    #[must_use]
    pub fn name(&self, words: &Words) -> &str {
        let todo = self.todos.first().map(|todo| todo.0.as_str());
        let first = [
            self.title.as_str(),
            self.text.lines().next().unwrap_or_default(),
        ];
        let mut first = first.into_iter().chain(todo);
        let name = first.find(|one| !one.trim().is_empty());
        name.unwrap_or(words.note)
    }

    /// Yapılacaklar, her satırda biri.\
    /// The things to do, one per line.
    #[must_use]
    pub fn todo_lines(&self) -> String {
        let lines: Vec<_> = self.todos.iter().map(|todo| todo.0.as_str()).collect();
        lines.join("\n")
    }

    /// Formda yazılanları işler. Yazısı değişmeyen yapılacağın işareti kalır.\
    /// Takes what was written in the form. A thing to do whose text did not change keeps its tick.
    pub fn write(&mut self, title: &str, text: &str, todos: &str) {
        title.trim().clone_into(&mut self.title);
        text.trim().clone_into(&mut self.text);
        let before = std::mem::take(&mut self.todos);
        let done = |text: &str| before.iter().any(|todo| todo.0 == text && todo.1);
        let lines = todos.lines().map(str::trim).filter(|line| !line.is_empty());
        self.todos = lines.map(|line| (line.to_owned(), done(line))).collect();
    }
}

/// Kullanıcının nota yaptığı.\
/// What the user did to a note.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoteAct {
    /// Notu ekler veya değiştirir.\
    /// Adds or changes the note.
    Save(Note),
    /// Yapılacağı işaretler veya işaretini kaldırır: notun kısa adı ve sırası.\
    /// Ticks a thing to do or removes the tick: the short name of the note and the place.
    Tick(String, usize),
    /// Üste sabitler veya bırakır.\
    /// Pins to the top or lets go.
    Pin(String),
    /// Arşive kaldırır veya geri getirir.\
    /// Puts into the archive or brings back.
    Archive(String),
    /// Siler.\
    /// Deletes.
    Delete(String),
}

impl NoteAct {
    /// Yapılanı bellekteki notlara uygular. Yeni not başa eklenir.\
    /// Applies what was done to the notes in memory. A new note is added to the start.
    pub fn apply(self, notes: &mut Vec<Note>) {
        let place = |id: &str| notes.iter().position(|note| note.id == id);
        match self {
            Self::Save(note) => match place(&note.id) {
                Some(at) => notes[at] = note,
                None => notes.insert(0, note),
            },
            Self::Tick(id, at) => {
                let todo = place(&id).and_then(|note| notes[note].todos.get_mut(at));
                if let Some(todo) = todo {
                    todo.1 = !todo.1;
                }
            }
            Self::Pin(id) => {
                if let Some(at) = place(&id) {
                    notes[at].pinned = !notes[at].pinned;
                }
            }
            Self::Archive(id) => {
                if let Some(at) = place(&id) {
                    notes[at].archived = !notes[at].archived;
                    notes[at].pinned = false;
                }
            }
            Self::Delete(id) => notes.retain(|note| note.id != id),
        }
    }
}

/// Notların araması ve süzgeci.\
/// The search and the filter of the notes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NoteList {
    /// Aranan.\
    /// What is searched for.
    pub query: String,
    /// Yalnız bu etikettekiler; yoksa hepsi.\
    /// Only the ones with this label; all if there is none.
    pub label: Option<String>,
    /// Arşiv mi görünüyor?\
    /// Is the archive shown?
    pub archive: bool,
}

impl NoteList {
    /// Sabitlenen ve öteki notlar, verildikleri sırada.\
    /// The pinned notes and the others in the order they were given.
    #[must_use]
    pub fn found<'a>(&self, notes: &'a [Note]) -> (Vec<&'a Note>, Vec<&'a Note>) {
        let query = self.query.trim();
        let holds = |note: &&Note| {
            let mut texts = [&note.title, &note.text]
                .into_iter()
                .chain(note.todos.iter().map(|todo| &todo.0));
            note.archived == self.archive
                && self
                    .label
                    .as_ref()
                    .is_none_or(|label| note.labels.contains(label))
                && (query.is_empty() || texts.any(|text| find(text, query).is_some()))
        };
        notes.iter().filter(holds).partition(|note| note.pinned)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(id: &str) -> Note {
        Note {
            id: id.to_owned(),
            title: format!("Not {id}"),
            todos: vec![("Süt".to_owned(), false)],
            labels: vec!["home".to_owned()],
            ..Note::default()
        }
    }

    /// Arşivlenen not sabitlenmiş görünmeye devam etmemeli, olmayan madde işaretlenince çökmemeli.
    /// Not sabitlenir, işaretlenir, arşivlenir, eklenir ve silinir.
    /// An archived note must not stay pinned, and ticking a missing item must not crash. A note is
    /// pinned, ticked, archived, added and deleted.
    #[test]
    fn acts_are_applied_and_the_archive_lets_go_of_the_pin() {
        let mut notes = vec![note("1"), note("2")];
        let id = || "2".to_owned();
        NoteAct::Pin(id()).apply(&mut notes);
        NoteAct::Tick(id(), 0).apply(&mut notes);
        NoteAct::Tick(id(), 9).apply(&mut notes);
        let list = NoteList::default();
        let (pinned, others) = list.found(&notes);
        assert_eq!((pinned[0].id.as_str(), others.len()), ("2", 1));
        assert!(pinned[0].todos[0].1);

        NoteAct::Archive(id()).apply(&mut notes);
        let archive = NoteList {
            archive: true,
            ..NoteList::default()
        };
        assert_eq!(archive.found(&notes), (vec![], vec![&notes[1]]));
        NoteAct::Save(note("3")).apply(&mut notes);
        assert_eq!(notes[0].id, "3");
        NoteAct::Delete(id()).apply(&mut notes);
        assert_eq!(notes.len(), 2);
    }

    /// Yapılacaklar listesindeki sözcük de aranınca bulunmalı. Yalnız yapılacaklarda geçen sözcük
    /// büyük harfle aranır, sonra uymayan etiket seçilir.
    /// A word in a list of things to do must be found too. A word that is only there is searched in
    /// capitals, then a label that does not match is chosen.
    #[test]
    fn search_looks_at_the_things_to_do() {
        let notes = [note("1")];
        let mut list = NoteList {
            query: "SÜT".to_owned(),
            ..NoteList::default()
        };
        assert_eq!(list.found(&notes).1.len(), 1);
        list.label = Some("work".to_owned());
        assert!(list.found(&notes).1.is_empty());
    }

    /// Formda satırı silinen, eklenen ve değişmeyen yapılacakları sınar; kullanıcı notu düzenleyince
    /// biten işin işareti kaybolmasın diye. Silinirken söylenen ad da boş kalmaz.
    /// Tests things to do that were removed, added and left as they were in the form, so that the
    /// tick of a finished one is not lost when the user edits the note. The name told when deleting
    /// is never empty either.
    #[test]
    fn written_note_keeps_the_ticks_and_always_has_a_name() {
        let mut own = note("1");
        own.todos = vec![("Süt".to_owned(), true), ("Un".to_owned(), true)];
        own.write("  ", "", "Süt\n\n Şeker ");
        let todos = [("Süt".to_owned(), true), ("Şeker".to_owned(), false)];
        assert_eq!(own.todos, todos);
        assert_eq!(own.todo_lines(), "Süt\nŞeker");
        let words = Words::of(&turevia_locale::Locale::TURKISH);
        assert_eq!(own.name(words), "Süt");
        own.write("", "", "");
        assert_eq!(own.name(words), words.note);
    }
}
