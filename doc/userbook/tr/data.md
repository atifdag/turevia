# Veri

`data` özelliği tablonun aranmasını, süzülmesini, sıralanmasını, sayfalarını, seçimini ve sütun ayarlarını tutar. Ekran çizmez; kayıtlar sizde kalır.

Örneklerdeki `ShopTexts` uygulamanın yazı takımıdır; [Dil, sayı ve tarih](locale.md#yazılar-ve-çeviriler) sayfasındaki gibi bir kez tanımlanır.

## Tablo

```rust
use shop::ShopTexts;
use turevia::data::{Cell, Column, Filter, Row, Table};
use turevia::locale::Locale;

let locale = Locale::TURKISH;
// Uygulamanın kendi yazıları, arayüzün dilinde.
let texts = ShopTexts::of(&locale);
// Kayıtlar: önce kaydın kısa adı, sonra sütun sırasıyla kutuları.
let rows = [
    Row::new("1", [Cell::from("Çınar"), Cell::choice("izmir", texts.izmir), Cell::from(12)]),
    Row::new("2", [Cell::from("Cem"), Cell::choice("ankara", texts.ankara), Cell::from(40)]),
    // Değeri bilinmeyen kutu boş bırakılır.
    Row::new("3", [Cell::from("Ada"), Cell::choice("izmir", texts.izmir), Cell::Empty]),
];
// Sütunlar: metin, seçenek ve ondalıksız sayı. `filtered` olanlar filtre çubuğunda görünür.
let mut table = Table::new([
    Column::text("name"),
    Column::choice("city").filtered(),
    Column::number("orders", 0).filtered(),
]);

// Başlığa basılınca olan iş: ada göre sıralar. Türkçede Ç, C'den sonra gelir.
table.press_heading("name", false);
// Görünecek kayıtların sıra numaraları: Ada, Cem, Çınar.
assert_eq!(table.found(&rows, &locale), [2, 1, 0]);

// Yalnız İzmir'deki kayıtlar kalır.
table.toggle_choice("city", "izmir");
// Siparişi en az 10 olanlar; üst sınır yok.
table.set_filter("orders", Filter::Between(Some(10), None));
assert_eq!(table.found(&rows, &locale), [0]);

// Kayıtlar sunucudaysa aynı seçimi sorgu için buradan alın.
let query = table.query();
assert_eq!((query.sort[0].0, query.skip, query.size), ("name", 0, 25));
```

- `found`, aramadan ve filtrelerden geçen kayıtların yerlerini sıralı verir. `range` bunların açık sayfada kalan bölümüdür.
- Metin, seçili dilin alfabesine göre sıralanır. Boş hücreler hep sondadır.
- Seçenek hücresinin değişmeyen kısa adını ve ekrandaki yazısını ayrı verin; filtre kısa ada bakar.
- Kayıtlar sunucudan sayfa sayfa geliyorsa `found` yerine `Remote` kullanın; soruyu ve yanıtı [Tabloyu ve formu sunucuya bağlamak](records.md) sayfası anlatır.
- `layout` sütun ayarlarını tek satır yazıya çevirir, `set_layout` geri okur. Nerede saklanacağı [Tercihler ve taslaklar](store.md) sayfasındadır.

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
    // Arayüzün o anki dili.
    let locale = use_locale();
    // Sıralama, filtre ve sayfa bilgisi burada durur.
    let table = RwSignal::new(Table::new([
        Column::text("name"),
        Column::money("price", Currency::LIRA).filtered(),
    ]));
    // Para kuruş olarak verilir: 4_550, 45,50 TL demektir.
    let rows = RwSignal::new(vec![Row::new("A-100", [Cell::from("A-100"), Cell::from(4_550)])]);
    // Sütunun kısa adını, ekranda görünen başlığa çevirir.
    let heading = move |column| {
        let texts = ShopTexts::of(&locale.get());
        if column == "price" { texts.price } else { texts.basket }.to_owned()
    };
    // Her satırın sonundaki menüde duran işler.
    let actions = Signal::derive(move || {
        let label = Words::of(&locale.get()).delete.to_owned();
        vec![RowAction { id: "delete", label, icon: Icon::Delete }]
    });
    view! {
        // Arama kutusu ve filtreler; tabloyla aynı bilgiyi kullanır.
        <FilterBar table heading />
        <TableView
            // Ekran okuyucunun okuduğu ad.
            label=text(|t: &ShopTexts| t.basket)
            table
            rows
            heading
            // Satırların başında seçme kutusu bulunur.
            pickable=true
            actions
            // İşin kısa adı ve kaydın kısa adı gelir; kaydı burada silersiniz.
            on_action=move |(_, id): (&'static str, String)| {
                rows.update(|rows| rows.retain(|row| row.id != id));
            }
            // Sütun düzenini bu adla tarayıcıda saklar.
            remember="basket"
        />
    }
}
```

- `heading` sütunun başlığını verir. Seçenek sütununun filtresi için `FilterBar` parçasına `options` da verin.
- Kayıtlar sunucudan sayfa sayfa geliyorsa tabloya `rows` yerine `records` verin; bekleme, hata ve sayfalar hazır gelir. Ayrıntısı [Tabloyu ve formu sunucuya bağlamak](records.md) sayfasındadır.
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
    // Uygulamanın kendi yazıları, arayüzün dilinde.
    let texts = ShopTexts::of(&locale.get_untracked());
    // Sayılar para olarak yazılır.
    let money = ColumnKind::Money(Currency::LIRA);
    // İki yılı yan yana sütunlarla gösteren grafik.
    let chart = Chart::new(ChartKind::Columns, money, ["2025", "2026"])
        // Her şehrin iki yıldaki satışı, kuruş olarak.
        .with(texts.izmir, [18_400_000, 21_500_000])
        // Bilinmeyen değer `None` yazılır; grafikte boş kalır.
        .with(texts.ankara, [Some(9_200_000), None]);
    // Dil değişince tutarın yazılışı da değişir.
    let total = move || Currency::LIRA.format(21_500_000, locale.get().numbers);
    view! {
        // Özet kartı: büyük sayı, değişim ve küçük çizgi.
        <SummaryCard
            label="2026"
            value=Signal::derive(total)
            // Önceki değerle farkı yüzde olarak hesaplar.
            change=Change::between(18_400_000, 21_500_000, "2025")
            // Küçük çizginin noktaları.
            values=vec![184, 190, 215]
        />
        // Grafik; kullanıcı aynı değerleri tablo olarak da açabilir.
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
    // Uygulamanın yazıları ve hazır sözler.
    let (texts, words) = (ShopTexts::of(&locale), Words::of(&locale));
    // Ağacın satırları.
    let items = RwSignal::new(vec![
        // İçinde bir dosya olan klasör.
        TreeItem::branch("archive", words.archive, [TreeItem::leaf("2026", "2026.pdf")]),
        // İçeriği, kullanıcı açınca yüklenecek klasör.
        TreeItem::later("backup", texts.backups),
    ]);
    // Hangi klasörün açık, hangi satırın seçili olduğu.
    let tree = RwSignal::new(Tree::opened(["archive"]));
    // Seçili satıra giden yol: kökten dosyaya kadar adlar.
    let steps = Signal::derive(move || {
        items.with(|items| {
            // Seçili satırın ağaçtaki yerini bulur.
            let found = tree.with(|tree| tree.chosen().and_then(|id| path(items, id)));
            let step = |item: &&TreeItem| (item.id.clone(), item.label.clone());
            found.iter().flatten().map(step).collect::<Vec<_>>()
        })
    });
    // Yoldaki bir ada basılınca o satırı seçer.
    let go = move |id: String| {
        items.with_untracked(|items| tree.update(|tree| tree.choose(&id, items)));
    };
    // Klasör ilk açıldığında çalışır; gerçek uygulamada içerik sunucudan gelir.
    let load = move |_: String| {
        items.update(|items| items[1] = TreeItem::branch("backup", texts.backups, []));
    };
    view! {
        // Konum yolu.
        <PathBar steps on_go=go />
        // Ağacın kendisi.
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
    // Panonun kutuları ve yerleri.
    let board = RwSignal::new(Board::new([
        // Sırasıyla: kısa ad, soldan ve üstten yeri, eni ve boyu. Pano 12 sütundur.
        Tile::new("sales", 0, 0, 8, 6).least(4, 4),
        Tile::new("orders", 8, 0, 4, 6),
        // Gizli başlar; kullanıcı “Kutu ekle” düğmesiyle açar.
        Tile::new("stock", 0, 6, 12, 4).hidden(),
    ]));
    let locale = use_locale();
    // Kutunun kısa adını, üstünde görünen başlığa çevirir.
    let title = move |id: String| {
        let texts = ShopTexts::of(&locale.get());
        match id.as_str() {
            "sales" => texts.sales.to_owned(),
            "orders" => texts.order_list.to_owned(),
            _ => texts.stock.to_owned(),
        }
    };
    // Kutunun içini çizer; buraya grafik veya tablo koyabilirsiniz.
    let draw = move |id: String| view! { <p>{move || title(id.clone())}</p> }.into_any();
    let label = text(|t: &ShopTexts| t.board);
    // `remember` kullanıcının düzenini tarayıcıda saklar.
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
    // Fiyat sıfırdan küçük olamaz.
    let price = MoneyRule::new(Currency::LIRA).min(0);
    // Her sütunun kısa adı ve kabul ettiği değer.
    let columns = [
        // Boş bırakılamayan metin sütunu.
        SheetColumn::new("product", SheetKind::Text(TextRule::new())).required(),
        SheetColumn::new("price", SheetKind::Money(price)),
    ];
    // Para kuruş olarak verilir: 4_550, 45,50 TL demektir.
    let rows = [Row::new("1", ["A-100".into(), 4_250.into()])];
    // `growing`, sona yeni kayıt için boş bir satır koyar.
    let sheet = RwSignal::new(Sheet::new(columns, rows).growing());
    // Sütunun kısa adını, ekranda görünen başlığa çevirir.
    let heading = move |id: &'static str| {
        let texts = ShopTexts::of(&locale.get());
        if id == "price" { texts.price } else { texts.basket }.to_owned()
    };
    // Kullanıcı kaydedince çalışır.
    let save = move |changes: SheetChanges| {
        // Değişikliklerin sayısı. Burada onları sunucuya gönderirsiniz.
        leptos::logging::log!("{}", changes.count());
        // Kaydettikten sonra sunucudan gelen kayıtları tabloya verin; değişiklik işaretleri silinir.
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
    // Kullanıcı Excel veya PDF seçince rapor burada hazırlanır.
    let report = move |()| {
        let locale = locale.get_untracked();
        // Uygulamanın kendi yazıları, arayüzün dilinde.
        let texts = ShopTexts::of(&locale);
        // Sütunun kısa adını, ekranda görünen başlığa çevirir.
        let heading = move |id: &'static str| {
            if id == "price" { texts.price } else { texts.basket }.to_owned()
        };
        table.with_untracked(|table| {
            rows.with_untracked(|rows| {
                // Ekranda görünen sütunlar ve filtreden geçen kayıtlar rapora girer.
                Report::of_table(texts.basket, table, rows, heading, &locale)
            })
        })
    };
    // Dışa aktarma menüsü.
    view! { <ExportMenu report=report /> }
}
```

- Menüyü tablonun üst şeridine, `TableView` veya `SheetView` etiketinin içine koyun.
- `Report::of_table` seçili satırları, seçim yoksa süzülenlerin hepsini alır. Kayıtlar sunucudan sayfa sayfa geliyorsa web'de [`ExportRecords`](records.md#web) kullanın; öteki ortamlarda hepsini isteyip `Report::of_answer` ile verin.
- `Report::of_sheet` hesap tablosunun raporudur.
- PDF için tarayıcının yazdırma penceresi açılır; kullanıcı orada “PDF olarak kaydet” seçer.
- `export` özelliği `web` ile birlikte ayrıca açılır. Masaüstünde menü ve dosyanın verilmesi [masaüstü sayfasındadır](desktop.md#dışa-aktarma). Başka yerde `Report::xlsx` dosyanın içeriğini, `Report::page` yazdırılacak HTML sayfasını verir.
