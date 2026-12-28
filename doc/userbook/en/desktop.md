# Desktop components

The desktop components are written with Iced and run on Windows, macOS and Linux.

```toml
[dependencies]
iced = "0.14"
turevia = { git = "https://github.com/atifdag/turevia", features = ["desktop", "fonts"] }
```

```rust,no_run
use iced::window::{self, Id};
use iced::{Element, Subscription, Task};
use turevia::desktop::{self, Button, Reader, Ui};
use turevia::fonts;
use turevia::locale::Locale;
use turevia::theme::{ButtonKind, Icon, Theme};

struct Texts {
    title: &'static str,
    save: &'static str,
}

fn texts(locale: Locale) -> Texts {
    match locale.id {
        "tr" => Texts { title: "Kayıt", save: "Kaydet" },
        "ar" => Texts { title: "التسجيل", save: "حفظ" },
        _ => Texts { title: "Record", save: "Save" },
    }
}

#[derive(Default)]
struct App {
    reader: Reader,
    saving: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Opened(Id),
    Reader,
    Tab(bool),
    Save,
    Closed,
}

fn main() -> iced::Result {
    let mut app = iced::daemon(App::open, App::update, App::view)
        .title(|_: &App, _| texts(ui().locale).title.to_owned())
        .theme(|_: &App, _| ui().iced())
        .subscription(App::listen);
    for family in fonts::ALL {
        app = app.font(family.regular).font(family.semibold);
    }
    app.run()
}

fn ui() -> Ui {
    Ui::new(Theme::TUREVIA, false)
}

impl App {
    fn open() -> (Self, Task<Message>) {
        let (_, open) = window::open(window::Settings {
            visible: false,
            ..window::Settings::default()
        });
        (Self::default(), open.map(Message::Opened))
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Opened(id) => {
                let show = window::set_mode(id, window::Mode::Windowed);
                return self.reader.attach(id).chain(show);
            }
            Message::Tab(back) => return desktop::tab(back),
            Message::Save => self.saving = true,
            Message::Closed => return iced::exit(),
            Message::Reader => {}
        }
        Task::none()
    }

    fn listen(&self) -> Subscription<Message> {
        Subscription::batch([
            desktop::tabs().map(Message::Tab),
            self.reader.requests().map(|()| Message::Reader),
            window::close_events().map(|_| Message::Closed),
        ])
    }

    fn view(&self, _window: Id) -> Element<'_, Message> {
        let ui = ui();
        let texts = texts(ui.locale);
        let save = Button::new(&ui, texts.save)
            .kind(ButtonKind::Primary)
            .icon(Icon::Save)
            .busy(self.saving)
            .on_press(Message::Save);
        let content = ui.ground(false, ui.card(save));
        self.reader.screen(texts.title, 1.0, content)
    }
}
```

- `Ui` carries the theme, the dark or light look and the language; every component takes it. The language is the operating system's, or English if that language is not ready. Change the `locale` field for another language.
- Your application supplies labels such as `Save`; the library does not translate them. Take your texts from the selected language as in the example: the labels then appear in the language of the interface.
- Your application loads the typeface. If you load your own, write its name in the theme's `font` field.

## Keyboard and screen readers

Iced itself supports neither moving with Tab nor screen readers. The example above turns both on:

1. Open the window hidden and show it when `Reader::attach` finishes. On Windows, a visible window can no longer be connected.
2. Wrap the whole screen with `Reader::screen`. The second value is the `scale_factor` you give to Iced.
3. Turn on the `Reader::requests` and `tabs` subscriptions. Pass the value from `tabs` to the `tab` function.

Each window has its own `Reader`. Wrap an element you draw yourself with `Part`: screen readers read its role and name, `keys` gives it keyboard focus, and `tip` adds a tooltip.

## Buttons and choices

```rust
use iced::Element;
use turevia::desktop::{Button, Segments, Ui};
use turevia::locale::Locale;
use turevia::theme::{Icon, Look};

struct Texts {
    look: &'static str,
    looks: [&'static str; 3],
    delete: &'static str,
}

fn texts(locale: Locale) -> Texts {
    match locale.id {
        "tr" => Texts {
            look: "Görünüm",
            looks: ["Sistem", "Açık", "Koyu"],
            delete: "Sil",
        },
        "ar" => Texts {
            look: "المظهر",
            looks: ["النظام", "فاتح", "داكن"],
            delete: "حذف",
        },
        _ => Texts {
            look: "Look",
            looks: ["System", "Light", "Dark"],
            delete: "Delete",
        },
    }
}

#[derive(Clone)]
enum Message {
    Look(Look),
    Delete,
}

fn tools<'a>(ui: &Ui, look: Look) -> Element<'a, Message> {
    let texts = texts(ui.locale);
    let options = Look::ALL.into_iter().zip(texts.looks.map(str::to_owned));
    ui.row(vec![
        Segments::new(ui, texts.look, options, &look, Message::Look).into(),
        Button::only_icon(ui, Icon::Delete, texts.delete)
            .on_press(Message::Delete)
            .into(),
    ])
    .into()
}
```

| Kind | Use |
| --- | --- |
| `Primary` | The main action on the screen. Have only one per screen. |
| `Secondary` | The second action; used when you do not name a kind. |
| `Quiet` | An action that stays in the background, such as “Cancel” or “Details”. |
| `Danger` | An action that is hard to undo, such as deleting. |

- A button without `on_press` is disabled.
- Set `busy` to true while work is in progress: the button ignores presses, shows a spinning icon and keeps the keyboard focus.
- `tip` is an extra explanation, shown in a tooltip and read by screen readers. Do not put information people must know only in a tooltip.
- One option of `Segments` is always selected. The arrow keys change the selection, and swap direction in right-to-left languages.

## Layout

| `Ui` function | Purpose |
| --- | --- |
| `row`, `column` | Arrange items in reading direction; order and alignment turn by themselves in right-to-left languages. |
| `text`, `muted`, `strong_text`, `title` | Text in the theme's typeface and color |
| `card` | Groups related content on an opaque surface. |
| `scroll` | Scrolls content that does not fit. It takes focus with Tab and scrolls with the arrow keys; screen readers read its name. |
| `separator` | Separates sections with a line. |
| `icon` | Draws an icon on its own. Screen readers skip it, so put text next to it. |
| `ground` | The background of the window; glass if you want it. |

## The user's computer settings

`settings` reads the text size and whether motion is reduced. Give the text size to Iced's `scale_factor`, and the motion setting to the `still` field of `Ui`. Read the settings when the window opens and when the user returns to it. macOS does not tell applications the text size.

For a glass background, open the window with `transparent: true` and `blur: true`, and pass the value from `glass` to `ground`. Glass appears on Windows 11 and macOS; on Linux, and when the user has turned transparency off, the background is opaque.
