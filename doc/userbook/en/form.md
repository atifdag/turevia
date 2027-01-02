# Form

The `form` feature holds the values of the fields, the error to show, the state of submitting and the steps. It draws no screen; the web, desktop and phone parts show the same form.

## Install

```toml
[dependencies]
turevia = { version = "0.1", features = ["form", "messages"] }
```

If you write the error sentences yourself, you do not need `messages`.

## Use

```rust
use turevia::form::{Field, Form, Submit};
use turevia::locale::Locale;
use turevia::validation::Code;

// The language and the fields of the form. Field names stay inside the app and are not shown.
let mut form = Form::new(Locale::TURKISH, [
    Field::text("name").required(),
    Field::email("email").required(),
    Field::checkbox("news"),
]);

// The components call this as the user types.
form.write("name", "Ada");
form.write("email", "ada@");
// The field is checked when the user leaves it.
form.leave("email");
assert_eq!(form.error("email").unwrap().code, Code::InvalidEmail);
// It is not sent while a field is wrong; the name of the first wrong field is returned.
assert_eq!(form.submit(), Submit::Wrong("email"));

// The user corrects the error.
form.write("email", "ada@example.com");
// If all fields are right the values arrive; send them to the server.
let Submit::Ready(values) = form.submit() else { panic!() };
assert_eq!(values.text("email"), Some("ada@example.com"));
assert!(!values.flag("news"));

// The server did not accept the record. What was typed stays in the form.
form.finish(false);
// Shows the error under the field it belongs to.
form.reject("email", Code::Custom("email_taken"));
assert_eq!(form.error("email").unwrap().code.id(), "email_taken");
```

- No error appears while the user types for the first time; it appears on leaving the field and goes away once corrected.
- `write` tells what was typed, `enter` and `leave` tell that the user came and went. If you also know the caret position, use `edit`.
- `submit` gives the name of the first wrong field, or the values. Once it gives the values the form is locked; tell the result of saving with `finish`.
- `reject` writes an error on a field the server did not accept. It goes away when the user changes the field.
- `error` gives a code; [`messages`](validation.md) writes its sentence.

## Fields

| Field | Read with |
| --- | --- |
| `text`, `text_with`, `long_text`, `password`, `email`, `phone`, `identity_number`, `iban`, `tax_number`, `plate`, `postal_code`, `card_number`, `one_time_code`, `color` | `values.text(name)` |
| `number`, `money`, `slider` | `values.number(name)` |
| `date`, `time`, `date_time` | `values.date(name)`, `values.time(name)`, `values.date_time(name)` |
| `checkbox` | `values.flag(name)` |
| `choice`, `choices` | `values.choice(name)`, `values.choices(name)` |
| `files` | `values.files(name)` |

Use your own rule with `Field::own`. `required` makes a field required. A required checkbox must be ticked.

## Your own rules and steps

`Field::check` looks at one field and `Form::check` at several. The error appears on the field you name. `steps` divides the form into steps; `next_step` checks only the fields of that step.

```rust
use turevia::form::{Field, Form};
use turevia::locale::Locale;
use turevia::validation::{Code, TextRule};

// At least 8 characters.
let password = TextRule::new().min(8);
// The rules of the fields themselves.
let mut form = Form::new(Locale::TURKISH, [
    Field::email("email").required(),
    Field::password("password", password).required(),
    Field::password("again", password).required(),
])
// Your own rule that checks two fields together. The error shows on the “again” field.
.check("again", |values| {
    let same = values.text("password") == values.text("again");
    // If the passwords differ this error code is returned; you write its sentence.
    (!same).then_some(Code::Custom("passwords_differ"))
})
// The first step asks for the email and the second for the passwords.
.steps([vec!["email"], vec!["password", "again"]]);

// The second step does not open while the email is empty.
assert_eq!(form.next_step(), Err("email"));
// The next step opens once the field is filled in.
form.write("email", "ada@example.com");
assert_eq!(form.next_step(), Ok(()));
// The current step and the number of steps. Counting starts at zero.
assert_eq!((form.step(), form.step_count()), (1, 2));
```

## Choices and files

You hold and send the content of a file; the form shows its name, size and state. A file that does not fit is not added to the list and the reason appears on the field.

```rust
use turevia::form::{Field, FileState, Form};
use turevia::locale::Locale;
use turevia::validation::{Code, CountRule, FileRule};

// PDF files of at most 5 MB.
let papers = FileRule::new().max_size(5 * 1024 * 1024).kinds(&["pdf"]);
let mut form = Form::new(Locale::TURKISH, [
    // A single choice.
    Field::choice("city").required(),
    // At least two days must be chosen.
    Field::choices("days", CountRule::new().min(2)),
    // At most three files can be added.
    Field::files("papers", papers, CountRule::new().max(3)),
]);

// Chooses a city from the list.
form.choose("city", Some("ankara"));
// Chooses the day; calling it again takes the choice back.
form.toggle("days", "monday");
form.toggle("days", "friday");

// Adds the file with its name and size; you send the content yourself.
let id = form.add_file("papers", "report.pdf", 2048).unwrap();
// 40 percent of the file has been sent.
form.set_file("papers", id, FileState::Sending(40));

// A file that is not a PDF is not added; its error shows under the field.
assert_eq!(form.add_file("papers", "photo.png", 2048), None);
assert_eq!(form.error("papers").unwrap().code, Code::WrongFileType);
```

`widget` sets how choice fields look:

| `widget` | How it looks |
| --- | --- |
| Not given | A list that opens for a single choice, checkboxes for a multiple choice |
| `Radios` | A single choice with all options visible |
| `Search` | A list that narrows while typing; use it when there are many options |
| `Transfer` | Moving between two lists for a multiple choice |
| `Switch` | A switch instead of a checkbox |

The empty row at the start of the drop-down list removes the choice. If one of the options is always chosen, turn it off with `empty_row`. To write your own text, such as “All branches”, in place of the “Choose” shown while nothing is chosen, use `empty_text`. On Android and iPhone they are called `emptyRow` and `emptyText`; there, unless you say otherwise, only a field that is not required has the empty row.

## When the language changes

`change_locale` rewrites the numbers, dates and times it can read for the new language. Text that cannot be read stays the same, and its error stays until the user changes it.

## An unfinished form

If the user leaves before finishing the form, what they typed can be kept. `draft` gives the text to keep and `offer_draft` offers it to the user at the next start. The store and examples for the four platforms are in [Preferences and drafts](store.md).

## Limits

- If you use a name that is not in the form, the program stops and says which name.
- Your server must check the values as well.
- What was typed and the names of files do not appear in debug output. Keeping the values you take from `values` out of your logs is up to you.
