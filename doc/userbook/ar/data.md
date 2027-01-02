# البيانات

تحفظ ميزة `data` البحث في الجدول وعوامل تصفيته وترتيبه وصفحاته وتحديده وإعدادات أعمدته. لا ترسم شاشة، وتبقى السجلات عندك.

`ShopTexts` في الأمثلة هي مجموعة نصوص التطبيق؛ تُعرَّف مرة واحدة كما في صفحة [اللغة والأرقام والتواريخ](locale.md#النصوص-والترجمات).

## الجدول

```rust
use shop::ShopTexts;
use turevia::data::{Cell, Column, Filter, Row, Table};
use turevia::locale::Locale;

let locale = Locale::TURKISH;
// نصوص التطبيق بلغة الواجهة.
let texts = ShopTexts::of(&locale);
// السجلات: الاسم المختصر للسجل أولًا، ثم خلاياه بترتيب الأعمدة.
let rows = [
    Row::new("1", [Cell::from("Çınar"), Cell::choice("izmir", texts.izmir), Cell::from(12)]),
    Row::new("2", [Cell::from("Cem"), Cell::choice("ankara", texts.ankara), Cell::from(40)]),
    // تُترك الخلية المجهولة القيمة فارغة.
    Row::new("3", [Cell::from("Ada"), Cell::choice("izmir", texts.izmir), Cell::Empty]),
];
// الأعمدة: نص وخيار ورقم بلا كسور. تظهر أعمدة `filtered` في شريط التصفية.
let mut table = Table::new([
    Column::text("name"),
    Column::choice("city").filtered(),
    Column::number("orders", 0).filtered(),
]);

// ما يحدث عند الضغط على العنوان: الترتيب حسب الاسم. في التركية يأتي Ç بعد C.
table.press_heading("name", false);
// أرقام مواضع السجلات التي ستظهر: Ada وCem وÇınar.
assert_eq!(table.found(&rows, &locale), [2, 1, 0]);

// تبقى السجلات الموجودة في إزمير فقط.
table.toggle_choice("city", "izmir");
// من لديهم 10 طلبات على الأقل؛ لا حد أعلى.
table.set_filter("orders", Filter::Between(Some(10), None));
assert_eq!(table.found(&rows, &locale), [0]);

// إن كانت السجلات على الخادم فخذ الاختيارات نفسها للاستعلام من هنا.
let query = table.query();
assert_eq!((query.sort[0].0, query.skip, query.size), ("name", 0, 25));
```

- يعطي `found` مواضع السجلات التي تجتاز البحث وعوامل التصفية مرتبة. و`range` هو الجزء الموجود منها في الصفحة المفتوحة.
- يُرتَّب النص حسب أبجدية اللغة المختارة، وتأتي الخلايا الفارغة في الآخر دائمًا.
- أعطِ خلية الخيار اسمها القصير الذي لا يتغير ونصها على الشاشة منفصلين؛ ينظر عامل التصفية إلى الاسم القصير.
- إذا كانت السجلات تأتي من الخادم صفحة بعد صفحة فاستخدم `Remote` بدلًا من `found`، وتشرح السؤالَ والجوابَ صفحةُ [ربط الجدول والنموذج بالخادم](records.md).
- يحوّل `layout` إعدادات الأعمدة إلى سطر واحد ويقرؤه `set_layout` من جديد. ولمعرفة مكان الحفظ انظر [التفضيلات والمسودات](store.md).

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
    // لغة الواجهة الحالية.
    let locale = use_locale();
    // يُحفظ هنا الترتيب والتصفية والصفحة.
    let table = RwSignal::new(Table::new([
        Column::text("name"),
        Column::money("price", Currency::LIRA).filtered(),
    ]));
    // يُعطى المبلغ بأصغر وحدة: 4_550 تعني 45.50 ليرة.
    let rows = RwSignal::new(vec![Row::new("A-100", [Cell::from("A-100"), Cell::from(4_550)])]);
    // يحوّل الاسم المختصر للعمود إلى العنوان الظاهر في الشاشة.
    let heading = move |column| {
        let texts = ShopTexts::of(&locale.get());
        if column == "price" { texts.price } else { texts.basket }.to_owned()
    };
    // الإجراءات في القائمة عند نهاية كل صف.
    let actions = Signal::derive(move || {
        let label = Words::of(&locale.get()).delete.to_owned();
        vec![RowAction { id: "delete", label, icon: Icon::Delete }]
    });
    view! {
        // مربع البحث وعوامل التصفية؛ تستخدم حالة الجدول نفسها.
        <FilterBar table heading />
        <TableView
            // الاسم الذي يقرؤه قارئ الشاشة.
            label=text(|t: &ShopTexts| t.basket)
            table
            rows
            heading
            // يوجد مربع اختيار في بداية الصفوف.
            pickable=true
            actions
            // يصل الاسم المختصر للإجراء وللسجل؛ هنا تحذف السجل.
            on_action=move |(_, id): (&'static str, String)| {
                rows.update(|rows| rows.retain(|row| row.id != id));
            }
            // يحفظ ترتيب الأعمدة في المتصفح بهذا الاسم.
            remember="basket"
        />
    }
}
```

- يعطي `heading` عنوان العمود. ولتصفية عمود الخيارات أعطِ `FilterBar` قيمة `options` أيضًا.
- إذا كانت السجلات تأتي من الخادم صفحة بعد صفحة فأعطِ الجدول `records` بدلًا من `rows`، فيأتي الانتظار والخطأ والصفحات جاهزة. التفاصيل في صفحة [ربط الجدول والنموذج بالخادم](records.md).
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
    // نصوص التطبيق بلغة الواجهة.
    let texts = ShopTexts::of(&locale.get_untracked());
    // تُكتب الأرقام على أنها مبالغ مالية.
    let money = ColumnKind::Money(Currency::LIRA);
    // مخطط يعرض سنتين في أعمدة متجاورة.
    let chart = Chart::new(ChartKind::Columns, money, ["2025", "2026"])
        // مبيعات كل مدينة في السنتين بأصغر وحدة نقدية.
        .with(texts.izmir, [18_400_000, 21_500_000])
        // تُكتب القيمة المجهولة `None` وتبقى فارغة في المخطط.
        .with(texts.ankara, [Some(9_200_000), None]);
    // تتغيّر كتابة المبلغ مع تغيّر اللغة.
    let total = move || Currency::LIRA.format(21_500_000, locale.get().numbers);
    view! {
        // بطاقة الملخص: رقم كبير والتغيّر وخط صغير.
        <SummaryCard
            label="2026"
            value=Signal::derive(total)
            // يحسب الفرق عن القيمة السابقة كنسبة مئوية.
            change=Change::between(18_400_000, 21_500_000, "2025")
            // نقاط الخط الصغير.
            values=vec![184, 190, 215]
        />
        // المخطط؛ يمكن للمستخدم فتح القيم نفسها كجدول.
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
    // نصوص التطبيق والكلمات الجاهزة.
    let (texts, words) = (ShopTexts::of(&locale), Words::of(&locale));
    // صفوف الشجرة.
    let items = RwSignal::new(vec![
        // مجلد فيه ملف واحد.
        TreeItem::branch("archive", words.archive, [TreeItem::leaf("2026", "2026.pdf")]),
        // مجلد يُحمَّل محتواه عندما يفتحه المستخدم.
        TreeItem::later("backup", texts.backups),
    ]);
    // أي مجلد مفتوح وأي صف محدد.
    let tree = RwSignal::new(Tree::opened(["archive"]));
    // الطريق إلى الصف المحدد: الأسماء من الجذر إلى الملف.
    let steps = Signal::derive(move || {
        items.with(|items| {
            // يجد موضع الصف المحدد في الشجرة.
            let found = tree.with(|tree| tree.chosen().and_then(|id| path(items, id)));
            let step = |item: &&TreeItem| (item.id.clone(), item.label.clone());
            found.iter().flatten().map(step).collect::<Vec<_>>()
        })
    });
    // يختار ذلك الصف عند الضغط على اسم في المسار.
    let go = move |id: String| {
        items.with_untracked(|items| tree.update(|tree| tree.choose(&id, items)));
    };
    // يعمل عند فتح المجلد أول مرة؛ في التطبيق الحقيقي يأتي المحتوى من الخادم.
    let load = move |_: String| {
        items.update(|items| items[1] = TreeItem::branch("backup", texts.backups, []));
    };
    view! {
        // شريط المسار.
        <PathBar steps on_go=go />
        // الشجرة نفسها.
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
    // صناديق اللوحة ومواضعها.
    let board = RwSignal::new(Board::new([
        // بالترتيب: الاسم المختصر والموضع من اليسار ومن الأعلى والعرض والارتفاع. للوحة 12 عمودًا.
        Tile::new("sales", 0, 0, 8, 6).least(4, 4),
        Tile::new("orders", 8, 0, 4, 6),
        // يبدأ مخفيًا؛ يضيفه المستخدم بزر «إضافة مربع».
        Tile::new("stock", 0, 6, 12, 4).hidden(),
    ]));
    let locale = use_locale();
    // يحوّل الاسم المختصر للصندوق إلى العنوان الظاهر عليه.
    let title = move |id: String| {
        let texts = ShopTexts::of(&locale.get());
        match id.as_str() {
            "sales" => texts.sales.to_owned(),
            "orders" => texts.order_list.to_owned(),
            _ => texts.stock.to_owned(),
        }
    };
    // يرسم محتوى الصندوق؛ يمكنك وضع مخطط أو جدول هنا.
    let draw = move |id: String| view! { <p>{move || title(id.clone())}</p> }.into_any();
    let label = text(|t: &ShopTexts| t.board);
    // تحفظ `remember` ترتيب المستخدم في المتصفح.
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
    // لا يمكن أن يقل السعر عن صفر.
    let price = MoneyRule::new(Currency::LIRA).min(0);
    // الاسم المختصر لكل عمود والقيمة التي يقبلها.
    let columns = [
        // عمود نصي لا يمكن تركه فارغًا.
        SheetColumn::new("product", SheetKind::Text(TextRule::new())).required(),
        SheetColumn::new("price", SheetKind::Money(price)),
    ];
    // يُعطى المبلغ بأصغر وحدة: 4_550 تعني 45.50 ليرة.
    let rows = [Row::new("1", ["A-100".into(), 4_250.into()])];
    // تضع `growing` صفًا فارغًا في النهاية لسجل جديد.
    let sheet = RwSignal::new(Sheet::new(columns, rows).growing());
    // يحوّل الاسم المختصر للعمود إلى العنوان الظاهر في الشاشة.
    let heading = move |id: &'static str| {
        let texts = ShopTexts::of(&locale.get());
        if id == "price" { texts.price } else { texts.basket }.to_owned()
    };
    // يعمل عندما يحفظ المستخدم.
    let save = move |changes: SheetChanges| {
        // عدد التغييرات. هنا ترسلها إلى الخادم.
        leptos::logging::log!("{}", changes.count());
        // بعد الحفظ أعطِ الجدول السجلات القادمة من الخادم، فتُمحى علامات التغيير.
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
    // يُجهَّز التقرير هنا عندما يختار المستخدم Excel أو PDF.
    let report = move |()| {
        let locale = locale.get_untracked();
        // نصوص التطبيق بلغة الواجهة.
        let texts = ShopTexts::of(&locale);
        // يحوّل الاسم المختصر للعمود إلى العنوان الظاهر في الشاشة.
        let heading = move |id: &'static str| {
            if id == "price" { texts.price } else { texts.basket }.to_owned()
        };
        table.with_untracked(|table| {
            rows.with_untracked(|rows| {
                // تدخل التقريرَ الأعمدةُ الظاهرة والسجلاتُ التي تجتاز التصفية.
                Report::of_table(texts.basket, table, rows, heading, &locale)
            })
        })
    };
    // قائمة التصدير.
    view! { <ExportMenu report=report /> }
}
```

- ضع القائمة في الشريط أعلى الجدول، داخل وسم `TableView` أو `SheetView`.
- يأخذ `Report::of_table` الصفوف المحددة، أو كل ما يمر من المرشحات إذا لم يُحدد شيء. إذا كانت السجلات تأتي من الخادم صفحة بعد صفحة فاستخدم [`ExportRecords`](records.md) على الويب، وفي غيره اطلبها كلها وأعطها بواسطة `Report::of_answer`.
- `Report::of_sheet` هو تقرير جدول البيانات القابل للتحرير.
- للحصول على PDF تُفتح نافذة الطباعة في المتصفح، ويختار المستخدم منها «حفظ بتنسيق PDF».
- تُفعَّل خاصية `export` على حدة إلى جانب `web`. أما القائمة على سطح المكتب وتسليم الملف ففي [صفحة سطح المكتب](desktop.md#التصدير). وفي غير ذلك يعطي `Report::xlsx` محتوى الملف و`Report::page` صفحة HTML المعدّة للطباعة.
