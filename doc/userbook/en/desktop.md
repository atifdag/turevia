# Desktop components

The desktop components are written with Iced and run on Windows, macOS and Linux.

```toml
[dependencies]
iced = { version = "0.14", default-features = false, features = ["thread-pool"] }
turevia = { version = "0.1", features = ["desktop", "fonts", "gpu"] }
```

```rust,no_run
use iced::window::{self, Id};
use iced::{Element, Subscription, Task};
use shop::ShopTexts;
use turevia::desktop::{self, Button, Reader, Ui};
use turevia::fonts;
use turevia::messages::Words;
use turevia::theme::{ButtonKind, Icon, Theme};

// What the app remembers.
#[derive(Default)]
struct App {
    // The connection to the screen reader.
    reader: Reader,
    // True while saving goes on.
    saving: bool,
}

// The events that can happen in the app. Every event arrives at `update`.
#[derive(Debug, Clone)]
enum Message {
    // The window was opened.
    Opened(Id),
    // The screen reader asked for something.
    Reader,
    // The Tab key was pressed; `true` if Shift was held too.
    Tab(bool),
    // The “Save” button was pressed.
    Save,
    // The window was closed.
    Closed,
}

// Sets up and starts the app: Iced calls the functions below when needed.
fn main() -> iced::Result {
    let mut app = iced::daemon(App::open, App::update, App::view)
        // The title of the window.
        .title(|_: &App, _| ShopTexts::of(&ui().locale).basket.to_owned())
        // Gives the colors of the theme to the window too.
        .theme(|_: &App, _| ui().iced())
        // The events to listen to.
        .subscription(App::listen);
    // Loads the ready typefaces in their regular and bold forms.
    for family in fonts::ALL {
        app = app.font(family.regular).font(family.semibold);
    }
    app.run()
}

// Theme and look. For the dark look write `true` instead of `false`. The language comes from the computer.
fn ui() -> Ui {
    Ui::new(Theme::TUREVIA, false)
}

impl App {
    // The start: opens the window and gives the first values.
    fn open() -> (Self, Task<Message>) {
        let (_, open) = window::open(window::Settings {
            // The window stays hidden until the screen reader is connected.
            visible: false,
            ..window::Settings::default()
        });
        // `Message::Opened` arrives when the window is open.
        (Self::default(), open.map(Message::Opened))
    }

    // Handles the event and changes the values. The screen is drawn again afterwards.
    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            // Connects the screen reader first, then shows the window.
            Message::Opened(id) => {
                let show = window::set_mode(id, window::Mode::Windowed);
                // `chain` keeps the order: the window does not appear before the connection is made.
                return self.reader.attach(id).chain(show);
            }
            // Moves to the next or the previous component with the keyboard.
            Message::Tab(back) => return desktop::tab(back),
            // You start saving here; the button goes into its waiting state.
            Message::Save => self.saving = true,
            // Ends the program when the window is closed.
            Message::Closed => return iced::exit(),
            // Nothing to do; the request is answered when the screen is drawn again.
            Message::Reader => {}
        }
        // No other work is left to do.
        Task::none()
    }

    // The events the app listens to; each one goes to `update`.
    fn listen(&self) -> Subscription<Message> {
        Subscription::batch([
            // The Tab key: for moving between the components with the keyboard.
            desktop::tabs().map(Message::Tab),
            // The requests of the screen reader arrive here.
            self.reader.requests().map(|()| Message::Reader),
            // The closing of the window: for ending the program.
            window::close_events().map(|_| Message::Closed),
        ])
    }

    // Draws the screen from the current values.
    fn view(&self, _window: Id) -> Element<'_, Message> {
        // All components take the theme and the language from here.
        let ui = ui();
        let title = ShopTexts::of(&ui.locale).basket;
        let save = Button::new(&ui, Words::of(&ui.locale).save)
            // It is colored because it is the main action on the screen.
            .kind(ButtonKind::Primary)
            .icon(Icon::Save)
            // While the work goes on the button shows a turning icon and cannot be pressed again.
            .busy(self.saving)
            // Without this line the button cannot be pressed.
            .on_press(Message::Save);
        // The ground of the window with a card on it. For a glass ground give `true` instead of `false`.
        let content = ui.ground(false, ui.card(save));
        // Gives the screen to the window and the screen reader. `1.0` is the zoom.
        self.reader.screen(title, 1.0, content)
    }
}
```

