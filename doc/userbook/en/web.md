# Web components

The web components are written with Leptos. The same component is drawn in the browser and on the server.

```toml
[dependencies]
leptos = { version = "0.8", features = ["csr"] }
turevia = { version = "0.1", features = ["fonts", "web"] }
```

For a page prepared on the server, use the `ssr` feature on the server and `hydrate` in the browser instead of `csr`. Serve the font files from the address you give to `fonts::css`.

If your site runs under a security policy that says `style-src 'self'`, write the text of `fonts::css` and `style` into a `.css` file you serve, not into `<style>`. The components set their own sizes and colors in a way this policy does not block. On a page prepared on the server, these sizes apply once the program starts in the browser.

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
    // Light or dark look; `System` follows the setting of the computer.
    let look = RwSignal::new(Look::System);
    // True while saving goes on.
    let saving = RwSignal::new(false);
    view! {
        // The typefaces, the colors and the sizes.
        <style inner_html=fonts::css(&fonts::ALL, "/fonts") + &style(&Theme::ALL)></style>
        // All components stand inside this.
        <ThemeRoot theme=Theme::TUREVIA look>
            // A framed box.
            <Card>
                <Button
                    // The text of the button; it changes with the language too.
                    label=text(|w: &Words| w.save)
                    // It is colored because it is the main action on the screen.
                    kind=ButtonKind::Primary
                    icon=Icon::Save
                    // While the work goes on the button shows a turning icon and cannot be pressed again.
                    busy=saving
                    // Runs when the button is pressed.
                    on_press=move || saving.set(true)
                />
                // A button without a kind shows the second action.
                <Button label=text(|w: &Words| w.cancel) on_press=move || saving.set(false) />
            </Card>
        </ThemeRoot>
    }
}
```

Every component lives inside `ThemeRoot`, which sets the theme, the look, the language and the writing direction. Changing them does not reload the page. Without `locale`, the browser's language is used, or English if that language is not ready. If you prepare the page on the server, choose the language from the `Accept-Language` header with `Locale::choose` and pass it to `ThemeRoot`; in the browser, `browser_locale()` gives the same language.

`text` gives a text in the language of the interface and changes with it. `Words` holds the ready words. Put your own texts in translation files rather than writing a label in one language in the code. `ShopTexts` in the examples is the text set of the application; it is declared once, as shown in [Language, numbers and dates](locale.md#texts-and-translations).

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
use shop::ShopTexts;
use turevia::messages::Words;
use turevia::theme::{Icon, Look};
use turevia::web::{IconButton, Segments, Tooltip, text, use_locale};

#[component]
fn Tools() -> impl IntoView {
    // The current language of the interface.
    let locale = use_locale();
    let look = RwSignal::new(Look::System);
    // The options: first the value, then the text shown on the screen.
    let options = Signal::derive(move || {
        // Ready words in the language of the interface.
        let words = Words::of(&locale.get());
        let names = [words.system, words.light, words.dark].map(str::to_owned);
        Look::ALL.into_iter().zip(names).collect::<Vec<_>>()
    });
    view! {
        // Options side by side; one is always chosen.
        <Segments
            name="look"
            label=text(|w: &Words| w.look)
            options
            // The chosen value.
            selected=look
            // Runs when the user presses another option.
            on_select=move |value| look.set(value)
        />
        // A button that shows only its icon; the screen reader reads its text.
        <IconButton icon=Icon::Delete label=text(|w: &Words| w.delete) on_press=|| () />
        // A tooltip that opens on hover or keyboard focus.
        <Tooltip id="price-tip" text=text(|t: &ShopTexts| t.tax_included)>
            // `aria-describedby` ties the tooltip to the screen reader.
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
use shop::ShopTexts;
use turevia::form::{Field, Form, Values, Widget};
use turevia::locale::Locale;
use turevia::messages::Words;
use turevia::theme::ButtonKind;
use turevia::web::{Actions, Button, FormField, FormView, text};

#[component]
fn Join() -> impl IntoView {
    // The language, the fields and the rules of the form.
    let form = RwSignal::new(Form::new(Locale::ENGLISH, [
        // A required email field.
        Field::email("email").required(),
        // An optional date field.
        Field::date("birthday", Default::default()),
        // A required field chosen from a list.
        Field::choice("city").required(),
    ]));
    let ankara = text(|t: &ShopTexts| t.ankara);
    let izmir = text(|t: &ShopTexts| t.izmir);
    // The options: first the stored value, then the text shown.
    let cities = Signal::derive(move || {
        vec![("ankara".to_owned(), ankara.get()), ("izmir".to_owned(), izmir.get())]
    });
    view! {
        // Runs only if all fields are right.
        <FormView id="join" form on_submit=move |values: Values| {
            // This is where you send the value to the server.
            let _email = values.text("email");
            // Tells that saving has ended; give `false` if it failed.
            form.update(|form| form.finish(true));
        }>
            // The field itself decides the kind of box, its label and its error.
            <FormField name="email" label=text(|w: &Words| w.email) />
            <FormField name="birthday" label=text(|t: &ShopTexts| t.birthday) />
            <FormField
                name="city"
                label=text(|t: &ShopTexts| t.city)
                options=cities
                // The options are searched by typing.
                widget=Widget::Search
            />
            // The buttons at the bottom of the form.
            <Actions>
                <Button
                    label=text(|w: &Words| w.save)
                    kind=ButtonKind::Primary
                    // This button and the Enter key send the form.
                    submit=true
                    // The button waits while the form is being sent.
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
- Fields are placed in one to four columns by the width of the page. Long text, IBANs, files and multiple choice take the whole row; you can change this with `wide`. Put the buttons in `Actions` and write the button of the main action last.
- “Optional” is written by itself in the label of a field that is not required.

[`widget`](form.md#choices-and-files) sets how choice fields look.

### Files and steps

- `on_file` gives every file that enters the list and its number. You send the file and report the progress with `Form::set_file`. `on_retry` is called when a file that could not be sent is tried again.
- In a form with steps, put the fields of each step in a `FormStep` and show the names of the steps with `FormSteps`. Until the last step the `submit` button goes to the next step. Call `Form::back` to go back.
- `Details` lists labels and values for reading.

You can also use the boxes without a form: `TextBox`, `Checkbox`, `Radios`, `Checks`, `Select`, `SearchSelect`, `SearchChecks`, `Transfer`, `Calendar`, `TimeList`, `Range`, `ColorBox` and `FilePicker`. Put them in a `FieldFrame` to tie the label and the error.

## Feedback

Show finished work with a notice, an action with heavy results with a confirm window, and a lasting problem with an alert strip.

```rust
use leptos::prelude::*;
use shop::ShopTexts;
use turevia::messages::Words;
use turevia::theme::Icon;
use turevia::web::{Button, Confirm, Notice, text, use_locale, use_notices};

