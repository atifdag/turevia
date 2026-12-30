# Veri

`data` özelliği tablonun aranmasını, süzülmesini, sıralanmasını, sayfalarını, seçimini ve sütun ayarlarını tutar. Ekran çizmez; kayıtlar sizde kalır.

Örneklerdeki `ShopTexts` uygulamanın yazı takımıdır; [Dil, sayı ve tarih](locale.md#yazılar-ve-çeviriler) sayfasındaki gibi bir kez tanımlanır.

## Tablo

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

- `found`, aramadan ve filtrelerden geçen kayıtların yerlerini sıralı verir. `range` bunların açık sayfada kalan bölümüdür.
- Metin, seçili dilin alfabesine göre sıralanır. Boş hücreler hep sondadır.
- Seçenek hücresinin değişmeyen kısa adını ve ekrandaki yazısını ayrı verin; filtre kısa ada bakar.
- Kayıtlar sunucudan sayfa sayfa geliyorsa `found` yerine `query` kullanın: aranan yazıyı, filtreleri, sıralamayı ve istenen kayıtların yerini verir.
- `layout` sütun ayarlarını tek satır yazıya çevirir, `set_layout` geri okur. Kullanıcının hesabında saklayabilirsiniz.

## Web'de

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

- `heading` sütunun başlığını verir. Seçenek sütununun filtresi için `FilterBar` parçasına `options` da verin.
- `total` verirseniz tablo süzmez ve sıralamaz; `rows` yalnız açık sayfanın kayıtları olmalıdır. `table` değişince `query` ile yeni sayfayı isteyin, beklerken `busy` verin.
- `on_open` satırın adını düğme yapar, `on_move` satırların taşınmasını açar. Tablo sıralıyken satır taşınmaz.
- `draw` bir hücreyi rozet veya bağlantı olarak çizmenizi sağlar.
- `remember` sütun ayarlarını tarayıcıda bu adla saklar.
- Ekleme gibi düğmeleri `TableView` içine yazın; asıl iş en sona gelir. Seçilenleri `Table::picked` verir.
- Dar ekranda satırlar liste olur: ilk sütun başlıktır, ötekiler sütun adıyla alt alta yazılır. Bunun için bir şey yapmanız gerekmez.

## Grafik ve özet kartı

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

- Türler: `Columns`, `Stacked`, `Bars`, `Lines`, `Areas` ve `Ring`. Halkada başlık listesi boş bırakılır, her seri bir dilimdir.
- Değerler tam sayıdır; parada en küçük birimle yazılır. `unit` değerin arkasına `kg` gibi bir birim ekler.
- Bilinmeyen değer için `None` verin. En çok sekiz seri olur; fazlasını “Diğer” adıyla toplayın.
- Kullanıcı aynı değerleri tablo olarak da görebilir; bunun için bir şey yazmanız gerekmez.
- Şikâyet sayısı gibi azalması iyi olan değerlerde `Change` için `lower_is_better` kullanın.

## Ağaç ve konum yolu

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

- `TreeItem::later` ile verdiğiniz dalın içeriği ilk açılışta `on_load` ile istenir. Yüklenince dalı `TreeItem::branch` ile değiştirin.
- `on_choose` satır seçilince çalışır; `icon` klasör ve dosya yerine başka simge verir.
- Konum yolu sığmayınca ortadaki adımları kendisi menüye alır.

## Özet panosu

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

- `Tile::new` kutunun adını, sütununu, satırını, enini ve boyunu alır. Pano on iki sütundur.
- `least` kutunun en küçük boyudur. `hidden` verilen kutu, kullanıcı “Kutu ekle” ile seçince görünür.
- `remember` verirseniz yerleşim tarayıcıda saklanır. Kendiniz saklamak için `Board::layout` ve `Board::set_layout` kullanın.
- Kutular başlığından taşınır, kenarlarından ve köşelerinden boyutlanır. Taşınmaması gereken grafiği panoya değil `Card` içine koyun.
- Dar ekranda kutular alt alta iner.

## Hesap tablosu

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

- `on_save` eklenen, değişen ve silinen satırları birlikte verir. Hepsini tek seferde kaydedin, sonra kayıtları `Sheet::set_rows` ile yenileyin. Kayıt sürerken `busy` verin.
- Hatalı hücre varken `on_save` çalışmaz; kullanıcı o hücreye götürülür. Hatanın yeri ve nedeni tablonun altında yazar.
- `growing` sona, yazılınca yeni kayıt olan boş bir satır koyar.
- `required` boş bırakılamayan, `locked` yalnız okunan sütundur.
- Sütun türleri: `Text`, `Number`, `Money`, `Date`, `Time`, `Switch` ve `Choice`. Açık olan açma kapama hücresinin değeri `Cell::On`, kapalı olanınki `Cell::Empty` olur.
- Kullanıcı hücreleri başka bir hesap tablosundan yapıştırabilir ve oraya kopyalayabilir.

## Dışa aktarma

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

- Menüyü tablonun üst şeridine, `TableView` veya `SheetView` etiketinin içine koyun.
- `Report::of_table` seçili satırları, seçim yoksa süzülenlerin hepsini alır. Kayıtlar sunucudan sayfa sayfa geliyorsa hepsini kendiniz getirip `Report::new` ile verin.
- `Report::of_sheet` hesap tablosunun raporudur.
- PDF için tarayıcının yazdırma penceresi açılır; kullanıcı orada “PDF olarak kaydet” seçer.
- `export` özelliği `web` ile birlikte ayrıca açılır. Masaüstünde menü ve dosyanın verilmesi [masaüstü sayfasındadır](desktop.md#dışa-aktarma). Başka yerde `Report::xlsx` dosyanın içeriğini, `Report::page` yazdırılacak HTML sayfasını verir.
