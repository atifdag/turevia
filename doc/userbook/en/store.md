# Preferences and drafts

The user's language, theme, table and panel layouts and an unfinished form come back at the next start. The records are kept in a store under their short names. You decide what is kept; a layout or form you give no name to is not.

## Where it is kept

| Platform | Ready store |
| --- | --- |
| Web | The browser's lasting storage (`BrowserStore`) |
| Desktop | One file per record in the user's settings folder (`FileStore`) |
| Android | The app's settings store (`TureviaPhoneStore`) |
| iPhone | The app's settings store (`TureviaPhoneStore`) |

If the text cannot be kept, the app does not stop; the choice lasts until the app closes and the default comes at the next start. A language or theme that you no longer offer is ignored.

## Web

```rust
use leptos::prelude::*;
use turevia::form::{Field, Form, Values};
use turevia::locale::Locale;
use turevia::theme::{ButtonKind, Theme};
use turevia::web::{
    Actions, Button, FormField, FormView, LookMenu, ThemeRoot, browser_locale, use_preferences,
};

#[component]
fn App() -> impl IntoView {
    // Starts with the kept choice; it is kept by itself when the user changes it.
    let chosen = use_preferences([Theme::PLAIN, Theme::SPRING]);
    let form = RwSignal::new(Form::new(Locale::ENGLISH, [Field::text("name").required()]));
    // If saving succeeds, the draft is deleted by itself.
    let save = move |_: Values| form.update(|form| form.finish(true));
    // The names of the themes, as the user will see them.
    let themes = vec![
        (Theme::PLAIN, "Plain".to_owned()),
        (Theme::SPRING, "Spring".to_owned()),
    ];
    view! {
        <ThemeRoot
            theme=Signal::derive(move || chosen.get().theme)
            look=Signal::derive(move || chosen.get().look)
            // If no language was chosen, the browser's language is used.
            locale=Signal::derive(move || chosen.get().locale_or(browser_locale()))
        >
            // A look chosen in the menu goes both to the screen and to the store.
            <LookMenu
                look=Signal::derive(move || chosen.get().look)
                on_look=move |look| chosen.update(|now| now.look = look)
                themes
                theme=Signal::derive(move || chosen.get().theme)
                on_theme=move |theme| chosen.update(|now| now.theme = theme)
            />
            // `draft` is the name the form is kept under; an unfinished form is asked about next time.
            <FormView id="order" form draft="order" on_submit=save>
                <FormField name="name" label="Name" />
                <Actions>
                    <Button label="Save" kind=ButtonKind::Primary submit=true />
                </Actions>
            </FormView>
        </ThemeRoot>
    }
}
```

- For a table, board, menu or panel, give a short name to the `remember` property: `<TableView remember="customers" … />`.
- If the server draws the page, it first comes with the default look; the kept choice is applied once the page is ready.

## Desktop

```rust
use iced::Task;
use turevia::data::Table;
use turevia::desktop::{FileStore, FormEvent};
use turevia::form::Form;
use turevia::shell::{Preferences, Store};
use turevia::theme::Theme;

struct App {
    store: FileStore,
    chosen: Preferences,
    table: Table,
    form: Form,
}

impl App {
    fn open(mut table: Table, mut form: Form) -> Self {
        // A folder named `my-app` is made in the user's settings folder. Do not change this name later.
        let store = FileStore::new("my-app");
        // The kept table layout is loaded; if there is no record the table stays as it is.
        if let Some(layout) = store.read("customers") {
            table.set_layout(&layout);
        }
        // The draft that was left is offered to the form. It is not written into the fields until the user decides.
        form.offer_draft(store.read_draft("order").as_deref());
        // The kept language, theme and look; write them with `write` when the user changes them.
        let chosen = Preferences::read(&store, &Theme::ALL);
        Self { store, chosen, table, form }
    }

    // Called after every event; a record that has not changed is not written again.
    fn keep(&self) {
        self.chosen.write(&self.store);
        self.store.write("customers", Some(&self.table.layout()));
        // The draft of a saved form is empty, and the record is deleted.
        self.store.write_draft("order", self.form.draft().as_deref());
    }

    fn on_form(&mut self, event: FormEvent) -> Task<FormEvent> {
        let (_answer, task) = event.apply(&mut self.form);
        self.keep();
        task
    }
}
```