#[component]
fn EmptyBasket() -> impl IntoView {
    let locale = use_locale();
    // The notices that appear at the corner of the screen.
    let notices = use_notices();
    // Whether the confirmation dialog is open.
    let asking = RwSignal::new(false);
    // Runs when the user confirms.
    let empty = move || {
        asking.set(false);
        // The language is read at that moment; the notice is written in it.
        let undo = Words::of(&locale.get_untracked()).undo;
        let basket = ShopTexts::of(&locale.get_untracked()).basket;
        // The notice that the work is done; write what “Undo” should do in place of `|| ()`.
        notices.show(Notice::success(basket).action(undo, || ()));
    };
    view! {
        <Button
            label=text(|w: &Words| w.delete)
            icon=Icon::Delete
            // It does not delete at once; it asks first.
            on_press=move || asking.set(true)
        />
        // The confirmation dialog.
        <Confirm
            open=asking
            title=text(|t: &ShopTexts| t.basket)
            text=text(|t: &ShopTexts| t.tax_included)
            // The text of the confirming button.
            action=text(|w: &Words| w.delete)
            on_confirm=empty
            // Runs on cancel or when Esc is pressed.
            on_close=move || asking.set(false)
        />
    }
}
```

- The time and order of a notice are set by themselves. An error shown with `Notice::error` stays until the user closes it.
- The notices stand at the bottom right. Change their place and their filled, outlined or soft look with `notices.set_style(NoticeStyle::new(NoticePlace::Top, NoticeLook::Soft))`. `without_close` takes the cross away; it still stands on an error, which does not close by itself.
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
