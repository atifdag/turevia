# Web components

The web components are written with Leptos. The same component is drawn in the browser and on the server.

```toml
[dependencies]
leptos = { version = "0.8", features = ["csr"] }
turevia = { git = "https://github.com/atifdag/turevia", features = ["fonts", "web"] }
```

For a page prepared on the server, use the `ssr` feature on the server and `hydrate` in the browser instead of `csr`. Serve the font files from the address you give to `fonts::css`.

If you build the page with Trunk, write this in `Trunk.toml`. Without it, Safari downloads the program twice:

```toml
[build]
pattern_preload = ""
```

```rust
use leptos::prelude::*;
use turevia::fonts;
use turevia::messages::Words;
use turevia::theme::{ButtonKind, Icon, Look, Theme};
use turevia::web::{Button, Card, ThemeRoot, style, text};

#[component]
fn App() -> impl IntoView {
    let look = RwSignal::new(Look::System);
    let saving = RwSignal::new(false);
    view! {
        <style inner_html=fonts::css(&fonts::ALL, "/fonts") + &style(&Theme::ALL)></style>
        <ThemeRoot theme=Theme::TUREVIA look>
            <Card>
                <Button
                    label=text(|w: &Words| w.save)
                    kind=ButtonKind::Primary
                    icon=Icon::Save
                    busy=saving
                    on_press=move || saving.set(true)
                />
                <Button label=text(|w: &Words| w.cancel) on_press=move || saving.set(false) />
            </Card>
        </ThemeRoot>
    }
}
```

Every component lives inside `ThemeRoot`, which sets the theme, the look, the language and the writing direction. Changing them does not reload the page. Without `locale`, the browser's language is used, or English if that language is not ready. If you prepare the page on the server, choose the language from the `Accept-Language` header with `Locale::choose` and pass it to `ThemeRoot`; in the browser, `browser_locale()` gives the same language.

`text` gives a text in the language of the interface and changes with it. `Words` holds the ready words. Put your own texts in translation files rather than writing a label in one language in the code.

## Buttons

| Kind | Use |
| --- | --- |
| `Primary` | The main action on the screen. Have only one per screen. |
| `Secondary` | The second action; used when you do not name a kind. |
| `Quiet` | An action that stays in the background, such as “Cancel” or “Details”. |
| `Danger` | An action that is hard to undo, such as deleting. |

- Set `busy` to true while work is in progress: the button ignores presses, shows a spinning icon and keeps the keyboard focus.
- `disabled` turns the button off.
- `submit` makes the button send the form it is in.
- `tip` is an extra explanation, shown in a tooltip and read by screen readers.

## Choices, icon buttons and tooltips

```rust
use leptos::prelude::*;
use turevia::messages::Words;
use turevia::theme::{Icon, Look};
use turevia::web::{IconButton, Segments, Tooltip, text, use_locale};

turevia::locale::texts! {
    pub struct ShopTexts { basket, price, tax, items }
    "en" = "texts/en.ftl",
    "tr" = "texts/tr.ftl",
    "ar" = "texts/ar.ftl",
}

#[component]
fn Tools() -> impl IntoView {
    let locale = use_locale();
    let look = RwSignal::new(Look::System);
    let options = Signal::derive(move || {
        let words = Words::of(&locale.get());
        let names = [words.system, words.light, words.dark].map(str::to_owned);
        Look::ALL.into_iter().zip(names).collect::<Vec<_>>()
    });
    view! {
        <Segments
            name="look"
            label=text(|w: &Words| w.look)
            options
            selected=look
            on_select=move |value| look.set(value)
        />
        <IconButton icon=Icon::Delete label=text(|w: &Words| w.delete) on_press=|| () />
        <Tooltip id="price-tip" text=text(|t: &ShopTexts| t.tax)>
            <a href="/price" aria-describedby="price-tip">{text(|t: &ShopTexts| t.price)}</a>
        </Tooltip>
    }
}
```