- `Ui` carries the theme, the dark or light look and the language; every component takes it. The language is the operating system's, or English if that language is not ready. Change the `locale` field for another language.
- `Words` gives the ready words in the language of the interface. Put your own texts in translation files rather than writing a label in one language in the code. `ShopTexts` in the examples is the text set of the application; it is declared once, as shown in [Language, numbers and dates](locale.md#texts-and-translations).
- Your application loads the typeface. If you load your own, write its name in the theme's `font` field. A theme without a typeface is drawn with that of the system; on Linux `window_settings` reads it, so open the window with these settings.
- The ready themes are only defaults. Give your own theme to `Ui::new` as well, and add it with its name to the list you give `look_menu` so that the user can choose it. [Appearance](appearance.md#themes) explains how to write a theme.

## Keyboard and screen readers

Iced itself supports neither moving with Tab nor screen readers. The example above turns both on:

1. Open the window hidden and show it when `Reader::attach` finishes. On Windows, a visible window can no longer be connected.
2. Wrap the whole screen with `Reader::screen`. The second value is the `scale_factor` you give to Iced.
3. Turn on the `Reader::requests` and `tabs` subscriptions. Pass the value from `tabs` to the `tab` function.

Each window has its own `Reader`. Wrap an element you draw yourself with `Part`: screen readers read its role and name, `keys` gives it keyboard focus, and `tip` adds a tooltip. Give its state with `selected`, `checked`, `expanded`, `value`, `level` and `disabled`. Take what the screen reader or dictation writes with `on_write`; `TextBox`, `LongText` and the code box take it by themselves.

## Buttons and choices

```rust
use iced::Element;
use turevia::desktop::{Button, Segments, Ui};
use turevia::messages::Words;
use turevia::theme::{Icon, Look};

// The events that can happen on the screen.
#[derive(Clone)]
enum Message {
    // A look was chosen: System, Light or Dark.
    Look(Look),
    // The delete button was pressed.
    Delete,
}

// `look` is the look chosen now.
fn tools<'a>(ui: &Ui, look: Look) -> Element<'a, Message> {
    let words = Words::of(&ui.locale);
    // The texts of the options, in the same order as `Look::ALL`.
    let names = [words.system, words.light, words.dark].map(str::to_owned);
    let options = Look::ALL.into_iter().zip(names);
    // Puts the components side by side.
    ui.row(vec![
        // Options side by side; one is always chosen.
        Segments::new(ui, words.look, options, &look, Message::Look).into(),
        // A button that shows only its icon; the screen reader reads its text.
        Button::only_icon(ui, Icon::Delete, words.delete)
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

## Form

`FormView` shows a [form](form.md) in the window. `field` draws the box that fits the kind of the field and ties the label, the explanation and the error to it. Your app holds the form; it works the event into the form with `apply` and runs the task that comes back.

```rust
use iced::{Element, Task};
use shop::ShopTexts;
use turevia::desktop::{FormAnswer, FormEvent, FormView, Ui, add_files};
use turevia::form::{Field, Form, Widget};
use turevia::locale::Locale;
use turevia::messages::Words;

// The language, the fields and the rules of the form.
fn join(locale: Locale) -> Form {
    Form::new(locale, [
        // A required email field.
        Field::email("email").required(),
        // An optional date field.
        Field::date("birthday", Default::default()),
        // A required field chosen from a list.
        Field::choice("city").required(),
    ])
}

// Draws the screen from the current values.
fn view<'a>(ui: &Ui, form: &'a Form) -> Element<'a, FormEvent> {
    let texts = ShopTexts::of(&ui.locale);
    // The options: first the stored value, then the text shown.
    let cities = [("ankara", texts.ankara), ("izmir", texts.izmir)];
    let cities = cities.map(|(id, name)| (id.to_owned(), name.to_owned()));
    // “join” is the short name of the form; it tells two forms in the same window apart.
    let view = FormView::new(ui, form, "join", |event| event);
    // Puts the components one under another.
    ui.column(vec![
        // The fields come side by side if there is room.
        view.fields([
            // The field itself decides the kind of box and its error.
            view.field("email", Words::of(&ui.locale).email),
            view.field("birthday", texts.birthday),
            view.field("city", texts.city)
                .options(cities.to_vec())
                // The options are searched by typing.
                .widget(Widget::Search),
        ])
        .into(),
        // The button that sends the form.
        view.submit(Words::of(&ui.locale).save),
    ])
    .into()
}

// Handles the events that come from the form.
fn update(form: &mut Form, event: FormEvent) -> Task<FormEvent> {
    // `answer` is the work left to you; `task` takes the focus to the right field.
    let (answer, task) = event.apply(form);
    match answer {
        // All fields are right; the values are ready to be sent.
        Some(FormAnswer::Save(values)) => {
            // This is where you send the value to the server.
            let _email = values.text("email");
            // Tells that saving has ended; give `false` if it failed.
            form.finish(true);
        }
        // The user wants to add a file; you open the file picker here.
        Some(FormAnswer::Choose { name, .. }) => {
            let chosen = vec!["report.pdf".into()];
            // Adds the chosen files to the form; one that breaks the rules is not added.
            let _added = add_files(form, name, chosen);
        }
        _ => {}
    }
    task
}
```

- `apply` gives the work left to you: `Save` the values, let the user `Choose` files, send the files `Added` to the list, `Retry` a file.
- If you do not run the task that comes back, the focus does not go to the wrong field.
- The form is locked while saving. When it ends, report the result with `finish`.
- Call `Form::change_locale` when the language of the interface changes.
- `help` is the explanation below the box and `unit` is the unit next to it. Give the sentences for your own error codes with `explain`.
- `fields` places the fields in one to four columns by the width. Choose a field that takes the whole row with `wide`. Write the button of the main action last.
- If there is more than one form in a window, give each its own identity; it is `join` in the example.

[`widget`](form.md#choices-and-files) sets how a choice field looks.

### Files and steps

- The app opens the window for choosing files. Add the chosen places to the form with `add_files`; the example adds one file as if it were chosen. Files dropped on the field are added by themselves and come with `Added`.
- Report the progress with `Form::set_file`.
- In a form with steps, write only the fields of that step in `fields` and show the names of the steps with `steps`. Until the last step the `submit` button says “Next” and goes to the next step. `back` gives no button on the first step.
- `Ui::details` lists labels and values for reading.

You can also use the boxes without a form: `TextBox`, `PasswordBox`, `LongText`, `Checkbox`, `Radios`, `Checks`, `Select`, `SearchSelect`, `SearchChecks`, `Transfer`, `DateBox`, `Range`, `ColorBox` and `FilePicker`. Give the label, the explanation and the error with `Naming`. If the label is already written beside the box use `bare`; for a text or select box as tall as the buttons in a toolbar use `compact`. In both the label is not written but read by the screen reader.

Right-clicking a text box opens a menu with cut, copy, paste and select all; the menu key and Shift+F10 open it too. A password cannot be cut or copied. If you wrap the box with `ContextMenu`, its own menu opens over the box.

The screen reader reads the name, the value and the error of a text box; it reads the place of the caret and the selected letters only on Windows and Linux.

## Feedback

Show work that is done with a notice, an action with heavy results with a confirmation window, and a problem that goes on with an alert strip.

```rust
use iced::Element;
use shop::ShopTexts;
use turevia::desktop::{Button, Dialog, Notice, NoticeEvent, Notices, Ui};
use turevia::messages::Words;
use turevia::theme::ButtonKind;

// What the screen remembers.
#[derive(Default)]
struct Basket {
    // The notices that appear at the corner of the screen.
    notices: Notices<Message>,
    // Whether the confirmation dialog is open.
    asking: bool,
}

// The events that can happen on the screen.
#[derive(Debug, Clone)]
enum Message {
    // Open or close the confirmation dialog.
    Ask(bool),
    // The user confirmed the deletion.
    Empty,
    // The user pressed “Undo”.
    Restore,
    // The notice's own events, such as its time running out.
    Notice(NoticeEvent),
}

impl Basket {
    // Handles the event and changes the values. The screen is drawn again afterwards.
    fn update(&mut self, ui: &Ui, message: Message) {
        match message {
            Message::Ask(asking) => self.asking = asking,
            Message::Empty => {
                self.asking = false;
                let undo = Words::of(&ui.locale).undo;
                // The notice that the work is done.
                let emptied = Notice::success(ShopTexts::of(&ui.locale).basket);
                // Adds an “Undo” button to the notice and shows it.
                self.notices.show(emptied.action(undo, Message::Restore));
            }
            // This is where you bring back what was deleted.
            Message::Restore => {}
            Message::Notice(event) => {
                // If the button on the notice was pressed, its message is handled.
                if let Some(message) = self.notices.update(event) {
                    self.update(ui, message);
                }
            }
        }
    }

