# Data

The `data` feature holds the search, filters, sorting, pages, selection and column settings of a table. It draws no screen; the records stay with you.

## Table

```rust
use turevia::data::{Cell, Column, Filter, Row, Table};
use turevia::locale::Locale;

let rows = [
    Row::new("1", [Cell::from("Çınar"), Cell::choice("izmir", "İzmir"), Cell::from(12)]),
    Row::new("2", [Cell::from("Cem"), Cell::choice("konya", "Konya"), Cell::from(40)]),
    Row::new("3", [Cell::from("Ada"), Cell::choice("izmir", "İzmir"), Cell::Empty]),
];
let mut table = Table::new([
    Column::text("name"),
    Column::choice("city").filtered(),
    Column::number("orders", 0).filtered(),
]);
let locale = Locale::TURKISH;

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
use turevia::data::{Cell, Column, Row, Table};
use turevia::locale::Currency;
use turevia::messages::Words;
use turevia::theme::Icon;
use turevia::web::{FilterBar, RowAction, TableView, text, use_locale};

turevia::locale::texts! {
    pub struct ShopTexts { basket, price, tax, items }
    "en" = "texts/en.ftl",
    "tr" = "texts/tr.ftl",
    "ar" = "texts/ar.ftl",
}

#[component]
fn Basket() -> impl IntoView {
    let locale = use_locale();
    let table = RwSignal::new(Table::new([
        Column::text("name"),
        Column::money("price", Currency::LIRA).filtered(),
    ]));
    let rows = RwSignal::new(vec![Row::new("tea", [Cell::from("Çay"), Cell::from(4_550)])]);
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
