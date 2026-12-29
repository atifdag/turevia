# Veri

`data` özelliği tablonun aranmasını, süzülmesini, sıralanmasını, sayfalarını, seçimini ve sütun ayarlarını tutar. Ekran çizmez; kayıtlar sizde kalır.

## Tablo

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

- `found`, aramadan ve filtrelerden geçen kayıtların yerlerini sıralı verir. `range` bunların açık sayfada kalan bölümüdür.
- Metin, seçili dilin alfabesine göre sıralanır. Boş hücreler hep sondadır.
- Seçenek hücresinin değişmeyen kısa adını ve ekrandaki yazısını ayrı verin; filtre kısa ada bakar.
- Kayıtlar sunucudan sayfa sayfa geliyorsa `found` yerine `query` kullanın: aranan yazıyı, filtreleri, sıralamayı ve istenen kayıtların yerini verir.
- `layout` sütun ayarlarını tek satır yazıya çevirir, `set_layout` geri okur. Kullanıcının hesabında saklayabilirsiniz.

## Web'de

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

- `heading` sütunun başlığını verir. Seçenek sütununun filtresi için `FilterBar` parçasına `options` da verin.
- `total` verirseniz tablo süzmez ve sıralamaz; `rows` yalnız açık sayfanın kayıtları olmalıdır. `table` değişince `query` ile yeni sayfayı isteyin, beklerken `busy` verin.
- `on_open` satırın adını düğme yapar, `on_move` satırların taşınmasını açar. Tablo sıralıyken satır taşınmaz.
- `draw` bir hücreyi rozet veya bağlantı olarak çizmenizi sağlar.
- `remember` sütun ayarlarını tarayıcıda bu adla saklar.
- Ekleme gibi düğmeleri `TableView` içine yazın; asıl iş en sona gelir. Seçilenleri `Table::picked` verir.