    // Draws the screen from the current values.
    fn view(&self, ui: &Ui) -> Element<'_, Message> {
        let (texts, words) = (ShopTexts::of(&ui.locale), Words::of(&ui.locale));
        // It does not delete at once; it asks first.
        let page = Button::new(ui, words.delete).on_press(Message::Ask(true));
        // The dialog exists only while the question is asked.
        let dialog = self.asking.then(|| {
            // It looks red because the action is hard to undo.
            let delete = Button::new(ui, words.delete).kind(ButtonKind::Danger);
            let delete = delete.on_press(Message::Empty);
            // The title, the explanation, the confirming button and the message sent on cancel.
            Dialog::confirm(ui, texts.basket, texts.tax_included, delete, Message::Ask(false))
        });
        // Shows the notices at the corner of the page.
        let page = ui.with_notices(page, &self.notices, Message::Notice);
        // Opens the dialog over the page.
        ui.with_dialog(page, dialog)
    }
}
```

- `with_notices` and `with_dialog` wrap the whole window; call them while there is no notice and no open window too. What is behind an open window cannot be used, and when it closes the focus returns to the item that opened it.
- `Notices` is kept in the state of your app. `update` gives the message of the notice whose button was pressed. The time and order of a notice are set by themselves; an error shown with `Notice::error` stays until the user closes it.
- The notices stand at the bottom right. Change their place and their filled, outlined or soft look with `notices.set_style(NoticeStyle::new(NoticePlace::Top, NoticeLook::Soft))`. `without_close` takes the cross away; it still stands on an error, which does not close by itself.
- Write the action and the record in the title of `Dialog::confirm`, and the name of the action on its button. Give `busy` to the button while the work goes on; the window does not close and the button cannot be pressed again.
- `Dialog::new` shows any content in a window that opens in front. The message you give comes when the user wants to close it; you close the window yourself. Call `wide` for content with columns and lay out the buttons at the bottom with `Ui::actions`.

| `Ui` function | When |
| --- | --- |
| `alert` | A problem goes on and affects the page. Give the button that solves it with `action`. |
| `progress` | Long work. If you do not know the percentage, give `None` and the line moves. |
| `loading` | A short wait. It is not seen for work shorter than 0.3 seconds. |
| `skeleton` | A list loads for the first time. |
| `empty` | There is nothing to show. Give the button of what can be done. |
| `badge`, `active_badge` | The state of a record: “Paid”, “Draft”. For a record in use `active_badge` is filled with the accent color of the theme. |
| `count_badge`, `dot_badge` | The number or dot at the corner of an item. Give its full name: “3 unread messages”. |

## Chart and summary card

```rust
use iced::Element;
use shop::ShopTexts;
use turevia::data::{Change, Chart, ChartKind, ColumnKind};
use turevia::desktop::{ChartView, Ui};
use turevia::locale::Currency;

// There is nothing to press on this screen.
#[derive(Debug, Clone)]
enum Message {}

fn sales(ui: &Ui) -> Element<'_, Message> {
    let texts = ShopTexts::of(&ui.locale);
    // The numbers are written as money.
    let money = ColumnKind::Money(Currency::LIRA);
    // A chart that shows two years in columns side by side.
    let chart = Chart::new(ChartKind::Columns, money, ["2025", "2026"])
        // The sales of each city in the two years, in the smallest unit of money.
        .with(texts.izmir, [18_400_000, 21_500_000])
        // An unknown value is written as `None` and stays empty in the chart.
        .with(texts.ankara, [Some(9_200_000), None]);
    // Prepares the amount the way the language of the interface writes it.
    let total = Currency::LIRA.format(21_500_000, ui.locale.numbers);
    // Works out the difference from the earlier year as a percentage.
    let change = Change::between(18_400_000, 21_500_000, "2025");
    ui.column(vec![
        // The summary card: a big number, the change and the points of the small line.
        ui.summary("2026", &total, change.as_ref(), &[184, 190, 215]),
        // The chart in a card; the same values can be opened as a table too.
        ui.card(ChartView::new(ui, texts.sales, chart)),
    ])
    .into()
}
```

- The kinds of chart and how the values are given are the same as on the [data page](data.md#chart-and-summary-card).
- The user moves with the mouse or the arrow keys; the chart itself keeps which value is being read, so do not expect a message.
- The chart takes the width of its place. In a box with a known height call `fill` and it grows to the height of the box.

## Summary board

```rust
use iced::Element;
use shop::ShopTexts;
use turevia::data::{Board, Tile};
use turevia::desktop::{BoardView, Ui};

// What the screen remembers.
struct Overview {
    board: Board,
}

impl Overview {
    // The first layout of the board.
    fn new() -> Self {
        Self {
            board: Board::new([
                // In order: the short name, the place from the left and the top, the width and the height. The board has 12 columns.
                Tile::new("sales", 0, 0, 8, 6).least(4, 4),
                Tile::new("orders", 8, 0, 4, 6),
                // It starts hidden; the user adds it with the “Add box” button.
                Tile::new("stock", 0, 6, 12, 4).hidden(),
            ]),
        }
    }

    // The new layout arrives when the user moves a box. If you want to keep it, do it here.
    fn update(&mut self, board: Board) {
        self.board = board;
    }

    // Draws the screen from the current values.
    fn view(&self, ui: &Ui) -> Element<'_, Board> {
        let texts = ShopTexts::of(&ui.locale);
        // Turns the short name of a box into the title on it.
        let title = move |id: &str| match id {
            "sales" => texts.sales.to_owned(),
            "orders" => texts.order_list.to_owned(),
            _ => texts.stock.to_owned(),
        };
        // The function that draws the boxes gets a copy of the theme and the language.
        let own = *ui;
        // Draws the inside of a box; you can put a chart or a table here.
        let draw = move |id: &str| own.text(title(id)).into();
        BoardView::new(ui, texts.board, &self.board, title, draw, |board| board).into()
    }
}
```

- The places and sizes of the boxes, and the ones that begin hidden, work as on the [data page](data.md#summary-board). `Board` lives in the state of your app; the message gives its new state and comes again and again while dragging.
- Take the layout with `Board::layout`, keep it with `FileStore` and give it back with `set_layout` when the app opens. There is an example in [Preferences and drafts](store.md).
- Call `fill` on a chart in a box and it grows to the height of the box. Put long content that may not fit into `Ui::scroll`.
- In a narrow window the boxes go below each other and are moved only from the menu; you do not need to do anything for this.

## Table and filter bar

```rust
use iced::Element;
use shop::ShopTexts;
use turevia::data::{Cell, Column, Row, Table};
use turevia::desktop::{Dialog, FilterBar, TableView, Ui};
use turevia::locale::Currency;
use turevia::messages::Words;
use turevia::theme::Icon;

