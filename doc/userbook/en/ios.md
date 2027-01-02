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
version = "0.1.4"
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

// Opens the Rust functions to Kotlin and Swift.
uniffi::setup_scaffolding!();

// The texts of your app. For a new text, add its name here and to the three translation files.
turevia::locale::texts! {
    // Each name is one line in the translation file.
    pub struct ShopTexts { basket, price, tax_included, items }
    "en" = "texts/en.ftl",
    "tr" = "texts/tr.ftl",
    "ar" = "texts/ar.ftl",
}

// The screen takes the texts in the chosen language from this function.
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
    // The name of the Rust package and the themes to use.
    Phone::new("shop-mobile", &Theme::ALL)
        // Turns the texts into the `ShopTexts` type used in Kotlin and Swift.
        .texts::<ShopTexts>("com.example.shop", "ShopTexts")
        // Prepares the files for Android or iPhone.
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

// The part that runs when the app opens.
@main
struct ShopApp: App {
    var body: some Scene {
        // Gives the theme, the look and the language to the whole screen.
        WindowGroup { TureviaRoot { Basket() } }
    }
}

// The basket page.
struct Basket: View {
    // The chosen theme, the language and the ready words come from here.
    @Environment(\.turevia) private var turevia
    // True while saving goes on. The screen updates by itself when it changes.
    @State private var saving = false

