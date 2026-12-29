//! Notlar.
//! Notes.

use leptos::prelude::*;
use turevia_form::Keyboard;
use turevia_locale::Locale;
use turevia_messages::Words;
use turevia_screens::{Note, NoteAct, NoteList};
use turevia_theme::{ButtonKind, Icon};
use turevia_validation::Input;

use crate::people::SearchBox;
use crate::{
    Actions, Button, Checkbox, Checks, ConfirmDelete, Dialog, EmptyState, FieldFrame, IconButton,
    Segments, Select, Tag, Tags, TextBox, text, use_locale,
};

/// Etiket seçiminde “Bütün etiketler”.
/// “All labels” in the choice of labels.
const ALL: &str = "*";

/// Notlar: sabitlenenler üsttedir, yapılacaklar notun üstünden işaretlenir. Notları uygulama
/// saklar; parça her değişikliği bildirir.
/// Notes: the pinned ones are on top and things to do are ticked on the note. The app keeps the
/// notes; the part tells every change.
#[component]
pub fn NotesView(
    /// Parçanın sayfada tek olan kimliği.
    /// The identity of the part, unique on the page.
    #[prop(into)]
    id: String,
    /// Notlar.
    /// The notes.
    #[prop(into)]
    notes: Signal<Vec<Note>>,
    /// Kullanılabilen etiketler.
    /// The labels that can be used.
    #[prop(optional, into)]
    tags: Signal<Vec<Tag>>,
    /// Yeni nota kısa ad verir.
    /// Gives a new note its short name.
    #[prop(into)]
    new_id: Callback<(), String>,
    /// Kullanıcının yaptığını alır.
    /// Takes what the user did.
    #[prop(into)]
    on_act: Callback<NoteAct>,
) -> impl IntoView {
    let locale = use_locale();
    let state = RwSignal::new(NoteList::default());
    let editing = RwSignal::new(None::<Note>);
    let deleting = RwSignal::new(None::<(String, String)>);
    let one = move |note: &Note| {
        let own = StoredValue::new(note.clone());
        let id = move || own.with_value(|note| note.id.clone());
        let act = move |make: fn(String) -> NoteAct| move || on_act.run(make(id()));
        let chosen = tags.with(|tags| {
            let own = note.labels.iter();
            own.filter_map(|label| tags.iter().find(|tag| tag.id == *label).cloned())
                .collect::<Vec<_>>()
        });
        let todos = note.todos.iter().enumerate().map(|(at, (todo, done))| {
            view! {
                <li>
                    <Checkbox
                        label=Signal::stored(todo.clone())
                        checked=*done
                        on_change=move |_| on_act.run(NoteAct::Tick(id(), at))
                    />
                </li>
            }
        });
        let todos = todos.collect::<Vec<_>>();
        let (pinned, archived) = (note.pinned, note.archived);
        let title =
            (!note.title.is_empty()).then(|| view! { <h4 dir="auto">{note.title.clone()}</h4> });
        let body = (!note.text.is_empty()).then(|| view! { <p dir="auto">{note.text.clone()}</p> });
        view! {
            <li class="tv-card tv-memo">
                {(!chosen.is_empty()).then(|| view! { <Tags tags=chosen /> })}
                // Klavyeyle aynı işi düzenleme düğmesi yapar.
                // With the keyboard the edit button does the same work.
                <div class="tv-memo-text" on:click=move |_| editing.set(Some(own.get_value()))>
                    {title}
                    {body}
                </div>
                {(!todos.is_empty()).then(|| view! { <ul class="tv-note-todos">{todos}</ul> })}
                <div class="tv-note-tools">
                    <IconButton
                        icon=Icon::Edit
                        label=text(|w: &Words| w.edit)
                        on_press=move || editing.set(Some(own.get_value()))
                    />
                    {(!archived)
                        .then(|| {
                            view! {
                                <IconButton
                                    icon=Icon::Pin
                                    label=text(|w: &Words| w.pin)
                                    on_press=act(NoteAct::Pin)
                                    attr:aria-pressed=if pinned { "true" } else { "false" }
                                />
                            }
                        })}
                    <IconButton
                        icon=Icon::Archive
                        label=if archived {
                            text(|w: &Words| w.bring_back)
                        } else {
                            text(|w: &Words| w.to_archive)
                        }
                        on_press=act(NoteAct::Archive)
                    />
                    <IconButton
                        icon=Icon::Delete
                        label=text(|w: &Words| w.delete)
                        on_press=move || deleting.set(Some((id(), named(&own.get_value(), &locale.get_untracked()))))
                    />
                </div>
            </li>
        }
        .into_any()
    };
    let lists = move || {
        notes.with(|notes| {
            let (pinned, others) = state.with(|state| {
                let (pinned, others) = state.found(notes);
                let own = |all: Vec<&Note>| all.into_iter().cloned().collect::<Vec<_>>();
                (own(pinned), own(others))
            });
            if pinned.is_empty() && others.is_empty() {
                let title = text(|w: &Words| w.no_notes);
                return view! { <EmptyState title icon=Icon::Note /> }.into_any();
            }
            let words = Words::of(&locale.get());
            let titled = !pinned.is_empty() && !others.is_empty();
            let part = |heading: &'static str, notes: Vec<Note>, titled: bool| {
                (!notes.is_empty()).then(|| {
                    view! {
                        <section class="tv-notes-part">
                            {titled.then(|| view! { <h3>{heading}</h3> })}
                            <ul class="tv-notes">{notes.iter().map(one).collect_view()}</ul>
                        </section>
                    }
                })
            };
            let has_pinned = !pinned.is_empty();
            view! {
                {part(words.pinned, pinned, has_pinned)}
                {part(words.other_notes, others, titled)}
            }
            .into_any()
        })
    };
    let labels = Signal::derive(move || {
        let mut all = vec![(
            ALL.to_owned(),
            Words::of(&locale.get()).all_labels.to_owned(),
        )];
        tags.with(|tags| all.extend(tags.iter().map(|tag| (tag.id.clone(), tag.label.clone()))));
        all
    });
    let places = Signal::derive(move || {
        let words = Words::of(&locale.get());
        vec![
            (false, words.notes.to_owned()),
            (true, words.archive.to_owned()),
        ]
    });
    let narrow = move |label: Option<String>| {
        state.update(|state| state.label = label.filter(|label| label != ALL));
    };
    let add = move || {
        editing.set(Some(Note {
            id: new_id.run(()),
            ..Note::default()
        }));
    };
    view! {
        <div class="tv-notes-view">
            <div class="tv-card tv-notes-tools">
                <SearchBox
                    value=Signal::derive(move || state.with(|state| state.query.clone()))
                    on_search=move |typed| state.update(|state| state.query = typed)
                />
                <FieldFrame id=format!("{id}-label") label=text(|w: &Words| w.labels)>
                    <Select
                        options=labels
                        selected=Signal::derive(move || {
                            Some(state.with(|state| state.label.clone().unwrap_or_else(|| ALL.to_owned())))
                        })
                        on_select=narrow
                    />
                </FieldFrame>
                <Segments
                    name=format!("{id}-place")
                    label=text(|w: &Words| w.notes)
                    options=places
                    selected=Signal::derive(move || state.with(|state| state.archive))
                    on_select=move |archive| state.update(|state| state.archive = archive)
                />
                <Button
                    label=text(|w: &Words| w.add_note)
                    kind=ButtonKind::Primary
                    icon=Icon::Add
                    on_press=add
                />
            </div>
            {lists}
            <Dialog
                open=Signal::derive(move || editing.with(Option::is_some))
                title=text(|w: &Words| w.note)
                on_close=move || editing.set(None)
            >
                {
                    let id = id.clone();
                    move || {
                        // Yalnız pencere açılınca kurulur; yazarken kutular yenilenmez.
                        // Built only when the window opens; the boxes are not renewed while typing.
                        let id = id.clone();
                        editing
                            .get_untracked()
                            .map(|note| view! { <NoteForm id note editing tags on_act /> })
                    }
                }
            </Dialog>
            <ConfirmDelete asked=deleting on_delete=move |id| on_act.run(NoteAct::Delete(id)) />
        </div>
    }
    .into_any()
}