// What the screen remembers.
struct Basket {
    // The sorting, the filters and the page.
    table: Table,
    // The records.
    rows: Vec<Row>,
    // The short name of the record being asked about.
    deleting: Option<String>,
}

// The events that can happen on the screen.
#[derive(Debug, Clone)]
enum Message {
    // The user sorted, filtered or changed the page.
    Table(Table),
    // Deleting a record was asked for.
    Ask(String),
    // The user gave up.
    Keep,
    // The user confirmed the deletion.
    Delete,
}

impl Basket {
    fn new() -> Self {
        let name = Column::text("name");
        // A `filtered` column appears in the filter bar.
        let price = Column::money("price", Currency::LIRA).filtered();
        Self {
            table: Table::new([name, price]),
            // Money is given in the smallest unit: 4_550 means 45.50 lira.
            rows: vec![Row::new("A-100", [Cell::from("A-100"), Cell::from(4_550)])],
            deleting: None,
        }
    }

    // Handles the event and changes the values. The screen is drawn again afterwards.
    fn update(&mut self, message: Message) {
        match message {
            Message::Table(table) => self.table = table,
            Message::Ask(id) => self.deleting = Some(id),
            Message::Keep => self.deleting = None,
            Message::Delete => {
                let id = self.deleting.take();
                // All but the confirmed record stay.
                self.rows.retain(|row| Some(&row.id) != id.as_ref());
            }
        }
    }

    // Draws the screen from the current values.
    fn view(&self, ui: &Ui) -> Element<'_, Message> {
        let texts = ShopTexts::of(&ui.locale);
        // Turns the short name of a column into the heading on the screen.
        let heading = move |column: &str| {
            if column == "price" { texts.price } else { texts.basket }.to_owned()
        };
        let delete = Words::of(&ui.locale).delete;
        // The table itself: its name, its state, its records and its headings.
        let table = TableView::new(
            ui,
            texts.basket,
            &self.table,
            self.rows.as_slice(),
            heading,
            Message::Table,
        )
        // There is a check box at the start of the rows.
        .pickable()
        // The action in the menu at the end of each row.
        .action(Icon::Delete, delete, |id| Message::Ask(id.to_owned()));
        let page = ui.column(vec![
            // The search box and the filters; they use the same state as the table.
            FilterBar::new(ui, &self.table, heading, Message::Table).into(),
            table.into(),
        ]);
        // The dialog is prepared if there is a record to delete.
        let dialog = self.deleting.as_deref().map(|name| {
            // The title, the explanation and the buttons come ready.
            Dialog::delete(ui, name, Message::Delete, Message::Keep)
        });
        ui.with_dialog(page, dialog)
    }
}
```

- Searching, filtering, sorting and pages work as on the [data page](data.md#table). `Table` lives in the state of your app; both the table and the filter bar give its new state with the same message.
- For the filter of an option column, give `options` to `FilterBar`.
- `action` puts a button at the end of a row. `on_open` turns the name of a row into a button, and double-clicking the row sends the same message. `on_move` lets rows be moved; rows are not moved while the table is sorted.
- `draw` lets you draw a cell as a badge, and `tool` puts a button such as “Add” at the end of the top bar. `Table::picked` gives the chosen rows.
- If the records come from a server page by page, give them with `remote`; waiting, errors and pages come ready. See [Connecting the table and the form to a server](records.md#desktop).
- Take the column settings with `Table::layout`, keep them with `FileStore` and give them back with `set_layout` when the app opens. There is an example in [Preferences and drafts](store.md).
- Ask with `Dialog::delete` before deleting; give the name of the record, and the library writes the sentence and the buttons.

## Sheet

```rust
use iced::Element;
use shop::ShopTexts;
use turevia::data::{Row, Sheet, SheetChanges, SheetColumn, SheetKind};
use turevia::desktop::{SheetView, Ui};
use turevia::locale::Currency;
use turevia::validation::{MoneyRule, TextRule};

// What the screen remembers.
struct Prices {
    sheet: Sheet,
}

// The events that can happen on the screen.
#[derive(Debug, Clone)]
enum Edited {
    // The user changed a cell.
    Sheet(Sheet),
    // The user wants to save.
    Save(SheetChanges),
}

impl Prices {
    fn new() -> Self {
        // The price cannot be below zero.
        let price = MoneyRule::new(Currency::LIRA).min(0);
        // The short name of each column and the value it accepts.
        let columns = [
            // A text column that cannot be left empty.
            SheetColumn::new("product", SheetKind::Text(TextRule::new())).required(),
            SheetColumn::new("price", SheetKind::Money(price)),
        ];
        // Money is given in the smallest unit: 4_550 means 45.50 lira.
        let rows = [Row::new("1", ["A-100".into(), 4_250.into()])];
        Self {
            // `growing` puts an empty row at the end for a new record.
            sheet: Sheet::new(columns, rows).growing(),
        }
    }

    // Handles the event and changes the values. The screen is drawn again afterwards.
    fn update(&mut self, edited: Edited) {
        match edited {
            Edited::Sheet(sheet) => self.sheet = sheet,
            Edited::Save(changes) => {
                // The number of changes. Here you send them to the server.
                println!("{}", changes.count());
                let rows = [Row::new("1", ["A-100".into(), 4_500.into()])];
                // After saving, give the records from the server to the sheet; the change marks are cleared.
                self.sheet.set_rows(rows);
            }
        }
    }