- `FormView::draft` puts the strip that tells of the draft on the screen; its buttons come with `FormEvent`.
- `Board` and `Panel` have the same `layout` and `set_layout` calls.

## Android

```kotlin
package com.example.shop

import androidx.compose.runtime.Composable
import io.github.atifdag.turevia.Turevia
import io.github.atifdag.turevia.TureviaFields
import io.github.atifdag.turevia.TureviaField
import io.github.atifdag.turevia.TureviaFormView
import io.github.atifdag.turevia.TureviaTableView
import io.github.atifdag.turevia.rememberTureviaForm
import io.github.atifdag.turevia.rememberTureviaPreferences
import io.github.atifdag.turevia.rememberTureviaTable

@Composable
fun Shop(texts: ShopTexts) {
    // Starts with the kept language, theme and look; they are kept by themselves when they change.
    val chosen = rememberTureviaPreferences()
    Turevia(chosen) {
        // The first value is the name under which the columns and the page size are kept.
        val table = rememberTureviaTable("basket", ::basketTable)
        TureviaTableView(texts.basket, table)
        // An unfinished form is kept under the name `join` and asked about next time.
        val form = rememberTureviaForm("join", ::joinForm)
        TureviaFormView(form, onSave = { form.finish(true) }) {
            TureviaFields { TureviaField("email", texts.email) }
        }
    }
}
```

- In the settings menu, writing `chosen.theme = …` is enough; the screen changes and the choice is kept. `chosen.language = null` goes back to the phone's language.
- Android may copy the settings store into the user's cloud backup. If you do not want drafts in the backup, leave the file `turevia.xml` out in the backup rules of your app.

## iPhone

```swift
import SwiftUI
import Turevia

struct Shop: View {
    // Starts with the kept language, theme and look; they are kept by themselves when they change.
    @State private var chosen = TureviaPreferences()
    // The first value is the name under which the columns and the page size are kept.
    @State private var table = TureviaTable(name: "basket") { basketTable(language: $0) }
    // An unfinished form is kept under the name `join` and asked about next time.
    @State private var form = TureviaForm(draft: "join") { joinForm(language: $0) }
    let texts: ShopTexts

    var body: some View {
        TureviaRoot(chosen) {
            TureviaTableView(texts.basket, table: table)
            TureviaFormView(form, onSave: { form.finish(true) }) {
                TureviaField("email", label: texts.email)
            }
        }
    }
}
```

- In the settings menu, writing `chosen.theme = …` is enough; the screen changes and the choice is kept. `chosen.language = nil` goes back to the phone's language.

## What is in a draft

- Only the fields the user changed and the step they were on are written.
- A password, a one-time code, a card number and files are never written. To leave out another field too, use `Field::private`; we recommend it for identity numbers, salaries and health information.
- If there is a draft, the form says “You have an unfinished entry.” and the user presses **Continue** or **Start empty**. What they type before deciding does not go over the old draft.
- The draft is deleted when the form is saved. If saving fails, the draft stays.
- In a form that edits a record, name the draft after the record: `customer-42`. Otherwise the draft of one customer is asked about in another.
- Delete all drafts when the user signs out; someone else may use the same device. `remove_drafts` does this, `removeDrafts` on phones.

## Your own store

To write the preferences to the user's account, give your own store. The calls return without waiting; take the records from the server when the program starts, hold them, and send changes in the background.

```rust
use std::collections::BTreeMap;
use std::sync::Mutex;

use turevia::shell::Store;

struct AccountStore {
    // The records taken from the server.
    records: Mutex<BTreeMap<String, String>>,
}

impl Store for AccountStore {
    fn read(&self, name: &str) -> Option<String> {
        self.records.lock().ok()?.get(name).cloned()
    }

    fn write(&self, name: &str, text: Option<&str>) {
        // The record at hand changes first; the screen does not wait for the server.
        let Ok(mut records) = self.records.lock() else { return };
        match text {
            Some(text) => records.insert(name.to_owned(), text.to_owned()),
            None => records.remove(name),
        };
        // Send the change to the server in the background here.
    }

    fn names(&self) -> Vec<String> {
        let records = self.records.lock();
        records.map_or_else(|_| Vec::new(), |records| records.keys().cloned().collect())
    }
}
```

On the web, give this store with `provide_store` in the outermost component. Android takes it with `rememberTureviaPreferences(store = …)` and iPhone with `TureviaPreferences(store: …)`; there you write the `TureviaStore` type.