/// Notun silinirken söylenecek adı: başlığı, yoksa ilk satırı.
/// The name told when the note is deleted: its title, or its first line if there is none.
fn named(note: &Note, locale: &Locale) -> String {
    let todo = note.todos.first().map(|todo| todo.0.as_str());
    let first = [
        note.title.as_str(),
        note.text.lines().next().unwrap_or_default(),
    ];
    let mut first = first.into_iter().chain(todo);
    let name = first.find(|one| !one.trim().is_empty());
    name.unwrap_or(Words::of(locale).note).to_owned()
}

/// Notun düzenlendiği form. Her satırı bir yapılacaktır.
/// The form where a note is edited. Every line of the list is a thing to do.
#[component]
fn NoteForm(
    id: String,
    note: Note,
    editing: RwSignal<Option<Note>>,
    tags: Signal<Vec<Tag>>,
    on_act: Callback<NoteAct>,
) -> impl IntoView {
    let lines = note
        .todos
        .iter()
        .map(|todo| todo.0.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    let (title, body) = (
        RwSignal::new(note.title.clone()),
        RwSignal::new(note.text.clone()),
    );
    let todos = RwSignal::new(lines);
    let labels = RwSignal::new(note.labels.clone());
    let own = StoredValue::new(note);
    let write = |to: RwSignal<String>| {
        move |input: Input| {
            to.set(input.text.clone());
            input
        }
    };
    let is_empty = Signal::derive(move || {
        [title, body, todos]
            .iter()
            .all(|one| one.with(|one| one.trim().is_empty()))
    });
    let save = move || {
        let mut note = own.get_value();
        note.title = title.get_untracked().trim().to_owned();
        note.text = body.get_untracked().trim().to_owned();
        note.labels = labels.get_untracked();
        let before = std::mem::take(&mut note.todos);
        // Yazısı değişmeyen yapılacağın işareti korunur.
        // The tick of a thing to do whose text did not change is kept.
        let done = |text: &str| before.iter().any(|todo| todo.0 == text && todo.1);
        let lines = todos.get_untracked();
        let lines = lines.lines().map(str::trim).filter(|line| !line.is_empty());
        note.todos = lines.map(|line| (line.to_owned(), done(line))).collect();
        editing.set(None);
        on_act.run(NoteAct::Save(note));
    };
    let options = Signal::derive(move || {
        tags.with(|tags| {
            tags.iter()
                .map(|tag| (tag.id.clone(), tag.label.clone()))
                .collect::<Vec<_>>()
        })
    });
    view! {
        <div class="tv-note-form">
            <FieldFrame id=format!("{id}-title") label=text(|w: &Words| w.title)>
                <TextBox value=title on_edit=write(title) keyboard=Keyboard::Text />
            </FieldFrame>
            <FieldFrame id=format!("{id}-text") label=text(|w: &Words| w.note)>
                <TextBox value=body on_edit=write(body) long=true />
            </FieldFrame>
            <FieldFrame
                id=format!("{id}-todos")
                label=text(|w: &Words| w.todos)
                help=text(|w: &Words| w.one_per_line)
            >
                <TextBox value=todos on_edit=write(todos) long=true />
            </FieldFrame>
            <FieldFrame id=format!("{id}-labels") label=text(|w: &Words| w.labels)>
                <Checks
                    options
                    selected=labels
                    on_toggle=move |label: String| {
                        labels
                            .update(|all| {
                                if all.contains(&label) {
                                    all.retain(|one| *one != label);
                                } else {
                                    all.push(label);
                                }
                            });
                    }
                />
            </FieldFrame>
            <Actions>
                <Button
                    label=text(|w: &Words| w.cancel)
                    kind=ButtonKind::Quiet
                    on_press=move || editing.set(None)
                />
                <Button
                    label=text(|w: &Words| w.save)
                    kind=ButtonKind::Primary
                    icon=Icon::Save
                    disabled=is_empty
                    on_press=save
                />
            </Actions>
        </div>
    }
}