    // Draws the screen from the current values.
    fn view(&self, ui: &Ui) -> Element<'_, Edited> {
        let texts = ShopTexts::of(&ui.locale);
        // Turns the short name of a column into the heading on the screen.
        let heading = move |id: &'static str| {
            if id == "price" { texts.price } else { texts.basket }.to_owned()
        };
        // The messages sent on a change and on saving.
        let (change, save) = (Edited::Sheet, Edited::Save);
        SheetView::new(ui, texts.basket, &self.sheet, heading, change, save).into()
    }
}
```

- The kinds of columns, `growing`, `required` and `locked` are as on the [data page](data.md#sheet). The `Sheet` stays in the state of your app; the message gives its new state.
- `Edited::Save` brings the added, changed and removed rows together. After saving, renew the records with `Sheet::set_rows`; give `busy(true)` while saving. While a cell has an error this message does not come and the user is taken to that cell.
- A long sheet scrolls inside itself and its headings stay at the top. Change the height of the area with `height`.
- When the window is closing, ask `Sheet::changes` whether there are unsaved rows.
- `tool` puts a button of your own in the top bar.

## Exporting

```rust
use shop::ShopTexts;
use std::io;
use std::path::PathBuf;

use iced::Element;
use turevia::data::{Row, Table};
use turevia::desktop::{Export, MenuButton, TableView, Ui};
use turevia::export::Report;
use turevia::locale::Locale;

// The events that can happen on the screen.
#[derive(Debug, Clone)]
enum Stock {
    // The user sorted, filtered or changed the page.
    Table(Table),
    // Exporting was asked for: Excel or PDF.
    Export(Export),
}

// Turns the short name of a column into the heading on the screen.
fn heading(locale: &Locale) -> impl Fn(&str) -> String + 'static {
    let texts = ShopTexts::of(locale);
    move |column| if column == "price" { texts.price } else { texts.basket }.to_owned()
}

// The table and the export menu above it.
fn stock<'a>(ui: &Ui, table: &Table, rows: &'a [Row]) -> Element<'a, Stock> {
    let title = ShopTexts::of(&ui.locale).basket;
    TableView::new(ui, title, table, rows, heading(&ui.locale), Stock::Table)
        // Puts the ready export menu above the table.
        .tool(MenuButton::export(ui, Stock::Export))
        .into()
}

// Prepares the report and gives it to the user.
fn give(
    export: Export,
    table: &Table,
    rows: &[Row],
    locale: &Locale,
) -> io::Result<Option<PathBuf>> {
    let title = ShopTexts::of(locale).basket;
    // The visible columns and the records that pass the filters go into the report.
    let report = Report::of_table(title, table, rows, heading(locale), locale);
    // The Excel file is written into the Downloads folder; for a PDF the print page opens.
    export.give(&report, locale)
}
```

- The Excel file is written into the user's Downloads folder; `give` gives the place of the file. Show that place to the user with a notice. If there is a file with the same name, a number is added to the name.
- For a PDF the report opens in the browser and the print window comes; the user chooses “Save as PDF” there. In that case `give` gives `None`.
- If you want to write the file somewhere else, take its content with `Report::xlsx` and its name with `Report::file_name`.
- The `export` feature is turned on separately, together with `desktop`. What goes into the report is on the [data page](data.md#exporting).

## Menu

If a record has several actions, gather them in a menu instead of lining up buttons.

```rust
use iced::Element;
use turevia::desktop::{MenuButton, MenuItem, Ui};
use turevia::locale::fill;
use turevia::messages::Words;
use turevia::theme::Icon;

// The events that can happen on the screen.
#[derive(Debug, Clone)]
enum Message {
    Edit,
    Delete,
}

// `name` is the name of the record the menu belongs to.
fn actions<'a>(ui: &Ui, name: &str) -> Element<'a, Message> {
    // Ready words in the language of the interface.
    let words = Words::of(&ui.locale);
    // The rows of the menu.
    let items = vec![
        // The text and the icon of the row and the message sent when it is pressed.
        MenuItem::new(words.edit).icon(Icon::Edit).on_press(Message::Edit),
        MenuItem::new(words.delete)
            .icon(Icon::Delete)
            // The delete row looks red.
            .danger()
            // It is separated from the other rows with a line.
            .separated()
            .on_press(Message::Delete),
    ];
    // The name read by the screen reader; it tells which record the menu belongs to.
    let label = fill(words.options_of, &ui.locale, &[("name", name.into())]);
    // The button with three dots.
    MenuButton::only_icon(ui, Icon::More, label, items).into()
}
```

- A row without a message is seen but cannot be pressed. Put the row that deletes the record at the bottom and set it apart with `danger` and `separated`.
- Use `checked` for rows of which one is chosen and `shortcut` for an action that also has a key. The button itself keeps whether the menu is open.
- Use `MenuItem::heading` for a heading that cannot be pressed and `detail` for a small line below the text. The name and address of the person at the top of an account menu are written this way.

## Tree and path bar

```rust
use iced::Element;
use shop::ShopTexts;
use turevia::data::{Tree, TreeItem, path};
use turevia::desktop::{TreeView, Ui};

// What the screen remembers.
struct Files {
    // The rows of the tree.
    items: Vec<TreeItem>,
    // Which folder is open and which row is chosen.
    tree: Tree,
}

// The events that can happen on the screen.
#[derive(Debug, Clone)]
enum Message {
    // The user opened or closed a folder or chose a row.
    Tree(Tree),
    // A name on the path was pressed.
    Go(String),
    // A folder whose content is not loaded yet was opened.
    Load(String),
}

impl Files {
    // Handles the event and changes the values. The screen is drawn again afterwards.
    fn update(&mut self, message: Message) {
        match message {
            Message::Tree(tree) => self.tree = tree,
            Message::Go(id) => self.tree.choose(&id, &self.items),
            Message::Load(id) => {
                // Finds the folder that was opened.
                let found = self.items.iter_mut().find(|item| item.id == id);
                // In a real app the content comes from the disk or the server; here an empty folder is put in.
                found.map(|item| *item = TreeItem::branch(id.as_str(), item.label.clone(), []));
            }
        }
    }

