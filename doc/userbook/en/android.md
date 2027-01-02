# Android components

The Android components are written with Jetpack Compose and run on Android 11 and later. Language, translations and number formats stay in Rust; Kotlin uses them through ready functions.

Your computer needs Rust, the Android SDK, the NDK, a JDK and Gradle. The `ANDROID_HOME` variable points to the SDK folder. Add two Rust targets, one for real phones and one for the emulator.

```sh
rustup target add aarch64-linux-android x86_64-linux-android
git clone https://github.com/atifdag/turevia
```

In the example below, the folders `turevia`, `shop-mobile` (the Rust part) and `shop-android` (the Android project) sit next to each other.

## The Rust part

Create a small Rust package. Your translation files live in this package.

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
[bindings.kotlin]
package_name = "com.example.shop"
android = true
generate_immutable_records = true
kotlin_target_version = "2.0"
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

This program prepares the generated Kotlin code and the library:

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
cargo run --example phone -- android
```

Run this command again when you change the Rust code, the themes or the translation files. While trying things out, building for the emulator only is faster: add `x86_64` to the end of the command, or `arm64-v8a` on a Mac with Apple silicon.

- Add your own theme to the list you pass instead of `Theme::ALL`. The first theme is used when none is chosen. A theme whose text cannot be told apart from its background stops the command, which names the color.
- The ready typefaces come along by themselves. Put your own typeface in the `assets/fonts` folder of the application: if the theme calls it `My Font`, the files are `MyFont-Regular.ttf` and `MyFont-SemiBold.ttf`.

## The Android project

Tell the project where the generated files and the components are:

```properties
# gradle.properties
turevia.generated=../shop-mobile/target/phone/shop-mobile/android
android.useAndroidX=true
```

```text
// settings.gradle.kts
include(":turevia")
project(":turevia").projectDir = file("../turevia/src/android")

// build.gradle.kts
buildscript {
    dependencies { classpath("org.jetbrains.kotlin:kotlin-gradle-plugin:2.4.21") }
}
plugins {
    id("com.android.application") version "9.4.1"
    id("com.android.library") version "9.4.1" apply false
    id("org.jetbrains.kotlin.plugin.compose") version "2.4.21"
}
dependencies {
    implementation(project(":turevia"))
    implementation("androidx.activity:activity-compose:1.13.0")
}
```

Wrap the screen in `Turevia`:

```kotlin
package com.example.shop

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import io.github.atifdag.turevia.TextValue
import io.github.atifdag.turevia.Turevia
import io.github.atifdag.turevia.TureviaButton
import io.github.atifdag.turevia.TureviaButtonKind
import io.github.atifdag.turevia.TureviaCard
import io.github.atifdag.turevia.TureviaIcon
import io.github.atifdag.turevia.fillText

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent { Turevia { Basket() } }
    }
}

@Composable
fun Basket() {
    val language = Turevia.language
    val texts = remember(language) { ShopTexts(shopTexts(language)) }
    var saving by remember { mutableStateOf(false) }
    Column(Modifier.safeDrawingPadding()) {
        Text(texts.basket, style = MaterialTheme.typography.titleLarge)
        TureviaCard {
            Text(fillText(texts.items, language, mapOf("count" to TextValue.Number(3))))
            TureviaButton(
                Turevia.words.save,
                kind = TureviaButtonKind.Primary,
                icon = TureviaIcon.Save,
                busy = saving,
            ) { saving = true }
        }
    }
}
```

- `Turevia` takes the theme, the look and the language. If you leave them out, the first theme, the phone's light or dark setting and the phone's language are used; English is used if that language is not ready. Pass the language the user chose with `chooseLanguage("ar")`.
- `Turevia.words` gives the ready words in the language of the screen. Every text in your translation file is a field of `ShopTexts`: the key `select_all` becomes `selectAll`.
- `formatNumber` writes a number the way the language does.
- Material components take the same colors and typeface. When you need a color, use `Turevia.colors`.

If you change ready words with `Words::replace` or add a language with `Locale::offer` in Rust, expose a Rust function that does so with `#[uniffi::export]` and call it before `setContent`.

## Buttons and choices

