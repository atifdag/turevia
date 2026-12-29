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

## Form

The [form](form.md) sets the fields and the rules in Rust and Swift draws the screen. Add the `form` feature to the `turevia` dependency and the texts `email`, `birthday`, `city`, `ankara` and `izmir` to your translation file. Write a function that builds the form in the Rust part:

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

On the screen `TureviaField` draws the box that fits the kind of the field and ties the label, the explanation and the error to it:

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

- `TureviaForm` builds the form once; what was typed stays when the language changes.
- `onSave` runs only if all the fields are right. The form is locked while saving; when it ends call `form.finish(true)`, or `form.finish(false)` if saving failed.
- If there is an error, the focus goes to the first wrong field. Put the form in a `TureviaScroll` so that the screen scrolls there and the digits keyboard closes when scrolling.
- `help` is the explanation below the box and `unit` is the unit next to it. `autofill` chooses what is suggested from the information stored on the phone.
- `TureviaFields` places the fields in one to four columns by the width. Choose a field that takes the whole row with `wide: true`.
- Write the error on a field the server did not accept in Rust: `form.with(|form| form.reject("email", code))`. Call that function in Swift inside `form.change`; this is how the screen is refreshed. Give the sentences for your own error codes with `PhoneForm::explain`.

[`widget`](form.md#choices-and-files) sets how a choice field looks; in Swift the names are `.radios`, `.search`, `.transfer` and `.switch`.

### Files and steps

- The file button opens the phone's file window. The number and the place of the files that enter the list come with `onFiles`, and the number of a file to be tried again comes with `onRetry`. Before reading the file call the `startAccessingSecurityScopedResource` function of its place, and `stopAccessingSecurityScopedResource` when you finish.
- Report the progress with `form.change { $0.setFile(name: "papers", id: id, state: .going(percent: 40)) }`; give `.done` when it ends and `.failed` if it did not work.
- In a form with steps, write only the fields of that step in `TureviaFields`; the current step is `form.step`. Show the names of the steps with `TureviaSteps`. Until the last step `TureviaSubmit` says “Next” and goes to the next step. `TureviaBack` is not shown on the first step.
- `TureviaDetails` lists labels and values for reading.

You can also use the boxes without a form: `TureviaTextBox`, `TureviaPasswordBox`, `TureviaLongText`, `TureviaCheckbox`, `TureviaRadios`, `TureviaChecks`, `TureviaSelect`, `TureviaSearchSelect`, `TureviaSearchChecks`, `TureviaTransfer`, `TureviaDateBox`, `TureviaRange`, `TureviaColorBox` and `TureviaFilePicker`. Give the label, the explanation and the error with `TureviaNaming`; lock the box with `disabled`.

## Feedback

Show work that is done with a notice, an action with heavy results with a confirmation window, and a problem that goes on with an alert strip.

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

- `turevia.notices` is used from any screen. The time, order and place of a notice are set by themselves; an error shown with `.danger` stays until the user closes it.
- `onAction` runs after the screen was left too; change your app's record, not a value of the screen.
- The cross and the closing gesture of the screen reader close the window; touching outside does not.
- Write the action and the record in the title, and the name of the action on the button. Give `busy` while the work goes on; the window does not close and the button cannot be pressed again.
- `tureviaConfirmDelete` asks before deleting a record that cannot be brought back; its texts are ready.
- `tureviaDialog` shows any content in a window that opens in front. Write the buttons in `actions`; they are seen while the content scrolls too.

| Part | When |
| --- | --- |
| `TureviaAlert` | A problem goes on and affects the screen. Put the button that solves it inside. |
| `TureviaProgress` | Long work. If you do not know the percentage, leave out `percent` and the line moves. |
| `TureviaLoading` | A short wait. It is not seen for work shorter than 0.3 seconds. |
| `TureviaSkeleton` | A list loads for the first time. |
| `TureviaEmpty` | There is nothing to show. Put the button of what can be done inside. |
| `TureviaBadge` | The state of a record: “Paid”, “Draft”. Give `active` for a record in use; the badge is filled with the accent color of the theme. |
| `tureviaCount` | The number or dot at the corner of an item. Give its full name with `label`: “3 unread messages”. |

## Chart and summary card

Set the kind and the values of the [chart](data.md#chart-and-summary-card) in Rust; the phone draws it. Add the `data` feature to the `turevia` dependency and the text `last_year` to your translation file. Write a function in the Rust part that builds the chart:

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

The screen builds the chart again when the language changes; numbers and money are written in that language:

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

- When the user touches the chart or slides a finger sideways, all the values there are read. Sliding up and down scrolls the page.
- The button in the corner shows the same values as a table; people who cannot tell the colors apart or use very large text read them there.
- A screen reader moves through the chart with the volume keys and tells the values of each place. The name you give the chart is read first.
- `changeBetween` finds the difference of two values as a percentage; if the value before is zero it returns nothing and the card does not write a change. For a value that is better when it falls, give `true` for `lowerIsBetter`.

## Layout

| Component | Purpose |
| --- | --- |
| `TureviaCard` | Groups related content in a column on an opaque background. |
| `TureviaScroll` | Scrolls content that does not fit; its name is read by the screen reader. |
| `TureviaWrap` | Places items side by side and moves those that do not fit to the next line. |
| `TureviaSeparator` | Separates sections with a line. |
| `TureviaSymbol` | Draws an icon. Pass a `label` if there is no text next to it. |

Text size and reduced motion come from the phone's settings. To use a connected keyboard, people turn on Full Keyboard Access on the phone.