    // Draws the screen from the current values.
    fn view(&self, ui: &Ui) -> Element<'_, Message> {
        // Finds the way to the chosen row.
        let found = self.tree.chosen().and_then(|id| path(&self.items, id));
        let step = |item: &&TreeItem| (item.id.clone(), item.label.clone());
        // The steps of the path: the short name and the text shown.
        let steps = found.iter().flatten().map(step).collect();
        let files = ShopTexts::of(&ui.locale).documents;
        let tree = TreeView::new(ui, files, self.items.clone(), &self.tree, Message::Tree)
            // Asks for the content when the folder is first opened.
            .on_load(|id| Message::Load(id.to_owned()))
            // A longer tree scrolls inside itself.
            .max_height(320.0);
        ui.column(vec![
            // The path bar; the steps that do not fit go into a menu.
            ui.path(steps, |id| Message::Go(id.to_owned())),
            tree.into(),
        ])
        .into()
    }
}
```

- `Tree` lives in the state of your app; it keeps the open branches and the chosen row. The message gives its new state.
- The content of a branch given with `TreeItem::later` is asked for with `on_load` when it is first opened. When it is loaded, replace the branch with `TreeItem::branch`.
- Give a long tree a `max_height`; the rows scroll inside the tree and the row the keyboard is on is always seen. `icon` gives an icon other than the folder and the file.
- When the path bar does not fit, it moves the steps in the middle into a menu by itself.

## The application frame

`AppFrame` divides the window into regions; you give the places and the page.

| Region | Place | What it shows | How it is given |
| --- | --- | --- | --- |
| Title bar | Top | The name, the command search, buttons and the window buttons | `tool`, `switcher`, `window` |
| Navigation pane | Start | The places to go to | `new`, `pinned`, `navigation` |
| Workspace | Middle | The page | `new` |
| Details pane | End | The information of the chosen record | `details` |
| Bottom pane | Below the workspace | The result of the work done | `bottom` |
| Status bar | Very bottom | Short information such as the connection | `status` |

```rust,no_run
use iced::Element;
use iced::window::Id;
use iced::Task;
use shop::ShopTexts;
use turevia::desktop::{AppFrame, MenuButton, MenuItem, Ui, WindowWork};
use turevia::locale::Locale;
use turevia::messages::Words;
use turevia::shell::{NavItem, Panel};
use turevia::theme::{Icon, Look, Theme};

// What the app remembers.
struct Shop {
    // The theme and the language.
    ui: Ui,
    // The chosen look: System, Light or Dark.
    look: Look,
    // The short name of the open page.
    page: String,
    // The width of the menu and whether it is open.
    navigation: Panel,
    // The window of the app.
    window: Id,
    // Whether the window covers the whole screen.
    maximized: bool,
    // Whether what is behind the window shows blurred.
    glass: bool,
}

// The events that can happen on the screen.
#[derive(Debug, Clone)]
enum Message {
    // A page was chosen in the menu.
    Go(String),
    // The menu was widened, narrowed or hidden.
    Navigation(Panel),
    // The window was moved, maximized, minimized or closed.
    Window(WindowWork),
    Language(Locale),
    Look(Look),
    Theme(Theme),
    // The user wants to sign out.
    SignOut,
}

impl Shop {
    // Handles the event and changes the values. The screen is drawn again afterwards.
    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Go(page) => self.page = page,
            Message::Navigation(panel) => self.navigation = panel,
            // Has the operating system do the work on the window.
            Message::Window(work) => return work.run(self.window),
            // The direction of the layout changes with the language.
            Message::Language(locale) => self.ui.locale = locale,
            Message::Look(look) => self.look = look,
            Message::Theme(theme) => self.ui.theme = theme,
            // This is where you end the session.
            Message::SignOut => {}
        }
        Task::none()
    }

    // Draws the screen from the current values.
    fn view(&self) -> Element<'_, Message> {
        let (ui, words) = (&self.ui, Words::of(&self.ui.locale));
        let texts = ShopTexts::of(&ui.locale);
        // The rows of the menu.
        let items = vec![
            NavItem::new("home", texts.board_view),
            // A section that opens and closes, with the pages in it.
            NavItem::section("sales", texts.sales, [
                NavItem::new("customers", texts.customers),
                NavItem::new("orders", texts.order_list),
            ]),
        ];
        // Chooses the icon of each row by its short name.
        let icon = |id: &str| match id {
            "home" => Icon::Home,
            "settings" => Icon::Settings,
            _ => Icon::Folder,
        };
        // In the language menu every language is written with its own name.
        let languages = [(Locale::TURKISH, "Türkçe"), (Locale::ENGLISH, "English")];
        let themes = vec![(Theme::TUREVIA, "Turevia".to_owned())];
        // The rows of the user menu.
        let person = vec![
            MenuItem::new(words.sign_out).icon(Icon::SignOut).on_press(Message::SignOut),
        ];
        // The inside of the page; here it has only its title.
        let page = ui.page_header(texts.board_view, None, Vec::new());
        // The title bar, the menu and the page together.
        AppFrame::new(ui, texts.title, items, &self.page, icon, Message::Go, page)
            // The rows at the very bottom of the menu.
            .pinned(vec![NavItem::new("settings", words.settings)])
            // The buttons at the end of the title bar: language, look and user.
            .tool(ui.language_menu(languages, Message::Language))
            .tool(ui.look_menu(self.look, Message::Look, themes, Message::Theme))
            .tool(MenuButton::person(ui, "Ada Brook", person))
            // The status bar at the bottom. `on_glass` keeps the text readable on glass.
            .status(vec![ui.on_glass(self.glass).muted(texts.connected).into()])
            // Sends a message when the size of the menu changes.
            .navigation(self.navigation, Message::Navigation)
            // The frame draws the title and the buttons of the window too.
            .window(self.maximized, Message::Window)
            // If the glass ground is on, the frame is drawn accordingly.
            .glass(self.glass)
            .into()
    }
}
```

- Open the window with `window::open(desktop::window_settings())`. The frame draws the title bar: the window is moved by the empty part of the bar, grows with a double click and is resized by its edges. On macOS the system draws the window buttons.
- For `window`, read whether the window covers the screen with `window::is_maximized` each time its size changes. The close button sends you `WindowWork::Close`; if there is unsaved work, ask before calling `run`. Listen to the close request of the system with `window::close_requests` and tie it to the same message.
- The navigation pane, the details pane and the bottom pane are used in the same way. The button in the title bar shows and hides the pane, the pane's own button shrinks and widens it, and its edge changes its size. When the edge is pulled in, the pane gets thin first and closes after that; a double click brings back its first size. The shortcuts are Ctrl+B, Ctrl+Alt+B and Ctrl+J in that order, and Ctrl+K opens the command search; on macOS Cmd is pressed.
- While the window is narrower than 1120 pixels and the details pane is open, the navigation pane stays thin. Below 896 pixels the two side panes open over the page, one at a time. When the window grows the user's choice comes back.
- The places in the menu enter the command search by themselves; add your own actions with `commands`.
- Give the dialog you open to the frame with `dialog`, so that the bar and the menu stay behind it too. Give those that open over one another in order.
- Call `fixed` for a page that scrolls inside itself.
- `navigation`, `details` and `bottom` take a `Panel`, the message to send when it changes and the inside of the pane; you keep its size and state. The first values are `Panel::NAVIGATION`, `Panel::DETAILS` and `Panel::BOTTOM`; call `closed` to start it closed. The frame adds the name of the pane, its buttons, its shortcut and its row in the search. When work started by the user ends, open the bottom pane yourself.
- Every region has an identity that never changes: `title-bar`, `navigation`, `workspace`, `details`, `bottom`, `status-bar`. It does not depend on the language and is told to the screen reader too; find the region by it in automatic tests. In code it is `turevia::shell::Region`.
- Put a choice such as the organization, the branch or the workspace beside the name with `switcher`: give it a `MenuButton` that has an icon. When room runs out only its icon is left.

## Tabs, panels and the other menus

```rust
use iced::Element;
use shop::ShopTexts;
use turevia::desktop::{Button, Collapse, ContextMenu, MenuItem, PanelView, SplitButton, Tabs, Ui};
use turevia::messages::Words;
use turevia::shell::{Panel, Shortcut};

