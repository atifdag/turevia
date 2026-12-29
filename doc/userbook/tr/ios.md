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
version = "0.1.0"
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
    pub struct ShopTexts { basket, price, tax, items }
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

Alanları ve kuralları Rust'ta [form](form.md) belirler, ekranı Swift çizer. `turevia` bağımlılığına `form` özelliğini, çeviri dosyanıza `email`, `birthday`, `city`, `ankara` ve `izmir` yazılarını ekleyin. Rust bölümüne formu kuran bir işlev yazın:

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
                    TureviaField("email", label: texts.email)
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
                text: texts.tax,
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

- `turevia.notices` her ekrandan kullanılır. Bildirimin süresi, sırası ve yeri kendiliğinden ayarlanır; `.danger` ile gösterilen hata, kullanıcı kapatana kadar kalır.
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
    let money = ColumnKind::Money(Currency::LIRA);
    let chart = Chart::new(ChartKind::Columns, money, ["2025", "2026"])
        .with("İzmir", [18_400_000, 21_500_000])
        .with("Ankara", [14_200_000, 16_900_000]);
    PhoneChart::new(&chart, &language.locale())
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

## Yerleşim

| Parça | Görevi |
| --- | --- |
| `TureviaCard` | İlgili içeriği opak bir zeminde alt alta toplar. |
| `TureviaScroll` | Sığmayan içeriği kaydırır; adı ekran okuyucuda okunur. |
| `TureviaWrap` | Öğeleri yan yana dizer, sığmayanı alt satıra geçirir. |
| `TureviaSeparator` | Bölümleri çizgiyle ayırır. |
| `TureviaSymbol` | Simge çizer. Yanında yazı yoksa `label` verin. |

Yazı boyutu ve hareketin azaltılması telefonun ayarından gelir. Bağlı klavyeyle kullanım için kullanıcı telefonun Tam Klavye Erişimi ayarını açar.