```kotlin
package com.example.shop

import androidx.compose.foundation.layout.Row
import androidx.compose.runtime.Composable
import io.github.atifdag.turevia.Turevia
import io.github.atifdag.turevia.TureviaIcon
import io.github.atifdag.turevia.TureviaIconButton
import io.github.atifdag.turevia.TureviaLook
import io.github.atifdag.turevia.TureviaSegments

@Composable
fun Tools(look: TureviaLook, onLook: (TureviaLook) -> Unit, onDelete: () -> Unit) {
    val words = Turevia.words
    val names = listOf(words.system, words.light, words.dark)
    Row {
        TureviaSegments(words.look, TureviaLook.entries.zip(names), look, onSelect = onLook)
        TureviaIconButton(TureviaIcon.Delete, words.delete, onClick = onDelete)
    }
}
```

| Kind | Use |
| --- | --- |
| `Primary` | The main action on the screen. Keep one per screen. |
| `Secondary` | A second action; used when you give no kind. |
| `Quiet` | An action that stays in the background, such as “Cancel” or “Details”. |
| `Danger` | An action that is hard to undo, such as deleting. |

- Keep `busy` true while the work is running: the button ignores presses, shows a spinning icon and tells the screen reader that it is waiting.
- `tip` is an extra explanation shown when the button is held and read by the screen reader. Do not put information people must know only in the tip.
- One of the `TureviaSegments` options is always selected. Options that do not fit move to the next line.

## Form

The [form](form.md) sets the fields and the rules in Rust and Kotlin draws the screen. Add the `form` feature to the `turevia` dependency and the texts `birthday`, `city`, `ankara` and `izmir` to your translation file; the email label comes from the ready words. Write a function that builds the form in the Rust part:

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

```kotlin
package com.example.shop

import androidx.compose.runtime.Composable
import io.github.atifdag.turevia.FieldValue
import io.github.atifdag.turevia.Turevia
import io.github.atifdag.turevia.TureviaField
import io.github.atifdag.turevia.TureviaFields
import io.github.atifdag.turevia.TureviaFormView
import io.github.atifdag.turevia.TureviaSubmit
import io.github.atifdag.turevia.TureviaWidget
import io.github.atifdag.turevia.rememberTureviaForm

@Composable
fun Join(texts: ShopTexts, onSave: (Map<String, FieldValue>, (Boolean) -> Unit) -> Unit) {
    val form = rememberTureviaForm(::joinForm)
    val cities = listOf("ankara" to texts.ankara, "izmir" to texts.izmir)
    TureviaFormView(form, onSave = { onSave(form.core.values(), form::finish) }) {
        TureviaFields {
            TureviaField("email", Turevia.words.email)
            TureviaField("birthday", texts.birthday)
            TureviaField("city", texts.city, options = cities, widget = TureviaWidget.Search)
        }
        TureviaSubmit(Turevia.words.save)
    }
}
```

- `rememberTureviaForm` builds the form once; what was typed stays when the screen is rotated and when the language changes.
- `onSave` runs only if all the fields are right. The form is locked while saving; when it ends call `form.finish(true)`, or `form.finish(false)` if saving failed.
- If there is an error, the screen scrolls to the first wrong field and the focus goes there.
- `help` is the explanation below the box and `unit` is the unit next to it. `autofill` chooses what is suggested from the information stored on the phone.
- `TureviaFields` places the fields in one to four columns by the width. Choose a field that takes the whole row with `wide = true`.
- So that the keyboard does not cover the box, put the form in a column that scrolls and give the column `imePadding`.
- Write the error on a field the server did not accept in Rust: `form.with(|form| form.reject("email", code))`. Call that function in Kotlin inside `form.change`; this is how the screen is refreshed. Give the sentences for your own error codes with `PhoneForm::explain`.

