# iPhone parçaları

iPhone parçaları SwiftUI ile yazılmıştır; iOS 17 ve üstünde çalışır. Dil, çeviri ve sayı yazımı Rust'ta kalır, Swift onları hazır işlevlerle kullanır.

Mac, Rust ve Xcode gerekir. Rust'a iki hedef ekleyin: gerçek iPhone ve sanal iPhone.

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
git clone https://github.com/atifdag/turevia
```

Intel işlemcili Mac'te ikinci hedefin adı `x86_64-apple-ios` olur. Aşağıdaki örnekte `turevia` ve `shop-mobile` (Rust bölümü) klasörleri yan yana durur.

## Rust bölümü

Küçük bir Rust paketi kurun. Çeviri dosyalarınız bu pakettedir. Android uygulamanız da varsa ikisi aynı paketi kullanır.

```toml
[package]
name = "shop-mobile"
version = "0.1.3"
edition = "2024"

[dependencies]
turevia = { path = "../turevia/src/turevia", features = ["locale"] }
turevia-mobile = { path = "../turevia/src/turevia-mobile" }
uniffi = { version = "0.33", default-features = false, features = ["macro-scaffolding"] }

[dev-dependencies]
turevia-phone = { path = "../turevia/tools/phone" }
turevia-theme = { path = "../turevia/src/turevia-theme" }
```

```toml
# uniffi.toml
[bindings.swift]
module_name = "ShopCore"
ffi_module_name = "ShopCoreFFI"
generate_immutable_records = true
```

```rust,ignore
// src/lib.rs
use std::collections::HashMap;

use turevia_mobile::{Language, texts};

uniffi::setup_scaffolding!();

turevia::locale::texts! {
    pub struct ShopTexts { basket, price, tax_included, items }
    "en" = "texts/en.ftl",
    "tr" = "texts/tr.ftl",
    "ar" = "texts/ar.ftl",
}

#[uniffi::export]
pub fn shop_texts(language: &Language) -> HashMap<String, String> {
    texts::<ShopTexts>(language)
}
```

Swift paketini bu program hazırlar. `texts` işlevinin ilk değeri yalnız Android'de kullanılır.

```rust,ignore
// examples/phone.rs
use shop_mobile::ShopTexts;
use turevia_phone::Phone;
use turevia_theme::Theme;

fn main() -> std::process::ExitCode {
    Phone::new("shop-mobile", &Theme::ALL)
        .texts::<ShopTexts>("com.example.shop", "ShopTexts")
        .run()
}
```

```sh
cargo run --example phone -- ios
```

Rust kodunu, temaları veya çeviri dosyalarını değiştirince bu komutu yeniden çalıştırın.

- Kendi temanızı `Theme::ALL` yerine verdiğiniz listeye ekleyin. İlk tema, seçim yapılmamışsa kullanılır. Yazısı zemininden ayırt edilmeyen tema komutu durdurur ve rengin adını söyler.
- Hazır yazı tipleri kendiliğinden gelir. Kendi yazı tipinizi uygulamaya Xcode ile ekleyin: temada adı `My Font` ise dosyalar `MyFont-Regular.ttf` ve `MyFont-SemiBold.ttf`, yazı tipinin PostScript adları da `MyFont-Regular` ve `MyFont-SemiBold` olur. İki dosyayı `Info.plist` içindeki “Fonts provided by application” listesine yazın.

## Xcode projesi

Projede “Add Package Dependencies” ve “Add Local” seçeneklerini açın, `shop-mobile/target/phone/shop-mobile/ios` klasörünü seçin ve `Turevia` kitaplığını uygulamaya ekleyin. Ekranı `TureviaRoot` ile sarın:

```swift
import SwiftUI
import Turevia

@main
struct ShopApp: App {
    var body: some Scene {
        WindowGroup { TureviaRoot { Basket() } }
    }
}

struct Basket: View {
    @Environment(\.turevia) private var turevia
    @State private var saving = false

    var body: some View {
        let language = turevia.language
        let texts = ShopTexts(shopTexts(language: language))
        let count = ["count": TextValue.number(number: 3)]
        VStack(alignment: .leading) {
            Text(texts.basket).font(turevia.font(TureviaSize.title, strong: true))
            TureviaCard {
                Text(fillText(text: texts.items, language: language, values: count))
                TureviaButton(turevia.words.save, kind: .primary, icon: .save, busy: saving) {
                    saving = true
                }
            }
        }
        .padding()
    }
}
```

- `TureviaRoot` temayı, görünümü ve dili alır. Vermezseniz ilk tema, telefonun açık veya koyu seçimi ve telefonun dili kullanılır; o dil hazır değilse İngilizce gelir. Kullanıcının seçtiği dili `chooseLanguage(languages: "ar")` ile verin.
- `turevia.words` hazır sözleri ekranın dilinde verir. Çeviri dosyanızdaki her yazı `ShopTexts` içinde bir alandır: `select_all` anahtarı `selectAll` olur.
- `formatNumber` sayıyı dilin yazımıyla yazar.
- SwiftUI parçaları da aynı renkleri ve yazı tipini alır. Renk gerekiyorsa `turevia.colors`, başka boyutta yazı gerekiyorsa `turevia.font` kullanın.

Hazır sözü Rust'ta `Words::replace` ile değiştiriyor veya `Locale::offer` ile dil ekliyorsanız, bunu yapan bir Rust işlevini `#[uniffi::export]` ile açın ve `ShopApp` için yazacağınız `init` içinde çalıştırın.

