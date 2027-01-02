# Data

The `data` feature holds the search, filters, sorting, pages, selection and column settings of a table. It draws no screen; the records stay with you.

`ShopTexts` in the examples is the text set of the application; it is declared once, as shown in [Language, numbers and dates](locale.md#texts-and-translations).

## Table

```rust
use shop::ShopTexts;
use turevia::data::{Cell, Column, Filter, Row, Table};
use turevia::locale::Locale;

let locale = Locale::TURKISH;
// The app's own texts in the language of the interface.
let texts = ShopTexts::of(&locale);
// The records: first the short name of the record, then its cells in column order.
let rows = [
    Row::new("1", [Cell::from("Çınar"), Cell::choice("izmir", texts.izmir), Cell::from(12)]),
    Row::new("2", [Cell::from("Cem"), Cell::choice("ankara", texts.ankara), Cell::from(40)]),
    // A cell with an unknown value is left empty.
    Row::new("3", [Cell::from("Ada"), Cell::choice("izmir", texts.izmir), Cell::Empty]),
];
// The columns: text, choice and a number without decimals. The `filtered` ones appear in the filter bar.
let mut table = Table::new([
    Column::text("name"),
    Column::choice("city").filtered(),
    Column::number("orders", 0).filtered(),
]);

// What happens when the heading is pressed: it sorts by name. In Turkish Ç comes after C.
table.press_heading("name", false);
// The positions of the records to show: Ada, Cem, Çınar.
assert_eq!(table.found(&rows, &locale), [2, 1, 0]);

// Only the records in İzmir remain.
table.toggle_choice("city", "izmir");
// Those with at least 10 orders; there is no upper limit.
table.set_filter("orders", Filter::Between(Some(10), None));
assert_eq!(table.found(&rows, &locale), [0]);

// If the records are on the server, take the same choices for the query from here.
let query = table.query();
assert_eq!((query.sort[0].0, query.skip, query.size), ("name", 0, 25));
```

- `found` gives the places of the records that pass the search and the filters, in order. `range` is the part of them on the open page.
- Text is sorted by the alphabet of the chosen language. Empty cells are always last.
- Give the short name of an option cell, which never changes, and its text on the screen separately; the filter looks at the short name.
- If the records come from a server page by page, use `Remote` instead of `found`; the query and the answer are told in [Connecting the table and the form to a server](records.md).
- `layout` turns the column settings into one line of text and `set_layout` reads it back. For where to keep it, see [Preferences and drafts](store.md).

## On the web

```rust
use leptos::prelude::*;
use shop::ShopTexts;
use turevia::data::{Cell, Column, Row, Table};
use turevia::locale::Currency;
use turevia::messages::Words;
use turevia::theme::Icon;
use turevia::web::{FilterBar, RowAction, TableView, text, use_locale};

#[component]
fn Basket() -> impl IntoView {
    // The current language of the interface.
    let locale = use_locale();
    // The sorting, the filters and the page are kept here.
    let table = RwSignal::new(Table::new([
        Column::text("name"),
        Column::money("price", Currency::LIRA).filtered(),
    ]));
    // Money is given in the smallest unit: 4_550 means 45.50 lira.
    let rows = RwSignal::new(vec![Row::new("A-100", [Cell::from("A-100"), Cell::from(4_550)])]);
    // Turns the short name of a column into the heading on the screen.
    let heading = move |column| {
        let texts = ShopTexts::of(&locale.get());
        if column == "price" { texts.price } else { texts.basket }.to_owned()
    };
    // The actions in the menu at the end of each row.
    let actions = Signal::derive(move || {
        let label = Words::of(&locale.get()).delete.to_owned();
        vec![RowAction { id: "delete", label, icon: Icon::Delete }]
    });
    view! {
        // The search box and the filters; they use the same state as the table.
        <FilterBar table heading />
        <TableView
            // The name read by the screen reader.
            label=text(|t: &ShopTexts| t.basket)
            table
            rows
            heading
            // There is a check box at the start of the rows.
            pickable=true
            actions
            // The short names of the action and the record arrive; you delete the record here.
            on_action=move |(_, id): (&'static str, String)| {
                rows.update(|rows| rows.retain(|row| row.id != id));
            }
            // Keeps the column layout in the browser under this name.
            remember="basket"
        />
    }
}
```

- `heading` gives the heading of a column. For the filter of an option column, also give `options` to `FilterBar`.
- If the records come from a server page by page, give the table `records` instead of `rows`; waiting, errors and pages come ready. See [Connecting the table and the form to a server](records.md).
- `on_open` turns the name of a row into a button and `on_move` lets rows be moved. Rows are not moved while the table is sorted.
- `draw` lets you draw a cell as a badge or a link.
- `remember` keeps the column settings in the browser under this name.
- Write buttons such as “Add” inside `TableView`; the main action comes last. `Table::picked` gives the chosen rows.
- On a narrow screen the rows become a list: the first column is the heading and the others are written below it with their column names. You do not need to do anything for this.

## Chart and summary card

```rust
use leptos::prelude::*;
use shop::ShopTexts;
use turevia::data::{Change, Chart, ChartKind, ColumnKind};
use turevia::locale::Currency;
use turevia::web::{ChartView, SummaryCard, text, use_locale};

#[component]
fn Sales() -> impl IntoView {
    let locale = use_locale();
    // The app's own texts in the language of the interface.
    let texts = ShopTexts::of(&locale.get_untracked());
    // The numbers are written as money.
    let money = ColumnKind::Money(Currency::LIRA);
    // A chart that shows two years in columns side by side.
    let chart = Chart::new(ChartKind::Columns, money, ["2025", "2026"])
        // The sales of each city in the two years, in the smallest unit of money.
        .with(texts.izmir, [18_400_000, 21_500_000])
        // An unknown value is written as `None` and stays empty in the chart.
        .with(texts.ankara, [Some(9_200_000), None]);
    // The way the amount is written changes with the language.
    let total = move || Currency::LIRA.format(21_500_000, locale.get().numbers);
    view! {
        // The summary card: a big number, the change and a small line.
        <SummaryCard
            label="2026"
            value=Signal::derive(total)
            // Works out the difference from the earlier value as a percentage.
            change=Change::between(18_400_000, 21_500_000, "2025")
            // The points of the small line.
            values=vec![184, 190, 215]
        />
        // The chart; the user can also open the same values as a table.
        <ChartView label=text(|t: &ShopTexts| t.sales) chart />
    }
}
```

- The kinds are `Columns`, `Stacked`, `Bars`, `Lines`, `Areas` and `Ring`. For a ring, leave the list of labels empty; each series is one slice.
- Values are whole numbers; money is given in its smallest unit. `unit` adds a unit such as `kg` after the value.
- Give `None` for an unknown value. There can be at most eight series; add up the rest as “Other”.
- The user can also see the same values as a table; you do not need to write anything for this.
- For values that are better when lower, such as the number of complaints, use `lower_is_better` on `Change`.

## Tree and path bar

```rust
use leptos::prelude::*;
use shop::ShopTexts;
use turevia::data::{Tree, TreeItem, path};
use turevia::messages::Words;
use turevia::web::{PathBar, TreeView, text, use_locale};

#[component]
fn Files() -> impl IntoView {
    let locale = use_locale().get_untracked();
    // The app's texts and the ready words.
    let (texts, words) = (ShopTexts::of(&locale), Words::of(&locale));
    // The rows of the tree.
    let items = RwSignal::new(vec![
        // A folder with one file in it.
        TreeItem::branch("archive", words.archive, [TreeItem::leaf("2026", "2026.pdf")]),
        // A folder whose content is loaded when the user opens it.
        TreeItem::later("backup", texts.backups),
    ]);
    // Which folder is open and which row is chosen.
    let tree = RwSignal::new(Tree::opened(["archive"]));
    // The way to the chosen row: the names from the root to the file.
    let steps = Signal::derive(move || {
        items.with(|items| {
            // Finds the place of the chosen row in the tree.
            let found = tree.with(|tree| tree.chosen().and_then(|id| path(items, id)));
            let step = |item: &&TreeItem| (item.id.clone(), item.label.clone());
            found.iter().flatten().map(step).collect::<Vec<_>>()
        })
    });
    // Chooses that row when a name on the path is pressed.
    let go = move |id: String| {
        items.with_untracked(|items| tree.update(|tree| tree.choose(&id, items)));
    };
    // Runs when the folder is first opened; in a real app the content comes from the server.
    let load = move |_: String| {
        items.update(|items| items[1] = TreeItem::branch("backup", texts.backups, []));
    };
    view! {
        // The path bar.
        <PathBar steps on_go=go />
        // The tree itself.
        <TreeView label=text(|t: &ShopTexts| t.documents) items tree on_load=load />
    }
}
```

- The content of a branch given with `TreeItem::later` is asked for with `on_load` when it is first opened. When it is loaded, replace the branch with `TreeItem::branch`.
- `on_choose` runs when a row is chosen; `icon` gives another icon instead of the folder and the file.
- When the path does not fit, the bar itself moves the steps in the middle into a menu.

## Summary board

```rust
use leptos::prelude::*;
use shop::ShopTexts;
use turevia::data::{Board, Tile};
use turevia::web::{BoardView, text, use_locale};

#[component]
fn Overview() -> impl IntoView {
    // The boxes of the board and their places.
    let board = RwSignal::new(Board::new([
        // In order: the short name, the place from the left and the top, the width and the height. The board has 12 columns.
        Tile::new("sales", 0, 0, 8, 6).least(4, 4),
        Tile::new("orders", 8, 0, 4, 6),
        // It starts hidden; the user adds it with the “Add box” button.
        Tile::new("stock", 0, 6, 12, 4).hidden(),
    ]));
    let locale = use_locale();
    // Turns the short name of a box into the title on it.
    let title = move |id: String| {
        let texts = ShopTexts::of(&locale.get());
        match id.as_str() {
            "sales" => texts.sales.to_owned(),
            "orders" => texts.order_list.to_owned(),
            _ => texts.stock.to_owned(),
        }
    };
    // Draws the inside of a box; you can put a chart or a table here.
    let draw = move |id: String| view! { <p>{move || title(id.clone())}</p> }.into_any();
    let label = text(|t: &ShopTexts| t.board);
    // `remember` keeps the user's layout in the browser.
    view! { <BoardView label board title draw remember="overview" /> }
}
```

- `Tile::new` takes the name, the column, the row, the width and the height of the box. The board has twelve columns.
- `least` is the smallest size of the box. A box given `hidden` appears when the user chooses it with “Add box”.
- If you give `remember`, the layout is kept in the browser. To keep it yourself, use `Board::layout` and `Board::set_layout`.
- Boxes are moved by their title and resized by their edges and corners. Put a chart that should not move into a `Card`, not on the board.
- On a narrow screen the boxes go below each other.

## Sheet

```rust
use leptos::prelude::*;
use shop::ShopTexts;
use turevia::data::{Row, Sheet, SheetChanges, SheetColumn, SheetKind};
use turevia::locale::Currency;
use turevia::validation::{MoneyRule, TextRule};
use turevia::web::{SheetView, text, use_locale};

#[component]
fn Prices() -> impl IntoView {
    let locale = use_locale();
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
    // `growing` puts an empty row at the end for a new record.
    let sheet = RwSignal::new(Sheet::new(columns, rows).growing());
    // Turns the short name of a column into the heading on the screen.
    let heading = move |id: &'static str| {
        let texts = ShopTexts::of(&locale.get());
        if id == "price" { texts.price } else { texts.basket }.to_owned()
    };
    // Runs when the user saves.
    let save = move |changes: SheetChanges| {
        // The number of changes. Here you send them to the server.
        leptos::logging::log!("{}", changes.count());
        // After saving, give the records from the server to the sheet; the change marks are cleared.
        sheet.update(|sheet| sheet.set_rows([Row::new("1", ["A-100".into(), 4_500.into()])]));
    };
    view! { <SheetView label=text(|t: &ShopTexts| t.basket) sheet heading on_save=save /> }
}
```

- `on_save` gives the added, changed and removed rows together. Save all of them at once, then renew the records with `Sheet::set_rows`. Give `busy` while saving.
- While a cell has an error, `on_save` does not run; the user is taken to that cell. The place and the reason of the error are written under the table.
- `growing` puts an empty row at the end which becomes a new record when it is written into.
- A `required` column cannot be left empty, a `locked` one can only be read.
- Kinds of columns: `Text`, `Number`, `Money`, `Date`, `Time`, `Switch` and `Choice`. The value of a switch cell is `Cell::On` when it is on and `Cell::Empty` when it is off.
- The user can paste cells from another spreadsheet and copy cells to it.

## Exporting

```rust
use leptos::prelude::*;
use shop::ShopTexts;
use turevia::data::{Row, Table};
use turevia::export::Report;
use turevia::web::{ExportMenu, use_locale};

#[component]
fn Export(table: RwSignal<Table>, rows: RwSignal<Vec<Row>>) -> impl IntoView {
    let locale = use_locale();
    // The report is prepared here when the user chooses Excel or PDF.
    let report = move |()| {
        let locale = locale.get_untracked();
        // The app's own texts in the language of the interface.
        let texts = ShopTexts::of(&locale);
        // Turns the short name of a column into the heading on the screen.
        let heading = move |id: &'static str| {
            if id == "price" { texts.price } else { texts.basket }.to_owned()
        };
        table.with_untracked(|table| {
            rows.with_untracked(|rows| {
                // The visible columns and the records that pass the filters go into the report.
                Report::of_table(texts.basket, table, rows, heading, &locale)
            })
        })
    };
    // The export menu.
    view! { <ExportMenu report=report /> }
}
```

- Put the menu in the bar above the table, inside the `TableView` or `SheetView` tag.
- `Report::of_table` takes the chosen rows, or all that pass the filters if nothing is chosen. If the records come from the server page by page, use [`ExportRecords`](records.md#web) on the web; elsewhere ask for all of them and give them with `Report::of_answer`.
- `Report::of_sheet` is the report of a sheet.
- For a PDF the print window of the browser opens; the user chooses “Save as PDF” there.
- The `export` feature is turned on separately, together with `web`. The menu on the desktop and how the file is given are on the [desktop page](desktop.md#exporting). Elsewhere `Report::xlsx` gives the content of the file and `Report::page` the HTML page to print.