// What the screen remembers.
struct Order {
    // The open tab.
    tab: usize,
    // The size of the help pane.
    panel: Panel,
    address: String,
}

// The events that can happen on the screen.
#[derive(Debug, Clone)]
enum Message {
    Tab(usize),
    Panel(Panel),
    Save,
    Copy,
}

fn order<'a>(ui: &Ui, order: &Order) -> Element<'a, Message> {
    let (texts, words) = (ShopTexts::of(&ui.locale), Words::of(&ui.locale));
    // The same rows are used in two menus.
    let copy = || vec![MenuItem::new(words.copy).on_press(Message::Copy)];
    let save = Button::new(ui, words.save).on_press(Message::Save);
    let page = ui.column(vec![
        // The main action is on the button and the others are behind the arrow next to it.
        SplitButton::new(ui, save, copy()).into(),
        // The menu that opens on a right click.
        ContextMenu::new(ui, words.options, copy(), ui.text("A-1042")).into(),
        // A section that opens and closes when its title is pressed; `open` starts it open.
        Collapse::new(ui, texts.customer_address, ui.text(order.address.clone())).open().into(),
    ]);
    let help = ui.text(texts.delivered);
    // The page and a pane beside it whose size can be changed.
    let page = PanelView::new(ui, words.details, order.panel, Message::Panel, page, help);
    // The tabs: first the value, then the text.
    let tabs = [(0, texts.orders.to_owned()), (1, texts.past.to_owned())];
    let page = Tabs::new(ui, texts.orders, tabs, &order.tab, Message::Tab, page);
    // The shortcut is Ctrl+S on Windows and Linux and ⌘S on a Mac.
    ui.with_shortcuts(page, [(Shortcut::command("S"), Message::Save)])
}
```

- Give `inner` to a second set of tabs inside a tab. The right and left arrows open the neighboring tab.
- With the keyboard the right-click menu opens over the focused item with the menu key or Shift+F10.
- The edge of the panel is dragged; while it has the focus it moves with the arrows, Enter closes the panel and a double click brings back the first size. Call `below` for a panel at the bottom. You can store the choice of the user with `Panel::layout`.
- The shortcuts do not work while a dialog is open over the page.

## Signing in, starting and settings

```rust
use iced::{Element, Task};
use shop::ShopTexts;
use turevia::desktop::{
    EntryScreen, FormAnswer, FormEvent, SignIn, SignInForm, SplashScreen, Ui,
};
use turevia::form::Form;

// What the screen remembers.
struct Enter {
    form: Form,
    // True if the email or the password turned out wrong.
    wrong: bool,
}

// The events that can happen on the screen.
#[derive(Debug, Clone)]
enum Message {
    // An event from the form.
    Form(FormEvent),
    // The answer of the server: whether signing in was accepted.
    Answer(bool),
    // “I forgot my password” was pressed.
    Forgot,
    // Trying again was asked for on the splash screen.
    Retry,
}

impl Enter {
    fn new(ui: &Ui) -> Self {
        // The ready sign in form: email, password and the choice to stay signed in.
        let form = SignIn::form(ui.locale);
        Self { form, wrong: false }
    }

    // Handles the event and changes the values. The screen is drawn again afterwards.
    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Form(event) => {
                let (answer, work) = event.apply(&mut self.form);
                if let Some(FormAnswer::Save(values)) = answer {
                    // Gives what was typed as separate fields.
                    let typed = SignIn::read(&values);
                    // typed.email, typed.password, typed.stay
                    // Any password is accepted in the example. In a real app the answer comes from the server.
                    return Task::done(Message::Answer(!typed.password.is_empty()));
                }
                return work.map(Message::Form);
            }
            Message::Answer(right) => {
                // The waiting state of the button ends.
                self.form.finish(right);
                self.wrong = !right;
            }
            Message::Forgot | Message::Retry => {}
        }
        Task::none()
    }

    // Draws the screen from the current values.
    fn view(&self, ui: &Ui) -> Element<'_, Message> {
        let texts = ShopTexts::of(&ui.locale);
        let card = SignInForm::new(ui, &self.form, Message::Form)
            // Write a sentence that does not tell whether the email is registered.
            .error(self.wrong.then(|| texts.sign_in_failed.to_owned()))
            .forgot(Message::Forgot);
        EntryScreen::new(ui, texts.title, card)
            // The introduction beside the form in a wide window.
            .aside(texts.slogan, texts.slogan_detail)
            .into()
    }
}