- One option of `Segments` is always selected. `name` must be unique on the page. The arrow keys change the selection, and swap direction in right-to-left languages.
- The optional `icon` puts an icon in front of the text of an option: `icon=|folder| Icon::Folder`.
- The `label` of an `IconButton` is not visible, but screen readers read it and the tooltip shows it.
- `Tooltip` adds a tooltip to your own element. The element must be reachable with the keyboard. Do not put information people must know only in a tooltip.

## Form

`FormView` shows a [form](form.md) on the page. `FormField` draws the box that suits the kind of field and ties the label, the explanation and the error to it. The form takes the language of the interface by itself.

```rust
use leptos::prelude::*;
use turevia::form::{Field, Form, Values, Widget};
use turevia::locale::Locale;
use turevia::messages::Words;
use turevia::theme::ButtonKind;
use turevia::web::{Actions, Button, FormField, FormView, text};

turevia::locale::texts! {
    pub struct JoinTexts { email, birthday, city, ankara, izmir }
    "en" = "texts/join/en.ftl",
    "tr" = "texts/join/tr.ftl",
    "ar" = "texts/join/ar.ftl",
}

#[component]
fn Join() -> impl IntoView {
    let form = RwSignal::new(Form::new(Locale::ENGLISH, [
        Field::email("email").required(),
        Field::date("birthday", Default::default()),
        Field::choice("city").required(),
    ]));
    let ankara = text(|t: &JoinTexts| t.ankara);
    let izmir = text(|t: &JoinTexts| t.izmir);
    let cities = Signal::derive(move || {
        vec![("ankara".to_owned(), ankara.get()), ("izmir".to_owned(), izmir.get())]
    });
    view! {
        <FormView id="join" form on_submit=move |values: Values| {
            let _email = values.text("email");
            form.update(|form| form.finish(true));
        }>
            <FormField name="email" label=text(|t: &JoinTexts| t.email) />
            <FormField name="birthday" label=text(|t: &JoinTexts| t.birthday) />
            <FormField
                name="city"
                label=text(|t: &JoinTexts| t.city)
                options=cities
                widget=Widget::Search
            />
            <Actions>
                <Button
                    label=text(|w: &Words| w.save)
                    kind=ButtonKind::Primary
                    submit=true
                    busy=Signal::derive(move || form.with(Form::is_sending))
                />
            </Actions>
        </FormView>
    }
}
```

- Submitting checks the fields. If there is an error the focus goes to the first wrong field, otherwise `on_submit` takes the values.
- The form is locked while saving. When it ends, report the result with `finish`. What was written is kept; `finish(true)` counts it as saved.
- Give the sentences for your own error codes with `explain`.
- `help` is the explanation below the box and `unit` is the unit next to it. `autocomplete` says what the browser can fill in: `name`, `new-password`.
- Fields are placed in one to four columns by the width of the page. Long text, files and multiple choice take the whole row; you can change this with `wide`. Put the buttons in `Actions` and write the button of the main action last.
- “Optional” is written by itself in the label of a field that is not required.

`widget` sets how choice fields look:

| `widget` | How it looks |
| --- | --- |
| Not given | A list that opens for a single choice, checkboxes for a multiple choice |
| `Radios` | A single choice with all options visible |
| `Search` | A list that narrows while typing; use it when there are many options |
| `Transfer` | Moving between two lists for a multiple choice |
| `Switch` | A switch instead of a checkbox |

### Files and steps

- `on_file` gives every file that enters the list and its number. You send the file and report the progress with `Form::set_file`. `on_retry` is called when a file that could not be sent is tried again.
- In a form with steps, put the fields of each step in a `FormStep` and show the names of the steps with `FormSteps`. Until the last step the `submit` button goes to the next step. Call `Form::back` to go back.
- `Details` lists labels and values for reading.

