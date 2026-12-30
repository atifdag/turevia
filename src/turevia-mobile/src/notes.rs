//! Notları telefonun ekranına açar.
//! Opens the notes to the phone's screen.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use turevia_form::{Field, Form, Value, Values};
use turevia_messages::Words;
use turevia_screens::{Note, NoteAct, NoteList, Tag};
use turevia_validation::{Code, CountRule, TextRule};

use crate::{Language, PhoneForm, PhoneTag};

/// Notların görünen hâli.
/// The notes as they are seen.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct NotesState {
    /// Sabitlenenler.
    /// The pinned ones.
    pub pinned: Vec<NoteCard>,
    /// Ötekiler.
    /// The others.
    pub others: Vec<NoteCard>,
    /// Arşiv mi görünüyor?
    /// Is the archive shown?
    pub archive: bool,
    /// Listeyi süzen etiket.
    /// The label the list is filtered by.
    pub label: Option<String>,
    /// Bütün etiketler.
    /// All the labels.
    pub tags: Vec<PhoneTag>,
}

/// Bir not.
/// A note.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct NoteCard {
    /// Kısa adı.
    /// The short name.
    pub id: String,
    /// Söylenecek adı: başlığı, yoksa ilk satırı.
    /// The name to tell: its title, or its first line if there is none.
    pub name: String,
    /// Başlığı; boş olabilir.
    /// Its title, which can be empty.
    pub title: String,
    /// Metni.
    /// Its text.
    pub text: String,
    /// Yapılacaklar.
    /// The things to do.
    pub todos: Vec<NoteTodo>,
    /// Etiketleri.
    /// Its labels.
    pub tags: Vec<PhoneTag>,
    /// Üstte mi durur?
    /// Does it stay on top?
    pub pinned: bool,
    /// Arşivde mi?
    /// Is it in the archive?
    pub archived: bool,
}

/// Nottaki bir yapılacak.
/// A thing to do in a note.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct NoteTodo {
    /// Yazısı.
    /// Its text.
    pub text: String,
    /// Bitti mi?
    /// Is it done?
    pub done: bool,
}

/// Kullanıcının nota yaptığı. Notun yeni hâli Rust'taki notlardan okunur.
/// What the user did to a note. The new state of the note is read from the notes in Rust.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum NoteWork {
    /// Yazılıp kaydedildi.
    /// Written and saved.
    Save {
        /// Kısa adı.
        /// The short name.
        id: String,
    },
    /// Yapılacağı işaretlendi veya işareti kaldırıldı.
    /// A thing to do was ticked or its tick removed.
    Tick {
        /// Notun kısa adı.
        /// The short name of the note.
        id: String,
        /// Yapılacağın sırası.
        /// The place of the thing to do.
        at: i32,
    },
    /// Üste sabitlendi veya bırakıldı.
    /// Pinned to the top or let go.
    Pin {
        /// Kısa adı.
        /// The short name.
        id: String,
    },
    /// Arşive kaldırıldı veya geri getirildi.
    /// Put into the archive or brought back.
    Archive {
        /// Kısa adı.
        /// The short name.
        id: String,
    },
    /// Silindi.
    /// Deleted.
    Delete {
        /// Kısa adı.
        /// The short name.
        id: String,
    },
}

#[derive(Debug)]
struct State {
    list: NoteList,
    notes: Vec<Note>,
    tags: Vec<Tag>,
}

/// Telefondaki notlar. Uygulamanın Rust bölümü kurar, ekran çizer.
/// The notes on the phone. The Rust part of the app builds them and the screen draws them.
#[derive(Debug, uniffi::Object)]
pub struct PhoneNotes {
    inner: Mutex<State>,
}

impl PhoneNotes {
    /// Verilen notlarla ve seçilebilecek etiketlerle kurar.
    /// Builds it with the given notes and the labels that can be chosen.
    #[must_use]
    pub fn new(notes: Vec<Note>, tags: Vec<Tag>) -> Self {
        let list = NoteList::default();
        Self {
            inner: Mutex::new(State { list, notes, tags }),
        }
    }

    /// Etiketleri değiştirir; dil değişince adları böyle yenilenir.
    /// Changes the labels; their names are renewed this way when the language changes.
    pub fn set_tags(&self, tags: Vec<Tag>) {
        self.lock().tags = tags;
    }

    /// Rust'ta notlara doğrudan ulaşır.
    /// Reaches the notes directly in Rust.
    pub fn with<T>(&self, act: impl FnOnce(&mut Vec<Note>) -> T) -> T {
        act(&mut self.lock().notes)
    }

    fn lock(&self) -> MutexGuard<'_, State> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[uniffi::export]
impl PhoneNotes {
    /// Notların görünen hâli.
    /// The notes as they are seen.
    pub fn state(&self, language: &Language) -> NotesState {
        let state = self.lock();
        let words = Words::of(&language.locale());
        let card = |note: &Note| {
            let tags = state.tags.iter();
            let tags = tags.filter(|tag| note.labels.contains(&tag.id));
            let todos = note.todos.iter().map(|(text, done)| NoteTodo {
                text: text.clone(),
                done: *done,
            });
            NoteCard {
                id: note.id.clone(),
                name: note.name(words).to_owned(),
                title: note.title.clone(),
                text: note.text.clone(),
                todos: todos.collect(),
                tags: tags.map(Into::into).collect(),
                pinned: note.pinned,
                archived: note.archived,
            }
        };
        let (pinned, others) = state.list.found(&state.notes);
        NotesState {
            pinned: pinned.into_iter().map(card).collect(),
            others: others.into_iter().map(card).collect(),
            archive: state.list.archive,
            label: state.list.label.clone(),
            tags: state.tags.iter().map(Into::into).collect(),
        }
    }