// The splash screen shown while the app gets ready.
fn starting<'a>(ui: &Ui, failed: bool) -> Element<'a, Message> {
    let texts = ShopTexts::of(&ui.locale);
    // 40 percent of the work is done. Give `None` if it is not known.
    let screen = SplashScreen::new(ui, texts.title).progress(Some(40));
    if failed {
        // Tells what happened and puts a button to try again.
        screen.failed(texts.splash_failed, Message::Retry).into()
    } else {
        screen.into()
    }
}
```

- The form itself tells about an empty or wrong field. Checking the password and opening the session are the work of your app. For the error, write a sentence that does not reveal whether the email is known.
- `other` adds another way to sign in, such as a company account, and `sign_up` adds a sign-up button. The introduction given with `aside` is seen only in a wide window.
- Set up the settings page with `Ui::settings_card` and `Ui::setting`, and the about part with `Ui::about_card`. A setting should be applied as soon as it is chosen.

## Ready screens

The task board, the calendar, the timeline, the approval flow, chat, email, notes and sliding cards work with the [shared behavior](screens.md) of the `screens` feature. Your app stores the records; the parts tell what the user did. The code editor, the console and the log are on the desktop only.

```rust
use shop::ShopTexts;
use std::collections::HashMap;

use iced::Element;
use turevia::desktop::{ChatView, CodeEditor, ConsoleView, LogView, TaskBoardView, Ui};
use turevia::screens::{Chat, Console, Language, Log, TaskBoard, TaskCard};

// The events that can happen on the screen.
#[derive(Debug, Clone)]
enum Message {
    // The user moved a task on the board.
    Board(TaskBoard),
    // A chat was opened; it counts as read.
    Read(String),
    // A message was sent: the short name of the chat and the text.
    Send(String, String),
    // Try a message that could not be sent again: the chat and the message.
    Retry(String, String),
    // The text in the code editor changed.
    Code(String),
    // A command was typed into the console.
    Run(String),
}

// Your app keeps the records; the screens draw them.
struct Office {
    board: TaskBoard,
    // From the short name of a task to what shows on its card.
    cards: HashMap<String, TaskCard>,
    chats: Vec<Chat>,
    code: String,
    console: Console,
    log: Log,
}

impl Office {
    // Draws the screen from the current values.
    fn view(&self, ui: &Ui) -> Element<'_, Message> {
        let texts = ShopTexts::of(&ui.locale);
        // Turns the short name of a column into its title.
        let title = move |column: &str| {
            if column == "done" { texts.column_done } else { texts.column_todo }.to_owned()
        };
        // A task without a card is drawn with an empty one.
        let card = |id: &str| self.cards.get(id).cloned().unwrap_or_default();
        ui.column(vec![
            // The task board.
            TaskBoardView::new(ui, texts.work, &self.board, title, card, Message::Board).into(),
            // The list of chats and the open chat.
            ChatView::new(ui, &self.chats, Message::Read, Message::Send, Message::Retry).into(),
            // A code editor with colors; here it is for SQL.
            CodeEditor::new(ui, texts.code, Language::Sql, &*self.code, Message::Code).into(),
            // The console where commands are typed and results are shown.
            ConsoleView::new(ui, texts.console, &self.console, Message::Run).into(),
            // The log that gets new lines at its end.
            LogView::new(ui, texts.server_log, &self.log).height(240.0).into(),
        ])
        .into()
    }
}
```

- `TaskBoardView` gives the changed board. A card is dragged, moved with Ctrl or Cmd and the arrows, or sent to another column from its menu. `filter` shows only the cards that meet a condition; `on_open` and `on_add` tell the pressed card and the wish to add one.
- `AgendaView` shows the events of the month and `Timeline` what has happened. If `today` is not given, both use the day of the computer.
- `FlowEditor` gives the changed flow. Use `locked(true)` only to show it.
- `ChatView`, `MailView` and `NotesView` tell the same things as on the web. In a chat Enter sends and Shift+Enter goes to a new line.
- `PeopleFilter` lets the user choose people. `ui.people`, `ui.person` and `ui.tags` draw people and labels; on the desktop initials are written instead of a person's picture.
- `CodeEditor` does the line numbers, the colors, undo (Ctrl+Z) and search (Ctrl+F) itself. Tab is not typed into the code; it moves the focus on. SQL, JSON and Rust are colored; give `Language::Plain` for other languages.
- `ConsoleView` gives the typed command. Add the command with `Console::run` and write its output with `Console::write`. Give `running(true)` while a command is running. The up and down arrows bring back old commands.
- `Log::new(1000)` keeps at most a thousand lines and removes the old ones. Only the lines that are seen are drawn, so a long log does not slow the screen. If the user is at the end the list moves with each new line; if they are higher up it stays in place.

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

## The graphics card and distribution

The `gpu` feature lets the graphics card draw the screen. The program carries only the drivers of the system it is built on: Vulkan and DirectX 12 on Windows, Metal on macOS, Vulkan and OpenGL on Linux. If the card cannot be used, the processor draws. Turn off Iced's own defaults; if they stay on, drivers that are not used go into the program too. If you do not choose `gpu`, turn on Iced's `wgpu` or `tiny-skia` feature yourself.

If the computer has two cards, the stronger one is chosen. To save the battery, start the program with the environment variable `WGPU_POWER_PREF=low`; to try drawing with the processor, start it with `ICED_BACKEND=tiny-skia`. The parts have no shadows when the processor draws.

Build the program you hand out on each system itself. For a fast and small result, add this profile to the `Cargo.toml` of your application and run `cargo build --profile dist`; the program is in the `target/dist` folder.

```toml
[profile.dist]
inherits = "release"
lto = "thin"
strip = true
```

## The user's computer settings

`settings` reads the text size and whether motion is reduced. Give the text size to Iced's `scale_factor`, and the motion setting to the `still` field of `Ui`. Read the settings when the window opens and when the user returns to it. macOS does not tell applications the text size.

For a glass background, open the window with `transparent: true` and `blur: true`, and pass the value from `glass` to `ground`; `window_settings` opens the window this way on Windows and macOS and `AppFrame` takes the value with its own `glass`. Call `glass` when the window opens, when the user returns to the window and when they go to another window; Windows turns the glass of a window left behind into a flat color every time. Glass appears on Windows 11 and macOS; on Linux, on Windows without Vulkan, and when the user has turned transparency off, the background is opaque. Do not open the window transparent on Linux; under X11 it is not seen when the graphics card cannot be used.

The theme decides how much the glass covers: enough for the main text to be read whatever the picture behind is. Your own theme gets its own value too; `Theme::glass_cover` gives it. Inside `AppFrame` the navigation pane has a slightly see-through ground, and the workspace, the details pane and the bottom pane have an opaque one; the status bar stands on the glass of the window. Glass only makes sure of the main text color: write the texts that stand straight on the glass, such as those in the status bar and the heading of a page without the frame, with `ui.on_glass(glass)`; secondary text takes the color of the main text there. A page inside the frame does not need this.
