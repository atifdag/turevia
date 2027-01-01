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

let mut form = Form::new(Locale::TURKISH, [
    Field::text("name").required(),
    Field::email("email").required(),
    Field::checkbox("news"),
]);

form.write("name", "Ada");
form.write("email", "ada@");
form.leave("email");
assert_eq!(form.error("email").unwrap().code, Code::InvalidEmail);
assert_eq!(form.submit(), Submit::Wrong("email"));

form.write("email", "ada@example.com");
let Submit::Ready(values) = form.submit() else { panic!() };
assert_eq!(values.text("email"), Some("ada@example.com"));
assert!(!values.flag("news"));

form.finish(false);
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
| `text`, `text_with`, `long_text`, `password`, `email`, `phone`, `identity_number`, `color` | `values.text(name)` |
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

let password = TextRule::new().min(8);
let mut form = Form::new(Locale::TURKISH, [
    Field::email("email").required(),
    Field::password("password", password).required(),
    Field::password("again", password).required(),
])
.check("again", |values| {
    let same = values.text("password") == values.text("again");
    (!same).then_some(Code::Custom("passwords_differ"))
})
.steps([vec!["email"], vec!["password", "again"]]);

assert_eq!(form.next_step(), Err("email"));
form.write("email", "ada@example.com");
assert_eq!(form.next_step(), Ok(()));
assert_eq!((form.step(), form.step_count()), (1, 2));
```

## Choices and files

You hold and send the content of a file; the form shows its name, size and state. A file that does not fit is not added to the list and the reason appears on the field.

```rust
use turevia::form::{Field, FileState, Form};
use turevia::locale::Locale;
use turevia::validation::{Code, CountRule, FileRule};

let papers = FileRule::new().max_size(5 * 1024 * 1024).kinds(&["pdf"]);
let mut form = Form::new(Locale::TURKISH, [
    Field::choice("city").required(),
    Field::choices("days", CountRule::new().min(2)),
    Field::files("papers", papers, CountRule::new().max(3)),
]);

form.choose("city", Some("ankara"));
form.toggle("days", "monday");
form.toggle("days", "friday");

let id = form.add_file("papers", "report.pdf", 2048).unwrap();
form.set_file("papers", id, FileState::Sending(40));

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

## Limits

- If you use a name that is not in the form, the program stops and says which name.
- Your server must check the values as well.
- What was typed and the names of files do not appear in debug output. Keeping the values you take from `values` out of your logs is up to you.