    /// Başlıkta, metinde ve yapılacaklarda arar.
    /// Searches the title, the text and the things to do.
    pub fn search(&self, query: String) {
        self.lock().list.query = query;
    }

    /// Yalnız bu etiketi taşıyanları gösterir; verilmezse hepsini.
    /// Shows only the ones with this label; all of them if it is not given.
    pub fn show_label(&self, label: Option<String>) {
        self.lock().list.label = label;
    }

    /// Arşivi veya notları gösterir.
    /// Shows the archive or the notes.
    pub fn show_archive(&self, archive: bool) {
        self.lock().list.archive = archive;
    }

    /// Notun formu: `title`, `text`, `todos` ve `labels`; ad verilmezse yeni notun.
    /// The form of the note: `title`, `text`, `todos` and `labels`; of a new note if no name is given.
    pub fn form(&self, id: Option<String>, language: &Language) -> Arc<PhoneForm> {
        let mut form = Form::new(
            language.locale(),
            [
                Field::text("title"),
                Field::long_text("text", TextRule::new()),
                Field::long_text("todos", TextRule::new()),
                Field::choices("labels", CountRule::new()),
            ],
        )
        .check("title", not_empty);
        let state = self.lock();
        let note = state
            .notes
            .iter()
            .find(|note| Some(&note.id) == id.as_ref());
        if let Some(note) = note {
            form.set("title", note.title.as_str());
            form.set("text", note.text.as_str());
            form.set("todos", note.todo_lines());
            form.set("labels", Value::Choices(note.labels.clone()));
        }
        Arc::new(PhoneForm::new(form))
    }

    /// Formdaki notu yazar ve kısa adını verir; yeni not başa eklenir.
    /// Writes the note in the form and returns its short name; a new note is added at the start.
    pub fn save(&self, id: Option<String>, form: &PhoneForm) -> String {
        let values = form.with(|form| form.values());
        let mut state = self.lock();
        let old = state
            .notes
            .iter()
            .find(|note| Some(&note.id) == id.as_ref());
        let mut note = old.cloned().unwrap_or_else(|| {
            let mut names = (1..).map(|number| format!("note-{number}"));
            let new = names.find(|id| state.notes.iter().all(|note| note.id != *id));
            Note {
                id: new.unwrap_or_default(),
                ..Note::default()
            }
        });
        let (title, text, todos) = (
            typed(&values, "title"),
            typed(&values, "text"),
            typed(&values, "todos"),
        );
        note.write(title, text, todos);
        if let Some(Value::Choices(labels)) = values.get("labels") {
            note.labels.clone_from(labels);
        } else {
            note.labels.clear();
        }
        let id = note.id.clone();
        NoteAct::Save(note).apply(&mut state.notes);
        id
    }

    /// Yapılanı notlara işler. Kaydedilen not [`save`](Self::save) ile yazılmıştır.
    /// Takes what was done to the notes. A saved note has been written with [`save`](Self::save).
    pub fn apply(&self, work: NoteWork) {
        let act = match work {
            NoteWork::Save { .. } => return,
            NoteWork::Tick { id, at } => {
                NoteAct::Tick(id, usize::try_from(at).unwrap_or(usize::MAX))
            }
            NoteWork::Pin { id } => NoteAct::Pin(id),
            NoteWork::Archive { id } => NoteAct::Archive(id),
            NoteWork::Delete { id } => NoteAct::Delete(id),
        };
        act.apply(&mut self.lock().notes);
    }
}

fn typed<'a>(values: &'a Values, name: &str) -> &'a str {
    match values.get(name) {
        Some(Value::Text(text)) => text,
        _ => "",
    }
}

/// Bütünüyle boş not kaydedilmez.
/// A note that is completely empty is not saved.
fn not_empty(values: &Values) -> Option<Code> {
    let empty = ["title", "text", "todos"]
        .iter()
        .all(|name| typed(values, name).trim().is_empty());
    empty.then_some(Code::Required)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Pressed;

    /// Neyi: notun formla yazılması. Niçin: düzenlemede biten işin işareti kaybolsa veya boş not
    /// kaydedilse kullanıcı işini yeniden yapardı. Nasıl: boş form gönderilir, sonra not yazılır,
    /// işi işaretlenir ve not yeniden düzenlenir.
    /// What: a note is written with its form. Why: if the tick of a finished job were lost while
    /// editing, or an empty note were saved, the user would do their work again. How: an empty form is
    /// sent, then a note is written, its job is ticked and the note is edited again.
    #[test]
    fn a_note_is_written_with_its_form() {
        let notes = PhoneNotes::new(Vec::new(), vec![Tag::new("home", "Ev", 2)]);
        let turkish = crate::choose_language("tr");
        let form = notes.form(None, &turkish);
        assert!(matches!(form.press_submit(), Pressed::Wrong { .. }));
        form.write("todos", "Süt\nEkmek".to_owned());
        form.choose_all("labels", vec!["home".to_owned()]);
        assert!(matches!(form.press_submit(), Pressed::Ready));
        let id = notes.save(None, &form);
        notes.apply(NoteWork::Tick {
            id: id.clone(),
            at: 1,
        });
        notes.apply(NoteWork::Pin { id: id.clone() });
        let form = notes.form(Some(id.clone()), &turkish);
        form.write("title", "Alışveriş".to_owned());
        assert_eq!(notes.save(Some(id.clone()), &form), id);
        let state = notes.state(&turkish);
        let card = &state.pinned[0];
        assert_eq!(
            (card.name.as_str(), card.tags[0].label.as_str()),
            ("Alışveriş", "Ev")
        );
        assert_eq!(
            card.todos.iter().map(|one| one.done).collect::<Vec<_>>(),
            [false, true]
        );
        assert_ne!(notes.save(None, &form), id);
    }
}
