# Data

The `data` feature holds the search, filters, sorting, pages, selection and column settings of a table. It draws no screen; the records stay with you.

`ShopTexts` in the examples is the text set of the application; it is declared once, as shown in [Language, numbers and dates](locale.md#texts-and-translations).

## Table

```rust
use shop::ShopTexts;
use turevia::data::{Cell, Column, Filter, Row, Table};
use turevia::locale::Locale;

let locale = Locale::TURKISH;
let texts = ShopTexts::of(&locale);
let rows = [
    Row::new("1", [Cell::from("Çınar"), Cell::choice("izmir", texts.izmir), Cell::from(12)]),
    Row::new("2", [Cell::from("Cem"), Cell::choice("ankara", texts.ankara), Cell::from(40)]),
    Row::new("3", [Cell::from("Ada"), Cell::choice("izmir", texts.izmir), Cell::Empty]),
];
let mut table = Table::new([
    Column::text("name"),
    Column::choice("city").filtered(),
    Column::number("orders", 0).filtered(),
]);

table.press_heading("name", false);
assert_eq!(table.found(&rows, &locale), [2, 1, 0]);

table.toggle_choice("city", "izmir");
table.set_filter("orders", Filter::Between(Some(10), None));
assert_eq!(table.found(&rows, &locale), [0]);

let query = table.query();
assert_eq!((query.sort[0].0, query.skip, query.size), ("name", 0, 25));
```

- `found` gives the places of the records that pass the search and the filters, in order. `range` is the part of them on the open page.
- Text is sorted by the alphabet of the chosen language. Empty cells are always last.
- Give the short name of an option cell, which never changes, and its text on the screen separately; the filter looks at the short name.
- If the records come from a server page by page, use `query` instead of `found`: it gives the searched text, the filters, the sorting and the place of the wanted records.
- `layout` turns the column settings into one line of text and `set_layout` reads it back. You can keep it in the user's account.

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
    let locale = use_locale();
    let table = RwSignal::new(Table::new([
        Column::text("name"),
        Column::money("price", Currency::LIRA).filtered(),
    ]));
    let rows = RwSignal::new(vec![Row::new("A-100", [Cell::from("A-100"), Cell::from(4_550)])]);
    let heading = move |column| {
        let texts = ShopTexts::of(&locale.get());
        if column == "price" { texts.price } else { texts.basket }.to_owned()
    };
    let actions = Signal::derive(move || {
        let label = Words::of(&locale.get()).delete.to_owned();
        vec![RowAction { id: "delete", label, icon: Icon::Delete }]
    });
    view! {
        <FilterBar table heading />
        <TableView
            label=text(|t: &ShopTexts| t.basket)
            table
            rows
            heading
            pickable=true
            actions
            on_action=move |(_, id): (&'static str, String)| {
                rows.update(|rows| rows.retain(|row| row.id != id));
            }
            remember="basket"
        />
    }
}
```

- `heading` gives the heading of a column. For the filter of an option column, also give `options` to `FilterBar`.
- If you give `total`, the table does not filter or sort; `rows` must then hold only the records of the open page. When `table` changes, ask for the new page with `query`, and give `busy` while waiting.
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
    let texts = ShopTexts::of(&locale.get_untracked());
    let money = ColumnKind::Money(Currency::LIRA);
    let chart = Chart::new(ChartKind::Columns, money, ["2025", "2026"])
        .with(texts.izmir, [18_400_000, 21_500_000])
        .with(texts.ankara, [Some(9_200_000), None]);
    let total = move || Currency::LIRA.format(21_500_000, locale.get().numbers);
    view! {
        <SummaryCard
            label="2026"
            value=Signal::derive(total)
            change=Change::between(18_400_000, 21_500_000, "2025")
            values=vec![184, 190, 215]
        />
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
    let (texts, words) = (ShopTexts::of(&locale), Words::of(&locale));
    let items = RwSignal::new(vec![
        TreeItem::branch("archive", words.archive, [TreeItem::leaf("2026", "2026.pdf")]),
        TreeItem::later("backup", texts.backups),
    ]);
    let tree = RwSignal::new(Tree::opened(["archive"]));
    let steps = Signal::derive(move || {
        items.with(|items| {
            let found = tree.with(|tree| tree.chosen().and_then(|id| path(items, id)));
            let step = |item: &&TreeItem| (item.id.clone(), item.label.clone());
            found.iter().flatten().map(step).collect::<Vec<_>>()
        })
    });
    let go = move |id: String| {
        items.with_untracked(|items| tree.update(|tree| tree.choose(&id, items)));
    };
    let load = move |_: String| {
        items.update(|items| items[1] = TreeItem::branch("backup", texts.backups, []));
    };
    view! {
        <PathBar steps on_go=go />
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
    let board = RwSignal::new(Board::new([
        Tile::new("sales", 0, 0, 8, 6).least(4, 4),
        Tile::new("orders", 8, 0, 4, 6),
        Tile::new("stock", 0, 6, 12, 4).hidden(),
    ]));
    let locale = use_locale();
    let title = move |id: String| {
        let texts = ShopTexts::of(&locale.get());
        match id.as_str() {
            "sales" => texts.sales.to_owned(),
            "orders" => texts.order_list.to_owned(),
            _ => texts.stock.to_owned(),
        }
    };
    let draw = move |id: String| view! { <p>{move || title(id.clone())}</p> }.into_any();
    let label = text(|t: &ShopTexts| t.board);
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
    let price = MoneyRule::new(Currency::LIRA).min(0);
    let columns = [
        SheetColumn::new("product", SheetKind::Text(TextRule::new())).required(),
        SheetColumn::new("price", SheetKind::Money(price)),
    ];
    let rows = [Row::new("1", ["A-100".into(), 4_250.into()])];
    let sheet = RwSignal::new(Sheet::new(columns, rows).growing());
    let heading = move |id: &'static str| {
        let texts = ShopTexts::of(&locale.get());
        if id == "price" { texts.price } else { texts.basket }.to_owned()
    };
    let save = move |changes: SheetChanges| {
        leptos::logging::log!("{}", changes.count());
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
    let report = move |()| {
        let locale = locale.get_untracked();
        let texts = ShopTexts::of(&locale);
        let heading = move |id: &'static str| {
            if id == "price" { texts.price } else { texts.basket }.to_owned()
        };
        table.with_untracked(|table| {
            rows.with_untracked(|rows| {
                Report::of_table(texts.basket, table, rows, heading, &locale)
            })
        })
    };
    view! { <ExportMenu report=report /> }
}
```

- Put the menu in the bar above the table, inside the `TableView` or `SheetView` tag.
- `Report::of_table` takes the chosen rows, or all that pass the filters if nothing is chosen. If the records come from the server page by page, get all of them yourself and give them with `Report::new`.
- `Report::of_sheet` is the report of a sheet.
- For a PDF the print window of the browser opens; the user chooses “Save as PDF” there.
- The `export` feature is turned on separately, together with `web`. The menu on the desktop and how the file is given are on the [desktop page](desktop.md#exporting). Elsewhere `Report::xlsx` gives the content of the file and `Report::page` the HTML page to print.
