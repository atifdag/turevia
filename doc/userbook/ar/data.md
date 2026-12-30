# البيانات

تحفظ ميزة `data` البحث في الجدول وعوامل تصفيته وترتيبه وصفحاته وتحديده وإعدادات أعمدته. لا ترسم شاشة، وتبقى السجلات عندك.

`ShopTexts` في الأمثلة هي مجموعة نصوص التطبيق؛ تُعرَّف مرة واحدة كما في صفحة [اللغة والأرقام والتواريخ](locale.md#النصوص-والترجمات).

## الجدول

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

- يعطي `found` مواضع السجلات التي تجتاز البحث وعوامل التصفية مرتبة. و`range` هو الجزء الموجود منها في الصفحة المفتوحة.
- يُرتَّب النص حسب أبجدية اللغة المختارة، وتأتي الخلايا الفارغة في الآخر دائمًا.
- أعطِ خلية الخيار اسمها القصير الذي لا يتغير ونصها على الشاشة منفصلين؛ ينظر عامل التصفية إلى الاسم القصير.
- إذا كانت السجلات تأتي من الخادم صفحة صفحة فاستعمل `query` بدلًا من `found`: يعطي نص البحث وعوامل التصفية والترتيب وموضع السجلات المطلوبة.
- يحوّل `layout` إعدادات الأعمدة إلى سطر واحد ويقرؤه `set_layout` من جديد. يمكنك حفظه في حساب المستخدم.

## على الويب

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

- يعطي `heading` عنوان العمود. ولتصفية عمود الخيارات أعطِ `FilterBar` قيمة `options` أيضًا.
- إذا أعطيت `total` فلا يصفي الجدول ولا يرتب، ويجب أن تحوي `rows` سجلات الصفحة المفتوحة فقط. عندما يتغير `table` اطلب الصفحة الجديدة بواسطة `query`، وأعطِ `busy` أثناء الانتظار.
- يجعل `on_open` اسم الصف زرًا، ويسمح `on_move` بنقل الصفوف. لا تُنقل الصفوف والجدول مرتب.
- يتيح لك `draw` رسم الخلية شارةً أو رابطًا.
- يحفظ `remember` إعدادات الأعمدة في المتصفح بهذا الاسم.
- اكتب الأزرار مثل «إضافة» داخل `TableView`، ويأتي العمل الأساسي في الآخر. ويعطي `Table::picked` الصفوف المحددة.
- على الشاشة الضيقة تصبح الصفوف قائمة: العمود الأول هو العنوان، وتُكتب الأعمدة الأخرى تحته مع أسمائها. ولا يلزمك فعل شيء لذلك.

## المخطط وبطاقة الملخص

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

- الأنواع هي `Columns` و`Stacked` و`Bars` و`Lines` و`Areas` و`Ring`. في الحلقة اترك قائمة العناوين فارغة، وكل سلسلة شريحة.
- القيم أعداد صحيحة، ويُكتب المال بأصغر وحداته. يضيف `unit` وحدة مثل `kg` بعد القيمة.
- أعطِ `None` للقيمة غير المعروفة. الحد الأقصى ثماني سلاسل، واجمع الباقي باسم «أخرى».
- يستطيع المستخدم رؤية القيم نفسها في جدول أيضًا دون أن تكتب شيئًا لذلك.
- للقيم التي يكون انخفاضها جيدًا، مثل عدد الشكاوى، استعمل `lower_is_better` مع `Change`.

## الشجرة وشريط الموقع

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

- يُطلب محتوى الفرع المعطى بواسطة `TreeItem::later` عن طريق `on_load` عند فتحه أول مرة. بعد تحميله استبدل الفرع بـ`TreeItem::branch`.
- يعمل `on_choose` عند اختيار صف، ويعطي `icon` أيقونة أخرى بدل المجلد والملف.
- إذا لم يتسع المكان للمسار ينقل الشريط الخطوات الوسطى إلى قائمة بنفسه.

## لوحة الملخص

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

- يأخذ `Tile::new` اسم المربع وعموده وصفه وعرضه وارتفاعه. تتكون اللوحة من اثني عشر عمودًا.
- `least` هو أصغر حجم للمربع. يظهر المربع الذي أُعطي `hidden` عندما يختاره المستخدم من «إضافة مربع».
- إذا أعطيت `remember` يُحفظ الترتيب في المتصفح. لحفظه بنفسك استخدم `Board::layout` و`Board::set_layout`.
- تُنقل المربعات من عنوانها ويتغير حجمها من حوافها وزواياها. ضع الرسم الذي لا ينبغي نقله داخل `Card` لا على اللوحة.
- على الشاشة الضيقة تنزل المربعات بعضها تحت بعض.

## جدول البيانات القابل للتحرير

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

- يعطي `on_save` الصفوف المضافة والمتغيرة والمحذوفة معًا. احفظها كلها مرة واحدة ثم جدّد السجلات بواسطة `Sheet::set_rows`. أعطِ `busy` أثناء الحفظ.
- لا يعمل `on_save` ما دامت هناك خلية فيها خطأ، ويُنقل المستخدم إلى تلك الخلية. ويظهر مكان الخطأ وسببه أسفل الجدول.
- يضع `growing` في النهاية صفًا فارغًا يصبح سجلًا جديدًا عند الكتابة فيه.
- لا يمكن ترك العمود `required` فارغًا، والعمود `locked` للقراءة فقط.
- أنواع الأعمدة: `Text` و`Number` و`Money` و`Date` و`Time` و`Switch` و`Choice`. قيمة خلية التشغيل `Cell::On` عندما تكون مشغّلة و`Cell::Empty` عندما تكون متوقفة.
- يستطيع المستخدم لصق خلايا من جدول بيانات آخر ونسخها إليه.

## التصدير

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

- ضع القائمة في الشريط أعلى الجدول، داخل وسم `TableView` أو `SheetView`.
- يأخذ `Report::of_table` الصفوف المحددة، أو كل ما يمر من المرشحات إذا لم يُحدد شيء. إذا كانت السجلات تأتي من الخادم صفحة بعد صفحة فاجلبها كلها بنفسك وأعطها بواسطة `Report::new`.
- `Report::of_sheet` هو تقرير جدول البيانات القابل للتحرير.
- للحصول على PDF تُفتح نافذة الطباعة في المتصفح، ويختار المستخدم منها «حفظ بتنسيق PDF».
- تُفعَّل خاصية `export` على حدة إلى جانب `web`. أما القائمة على سطح المكتب وتسليم الملف ففي [صفحة سطح المكتب](desktop.md#التصدير). وفي غير ذلك يعطي `Report::xlsx` محتوى الملف و`Report::page` صفحة HTML المعدّة للطباعة.
