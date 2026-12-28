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

## Yerleşim

| Parça | Görevi |
| --- | --- |
| `TureviaCard` | İlgili içeriği opak bir zeminde alt alta toplar. |
| `TureviaScroll` | Sığmayan içeriği kaydırır; adı ekran okuyucuda okunur. |
| `TureviaWrap` | Öğeleri yan yana dizer, sığmayanı alt satıra geçirir. |
| `TureviaSeparator` | Bölümleri çizgiyle ayırır. |
| `TureviaSymbol` | Simge çizer. Yanında yazı yoksa `label` verin. |

Yazı boyutu ve hareketin azaltılması telefonun ayarından gelir. Bağlı klavyeyle kullanım için kullanıcı telefonun Tam Klavye Erişimi ayarını açar.