## Düğme ve seçenek

```swift
import SwiftUI
import Turevia

struct Tools: View {
    @Environment(\.turevia) private var turevia
    @Binding var look: TureviaLook
    let onDelete: () -> Void

    var body: some View {
        let words = turevia.words
        let names = [words.system, words.light, words.dark]
        let options = zip(TureviaLook.allCases, names).map { (value: $0, name: $1) }
        HStack {
            TureviaSegments(words.look, options: options, selection: $look)
            TureviaIconButton(.delete, label: words.delete, action: onDelete)
        }
    }
}
```

| Tür | Kullanımı |
| --- | --- |
| `primary` | Ekrandaki asıl iş. Bir ekranda bir tane olsun. |
| `secondary` | İkinci iş; tür yazılmazsa bu kullanılır. |
| `quiet` | “Vazgeç” ve “Ayrıntılar” gibi geri planda kalan iş. |
| `danger` | Silme gibi geri dönüşü zor iş. |

- Pasif düğme için SwiftUI'ın `disabled` ayarını kullanın.
- `busy` iş sürerken doğru olsun: düğme basışı yok sayar, dönen simge gösterir ve ekran okuyucuya beklediğini bildirir.
- `tip`, basılı tutunca görünen ve ekran okuyucuda okunan ek açıklamadır. Bilinmesi şart olan bilgiyi yalnız ipucuna yazmayın.
- `TureviaSegments` seçeneklerinden biri hep seçilidir. Sığmayan seçenek alt satıra geçer.

## Form

Alanları ve kuralları Rust'ta [form](form.md) belirler, ekranı Swift çizer. `turevia` bağımlılığına `form` özelliğini, çeviri dosyanıza `birthday`, `city`, `ankara` ve `izmir` yazılarını ekleyin; e-posta etiketi hazır sözlerden gelir. Rust bölümüne formu kuran bir işlev yazın:

```rust,ignore
// src/lib.rs
use std::sync::Arc;

use turevia::form::{Field, Form};
use turevia_mobile::PhoneForm;

#[uniffi::export]
pub fn join_form(language: &Language) -> Arc<PhoneForm> {
    Arc::new(PhoneForm::new(Form::new(language.locale(), [
        Field::email("email").required(),
        Field::date("birthday", Default::default()),
        Field::choice("city").required(),
    ])))
}
```

Ekranda `TureviaField` alanın türüne uyan kutuyu çizer; etiketi, açıklamayı ve hatayı ona bağlar:

```swift
import SwiftUI
import Turevia

struct Join: View {
    @Environment(\.turevia) private var turevia
    @State private var form = TureviaForm(joinForm)
    let texts: ShopTexts
    let onSave: ([String: FieldValue], @escaping (Bool) -> Void) -> Void

    var body: some View {
        let cities = [(value: "ankara", name: texts.ankara), (value: "izmir", name: texts.izmir)]
        TureviaScroll(texts.basket) {
            TureviaFormView(form, onSave: { onSave(form.core.values(), form.finish) }) {
                TureviaFields {
                    TureviaField("email", label: turevia.words.email)
                    TureviaField("birthday", label: texts.birthday)
                    TureviaField("city", label: texts.city, options: cities, widget: .search)
                }
                TureviaSubmit(turevia.words.save)
            }
        }
    }
}
```

- `TureviaForm` formu bir kez kurar; dil değişince yazılanlar kalır.
- `onSave` yalnız bütün alanlar doğruysa çalışır. Kayıt sürerken form kilitlidir; bitince `form.finish(true)`, kayıt başarısızsa `form.finish(false)` çağırın.
- Hata varsa odak ilk hatalı alana geçer. Ekranın oraya kayması ve rakam klavyesinin kaydırınca kapanması için formu `TureviaScroll` içine koyun.
- `help` kutunun altındaki açıklama, `unit` yanındaki birimdir. `autofill`, telefonda kayıtlı bilgiden neyin önerileceğini seçer.
- `TureviaFields` alanları genişliğe göre bir ile dört sütuna dizer. Bütün satırı kaplayacak alanı `wide: true` ile seçin.
- Sunucunun kabul etmediği alana hatayı Rust'ta yazın: `form.with(|form| form.reject("email", kod))`. Bu işlevi Swift'te `form.change` içinde çağırın; ekran böyle yenilenir. Kendi hata kodlarınızın cümlesini `PhoneForm::explain` ile verin.