You can also use the boxes without a form: `TextBox`, `Checkbox`, `Radios`, `Checks`, `Select`, `SearchSelect`, `SearchChecks`, `Transfer`, `Calendar`, `TimeList`, `Range`, `ColorBox` and `FilePicker`. Put them in a `FieldFrame` to tie the label and the error.

## Feedback

Show finished work with a notice, an action with heavy results with a confirm window, and a lasting problem with an alert strip.

```rust
use leptos::prelude::*;
use turevia::messages::Words;
use turevia::theme::Icon;
use turevia::web::{Button, Confirm, Notice, text, use_locale, use_notices};

turevia::locale::texts! {
    pub struct ShopTexts { basket, price, tax, items }
    "en" = "texts/en.ftl",
    "tr" = "texts/tr.ftl",
    "ar" = "texts/ar.ftl",
}

#[component]
fn EmptyBasket() -> impl IntoView {
    let locale = use_locale();
    let notices = use_notices();
    let asking = RwSignal::new(false);
    let empty = move || {
        asking.set(false);
        let undo = Words::of(&locale.get_untracked()).undo;
        let basket = ShopTexts::of(&locale.get_untracked()).basket;
        notices.show(Notice::success(basket).action(undo, || ()));
    };
    view! {
        <Button
            label=text(|w: &Words| w.delete)
            icon=Icon::Delete
            on_press=move || asking.set(true)
        />
        <Confirm
            open=asking
            title=text(|t: &ShopTexts| t.basket)
            text=text(|t: &ShopTexts| t.tax)
            action=text(|w: &Words| w.delete)
            on_confirm=empty
            on_close=move || asking.set(false)
        />
    }
}
```

- The time, order and place of a notice are set by themselves. An error shown with `Notice::error` stays until the user closes it.
- Write the action and the record in the title of `Confirm`, and the name of the action in the `action` button. Give `busy` while the work goes on; the window does not close and the button cannot be pressed again.
- `ConfirmDelete` asks before deleting a record that cannot be brought back. It opens when you write the short name of the record and its name on the screen into `asked`; its texts are ready.
- `Dialog` shows any content in a window that opens in front. `on_close` is called when the user wants to close it; you change `open` yourself.

| Part | When |
| --- | --- |
| `Alert` | A problem goes on and affects the page. Put the button that solves it inside. |
| `Progress` | Long work. If you do not know the percentage, leave out `value` and the line moves. |
| `Loading` | A short wait. It is not seen for work shorter than 0.3 seconds. |
| `Skeleton` | A list loads for the first time. |
| `EmptyState` | There is nothing to show. Put the button of what can be done inside. |
| `Badge` | The state of a record: “Paid”, “Draft”. Give `active` for a record in use; the badge is filled with the accent color of the theme. |
| `CountBadge` | The number or dot at the corner of an item. Give its full name with `label`: “3 unread messages”. |

## Layout

| Component | Purpose |
| --- | --- |
| `Card` | Groups related content on an opaque surface. |
| `Glass` | The glass surface of a bar fixed to the top of the page. It becomes opaque when transparency is reduced. |
| `ScrollArea` | Scrolls content that does not fit inside its own area; screen readers read its `label`. |
| `Separator` | Separates sections with a line. |
| `IconView` | Draws an icon on its own. Screen readers skip it, so put text next to it. |

## Testing your app

The components give their role and visible name to screen readers and to tests in the same way. In a browser test, find an element by its role and name, not by its CSS class; classes can change between versions. With Playwright:

```js
import { expect, test } from "@playwright/test";

test.use({ locale: "en-US" });

test("an empty form is not sent", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("button", { name: "Save" }).click();
  const email = page.getByRole("textbox", { name: "Email" });
  await expect(email).toBeFocused();
  await expect(email).toHaveAttribute("aria-invalid", "true");
});
```

- The interface opens in the language of the browser. In the test, choose the language with `locale` and write the names in that language.
- The box of a field has the identity `<form id>-<field name>`: `#join-email` in the `join` form.
