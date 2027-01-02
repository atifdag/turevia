# Handling errors

Work that could not be done is told with the same kinds on the server, on the web, on the desktop and on the phone. The user sees a plain sentence and an error code; the technical details are written only to the log. The error code is the number of the request: once the user tells you the code, you find all its lines [in the log](log.md).

For now the server packages are taken from the repository instead of crates.io, and all of them must come from the same place:

```toml
[dependencies]
turevia-api = { git = "https://github.com/atifdag/turevia" }
turevia-log = { git = "https://github.com/atifdag/turevia" }
turevia-shell = { git = "https://github.com/atifdag/turevia" }
turevia-validation = { git = "https://github.com/atifdag/turevia" }
```

## Kinds

| Kind | When | What the user sees |
| --- | --- | --- |
| `InvalidInput` | Some fields were not accepted | The sentence below the field |
| `SignInRequired` | The session has ended | The sign-in screen |
| `NotAllowed` | The user has no permission | A notice or a page |
| `NotFound` | There is no record, or the user cannot see it | A notice or a page |
| `AlreadyExists` | The same record exists | A notice |
| `InUse` | It cannot be deleted because other records use it | A notice |
| `ChangedByOther` | Someone else changed the record | A notice |
| `TooManyRequests` | Too many requests in a short time | A notice |
| `Temporary` | The connection was lost or the service is closed | A notice, or a page with a “Retry” button |
| `Unexpected` | An error the code did not expect | A notice or the error screen |
| `Custom("stock_empty")` | The app's own kind | You give its sentence |

Report a record the user cannot see with `NotFound` too; `NotAllowed` would say that the record exists.

## Server

```rust
use turevia_api::{status, write_fault};
use turevia_log::fault;
use turevia_shell::Crash;
use turevia_validation::{Code, Error, Fault, Kind};

// The app's own field error; its name is the same at both ends.
const TAKEN: Code = Code::Custom("email_taken");

fn save(email: &str) -> Result<(), Fault> {
    if email == "ada@example.com" {
        // A field error: the user sees what to correct.
        return Err(Fault::new(Kind::InvalidInput).field("email", Error::new(TAKEN)));
    }
    // The details go to the log; only the kind and the error code enter the response.
    std::fs::write("/no/such/folder/orders", email).map_err(|cause| fault(Kind::Unexpected, &cause))
}

fn answer(email: &str) -> (u16, String) {
    // An unexpected error is caught too; the server does not close.
    let done = Crash::catch(|| save(email)).unwrap_or_else(|_| Err(Fault::new(Kind::Unexpected)));
    match done {
        Ok(()) => (200, String::new()),
        Err(fault) => (status(fault.kind), write_fault(&fault)),
    }
}

fn main() {
    assert_eq!(answer("ada@example.com").0, 422);
    assert!(!answer("bob@example.com").1.contains("folder"));
}
```

- `write_fault` gives the text of the response and `status` gives its status number.
- The fault type has no place for a query, a table name or an inner address; such information cannot slip into the response.

## Web

```rust
use leptos::prelude::*;
use turevia::form::{Field, Form};
use turevia::locale::Locale;
use turevia::validation::{Code, Fault};
use turevia::web::{
    Actions, BrowserStore, Button, FaultView, FormField, FormView, Notice, catch_crashes,
    use_locale, use_notices,
};
use turevia_api::{Own, keep_report, read_fault};

// The field errors the server knows are given here too.
const TAKEN: Code = Code::Custom("email_taken");

#[component]
fn Account() -> impl IntoView {
    let (locale, notices) = (use_locale(), use_notices());
    let form = RwSignal::new(Form::new(Locale::ENGLISH, [Field::email("email").required()]));
    // You send the request; if no response came, give status 0 and an empty text.
    let answered = move |status: u16, body: &str| {
        let fault = read_fault(status, body, Own { codes: &[TAKEN], ..Own::default() });
        // Field errors are written below the boxes. If there is anything else to say, a notice appears.
        if form.try_update(|form| form.receive(&fault)) == Some(false) {
            notices.show(Notice::fault(&fault, &locale.get_untracked()));
        }
    };
    view! {
        <FormView id="account" form on_submit=move |_| answered(0, "")>
            <FormField name="email" label="Email" />
            <Actions>
                <Button label="Save" submit=true />
            </Actions>
        </FormView>
    }
}

#[component]
fn Orders(loaded: RwSignal<Result<Vec<String>, Fault>>, load: Callback<()>) -> impl IntoView {
    move || match loaded.get() {
        Ok(all) => all.into_iter().map(|one| view! { <p>{one}</p> }).collect_view().into_any(),
        // If the page could not be loaded it stands in place of the content; the button does the work again.
        Err(fault) => view! { <FaultView fault on_retry=load /> }.into_any(),
    }
}

fn start() {
    // The error is kept and its code is seen on the screen; the only button opens the page again.
    catch_crashes(|crash| keep_report(&BrowserStore, "shop 1.2 web", crash));
}
```

- `catch_crashes` is called once at the start of the app.
- If the session has ended (`SignInRequired`), open the sign-in screen over the page, not in its place; the user finds what was written after signing in. `FaultView` also takes a “Sign in” button as its child.
- Give the sentence of your own kind with `text`.

## Desktop