[`widget`](form.md#choices-and-files) sets how a choice field looks; on the phone the names are `TureviaWidget.Radios`, `Search`, `Transfer` and `Switch`.

### Files and steps

- The file button opens the phone's file window; your app asks for no permission. The number and the place of the files that enter the list come with `onFiles`, and the number of a file to be tried again comes with `onRetry`.
- Report the progress with `form.change { setFile("papers", id, Sending.Going(40)) }`; give `Sending.Done` when it ends and `Sending.Failed` if it did not work.
- In a form with steps, write only the fields of that step in `TureviaFields`; the current step is `form.step`. Show the names of the steps with `TureviaSteps`. Until the last step `TureviaSubmit` says “Next” and goes to the next step. `TureviaBack` is not shown on the first step.
- `TureviaDetails` lists labels and values for reading.

You can also use the boxes without a form: `TureviaTextBox`, `TureviaPasswordBox`, `TureviaLongText`, `TureviaCheckbox`, `TureviaRadios`, `TureviaChecks`, `TureviaSelect`, `TureviaSearchSelect`, `TureviaSearchChecks`, `TureviaTransfer`, `TureviaDateBox`, `TureviaRange`, `TureviaColorBox` and `TureviaFilePicker`. Give the label, the explanation and the error with `TureviaNaming`.

## Feedback

Show work that is done with a notice, an action with heavy results with a confirmation window, and a problem that goes on with an alert strip.

```kotlin
package com.example.shop

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import io.github.atifdag.turevia.Turevia
import io.github.atifdag.turevia.TureviaButton
import io.github.atifdag.turevia.TureviaConfirm

@Composable
fun EmptyBasket(texts: ShopTexts, empty: () -> Unit, restore: () -> Unit) {
    val words = Turevia.words
    val notices = Turevia.notices
    var asking by rememberSaveable { mutableStateOf(false) }
    TureviaButton(words.delete) { asking = true }
    if (asking) {
        TureviaConfirm(
            title = texts.basket,
            text = texts.taxIncluded,
            action = words.delete,
            onConfirm = {
                asking = false
                empty()
                notices.show(texts.basket, action = words.undo, onAction = restore)
            },
            onClose = { asking = false },
        )
    }
}
```

- `Turevia.notices` is used from any screen. The time and order of a notice are set by themselves; an error shown with `TureviaTone.Danger` stays until the user closes it. The notices stay when the screen is turned.
- The notices stand at the bottom. `notices.place = NoticePlace.TOP` moves them to the top and `notices.look = NoticeLook.SOFT` draws them in a soft color. `notices.closable = false` takes the cross away; it still stands on an error, which does not close by itself.
- `onAction` runs after the screen was left too; change your app's record, not a value of the screen.
- Draw the window only while it is open. The back gesture and the cross call `onClose`; touching outside does not close it.
- Write the action and the record in the title, and the name of the action on the button. Give `busy` while the work goes on; the window does not close and the button cannot be pressed again.
- `TureviaConfirmDelete` asks before deleting a record that cannot be brought back; its texts are ready.
- `TureviaDialog` shows any content in a window that opens in front. Write the buttons in `actions`; they are seen while the content scrolls too.

| Part | When |
| --- | --- |
| `TureviaAlert` | A problem goes on and affects the screen. Put the button that solves it inside. |
| `TureviaProgress` | Long work. If you do not know the percentage, leave out `percent` and the line moves. |
| `TureviaLoading` | A short wait. It is not seen for work shorter than 0.3 seconds. |
| `TureviaSkeleton` | A list loads for the first time. |
| `TureviaEmpty` | There is nothing to show. Put the button of what can be done inside. |
| `TureviaBadge` | The state of a record: “Paid”, “Draft”. Give `active` for a record in use; the badge is filled with the accent color of the theme. |
| `TureviaCountBadge` | The number or dot at the corner of an item. Give its full name with `label`: “3 unread messages”. |

## Chart and summary card

Set the kind and the values of the [chart](data.md#chart-and-summary-card) in Rust; the phone draws it. Add the `data` feature to the `turevia` dependency and the text `last_year` to your translation file. Write a function in the Rust part that builds the chart:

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

Build the chart again when the language of the screen changes; numbers and money are written in that language:

```kotlin
package com.example.shop

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import io.github.atifdag.turevia.Turevia
import io.github.atifdag.turevia.TureviaCard
import io.github.atifdag.turevia.TureviaChart
import io.github.atifdag.turevia.TureviaSummary
import io.github.atifdag.turevia.changeBetween

@Composable
fun Sales(texts: ShopTexts) {
    val language = Turevia.language
    val chart = remember(language) { salesChart(language) }
    TureviaSummary(
        texts.items,
        value = "384",
        change = changeBetween(before = 326, now = 384, about = texts.lastYear, lowerIsBetter = false),
        values = listOf(298, 326, 384),
    )
    TureviaCard { TureviaChart(texts.items, chart) }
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

Searching, filters, sorting and pages are ready on the screen:

```kotlin
package com.example.shop

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import io.github.atifdag.turevia.Turevia
import io.github.atifdag.turevia.TureviaConfirmDelete
import io.github.atifdag.turevia.TureviaFilterBar
import io.github.atifdag.turevia.TureviaIcon
import io.github.atifdag.turevia.TureviaRowAction
import io.github.atifdag.turevia.TureviaTableView
import io.github.atifdag.turevia.rememberTureviaTable

@Composable
fun Items(texts: ShopTexts) {
    val table = rememberTureviaTable(::basketTable)
    var deleting by rememberSaveable { mutableStateOf<String?>(null) }
    val delete = TureviaRowAction(Turevia.words.delete, TureviaIcon.Delete, danger = true) { deleting = it }
    TureviaFilterBar(table)
    TureviaTableView(texts.basket, table, actions = listOf(delete), pickable = true)
    table.state.records.firstOrNull { it.id == deleting }?.let { record ->
        TureviaConfirmDelete(
            record.title,
            onDelete = {
                table.change { deleteItem(this, record.id) }
                deleting = null
            },
            onClose = { deleting = null },
        )
    }
}
```

- `table.state` is what is seen of the records on the screen. Call your function that changes the records inside `table.change`; this is how the screen is refreshed. `table.core.picked()` gives the chosen ones.
- Give the texts of an option column in Rust with `PhoneTable::options`; the filter uses them too.
- `actions` puts buttons next to a record; more than two are in the menu of one button. `onOpen` turns the title of a record into a button. `tools` puts a button such as “Add” above the list.
- `draw` lets you draw a value with another part, such as a badge; a value for which you return `null` is seen as text.
- If the records come from a server page by page, give the open page and the number of all of them in Rust with `fill_page` instead of `fill`. Each time `table.state.asked` changes, ask for the new page with `Table::query`, and give `busy` while waiting.
- Turn the column settings into text with `table.core.layout()` and store it; give it back with `setLayout` when the app opens.

## Tree and path bar

Build the rows of the tree in Rust as on the [data page](data.md#tree-and-path-bar). Give a branch whose content comes later with `TreeItem::later`, and write a function that fills it:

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

On the screen `TureviaTreeView` shows the tree and `TureviaPath` the place of the chosen row:

```kotlin
package com.example.shop

import androidx.compose.runtime.Composable
import androidx.compose.runtime.rememberCoroutineScope
import io.github.atifdag.turevia.TureviaCard
import io.github.atifdag.turevia.TureviaPath
import io.github.atifdag.turevia.TureviaTreeView
import io.github.atifdag.turevia.rememberTureviaTree
import kotlinx.coroutines.launch

@Composable
fun Files(texts: ShopTexts, load: suspend (String) -> List<String>) {
    val tree = rememberTureviaTree(::fileTree)
    val scope = rememberCoroutineScope()
    TureviaCard {
        TureviaPath(tree)
        TureviaTreeView(texts.items, tree) { folder ->
            scope.launch {
                val files = load(folder)
                tree.change { fillFolder(this, folder, files) }
            }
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

The buttons for adding, undoing, discarding and saving are ready on the screen:

```kotlin
package com.example.shop

import androidx.compose.runtime.Composable
import io.github.atifdag.turevia.TureviaSheetView
import io.github.atifdag.turevia.rememberTureviaSheet

@Composable
fun Stock(texts: ShopTexts) {
    val sheet = rememberTureviaSheet(::stockSheet)
    TureviaSheetView(texts.items, sheet) {
        sheet.change { keepStock(this) }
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

```kotlin
package com.example.shop

import androidx.compose.runtime.Composable
import io.github.atifdag.turevia.TureviaExport
import io.github.atifdag.turevia.TureviaTableView
import io.github.atifdag.turevia.rememberTureviaTable

@Composable
fun Report(texts: ShopTexts) {
    val table = rememberTureviaTable(::basketTable)
    TureviaTableView(
        texts.basket,
        table,
        tools = { TureviaExport { table.core.report(texts.basket) } },
    )
}
```

- The chosen records go into the report, or all that pass the filters if nothing is chosen. For a sheet use `sheet.core.report`. What goes into the report is on the [data page](data.md#exporting).
- The user chooses the place of the Excel file in the file window of the phone. The result is seen in the [notices](#feedback) of the app.
- For a PDF the print window of the phone opens; the user chooses “Save as PDF” there.
- If the records come from the server page by page, get all of them in Rust, give them with `Report::new` and return them with `PhoneReport::new`. For this turn on the `export` feature of the `turevia` dependency.

## App frame

`TureviaApp` builds the top bar and the navigation; you give the places and the page.

```kotlin
package com.example.shop

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import io.github.atifdag.turevia.NavItem
import io.github.atifdag.turevia.Turevia
import io.github.atifdag.turevia.TureviaApp
import io.github.atifdag.turevia.TureviaIcon
import io.github.atifdag.turevia.TureviaMenuItem
import io.github.atifdag.turevia.TureviaPageHeader
import io.github.atifdag.turevia.TureviaPersonMenu

@Composable
fun Shop(texts: ShopTexts, signOut: () -> Unit) {
    val words = Turevia.words
    var page by rememberSaveable { mutableStateOf("basket") }
    TureviaApp(
        texts.title,
        items = listOf(
            NavItem("basket", texts.basket),
            NavItem("stock", texts.items, listOf(NavItem("report", words.details))),
        ),
        current = page,
        icon = { if (it == "settings") TureviaIcon.Settings else TureviaIcon.Folder },
        onGo = { page = it },
        pinned = listOf(NavItem("settings", words.settings)),
        tools = {
            TureviaPersonMenu(
                "Ada Brook",
                listOf(TureviaMenuItem(words.signOut, onPress = signOut)),
            )
        },
    ) {
        when (page) {
            "settings" -> Settings(texts)
            else -> TureviaPageHeader(texts.basket)
        }
    }
}
```

- Between two and five places without sections stand in the bar at the bottom of the screen. If there is a section, or there are more places, the button in the top bar opens a menu. Pinned places are counted too. On a wide screen such as a tablet the menu is always seen at the start.
- The back gesture closes the open menu first, then returns to the first place, and from there leaves the app.
- When the place changes, the scroll position of the previous page and what is kept with `rememberSaveable` stay.
- If you give `logo`, your drawing of 32 units stands in place of the name; the screen reader still reads the name.
- Give `fixed` for a page that scrolls inside itself.

## Tabs and menus

```kotlin
package com.example.shop

import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import io.github.atifdag.turevia.Turevia
import io.github.atifdag.turevia.TureviaCollapse
import io.github.atifdag.turevia.TureviaContextMenu
import io.github.atifdag.turevia.TureviaIcon
import io.github.atifdag.turevia.TureviaMenuItem
import io.github.atifdag.turevia.TureviaSplitButton
import io.github.atifdag.turevia.TureviaTabs

@Composable
fun Order(texts: ShopTexts, save: () -> Unit, copy: () -> Unit) {
    val words = Turevia.words
    var tab by rememberSaveable { mutableIntStateOf(0) }
    val more = listOf(TureviaMenuItem(words.copy, TureviaIcon.Copy, onPress = copy))
    TureviaTabs(texts.basket, listOf(0 to texts.items, 1 to words.details), tab, { tab = it }) {
        TureviaSplitButton(words.save, more, onClick = save)
        TureviaContextMenu(more) { Text("A-1042") }
        TureviaCollapse(texts.taxIncluded) { Text("%20") }
    }
}
```

- Give `inner` to a second set of tabs inside a tab.
- `TureviaContextMenu` opens on a long press, on a right click with a mouse, or with the menu key of the keyboard. The screen reader offers the same actions as the item's own actions. Let the action be reached with a visible button too.
- `TureviaMenuButton` opens a menu from a button with a text, `TureviaIconMenu` from one with an icon.

## Sign-in, start and settings

```kotlin
package com.example.shop

import androidx.compose.runtime.Composable
import io.github.atifdag.turevia.TureviaEntryScreen
import io.github.atifdag.turevia.TureviaSignIn
import io.github.atifdag.turevia.TureviaSplash
import io.github.atifdag.turevia.rememberTureviaForm
import io.github.atifdag.turevia.signInForm

@Composable
fun Enter(texts: ShopTexts, error: String?, signIn: (email: String, password: String) -> Unit) {
    val form = rememberTureviaForm(::signInForm)
    TureviaEntryScreen(texts.title) {
        TureviaSignIn(
            form,
            onSignIn = {
                form.read { signIn(field("email").text, field("password").text) }
            },
            error = error,
        )
    }
}

@Composable
fun Starting(texts: ShopTexts, error: String?, retry: () -> Unit) {
    TureviaSplash(texts.title, error = error, onRetry = retry)
}
```

- `onSignIn` does not run while a field is empty. Call `form.finish` when the server answers; the button waits until then. The password manager of the phone fills the boxes.
- In the error, write a sentence that does not reveal whether the address is known. Give `others` for other ways to sign in, `onForgot` for a forgotten password and `onSignUp` for signing up.
- `TureviaSplash` shows the progress while there is no error, and the reason with a “Try again” button if there is one.

```kotlin
package com.example.shop

import androidx.compose.runtime.Composable
import io.github.atifdag.turevia.Turevia
import io.github.atifdag.turevia.TureviaAbout
import io.github.atifdag.turevia.TureviaLanguageMenu
import io.github.atifdag.turevia.TureviaSetting
import io.github.atifdag.turevia.TureviaSettingsCard

@Composable
fun Settings(texts: ShopTexts) {
    val languages = listOf("tr" to "Türkçe", "en" to "English")
    TureviaSettingsCard(
        {
            TureviaSetting(Turevia.words.language) {
                TureviaLanguageMenu(languages, short = false) { saveLanguage(it) }
            }
        },
    )
    TureviaAbout(texts.title, copyright = "© 2026 Example", licenses = listOf("Turevia, MIT" to "…"))
}
```

- Let a setting apply as soon as it is chosen; do not add a Save button. `saveLanguage` is your own function: it keeps the choice and gives it to the `Turevia` function.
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

On the screen:

```kotlin
package com.example.shop

import androidx.compose.runtime.Composable
import io.github.atifdag.turevia.Day
import io.github.atifdag.turevia.TureviaBoardView
import io.github.atifdag.turevia.TureviaChat
import io.github.atifdag.turevia.rememberTureviaScreen
import java.util.UUID

@Composable
fun Jobs(texts: ShopTexts, open: (String) -> Unit) {
    val board = rememberTureviaScreen(make = ::jobBoard)
    TureviaBoardView(texts.items, board, onOpen = open) { card ->
        saveJob(card, board.core.placeText(card))
    }
}

@Composable
fun Team(today: Day, deliver: (chat: String, id: String) -> Unit) {
    val chats = rememberTureviaScreen(make = ::teamChats)
    TureviaChat(chats, today, onRetry = deliver) { chat, text ->
        val id = UUID.randomUUID().toString()
        chats.change { addMessage(this, chat, id, text) }
        deliver(chat, id)
    }
}
```

- `rememberTureviaScreen` builds the data once and keeps it when the screen is rotated. Change the data inside `change`; the screen is refreshed. If your texts change with the language, give the Rust function that writes them again as the first function.
- `TureviaBoardView`: a card is held and dragged, and the board scrolls by itself at the edge. The menu of the card and the actions of the screen reader do the same move. To filter the cards by people, use `TureviaPeopleFilter` together with `PhoneBoard.showPeople`.
- `TureviaAgendaView` shows the events of the month; `PhoneAgenda` holds the data. Swiping sideways changes the month. The events of the chosen day are written below on a narrow screen and in a window on a wide one.
- `TureviaStream` shows what happened, divided into days. Prepare the days in Rust with `turevia_mobile::stream_days`; use `onMore` for the older records and `onOpen` for the pressed record.
- `TureviaFlowEditor` edits the steps a document passes through; `PhoneFlow` holds the data. The settings of a step open in a window and are applied when Save is pressed. Give `locked` to only show the flow.
- `TureviaChat` and `TureviaMail` cover the whole page; give `fixed` in the frame. On a wide screen the list and the open one stand side by side; on a narrow one the back gesture returns to the list. A message is held to copy it.
- `TureviaMail` and `TureviaNotes` tell what was done with `onAct`. Opening, starring, deleting and the changes in notes are already in the data; the screen for writing an email is yours.
- `TureviaSlides` draws sliding cards; `TureviaPersonCard`, `TureviaPeople` and `TureviaTags` draw people and labels.
- With `beside = true` as many sliding cards as fit in the width stand side by side. With `every = 6.seconds` they move by themselves; they wait while the user is on them or in them, and a button stops them. They start stopped for a user who wants less motion.
- For the pictures of people wrap the app in `TureviaPictures`; you give the function that loads and draws a picture. The initials are written if it is not given.

## Layout

| Component | Purpose |
| --- | --- |
| `TureviaCard` | Groups related content in a column on an opaque background. |
| `TureviaScroll` | Scrolls content that does not fit. When reached by keyboard its name is read and the arrow keys scroll it; while TalkBack is on it is not a stop, and what is inside is read in order. |
| `TureviaSeparator` | Separates sections with a line. |
| `TureviaIcon` | Draws an icon. Pass a `label` if there is no text next to it. |

Text size and turning motion off come from the phone's settings. If shrinking is on when you release the application, you do not need to write extra rules.