    var body: some View {
        let language = turevia.language
        // Your own texts in the chosen language.
        let texts = ShopTexts(shopTexts(language: language))
        let count = ["count": TextValue.number(number: 3)]
        VStack(alignment: .leading) {
            // The title in the typeface of the theme.
            Text(texts.basket).font(turevia.font(TureviaSize.title, strong: true))
            TureviaCard {
                // Puts the number in place of `count`; the language picks the singular or the plural form.
                Text(fillText(text: texts.items, language: language, values: count))
                // While `busy` is true the button shows a turning icon and cannot be pressed again.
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
    // The chosen look; its value is kept by the part that opens this view.
    @Binding var look: TureviaLook
    // Runs when the delete button is pressed.
    let onDelete: () -> Void

    var body: some View {
        let words = turevia.words
        // The texts of the options: System, Light, Dark.
        let names = [words.system, words.light, words.dark]
        // The options: first the stored value, then the text shown.
        let options = zip(TureviaLook.allCases, names).map { (value: $0, name: $1) }
        HStack {
            // Options side by side; one is always chosen.
            TureviaSegments(words.look, options: options, selection: $look)
            // A button that shows only its icon; the screen reader reads its text.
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

The [form](form.md) sets the fields and the rules in Rust and Swift draws the screen. Add the `form` feature to the `turevia` dependency and the texts `birthday`, `city`, `ankara` and `izmir` to your translation file; the email label comes from the ready words. Write a function that builds the form in the Rust part:

```rust,ignore
// src/lib.rs
use std::sync::Arc;

use turevia::form::{Field, Form};
use turevia_mobile::PhoneForm;

// The language, the fields and the rules of the form. The screen takes them from here.
#[uniffi::export]
pub fn join_form(language: &Language) -> Arc<PhoneForm> {
    Arc::new(PhoneForm::new(Form::new(language.locale(), [
        // A required email field.
        Field::email("email").required(),
        // An optional date field.
        Field::date("birthday", Default::default()),
        // A required field chosen from a list.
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
    // Built once with the function in Rust; its texts change with the language.
    @State private var form = TureviaForm(joinForm)
    let texts: ShopTexts
    // Takes what was typed and tells the result when done.
    let onSave: ([String: FieldValue], @escaping (Bool) -> Void) -> Void

    var body: some View {
        // The options: first the stored value, then the text shown.
        let cities = [(value: "ankara", name: texts.ankara), (value: "izmir", name: texts.izmir)]
        // A page that can be scrolled down; the screen reader reads its name.
        TureviaScroll(texts.basket) {
            // Saves only if all fields are right. You tell the result with `finish`.
            TureviaFormView(form, onSave: { onSave(form.core.values(), form.finish) }) {
                // On a wide screen the fields come side by side.
                TureviaFields {
                    // The field itself decides the kind of box and its error.
                    TureviaField("email", label: turevia.words.email)
                    TureviaField("birthday", label: texts.birthday)
                    // The options are searched by typing.
                    TureviaField("city", label: texts.city, options: cities, widget: .search)
                }
                // The button that sends the form; it waits while sending.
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
    // Whether the confirmation dialog is open.
    @State private var asking = false
    let texts: ShopTexts
    // Your own functions that empty the basket and bring it back.
    let empty: () -> Void
    let restore: () -> Void

    var body: some View {
        let words = turevia.words
        // It does not delete at once; it asks first.
        TureviaButton(words.delete) { asking = true }
            // The confirmation dialog.
            .tureviaConfirm(
                texts.basket,
                text: texts.taxIncluded,
                action: words.delete,
                isPresented: $asking
            ) {
                // Runs when the user confirms.
                asking = false
                empty()
                // The notice has an “Undo” button too.
                turevia.notices.show(texts.basket, action: words.undo, onAction: restore)
            }
    }
}
```

- `turevia.notices` is used from any screen. The time and order of a notice are set by themselves; an error shown with `.danger` stays until the user closes it.
- The notices stand at the bottom. `notices.place = .top` moves them to the top and `notices.look = .soft` draws them in a soft color. `notices.closable = false` takes the cross away; it still stands on an error, which does not close by itself.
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

// Rust prepares the chart and the phone draws it.
#[uniffi::export]
pub fn sales_chart(language: &Language) -> PhoneChart {
    let locale = language.locale();
    // The app's own texts in the language of the interface.
    let texts = ShopTexts::of(&locale);
    // The numbers are written as money.
    let money = ColumnKind::Money(Currency::LIRA);
    // A chart that shows two years in columns side by side.
    let chart = Chart::new(ChartKind::Columns, money, ["2025", "2026"])
        // The sales of each city in the two years, in the smallest unit of money.
        .with(texts.izmir, [18_400_000, 21_500_000])
        .with(texts.ankara, [14_200_000, 16_900_000]);
    // Prepares the numbers too in the writing of the chosen language.
    PhoneChart::new(&chart, &locale)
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
        // The summary card: a big number, the change and a small line.
        TureviaSummary(
            texts.items,
            value: "384",
            // Works out the difference as a percentage; the last setting is true for a value that should go down.
            change: changeBetween(before: 326, now: 384, about: texts.lastYear, lowerIsBetter: false),
            // The points of the small line.
            values: [298, 326, 384]
        )
        TureviaCard {
            // Draws the chart prepared in Rust.
            TureviaChart(texts.items, salesChart(language: turevia.language))
        }
    }
}
```

- When the user touches the chart or slides a finger sideways, all the values there are read. Sliding up and down scrolls the page.
- The button in the corner shows the same values as a table; people who cannot tell the colors apart or use very large text read them there.
- A screen reader moves through the chart with the volume keys and tells the values of each place. The name you give the chart is read first.
- `changeBetween` finds the difference of two values as a percentage; if the value before is zero it returns nothing and the card does not write a change. For a value that is better when it falls, give `true` for `lowerIsBetter`.

## Table and filter bar

On the phone a table is a list: the first column is the title of the record and the other columns are rows below it with their names. Give the columns and the records in Rust as on the [data page](data.md#table). Turn on the `data` feature of the `turevia` dependency, and write two functions in the Rust part, one that builds the table and one that deletes a record:

```rust,ignore
// src/lib.rs
use std::sync::Arc;

use turevia::data::{Cell, Column, Row, Table};
use turevia::locale::Currency;
use turevia_mobile::PhoneTable;

// The columns, the headings and the records of the table.
#[uniffi::export]
pub fn basket_table(language: &Language) -> Arc<PhoneTable> {
    let name = Column::text("name");
    // A `filtered` column appears in the filter bar.
    let price = Column::money("price", Currency::LIRA).filtered();
    let table = Table::new([name, price]);
    // Turns the short name of a column into the heading on the screen.
    let table = PhoneTable::new(table, language.locale(), |column, locale| {
        let texts = ShopTexts::of(locale);
        if column == "price" { texts.price } else { texts.basket }
    });
    // Money is given in the smallest unit: 4_550 means 45.50 lira.
    table.fill(vec![Row::new("A-100", [Cell::from("A-100"), Cell::from(4_550)])]);
    Arc::new(table)
}

// The delete button on the screen calls this function.
#[uniffi::export]
pub fn delete_item(table: &PhoneTable, id: &str) {
    // All but the given record stay.
    table.with(|_, rows| rows.retain(|row| row.id != id));
}
```

Searching, filters, sorting and pages are ready on the screen:

```swift
import SwiftUI
import Turevia

struct Items: View {
    @Environment(\.turevia) private var turevia
    // Built once with the function in Rust; its texts change with the language.
    @State private var table = TureviaTable { basketTable(language: $0) }
    // The record being asked about; without one the dialog is closed.
    @State private var deleting: TableRecord?
    let texts: ShopTexts

    var body: some View {
        // The action in the menu of a row; `danger` shows it in red.
        let delete = TureviaRowAction(turevia.words.delete, icon: .delete, danger: true) { id in
            deleting = table.state.records.first { $0.id == id }
        }
        // The dialog stays open while there is a record to delete.
        let asking = Binding(get: { deleting != nil }, set: { if !$0 { deleting = nil } })
        // The search box and the filters; they use the same state as the table.
        TureviaFilterBar(table)
        // The table itself; `pickable` puts a check box on the rows.
        TureviaTableView(texts.basket, table: table, actions: [delete], pickable: true)
            // The title, the explanation and the buttons come ready.
            .tureviaConfirmDelete(deleting?.title ?? "", isPresented: asking) {
                // Deletes the record with the function in Rust and refreshes the screen.
                if let id = deleting?.id { table.change { deleteItem(table: $0, id: id) } }
                deleting = nil
            }
    }
}
```

- `table.state` is what is seen of the records on the screen. Call your function that changes the records inside `table.change`; this is how the screen is refreshed. `table.core.picked()` gives the chosen ones.
- Give the texts of an option column in Rust with `PhoneTable::options`; the filter uses them too.
- `actions` puts buttons next to a record; more than two are in the menu of one button. `onOpen` turns the title of a record into a button. `tools` puts a button such as “Add” above the list.
- `draw` lets you draw a value with another part, such as a badge; a value for which you return `nil` is seen as text.
- If the records come from a server page by page, use `from_server` instead of `fill` in Rust; the screen asks for the pages itself. See [Connecting the table and the form to a server](records.md#android-and-iphone).
- To bring back the columns the user chose at the next start, give the table a name: `TureviaTable(name: "basket") { … }`. See [Preferences and drafts](store.md).

## Tree and path bar

Build the rows of the tree in Rust as on the [data page](data.md#tree-and-path-bar). Give a branch whose content comes later with `TreeItem::later`, and write a function that fills it:

```rust,ignore
// src/lib.rs
use std::sync::Arc;

use turevia::data::{Tree, TreeItem};
use turevia_mobile::PhoneTree;

// The first state of the tree.
#[uniffi::export]
pub fn file_tree(_language: &Language) -> Arc<PhoneTree> {
    // A folder with one file in it.
    let year = TreeItem::branch("2026", "2026", [TreeItem::leaf("bill", "bill.pdf")]);
    // A folder whose content is loaded when the user opens it.
    let items = vec![year, TreeItem::later("2025", "2025")];
    Arc::new(PhoneTree::new(Tree::default(), items))
}

// Puts the files that arrive later into the folder.
#[uniffi::export]
pub fn fill_folder(tree: &PhoneTree, id: &str, files: Vec<String>) {
    tree.with(|_, items| {
        // Turns every name into a file row in the tree.
        let files = files.into_iter().map(|name| TreeItem::leaf(name.as_str(), name.as_str()));
        // Finds the folder that was opened and fills it.
        if let Some(folder) = items.iter_mut().find(|item| item.id == id) {
            *folder = TreeItem::branch(id, folder.label.as_str(), files);
        }
    });
}
```

On the screen `TureviaTreeView` shows the tree and `TureviaPath` the place of the chosen row:

```swift
import SwiftUI
import Turevia

struct Files: View {
    // Built once with the function in Rust; its texts change with the language.
    @State private var tree = TureviaTree { fileTree(language: $0) }
    let texts: ShopTexts
    // Your own function that brings the files of a folder.
    let load: (String) async -> [String]

    var body: some View {
        TureviaCard {
            // The way to the chosen row; the names can be pressed.
            TureviaPath(tree)
            // The tree; `onLoad` runs when a folder is first opened.
            TureviaTreeView(texts.items, tree: tree, onLoad: { folder in
                Task {
                    // Brings the content; the screen does not freeze meanwhile.
                    let files = await load(folder)
                    // Puts the files into the folder with the function in Rust.
                    tree.change { fillFolder(tree: $0, id: folder, files: files) }
                }
            })
        }
    }
}
```

- Pressing a row chooses it, and pressing the arrow of a branch opens and closes it. The chosen row is known by its `chosen` value in `lines`.
- When a branch whose content is not loaded yet is opened, its short name comes with `onLoad` and a waiting icon turns below it. Give the content inside `tree.change`.
- For icons other than the folder and the file, give `icon`.
- When the path does not fit, the steps in the middle go into a menu; the first and the last step are always seen.
- If the texts of the rows change with the language, give the rows again with `PhoneTree::fill` when the language of the screen changes; the open branches and the choice are kept.

## Sheet

On a phone every row is seen with its cells one below the other, and the cells are edited one by one. Give the columns and the records in Rust as on the [data page](data.md#sheet); in the Rust part write one function that builds the sheet and one that saves the changes:

```rust,ignore
// src/lib.rs
use std::sync::Arc;

use turevia::data::{Cell, Row, Sheet, SheetColumn, SheetKind};
use turevia::locale::Currency;
use turevia::validation::{MoneyRule, TextRule};
use turevia_mobile::PhoneSheet;

// The columns and the records of the sheet to edit.
#[uniffi::export]
pub fn stock_sheet(language: &Language) -> Arc<PhoneSheet> {
    // The price cannot be below zero.
    let price = MoneyRule::new(Currency::LIRA).min(0);
    let columns = [
        // A text column that cannot be left empty.
        SheetColumn::new("name", SheetKind::Text(TextRule::new())).required(),
        SheetColumn::new("price", SheetKind::Money(price)),
    ];
    // Money is given in the smallest unit: 4_550 means 45.50 lira.
    let rows = [Row::new("A-100", [Cell::from("A-100"), Cell::from(4_550)])];
    // `growing` puts an empty row at the end for a new record.
    let sheet = Sheet::new(columns, rows).growing();
    // Turns the short name of a column into the heading on the screen.
    let heading = |column: &str, locale: &_| {
        let texts = ShopTexts::of(locale);
        if column == "price" { texts.price } else { texts.basket }
    };
    Arc::new(PhoneSheet::new(sheet, language.locale(), heading))
}

// Runs when the user saves.
#[uniffi::export]
pub fn keep_stock(sheet: &PhoneSheet) {
    sheet.with(|sheet| {
        let changes = sheet.changes();
        // The number of changes. Here you send them to the server.
        println!("{}", changes.count());
        // After saving, give the records from the server to the sheet; the change marks are cleared.
        sheet.set_rows([Row::new("A-100", [Cell::from("A-100"), Cell::from(5_000)])]);
    });
}
```

The buttons for adding, undoing, discarding and saving are ready on the screen:

```swift
import SwiftUI
import Turevia

struct Stock: View {
    // Built once with the function in Rust; its texts change with the language.
    @State private var sheet = TureviaSheet { stockSheet(language: $0) }
    let texts: ShopTexts

    var body: some View {
        // The sheet to edit. Pressing a value edits that cell.
        TureviaSheetView(texts.items, sheet: sheet) {
            // Gives the changes to the function in Rust when the user saves.
            sheet.change { keepStock(sheet: $0) }
        }
    }
}
```

- Pressing a value opens the box of that cell at the bottom. An on and off cell changes in place.
- A changed cell stands on a coloured ground with its previous value below it. A removed row stays struck through until saving and can be brought back.
- The save button calls your `onSave` only when all cells are right; if there is an error, the box of that cell opens.
- `Sheet::changes` gives the added, changed and removed rows together. After saving, renew the records with `Sheet::set_rows`; give `busy` while saving.
- The texts of a choice column are in `SheetKind::Choice`. Before leaving the screen, ask `sheet.state.changed` whether there are unsaved changes.

## Exporting

`TureviaExport` is the button that opens the Excel and PDF options. Put it in the `tools` part of the list or of the sheet:

```swift
import SwiftUI
import Turevia

struct Report: View {
    // Built once with the function in Rust; its texts change with the language.
    @State private var table = TureviaTable { basketTable(language: $0) }
    let texts: ShopTexts

    var body: some View {
        TureviaTableView(texts.basket, table: table, tools: {
            // The export button; the report is prepared when Excel or PDF is chosen.
            TureviaExport { table.core.report(title: texts.basket) }
        })
    }
}
```

- The chosen records go into the report, or all that pass the filters if nothing is chosen. For a sheet use `sheet.core.report`. What goes into the report is on the [data page](data.md#exporting).
- The user chooses the place of the Excel file in the file window of the phone. The result is seen in the [notices](#feedback) of the app.
- For a PDF the print window of the phone opens; the user saves or sends the PDF there with the share button.
- If the records come from the server page by page, give the button the table itself: `TureviaExport(texts.basket, table: table)`. If nothing is chosen, all records that pass the filters are asked for from the server.

## App frame

`TureviaApp` builds the top bar and the navigation; you give the places and the pages.

```swift
import SwiftUI
import Turevia

struct Shop: View {
    @Environment(\.turevia) private var turevia
    // The short name of the open page.
    @State private var page = "basket"
    let texts: ShopTexts
    let signOut: () -> Void

    var body: some View {
        let words = turevia.words
        // The title bar, the menu and the page together.
        TureviaApp(
            texts.title,
            // The rows of the menu; a row with rows in it opens and closes.
            items: [
                NavItem(id: "basket", label: texts.basket),
                NavItem(
                    id: "stock", label: texts.items,
                    items: [NavItem(id: "report", label: words.details)]),
            ],
            // This value changes when a row of the menu is chosen.
            current: $page,
            // The rows at the very bottom of the menu.
            pinned: [NavItem(id: "settings", label: words.settings)],
            // Chooses the icon of each row by its short name.
            icon: { $0 == "settings" ? .settings : .folder }
        ) { place in
            // Draws the page chosen in the menu.
            switch place {
            case "settings": Settings(texts: texts)
            default: TureviaPageHeader(texts.basket)
            }
        } tools: {
            // The user's menu; its button shows the initials of the name.
            TureviaPersonMenu("Ada Brook", items: [TureviaMenuItem(words.signOut, icon: .signOut, action: signOut)])
        }
    }
}
```

- Between two and five places without sections stand in the bar at the bottom of the screen. If there is a section, or there are more places, the button in the top bar opens a menu. Pinned places are counted too. On a wide screen such as an iPad the menu is always seen at the start.
- The opened menu closes when the user presses outside it, swipes it towards its edge or makes the back gesture of the screen reader.
- When the place changes, the previous page and what was written in it are kept.
- If you give `logo`, your drawing of 32 units stands in place of the name; the screen reader still reads the name.
- To have the name and address of the person at the top of the account menu, write `.heading("Ada Brook", detail: "ada@example.com")` as its first row; this row cannot be pressed.
- Give the short names of the pages that scroll inside themselves with `fixed`.

## Tabs and menus

```swift
import SwiftUI
import Turevia

struct Order: View {
    @Environment(\.turevia) private var turevia
    // The open tab.
    @State private var tab = 0
    let texts: ShopTexts
    let save: () -> Void
    let copy: () -> Void

    var body: some View {
        let words = turevia.words
        // The same rows are used in two menus.
        let more = [TureviaMenuItem(words.copy, icon: .copy, action: copy)]
        // The tabs: first the value, then the text.
        let tabs = [(value: 0, name: texts.items), (value: 1, name: words.details)]
        TureviaTabs(texts.basket, tabs: tabs, selection: $tab) {
            // The main action is on the button and the others are behind the arrow next to it.
            TureviaSplitButton(words.save, items: more, action: save)
            // The menu that opens on a long press.
            TureviaContextMenu(more) { Text("A-1042") }
            // A section that opens and closes when its title is pressed.
            TureviaCollapse(texts.taxIncluded) { Text("%20") }
        }
    }
}
```

- Give `inner` to a second set of tabs inside a tab.
- The phone itself draws the menus.
- `TureviaContextMenu` opens on a long press or on a right click with a mouse. The screen reader offers the same actions as the item's own actions. Let the action be reached with a visible button too.
- `TureviaMenuButton` opens a menu from a button with a text, `TureviaIconMenu` from one with an icon.

## Sign-in, start and settings

```swift
import SwiftUI
import Turevia

struct Enter: View {
    let texts: ShopTexts
    // The ready sign in form: email and password.
    @State private var form = TureviaForm { signInForm(language: $0) }
    // Tells why signing in failed; give `nil` if there is none.
    let error: String?
    let signIn: (_ email: String, _ password: String) -> Void

    var body: some View {
        // The layout of the screen and the name of the app.
        TureviaEntryScreen(texts.title) {
            TureviaSignIn(form, error: error, onSignIn: {
                // Reads what was typed and hands signing in to your app.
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
        // The screen shown while the app gets ready; on an error a button to try again appears.
        TureviaSplash(texts.title, error: error, onRetry: retry)
    }
}
```

- `onSignIn` does not run while a field is empty. Call `form.finish` when the server answers; the button waits until then. The password manager of the phone fills the boxes.
- In the error, write a sentence that does not reveal whether the address is known. Give `others` for other ways to sign in, `onForgot` for a forgotten password and `onSignUp` for signing up.
- `TureviaSplash` shows the progress while there is no error, and the reason with a “Try again” button if there is one.

```swift
import SwiftUI
import Turevia

struct Settings: View {
    let texts: ShopTexts
    @Environment(\.turevia) private var turevia

    var body: some View {
        // Every language is written with its own name.
        let languages = [(value: "tr", name: "Türkçe"), (value: "en", name: "English")]
        // The settings card; every row holds one setting.
        TureviaSettingsCard {
            TureviaSetting(turevia.words.language) {
                // `saveLanguage` is your own function: it keeps the choice and changes the language.
                TureviaLanguageMenu(languages, short: false) { saveLanguage($0) }
            }
        }
        // The name and the version of the app and the licenses of what it uses.
        TureviaAbout(texts.title, copyright: "© 2026 Example", licenses: [(title: "Turevia, MIT", text: "…")])
    }
}
```

- Let a setting apply as soon as it is chosen; do not add a Save button. `saveLanguage` is your own function: it keeps the choice and gives it to `TureviaRoot`.
- `TureviaLookMenu` gathers the look and the theme in one menu.
- `TureviaAbout` reads the version from the app installed on the phone; you give the full text of the licenses.

## Ready screens

The task board, calendar, timeline, approval flow, chat, mail and notes work with the [shared behavior](screens.md). Build the records in Rust and handle what the user did with your app's own functions. `now` is your own function that gives the time. Turn on the `screens` feature of the `turevia` package:

```rust,ignore
// src/lib.rs
use std::sync::Arc;

use turevia::locale::DateTime;
use turevia::screens::{Chat, ChatMessage, Delivery, TaskBoard, TaskCard};
use turevia_mobile::{PhoneBoard, PhoneChats};

// The columns, the titles and the cards of the task board.
#[uniffi::export]
pub fn job_board(language: &Language) -> Arc<PhoneBoard> {
    let texts = ShopTexts::of(&language.locale());
    // The columns and the tasks in them, by their short names.
    let board = TaskBoard::new([("todo", vec!["offer"]), ("done", vec![])]);
    // The names of the columns shown on the screen.
    let titles = [("todo", texts.column_todo), ("done", texts.column_done)];
    let titles = titles.map(|(id, title)| (id.to_owned(), title.to_owned()));
    // What shows on the card of the task; what is not written stays empty.
    let card = TaskCard { title: texts.task_offer.to_owned(), ..TaskCard::default() };
    Arc::new(PhoneBoard::new(board, titles, [("offer".to_owned(), card)]))
}

// The chats. In a real app they come from the server.
#[uniffi::export]
pub fn team_chats(_language: &Language) -> Arc<PhoneChats> {
    let (id, name) = ("lina".to_owned(), "Lina Noor".to_owned());
    Arc::new(PhoneChats::new(vec![Chat { id, name, messages: Vec::new(), unread: 0 }]))
}

// Adds the typed message to the chat.
#[uniffi::export]
pub fn add_message(chats: &PhoneChats, chat: &str, id: String, text: String) {
    let at: DateTime = now();
    // `from: None` says that the user wrote the message.
    let message = ChatMessage { id, from: None, text, at, delivery: Delivery::Sending };
    chats.with(|chats| {
        // The message is added only to the chat that is open.
        for one in chats.iter_mut().filter(|one| one.id == chat) {
            one.messages.push(message.clone());
        }
    });
}
```

On the screen:

```swift
import SwiftUI
import Turevia

struct Jobs: View {
    // Built once with the function in Rust; its texts change with the language.
    @State private var board = TureviaScreenData { jobBoard(language: $0) }
    let texts: ShopTexts
    // Your own function that opens the pressed card.
    let open: (String) -> Void

    var body: some View {
        // The task board. Your app keeps the new place when a card is moved.
        TureviaBoardView(texts.items, board: board, onOpen: open) { card in
            saveJob(card, board.core.placeText(card: card))
        }
    }
}

struct Team: View {
    @State private var chats = TureviaScreenData { teamChats(language: $0) }
    // The date of today; the days of the messages are written by it.
    let today: Day
    // Your app sends it to the server.
    let deliver: (_ chat: String, _ id: String) -> Void

    var body: some View {
        // The chats. `onRetry` sends a message again if it could not be sent.
        TureviaChat(chats, today: today, onRetry: deliver) { chat, text in
            // Gives every message its own short name.
            let id = UUID().uuidString
            // The message shows at once as being sent.
            chats.change { addMessage(chats: $0, chat: chat, id: id, text: text) }
            deliver(chat, id)
        }
    }
}
```

- `TureviaScreenData` builds the data once in the language of the phone. Change the data inside `change`; the screen is refreshed. If your texts change with the language, give the Rust function that writes them again with `rewrite`.
- `TureviaBoardView`: a card is held and dragged, and the board scrolls by itself at the edge. The menu of the card and the actions of the screen reader do the same move. To filter the cards by people, use `TureviaPeopleFilter` together with `PhoneBoard.showPeople`.
- `TureviaAgendaView` shows the events of the month; `PhoneAgenda` holds the data. Swiping sideways changes the month. The events of the chosen day are written below on a narrow screen and in a window on a wide one.
- `TureviaStream` shows what happened, divided into days. Prepare the days in Rust with `turevia_mobile::stream_days`; use `onMore` for the older records and `onOpen` for the pressed record.
- `TureviaFlowEditor` edits the steps a document passes through; `PhoneFlow` holds the data. The settings of a step open in a window and are applied when Save is pressed. Give `locked` to only show the flow.
- `TureviaChat` and `TureviaMail` cover the whole page; give the short names of their pages with `fixed` in the frame. On a wide screen the list and the open one stand side by side; on a narrow one a swipe from the edge returns to the list. A message is held to copy it.
- `TureviaMail` and `TureviaNotes` tell what was done with `onAct`. Opening, starring, deleting and the changes in notes are already in the data; the screen for writing an email is yours.
- `TureviaSlides` draws sliding cards; `TureviaPersonCard`, `TureviaPeople` and `TureviaTags` draw people and labels.
- With `beside: true` as many sliding cards as fit in the width stand side by side. With `every: .seconds(6)` they move by themselves; they wait while the user is on them or in them, and a button stops them. They start stopped for a user who wants less motion.
- For the pictures of people add `tureviaPictures` to the page; you give the function that loads and draws a picture. The initials are written if it is not given.

## Layout

| Component | Purpose |
| --- | --- |
| `TureviaCard` | Groups related content in a column on an opaque background. |
| `TureviaScroll` | Scrolls content that does not fit; its name is read by the screen reader. |
| `TureviaWrap` | Places items side by side and moves those that do not fit to the next line. |
| `TureviaSeparator` | Separates sections with a line. |
| `TureviaSymbol` | Draws an icon. Pass a `label` if there is no text next to it. |

Text size and reduced motion come from the phone's settings. To use a connected keyboard, people turn on Full Keyboard Access on the phone.