```rust
use iced::{Element, Task};
use turevia::desktop::{FileStore, Ui};
use turevia::shell::Crash;
use turevia::validation::{Fault, Kind};
use turevia_api::keep_report;

#[derive(Clone)]
enum Message {
    Load,
    Reopen,
}

struct App {
    store: FileStore,
    fault: Option<Fault>,
}

impl App {
    fn update(&mut self, message: Message) -> Task<Message> {
        // The app does not close; the error is kept and its code is shown.
        Crash::catch(|| self.work(&message)).unwrap_or_else(|crash| {
            let code = keep_report(&self.store, "shop 1.2 desktop", &crash);
            self.fault = Some(Fault::new(Kind::Unexpected).code(code));
            Task::none()
        })
    }

    fn work(&mut self, message: &Message) -> Task<Message> {
        if matches!(message, Message::Reopen) {
            self.fault = None;
        }
        Task::none()
    }

    fn view(&self, ui: &Ui) -> Element<'_, Message> {
        match &self.fault {
            Some(fault) => ui.fault(fault, None, Some(Message::Reopen)),
            // If there is no fault the app's own page is drawn.
            None => ui.text("…").into(),
        }
    }
}
```

## Android and iPhone

```kotlin
package com.example.shop

import androidx.compose.runtime.Composable
import io.github.atifdag.turevia.PhoneFault
import io.github.atifdag.turevia.Turevia
import io.github.atifdag.turevia.TureviaFault
import io.github.atifdag.turevia.TureviaField
import io.github.atifdag.turevia.TureviaFields
import io.github.atifdag.turevia.TureviaFormView
import io.github.atifdag.turevia.rememberTureviaForm
import io.github.atifdag.turevia.show

@Composable
fun Join(texts: ShopTexts, send: () -> Pair<Int, String>) {
    val (notices, language) = Turevia.notices to Turevia.language
    val form = rememberTureviaForm(::joinForm)
    TureviaFormView(form, onSave = {
        // The response of the server; if none came, status 0 and an empty text are given.
        val (status, body) = send()
        val fault = PhoneFault.read(status.toUShort(), body)
        // Field errors are written below the boxes; the rest is seen in a notice.
        if (!form.receive(fault)) notices.show(fault, language)
    }) {
        TureviaFields { TureviaField("email", texts.email) }
    }
}

@Composable
fun Lost(fault: PhoneFault, load: () -> Unit) = TureviaFault(fault, onRetry = load)
```

```swift
import SwiftUI
import Turevia

struct Join: View {
    @Environment(\.turevia) private var turevia
    @State private var form = TureviaForm { joinForm(language: $0) }
    let texts: ShopTexts
    let send: () -> (UInt16, String)

    var body: some View {
        TureviaFormView(form, onSave: {
            // The response of the server; if none came, status 0 and an empty text are given.
            let (status, text) = send()
            let fault = PhoneFault.read(status: status, text: text)
            // Field errors are written below the boxes; the rest is seen in a notice.
            if !form.receive(fault) { turevia.notices.show(fault, language: turevia.language) }
        }) {
            TureviaField("email", label: texts.email)
        }
    }
}

struct Lost: View {
    let fault: PhoneFault
    let load: () -> Void

    var body: some View { TureviaFault(fault, onRetry: load) }
}
```

- `TureviaCrashes` keeps the errors on the phone. Call `watch()` at the start of the app; `last` gives the error code of an app that closed the next time it opens.
- The phone still closes the app on an unexpected error. On the iPhone, Swift's own stops (such as `fatalError`) happen without telling the app and cannot be kept; they are in the crash records of App Store Connect.
- `keep(error)` keeps an error you caught and gives the code to show.

## Sending an error on a device to the server

The kept errors stay on the device until you send them; at most 20 are kept and a new one takes the place of the oldest. Send the waiting ones when the app opens and when the connection comes back. The code the user saw is the same in the log of the server.

```rust
use turevia_api::{read_reports, reports_sent, waiting_reports};
use turevia_log::write_report;
use turevia_shell::Store;

// The device: takes what is waiting, sends it and deletes it only once it was sent.
fn send_reports(store: &dyn Store, post: impl Fn(&str) -> bool) {
    if let Some(waiting) = waiting_reports(store)
        && post(&waiting)
    {
        reports_sent(store, &waiting);
    }
}

// The server: the text comes from outside; a long or broken text is not read.
fn receive_reports(body: &str) {
    for report in read_reports(body) {
        // The line in the log is found with the code the user saw.
        write_report(&report);
    }
}
```

On the phone `waiting()` and `sent(…)` do the same. Say in your privacy text that error information is sent.

## Trying again

`Retry` tells how long to wait: only for a temporary fault, longer each time and a limited number of times. Before trying a request that adds a record again by itself, give it a key with `new_request_key`; the server does not count a request that comes a second time with the same key as a new record.

```rust
use std::time::Duration;
use turevia_api::new_request_key;
use turevia_validation::{Fault, Kind, Retry};

fn add(send: impl Fn(&str) -> Result<(), Fault>, random: u64) -> Result<(), Fault> {
    // The key is made once when the work starts and goes the same with every try.
    let key = new_request_key();
    let mut tried = 0;
    loop {
        let Err(fault) = send(&key) else { return Ok(()) };
        tried += 1;
        // It is empty if the work is not to be tried again; then the fault is shown to the user.
        let Some(wait) = Retry::default().wait(tried, &fault, random) else { return Err(fault) };
        std::thread::sleep(wait.min(Duration::from_millis(1)));
    }
}

fn main() {
    assert!(add(|_| Err(Fault::new(Kind::Temporary)), 7).is_err());
}
```