Seçim alanının görünüşünü [`widget`](form.md#seçimler-ve-dosyalar) belirler; Swift'te adları `.radios`, `.search`, `.transfer` ve `.switch` olur.

### Dosyalar ve adımlar

- Dosya düğmesi telefonun dosya penceresini açar. Listeye giren dosyaların numarası ve yeri `onFiles` ile, yeniden denenecek dosyanın numarası `onRetry` ile gelir. Dosyayı okumadan önce yerinin `startAccessingSecurityScopedResource` işlevini, bitince `stopAccessingSecurityScopedResource` işlevini çağırın.
- İlerlemeyi `form.change { $0.setFile(name: "papers", id: id, state: .going(percent: 40)) }` ile bildirin; bitince `.done`, olmazsa `.failed` verin.
- Adımlı formda `TureviaFields` içine yalnız o adımın alanlarını yazın; bulunulan adım `form.step` değeridir. Adımların adlarını `TureviaSteps` ile gösterin. `TureviaSubmit` son adıma kadar “İleri” yazar ve sonraki adıma geçer. `TureviaBack` ilk adımda görünmez.
- `TureviaDetails`, etiketleri ve değerleri okunur biçimde sıralar.

Kutuları form olmadan da kullanabilirsiniz: `TureviaTextBox`, `TureviaPasswordBox`, `TureviaLongText`, `TureviaCheckbox`, `TureviaRadios`, `TureviaChecks`, `TureviaSelect`, `TureviaSearchSelect`, `TureviaSearchChecks`, `TureviaTransfer`, `TureviaDateBox`, `TureviaRange`, `TureviaColorBox` ve `TureviaFilePicker`. Etiketi, açıklamayı ve hatayı `TureviaNaming` ile verin; kutuyu `disabled` ile kilitleyin.

## Geri bildirim

Biten işi bildirimle, sonucu ağır işi onay penceresiyle, süren sorunu uyarı şeridiyle gösterin.

```swift
import SwiftUI
import Turevia

struct EmptyBasket: View {
    @Environment(\.turevia) private var turevia
    @State private var asking = false
    let texts: ShopTexts
    let empty: () -> Void
    let restore: () -> Void

    var body: some View {
        let words = turevia.words
        TureviaButton(words.delete) { asking = true }
            .tureviaConfirm(
                texts.basket,
                text: texts.taxIncluded,
                action: words.delete,
                isPresented: $asking
            ) {
                asking = false
                empty()
                turevia.notices.show(texts.basket, action: words.undo, onAction: restore)
            }
    }
}
```

- `turevia.notices` her ekrandan kullanılır. Bildirimin süresi ve sırası kendiliğinden ayarlanır; `.danger` ile gösterilen hata, kullanıcı kapatana kadar kalır.
- Bildirimler altta durur. `notices.place = .top` onları üste alır, `notices.look = .soft` yumuşak renkle çizer. `notices.closable = false` çarpıyı kaldırır; kendiliğinden kapanmayan hatada çarpı yine durur.
- `onAction` ekrandan çıkılmışken de çalışır; ekranın değerini değil, uygulamanızın kaydını değiştirin.
- Pencereyi çarpı ve ekran okuyucunun kapatma hareketi kapatır; dışına dokunmak kapatmaz.
- Başlıkta işi ve kaydı, düğmede işin adını yazın. İş sürerken `busy` verin; pencere kapanmaz ve düğmeye yeniden basılamaz.
- `tureviaConfirmDelete` geri getirilemeyen kaydı silmeden önce sorar; yazıları hazırdır.
- `tureviaDialog` her içeriği öne açılan pencerede gösterir. Düğmeleri `actions` içine yazın; içerik kayınca da görünürler.

| Parça | Ne zaman |
| --- | --- |
| `TureviaAlert` | Sorun sürüyor ve ekranı etkiliyor. Çözüm düğmesini içine koyun. |
| `TureviaProgress` | Uzun iş. Yüzdesini bilmiyorsanız `percent` vermeyin, çizgi hareket eder. |
| `TureviaLoading` | Kısa bekleme. 0,3 saniyeden kısa işte görünmez. |
| `TureviaSkeleton` | Liste ilk kez yükleniyor. |
| `TureviaEmpty` | Gösterilecek kayıt yok. Yapılabilecek işin düğmesini içine koyun. |
| `TureviaBadge` | Kaydın durumu: “Ödendi”, “Taslak”. Etkin kayıtta `active` verin; rozet temanın ana rengiyle dolar. |
| `tureviaCount` | Bir öğenin köşesindeki sayı veya nokta. `label` ile tam adını verin: “3 okunmamış ileti”. |

## Grafik ve özet kartı

[Grafiğin](data.md#grafik-ve-özet-kartı) türünü ve değerlerini Rust'ta verin; telefon çizer. `turevia` bağımlılığına `data` özelliğini, çeviri dosyanıza `last_year` yazısını ekleyin. Rust bölümüne grafiği kuran bir işlev yazın:

```rust,ignore
// src/lib.rs
use turevia::data::{Chart, ChartKind, ColumnKind};
use turevia::locale::Currency;
use turevia_mobile::PhoneChart;

#[uniffi::export]
pub fn sales_chart(language: &Language) -> PhoneChart {
    let locale = language.locale();
    let texts = ShopTexts::of(&locale);
    let money = ColumnKind::Money(Currency::LIRA);
    let chart = Chart::new(ChartKind::Columns, money, ["2025", "2026"])
        .with(texts.izmir, [18_400_000, 21_500_000])
        .with(texts.ankara, [14_200_000, 16_900_000]);
    PhoneChart::new(&chart, &locale)
}
```

Ekran, dil değişince grafiği yeniden kurar; sayılar ve paralar o dilde yazılır:

```swift
import SwiftUI
import Turevia

struct Sales: View {
    @Environment(\.turevia) private var turevia
    let texts: ShopTexts

    var body: some View {
        TureviaSummary(
            texts.items,
            value: "384",
            change: changeBetween(before: 326, now: 384, about: texts.lastYear, lowerIsBetter: false),
            values: [298, 326, 384]
        )
        TureviaCard {
            TureviaChart(texts.items, salesChart(language: turevia.language))
        }
    }
}
```

- Kullanıcı grafiğe dokununca veya parmağını yana kaydırınca oradaki bütün değerler okunur. Yukarı aşağı kaydırma sayfayı kaydırır.
- Köşedeki düğme aynı değerleri tablo olarak gösterir; renkleri ayırt edemeyen veya çok büyük yazı kullanan kişi oradan okur.
- Ekran okuyucu grafikte ses tuşuyla ilerler ve her yerin değerlerini söyler. Grafiğe verdiğiniz ad ilk o okunur.
- `changeBetween` iki değerin yüzde farkını bulur; önceki değer sıfırsa boş döner ve kart değişimi yazmaz. Azalmasının iyi olduğu değerde `lowerIsBetter` için `true` verin.

## Tablo ve filtre çubuğu

Telefonda tablo liste olur: ilk sütun kaydın başlığıdır, öteki sütunlar adlarıyla altında birer satırdır. Sütunları ve kayıtları [veri sayfasındaki](data.md#tablo) gibi Rust'ta verin. `turevia` bağımlılığında `data` özelliği açık olsun; Rust bölümüne tabloyu kuran ve kaydı silen birer işlev yazın:

```rust,ignore
// src/lib.rs
use std::sync::Arc;

use turevia::data::{Cell, Column, Row, Table};
use turevia::locale::Currency;
use turevia_mobile::PhoneTable;

#[uniffi::export]
pub fn basket_table(language: &Language) -> Arc<PhoneTable> {
    let name = Column::text("name");
    let price = Column::money("price", Currency::LIRA).filtered();
    let table = Table::new([name, price]);
    let table = PhoneTable::new(table, language.locale(), |column, locale| {
        let texts = ShopTexts::of(locale);
        if column == "price" { texts.price } else { texts.basket }
    });
    table.fill(vec![Row::new("A-100", [Cell::from("A-100"), Cell::from(4_550)])]);
    Arc::new(table)
}

#[uniffi::export]
pub fn delete_item(table: &PhoneTable, id: &str) {
    table.with(|_, rows| rows.retain(|row| row.id != id));
}
```

Arama, filtreler, sıralama ve sayfalar ekranda hazırdır:

```swift
import SwiftUI
import Turevia

struct Items: View {
    @Environment(\.turevia) private var turevia
    @State private var table = TureviaTable { basketTable(language: $0) }
    @State private var deleting: TableRecord?
    let texts: ShopTexts

    var body: some View {
        let delete = TureviaRowAction(turevia.words.delete, icon: .delete, danger: true) { id in
            deleting = table.state.records.first { $0.id == id }
        }
        let asking = Binding(get: { deleting != nil }, set: { if !$0 { deleting = nil } })
        TureviaFilterBar(table)
        TureviaTableView(texts.basket, table: table, actions: [delete], pickable: true)
            .tureviaConfirmDelete(deleting?.title ?? "", isPresented: asking) {
                if let id = deleting?.id { table.change { deleteItem(table: $0, id: id) } }
                deleting = nil
            }
    }
}
```

- `table.state` kayıtların ekranda görünen hâlidir. Kayıtları değiştiren işlevinizi `table.change` içinde çağırın; ekran böyle yenilenir. Seçilenleri `table.core.picked()` verir.
- Seçenek sütununun yazılarını Rust'ta `PhoneTable::options` ile verin; filtre de onları kullanır.
- `actions` kaydın yanına düğme koyar; ikiden çok iş tek düğmenin menüsünde durur. `onOpen` kaydın başlığını düğme yapar. `tools` listenin üstüne “Ekle” gibi bir düğme koyar.
- `draw` bir değeri rozet gibi başka bir parçayla çizmenizi sağlar; `nil` döndürdüğünüz değer yazı olarak görünür.
- Kayıtlar sunucudan sayfa sayfa geliyorsa Rust'ta `fill` yerine `fill_page` ile açık sayfayı ve hepsinin sayısını verin. `table.state.asked` her değiştiğinde yeni sayfayı `Table::query` ile isteyin, beklerken `busy` verin.
- Sütun ayarlarını `table.core.layout()` ile yazıya çevirip saklayın, açılışta `setLayout` ile geri verin.

## Ağaç ve konum yolu

Ağacın satırlarını Rust'ta [veri sayfasındaki](data.md#ağaç-ve-konum-yolu) gibi kurun. İçeriği sonra gelecek dalı `TreeItem::later` ile verin ve onu dolduran bir işlev yazın:

```rust,ignore
// src/lib.rs
use std::sync::Arc;

use turevia::data::{Tree, TreeItem};
use turevia_mobile::PhoneTree;

#[uniffi::export]
pub fn file_tree(_language: &Language) -> Arc<PhoneTree> {
    let year = TreeItem::branch("2026", "2026", [TreeItem::leaf("bill", "bill.pdf")]);
    let items = vec![year, TreeItem::later("2025", "2025")];
    Arc::new(PhoneTree::new(Tree::default(), items))
}

#[uniffi::export]
pub fn fill_folder(tree: &PhoneTree, id: &str, files: Vec<String>) {
    tree.with(|_, items| {
        let files = files.into_iter().map(|name| TreeItem::leaf(name.as_str(), name.as_str()));
        if let Some(folder) = items.iter_mut().find(|item| item.id == id) {
            *folder = TreeItem::branch(id, folder.label.as_str(), files);
        }
    });
}
```

Ekranda `TureviaTreeView` ağacı, `TureviaPath` seçili satırın yerini gösterir:

```swift
import SwiftUI
import Turevia

struct Files: View {
    @State private var tree = TureviaTree { fileTree(language: $0) }
    let texts: ShopTexts
    let load: (String) async -> [String]

    var body: some View {
        TureviaCard {
            TureviaPath(tree)
            TureviaTreeView(texts.items, tree: tree, onLoad: { folder in
                Task {
                    let files = await load(folder)
                    tree.change { fillFolder(tree: $0, id: folder, files: files) }
                }
            })
        }
    }
}
```

- Satıra basmak seçer, dalın okuna basmak açar ve kapatır. Seçili satır `lines` içinde `chosen` değeriyle belli olur.
- İçeriği daha yüklenmemiş dal açılınca kısa adı `onLoad` ile gelir ve altında bekleme simgesi döner. İçeriği `tree.change` içinde verin.
- Klasör ve dosya yerine başka simge için `icon` verin.
- Yol sığmayınca ortadaki adımlar menüye girer; ilk ve son adım hep görünür.
- Satırların yazıları dile göre değişiyorsa ekranın dili değişince satırları `PhoneTree::fill` ile yeniden verin; açık dallar ve seçim korunur.

## Hesap tablosu

Telefonda her satır alt alta duran hücreleriyle görünür ve hücreler tek tek düzenlenir. Sütunları ve kayıtları [veri sayfasındaki](data.md#hesap-tablosu) gibi Rust'ta verin; Rust bölümüne tabloyu kuran ve değişiklikleri kaydeden birer işlev yazın:

```rust,ignore
// src/lib.rs
use std::sync::Arc;

use turevia::data::{Cell, Row, Sheet, SheetColumn, SheetKind};
use turevia::locale::Currency;
use turevia::validation::{MoneyRule, TextRule};
use turevia_mobile::PhoneSheet;

#[uniffi::export]
pub fn stock_sheet(language: &Language) -> Arc<PhoneSheet> {
    let price = MoneyRule::new(Currency::LIRA).min(0);
    let columns = [
        SheetColumn::new("name", SheetKind::Text(TextRule::new())).required(),
        SheetColumn::new("price", SheetKind::Money(price)),
    ];
    let rows = [Row::new("A-100", [Cell::from("A-100"), Cell::from(4_550)])];
    let sheet = Sheet::new(columns, rows).growing();
    let heading = |column: &str, locale: &_| {
        let texts = ShopTexts::of(locale);
        if column == "price" { texts.price } else { texts.basket }
    };
    Arc::new(PhoneSheet::new(sheet, language.locale(), heading))
}

#[uniffi::export]
pub fn keep_stock(sheet: &PhoneSheet) {
    sheet.with(|sheet| {
        let changes = sheet.changes();
        println!("{}", changes.count());
        sheet.set_rows([Row::new("A-100", [Cell::from("A-100"), Cell::from(5_000)])]);
    });
}
```

Ekleme, geri alma, vazgeçme ve kaydetme düğmeleri ekranda hazırdır:

```swift
import SwiftUI
import Turevia

struct Stock: View {
    @State private var sheet = TureviaSheet { stockSheet(language: $0) }
    let texts: ShopTexts

    var body: some View {
        TureviaSheetView(texts.items, sheet: sheet) {
            sheet.change { keepStock(sheet: $0) }
        }
    }
}
```

- Değere basınca altta o hücrenin kutusu açılır. Açma kapama hücresi yerinde değişir.
- Değişen hücre renkli zeminde durur ve altında önceki değeri yazar. Silinen satır kaydedilene kadar üstü çizili kalır ve geri alınabilir.
- Kaydet düğmesi `onSave` işlevinizi yalnız bütün hücreler doğruyken çağırır; hata varsa o hücrenin kutusu açılır.
- Eklenen, değişen ve silinen satırları `Sheet::changes` birlikte verir. Kaydettikten sonra kayıtları `Sheet::set_rows` ile yenileyin; kayıt sürerken `busy` verin.
- Seçenek sütununun yazıları `SheetKind::Choice` içindedir. Ekrandan çıkmadan önce kaydedilmemiş değişiklik olup olmadığını `sheet.state.changed` ile sorun.

## Dışa aktarma

`TureviaExport` Excel ve PDF seçeneklerini açan düğmedir. Listenin veya hesap tablosunun `tools` bölümüne koyun:

```swift
import SwiftUI
import Turevia

struct Report: View {
    @State private var table = TureviaTable { basketTable(language: $0) }
    let texts: ShopTexts

    var body: some View {
        TureviaTableView(texts.basket, table: table, tools: {
            TureviaExport { table.core.report(title: texts.basket) }
        })
    }
}
```

- Rapora seçili kayıtlar, seçim yoksa süzülenlerin hepsi girer. Hesap tablosu için `sheet.core.report` kullanın. Rapora nelerin girdiği [veri sayfasında](data.md#dışa-aktarma) yazar.
- Excel dosyasının yerini kullanıcı telefonun dosya penceresinde seçer. Sonuç, uygulamanın [bildirimlerinde](#geri-bildirim) görünür.
- PDF için telefonun yazdırma penceresi açılır; kullanıcı orada paylaş düğmesiyle PDF'i kaydeder veya gönderir.
- Kayıtlar sunucudan sayfa sayfa geliyorsa hepsini Rust'ta getirip `Report::new` ile verin ve `PhoneReport::new` ile döndürün. Bunun için `turevia` bağımlılığında `export` özelliğini açın.

## Uygulama çerçevesi

`TureviaApp` üst çubuğu ve gezinmeyi kurar; siz yerleri ve sayfaları verirsiniz.

```swift
import SwiftUI
import Turevia

struct Shop: View {
    @Environment(\.turevia) private var turevia
    @State private var page = "basket"
    let texts: ShopTexts
    let signOut: () -> Void

    var body: some View {
        let words = turevia.words
        TureviaApp(
            texts.title,
            items: [
                NavItem(id: "basket", label: texts.basket),
                NavItem(
                    id: "stock", label: texts.items,
                    items: [NavItem(id: "report", label: words.details)]),
            ],
            current: $page,
            pinned: [NavItem(id: "settings", label: words.settings)],
            icon: { $0 == "settings" ? .settings : .folder }
        ) { place in
            switch place {
            case "settings": Settings(texts: texts)
            default: TureviaPageHeader(texts.basket)
            }
        } tools: {
            TureviaPersonMenu("Ada Brook", items: [TureviaMenuItem(words.signOut, action: signOut)])
        }
    }
}
```

- Bölümsüz iki ile beş yer ekranın altındaki çubukta durur. Bölüm varsa veya yer daha çoksa üst çubuktaki düğme menüyü açar. Sabit yerler de sayılır. iPad gibi geniş ekranda menü başta hep görünür.
- Açılan menü, dışına basınca, kenarına doğru kaydırınca veya ekran okuyucunun geri hareketiyle kapanır.
- Yer değişince önceki sayfa ve içinde yazılanlar korunur.
- `logo` verirseniz adın yerine 32 birimlik çiziminiz durur; ekran okuyucu yine adı okur.
- Kendi içinde kayan sayfaların kısa adlarını `fixed` ile verin.

## Sekmeler ve menüler

```swift
import SwiftUI
import Turevia

struct Order: View {
    @Environment(\.turevia) private var turevia
    @State private var tab = 0
    let texts: ShopTexts
    let save: () -> Void
    let copy: () -> Void

    var body: some View {
        let words = turevia.words
        let more = [TureviaMenuItem(words.copy, icon: .copy, action: copy)]
        let tabs = [(value: 0, name: texts.items), (value: 1, name: words.details)]
        TureviaTabs(texts.basket, tabs: tabs, selection: $tab) {
            TureviaSplitButton(words.save, items: more, action: save)
            TureviaContextMenu(more) { Text("A-1042") }
            TureviaCollapse(texts.taxIncluded) { Text("%20") }
        }
    }
}
```

- Sekme içindeki ikinci sekme takımına `inner` verin.
- Menüleri telefonun kendisi çizer.
- `TureviaContextMenu` basılı tutunca veya fareyle sağ tıklayınca açılır. Ekran okuyucu aynı işleri öğenin kendi işleri olarak sunar. Oradaki işe görünen bir düğmeyle de ulaşılsın.
- `TureviaMenuButton` yazılı, `TureviaIconMenu` simgeli düğmeden menü açar.

## Giriş, açılış ve ayarlar

```swift
import SwiftUI
import Turevia

struct Enter: View {
    let texts: ShopTexts
    @State private var form = TureviaForm { signInForm(language: $0) }
    let error: String?
    let signIn: (_ email: String, _ password: String) -> Void

    var body: some View {
        TureviaEntryScreen(texts.title) {
            TureviaSignIn(form, error: error, onSignIn: {
                let (email, password) = form.read {
                    ($0.field(name: "email").text, $0.field(name: "password").text)
                }
                signIn(email, password)
            })
        }
    }
}

struct Starting: View {
    let texts: ShopTexts
    let error: String?
    let retry: () -> Void

    var body: some View {
        TureviaSplash(texts.title, error: error, onRetry: retry)
    }
}
```

- Boş alan varken `onSignIn` çalışmaz. Sunucu yanıt verince `form.finish` çağırın; o ana kadar düğme bekler. Kutuları telefonun parola yöneticisi doldurur.
- Hatada adresin kayıtlı olup olmadığını belli etmeyen bir cümle yazın. Başka giriş yolları için `others`, unutulan parola için `onForgot`, kayıt için `onSignUp` verin.
- `TureviaSplash` hata yokken ilerlemeyi, hata varken nedeni ve “Yeniden dene” düğmesini gösterir.

```swift
import SwiftUI
import Turevia

struct Settings: View {
    let texts: ShopTexts
    @Environment(\.turevia) private var turevia

    var body: some View {
        let languages = [(value: "tr", name: "Türkçe"), (value: "en", name: "English")]
        TureviaSettingsCard {
            TureviaSetting(turevia.words.language) {
                TureviaLanguageMenu(languages, short: false) { saveLanguage($0) }
            }
        }
        TureviaAbout(texts.title, copyright: "© 2026 Example", licenses: [(title: "Turevia, MIT", text: "…")])
    }
}
```

- Ayar seçilir seçilmez uygulansın; ayrıca Kaydet düğmesi koymayın. `saveLanguage` sizin işlevinizdir: seçimi saklar ve `TureviaRoot` parçasına verir.
- `TureviaLookMenu` görünüm ve temayı tek menüde toplar.
- `TureviaAbout` sürümü telefondaki kurulu uygulamadan okur; lisansların tam metnini siz verirsiniz.

## Hazır ekranlar

İş panosu, takvim, akış, onay akışı, sohbet, e-posta ve notlar [ortak davranışla](screens.md) çalışır. Kayıtları Rust'ta kurun; kullanıcının yaptığını uygulamanın kendi işlevleriyle işleyin. `now`, saati veren kendi işlevinizdir. `turevia` paketinde `screens` özelliğini açın:

```rust,ignore
// src/lib.rs
use std::sync::Arc;

use turevia::locale::DateTime;
use turevia::screens::{Chat, ChatMessage, Delivery, TaskBoard, TaskCard};
use turevia_mobile::{PhoneBoard, PhoneChats};

#[uniffi::export]
pub fn job_board(language: &Language) -> Arc<PhoneBoard> {
    let texts = ShopTexts::of(&language.locale());
    let board = TaskBoard::new([("todo", vec!["offer"]), ("done", vec![])]);
    let titles = [("todo", texts.column_todo), ("done", texts.column_done)];
    let titles = titles.map(|(id, title)| (id.to_owned(), title.to_owned()));
    let card = TaskCard { title: texts.task_offer.to_owned(), ..TaskCard::default() };
    Arc::new(PhoneBoard::new(board, titles, [("offer".to_owned(), card)]))
}

#[uniffi::export]
pub fn team_chats(_language: &Language) -> Arc<PhoneChats> {
    let (id, name) = ("lina".to_owned(), "Lina Noor".to_owned());
    Arc::new(PhoneChats::new(vec![Chat { id, name, messages: Vec::new(), unread: 0 }]))
}

#[uniffi::export]
pub fn add_message(chats: &PhoneChats, chat: &str, id: String, text: String) {
    let at: DateTime = now();
    let message = ChatMessage { id, from: None, text, at, delivery: Delivery::Sending };
    chats.with(|chats| {
        for one in chats.iter_mut().filter(|one| one.id == chat) {
            one.messages.push(message.clone());
        }
    });
}
```

Ekranda:

```swift
import SwiftUI
import Turevia

struct Jobs: View {
    @State private var board = TureviaScreenData { jobBoard(language: $0) }
    let texts: ShopTexts
    let open: (String) -> Void

    var body: some View {
        TureviaBoardView(texts.items, board: board, onOpen: open) { card in
            saveJob(card, board.core.placeText(card: card))
        }
    }
}

struct Team: View {
    @State private var chats = TureviaScreenData { teamChats(language: $0) }
    let today: Day
    let deliver: (_ chat: String, _ id: String) -> Void

    var body: some View {
        TureviaChat(chats, today: today, onRetry: deliver) { chat, text in
            let id = UUID().uuidString
            chats.change { addMessage(chats: $0, chat: chat, id: id, text: text) }
            deliver(chat, id)
        }
    }
}
```

- `TureviaScreenData` veriyi telefonun dilinde bir kez kurar. Veriyi `change` içinde değiştirin; ekran yenilenir. Yazılarınız dile göre değişiyorsa onları yeniden yazan Rust işlevini `rewrite` ile verin.
- `TureviaBoardView`: kart basılı tutulup sürüklenir, kenarda pano kendiliğinden kayar. Kartın menüsü ve ekran okuyucunun işleri aynı taşımayı yapar. Kartları kişilere göre süzmek için `TureviaPeopleFilter` ile `PhoneBoard.showPeople` işlevini birlikte kullanın.
- `TureviaAgendaView` ayın olaylarını gösterir; veriyi `PhoneAgenda` taşır. Yana kaydırmak ayı değiştirir. Dar ekranda seçili günün olayları altta, geniş ekranda pencerede yazar.
- `TureviaStream` olan biteni günlere bölerek gösterir. Günleri Rust'ta `turevia_mobile::stream_days` ile hazırlayıp verin; eski kayıtlar için `onMore`, basılan kayıt için `onOpen` kullanın.
- `TureviaFlowEditor` belgenin geçeceği noktaları düzenler; veriyi `PhoneFlow` taşır. Noktanın ayarları pencerede açılır ve Kaydet'e basınca işlenir. Yalnız göstermek için `locked` verin.
- `TureviaChat` ve `TureviaMail` bütün sayfayı kaplar; sayfalarının kısa adını çerçevede `fixed` ile verin. Geniş ekranda liste ile açılan yan yana durur, dar ekranda kenardan kaydırmak listeye döner. İletiyi kopyalamak için basılı tutulur.
- `TureviaMail` ve `TureviaNotes` ne yapıldığını `onAct` ile bildirir. Açma, yıldızlama, silme ve not değişiklikleri veriye işlenmiştir; e-posta yazma ekranı sizindir.
- `TureviaSlides` kayan kartları, `TureviaPersonCard`, `TureviaPeople` ve `TureviaTags` kişileri ve etiketleri çizer.
- Kayan kartlara `beside: true` verince genişliğe sığdığı kadarı yan yana durur. `every: .seconds(6)` verince kendiliğinden geçerler; kullanıcı üstündeyken veya içindeyken bekler, bir düğmeyle durdurulur. Az hareket isteyen kullanıcıda durmuş başlarlar.
- Kişi resimleri için sayfaya `tureviaPictures` ekleyin; resmi indirip çizen işlevi siz verirsiniz. Verilmezse baş harfler yazar.

## Yerleşim

| Parça | Görevi |
| --- | --- |
| `TureviaCard` | İlgili içeriği opak bir zeminde alt alta toplar. |
| `TureviaScroll` | Sığmayan içeriği kaydırır; adı ekran okuyucuda okunur. |
| `TureviaWrap` | Öğeleri yan yana dizer, sığmayanı alt satıra geçirir. |
| `TureviaSeparator` | Bölümleri çizgiyle ayırır. |
| `TureviaSymbol` | Simge çizer. Yanında yazı yoksa `label` verin. |

Yazı boyutu ve hareketin azaltılması telefonun ayarından gelir. Bağlı klavyeyle kullanım için kullanıcı telefonun Tam Klavye Erişimi ayarını açar.
