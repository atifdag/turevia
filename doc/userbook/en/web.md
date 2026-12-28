# Web components

The web components are written with Leptos. The same component is drawn in the browser and on the server.

```toml
[dependencies]
leptos = { version = "0.8", features = ["csr"] }
turevia = { git = "https://github.com/atifdag/turevia", features = ["fonts", "web"] }
```

For a page prepared on the server, use the `ssr` feature on the server and `hydrate` in the browser instead of `csr`. Serve the font files from the address you give to `fonts::css`.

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
- The `label` of an `IconButton` is not visible, but screen readers read it and the tooltip shows it.
- `Tooltip` adds a tooltip to your own element. The element must be reachable with the keyboard. Do not put information people must know only in a tooltip.

## Layout

| Component | Purpose |
| --- | --- |
| `Card` | Groups related content on an opaque surface. |
| `Glass` | The glass surface of a bar fixed to the top of the page. It becomes opaque when transparency is reduced. |
| `ScrollArea` | Scrolls content that does not fit inside its own area; screen readers read its `label`. |
| `Separator` | Separates sections with a line. |
| `IconView` | Draws an icon on its own. Screen readers skip it, so put text next to it. |
