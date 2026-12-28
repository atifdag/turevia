# iPhone components

The iPhone components are written with SwiftUI and run on iOS 17 and later. Language, translations and number formats stay in Rust; Swift uses them through ready functions.

You need a Mac, Rust and Xcode. Add two Rust targets, one for real iPhones and one for the simulator.

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
git clone https://github.com/atifdag/turevia
```

On a Mac with an Intel processor the second target is `x86_64-apple-ios`. In the example below, the folders `turevia` and `shop-mobile` (the Rust part) sit next to each other.

## The Rust part

Create a small Rust package. Your translation files live in this package. If you also have an Android application, both use the same package.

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

This program prepares the Swift package. The first value of the `texts` function is used only on Android.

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

Run this command again when you change the Rust code, the themes or the translation files.

- Add your own theme to the list you pass instead of `Theme::ALL`. The first theme is used when none is chosen. A theme whose text cannot be told apart from its background stops the command, which names the color.
- The ready typefaces come along by themselves. Add your own typeface to the application with Xcode: if the theme calls it `My Font`, the files are `MyFont-Regular.ttf` and `MyFont-SemiBold.ttf`, and the PostScript names of the typeface are `MyFont-Regular` and `MyFont-SemiBold`. List both files under “Fonts provided by application” in `Info.plist`.

## The Xcode project

In the project, open “Add Package Dependencies”, then “Add Local”, choose the folder `shop-mobile/target/phone/shop-mobile/ios` and add the `Turevia` library to the application. Wrap the screen in `TureviaRoot`:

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

- `TureviaRoot` takes the theme, the look and the language. If you leave them out, the first theme, the phone's light or dark setting and the phone's language are used; English is used if that language is not ready. Pass the language the user chose with `chooseLanguage(languages: "ar")`.
- `turevia.words` gives the ready words in the language of the screen. Every text in your translation file is a field of `ShopTexts`: the key `select_all` becomes `selectAll`.
- `formatNumber` writes a number the way the language does.
- SwiftUI components take the same colors and typeface. When you need a color, use `turevia.colors`; for text in another size, use `turevia.font`.

If you change ready words with `Words::replace` or add a language with `Locale::offer` in Rust, expose a Rust function that does so with `#[uniffi::export]` and call it in an `init` you write for `ShopApp`.

## Buttons and choices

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

| Kind | Use |
| --- | --- |
| `primary` | The main action on the screen. Keep one per screen. |
| `secondary` | A second action; used when you give no kind. |
| `quiet` | An action that stays in the background, such as “Cancel” or “Details”. |
| `danger` | An action that is hard to undo, such as deleting. |

- To disable a button, use the `disabled` modifier of SwiftUI.
- Keep `busy` true while the work is running: the button ignores presses, shows a spinning icon and tells the screen reader that it is waiting.
- `tip` is an extra explanation shown when the button is held and read by the screen reader. Do not put information people must know only in the tip.
- One of the `TureviaSegments` options is always selected. Options that do not fit move to the next line.

## Layout

| Component | Purpose |
| --- | --- |
| `TureviaCard` | Groups related content in a column on an opaque background. |
| `TureviaScroll` | Scrolls content that does not fit; its name is read by the screen reader. |
| `TureviaWrap` | Places items side by side and moves those that do not fit to the next line. |
| `TureviaSeparator` | Separates sections with a line. |
| `TureviaSymbol` | Draws an icon. Pass a `label` if there is no text next to it. |

Text size and reduced motion come from the phone's settings. To use a connected keyboard, people turn on Full Keyboard Access on the phone.
