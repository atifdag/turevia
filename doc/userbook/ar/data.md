# البيانات

تحفظ ميزة `data` البحث في الجدول وعوامل تصفيته وترتيبه وصفحاته وتحديده وإعدادات أعمدته. لا ترسم شاشة، وتبقى السجلات عندك.

## الجدول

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

- يعطي `found` مواضع السجلات التي تجتاز البحث وعوامل التصفية مرتبة. و`range` هو الجزء الموجود منها في الصفحة المفتوحة.
- يُرتَّب النص حسب أبجدية اللغة المختارة، وتأتي الخلايا الفارغة في الآخر دائمًا.
- أعطِ خلية الخيار اسمها القصير الذي لا يتغير ونصها على الشاشة منفصلين؛ ينظر عامل التصفية إلى الاسم القصير.
- إذا كانت السجلات تأتي من الخادم صفحة صفحة فاستعمل `query` بدلًا من `found`: يعطي نص البحث وعوامل التصفية والترتيب وموضع السجلات المطلوبة.
- يحوّل `layout` إعدادات الأعمدة إلى سطر واحد ويقرؤه `set_layout` من جديد. يمكنك حفظه في حساب المستخدم.

## على الويب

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

- يعطي `heading` عنوان العمود. ولتصفية عمود الخيارات أعطِ `FilterBar` قيمة `options` أيضًا.
- إذا أعطيت `total` فلا يصفي الجدول ولا يرتب، ويجب أن تحوي `rows` سجلات الصفحة المفتوحة فقط. عندما يتغير `table` اطلب الصفحة الجديدة بواسطة `query`، وأعطِ `busy` أثناء الانتظار.
- يجعل `on_open` اسم الصف زرًا، ويسمح `on_move` بنقل الصفوف. لا تُنقل الصفوف والجدول مرتب.
- يتيح لك `draw` رسم الخلية شارةً أو رابطًا.
- يحفظ `remember` إعدادات الأعمدة في المتصفح بهذا الاسم.
- اكتب الأزرار مثل «إضافة» داخل `TableView`، ويأتي العمل الأساسي في الآخر. ويعطي `Table::picked` الصفوف المحددة.
