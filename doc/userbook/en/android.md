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

This program prepares the generated Kotlin code and the library:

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

// The screen that runs when the app opens.
class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // The app uses the whole screen.
        enableEdgeToEdge()
        // Gives the theme, the look and the language to the whole screen.
        setContent { Turevia { Basket() } }
    }
}

// The basket page.
@Composable
fun Basket() {
    val language = Turevia.language
    // Your own texts in the chosen language.
    val texts = remember(language) { ShopTexts(shopTexts(language)) }
    // True while saving goes on. The screen updates by itself when it changes.
    var saving by remember { mutableStateOf(false) }
    // Stays clear of the notch and the bottom bar.
    Column(Modifier.safeDrawingPadding()) {
        Text(texts.basket, style = MaterialTheme.typography.titleLarge)
        TureviaCard {
            // Puts the number in place of `count`; the language picks the singular or the plural form.
            Text(fillText(texts.items, language, mapOf("count" to TextValue.Number(3))))
            TureviaButton(
                Turevia.words.save,
                // It is colored because it is the main action on the screen.
                kind = TureviaButtonKind.Primary,
                icon = TureviaIcon.Save,
                // While true the button shows a turning icon and cannot be pressed again.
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

// `look` is the chosen look; `onLook` tells the new choice.
@Composable
fun Tools(look: TureviaLook, onLook: (TureviaLook) -> Unit, onDelete: () -> Unit) {
    val words = Turevia.words
    // The texts of the options: System, Light, Dark.
    val names = listOf(words.system, words.light, words.dark)
    Row {
        // Options side by side; one is always chosen.
        TureviaSegments(words.look, TureviaLook.entries.zip(names), look, onSelect = onLook)
        // A button that shows only its icon; the screen reader reads its text.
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

// `onSave` takes what was typed and tells the result when done.
@Composable
fun Join(texts: ShopTexts, onSave: (Map<String, FieldValue>, (Boolean) -> Unit) -> Unit) {
    // Built once with the function in Rust; its texts change with the language.
    val form = rememberTureviaForm(::joinForm)
    // The options: first the stored value, then the text shown.
    val cities = listOf("ankara" to texts.ankara, "izmir" to texts.izmir)
    // Saves only if all fields are right. You tell the result with `finish`.
    TureviaFormView(form, onSave = { onSave(form.core.values(), form::finish) }) {
        // On a wide screen the fields come side by side.
        TureviaFields {
            // The field itself decides the kind of box and its error.
            TureviaField("email", Turevia.words.email)
            TureviaField("birthday", texts.birthday)
            // The options are searched by typing.
            TureviaField("city", texts.city, options = cities, widget = TureviaWidget.Search)
        }
        // The button that sends the form; it waits while sending.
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
    // The notices that appear on the screen.
    val notices = Turevia.notices
    // Whether the confirmation dialog is open.
    var asking by rememberSaveable { mutableStateOf(false) }
    // It does not delete at once; it asks first.
    TureviaButton(words.delete) { asking = true }
    if (asking) {
        TureviaConfirm(
            title = texts.basket,
            text = texts.taxIncluded,
            // The text of the confirming button.
            action = words.delete,
            // Runs when the user confirms.
            onConfirm = {
                asking = false
                // Your app does the deleting.
                empty()
                // The notice has an “Undo” button too.
                notices.show(texts.basket, action = words.undo, onAction = restore)
            },
            // Runs when the user cancels.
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
    // The chart is prepared again only when the language changes.
    val chart = remember(language) { salesChart(language) }
    // The summary card: a big number, the change and a small line.
    TureviaSummary(
        texts.items,
        value = "384",
        // Works out the difference as a percentage; the last setting is true for a value that should go down.
        change = changeBetween(before = 326, now = 384, about = texts.lastYear, lowerIsBetter = false),
        // The points of the small line.
        values = listOf(298, 326, 384),
    )
    // Draws the chart prepared in Rust.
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
    // Built once with the function in Rust; its texts change with the language.
    val table = rememberTureviaTable(::basketTable)
    // The record being asked about; without one the dialog is closed.
    var deleting by rememberSaveable { mutableStateOf<String?>(null) }
    // The action in the menu of a row; `danger` shows it in red.
    val delete = TureviaRowAction(Turevia.words.delete, TureviaIcon.Delete, danger = true) { deleting = it }
    // The search box and the filters; they use the same state as the table.
    TureviaFilterBar(table)
    // The table itself; `pickable` puts a check box on the rows.
    TureviaTableView(texts.basket, table, actions = listOf(delete), pickable = true)
    // The dialog opens if a record to delete was chosen.
    table.state.records.firstOrNull { it.id == deleting }?.let { record ->
        // The title, the explanation and the buttons come ready.
        TureviaConfirmDelete(
            record.title,
            onDelete = {
                // Deletes the record with the function in Rust and refreshes the screen.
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
- If the records come from a server page by page, use `from_server` instead of `fill` in Rust; the screen asks for the pages itself. See [Connecting the table and the form to a server](records.md#android-and-iphone).
- To bring back the columns the user chose at the next start, give the table a name: `rememberTureviaTable("basket", ::basketTable)`. See [Preferences and drafts](store.md).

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

```kotlin
package com.example.shop

import androidx.compose.runtime.Composable
import androidx.compose.runtime.rememberCoroutineScope
import io.github.atifdag.turevia.TureviaCard
import io.github.atifdag.turevia.TureviaPath
import io.github.atifdag.turevia.TureviaTreeView
import io.github.atifdag.turevia.rememberTureviaTree
import kotlinx.coroutines.launch

// `load` is your own function that brings the files of a folder.
@Composable
fun Files(texts: ShopTexts, load: suspend (String) -> List<String>) {
    // Built once with the function in Rust; its texts change with the language.
    val tree = rememberTureviaTree(::fileTree)
    // Starts the work that runs in the background.
    val scope = rememberCoroutineScope()
    TureviaCard {
        // The way to the chosen row; the names can be pressed.
        TureviaPath(tree)
        // The tree. The work in the braces runs when a folder is first opened.
        TureviaTreeView(texts.items, tree) { folder ->
            scope.launch {
                // Brings the content; the screen does not freeze meanwhile.
                val files = load(folder)
                // Puts the files into the folder with the function in Rust.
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

```kotlin
package com.example.shop

import androidx.compose.runtime.Composable
import io.github.atifdag.turevia.TureviaSheetView
import io.github.atifdag.turevia.rememberTureviaSheet

@Composable
fun Stock(texts: ShopTexts) {
    // Built once with the function in Rust; its texts change with the language.
    val sheet = rememberTureviaSheet(::stockSheet)
    // The sheet to edit. Pressing a value edits that cell.
    TureviaSheetView(texts.items, sheet) {
        // Gives the changes to the function in Rust when the user saves.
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
    // Built once with the function in Rust; its texts change with the language.
    val table = rememberTureviaTable(::basketTable)
    TureviaTableView(
        texts.basket,
        table,
        // The export button; the report is prepared when Excel or PDF is chosen.
        tools = { TureviaExport { table.core.report(texts.basket) } },
    )
}
```

- The chosen records go into the report, or all that pass the filters if nothing is chosen. For a sheet use `sheet.core.report`. What goes into the report is on the [data page](data.md#exporting).
- The user chooses the place of the Excel file in the file window of the phone. The result is seen in the [notices](#feedback) of the app.
- For a PDF the print window of the phone opens; the user chooses “Save as PDF” there.
- If the records come from the server page by page, give the button the table itself: `TureviaExport(texts.basket, table)`. If nothing is chosen, all records that pass the filters are asked for from the server.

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
    // The short name of the open page.
    var page by rememberSaveable { mutableStateOf("basket") }
    // The title bar, the menu and the page together.
    TureviaApp(
        texts.title,
        // The rows of the menu; a row with rows in it opens and closes.
        items = listOf(
            NavItem("basket", texts.basket),
            NavItem("stock", texts.items, listOf(NavItem("report", words.details))),
        ),
        current = page,
        // Chooses the icon of each row by its short name.
        icon = { if (it == "settings") TureviaIcon.Settings else TureviaIcon.Folder },
        // Runs when a row of the menu is chosen.
        onGo = { page = it },
        // The rows at the very bottom of the menu.
        pinned = listOf(NavItem("settings", words.settings)),
        tools = {
            // The user's menu; its button shows the initials of the name.
            TureviaPersonMenu(
                "Ada Brook",
                listOf(TureviaMenuItem(words.signOut, TureviaIcon.SignOut, onPress = signOut)),
            )
        },
    ) {
        // Draws the page chosen in the menu.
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
- To have the name and address of the person at the top of the account menu, write `TureviaMenuItem.heading("Ada Brook", "ada@example.com")` as its first row; this row cannot be pressed.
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
    // The open tab.
    var tab by rememberSaveable { mutableIntStateOf(0) }
    // The same rows are used in two menus.
    val more = listOf(TureviaMenuItem(words.copy, TureviaIcon.Copy, onPress = copy))
    // The tabs: first the value, then the text.
    TureviaTabs(texts.basket, listOf(0 to texts.items, 1 to words.details), tab, { tab = it }) {
        // The main action is on the button and the others are behind the arrow next to it.
        TureviaSplitButton(words.save, more, onClick = save)
        // The menu that opens on a long press.
        TureviaContextMenu(more) { Text("A-1042") }
        // A section that opens and closes when its title is pressed.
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

// `error` tells why signing in failed; give `null` if there is none.
@Composable
fun Enter(texts: ShopTexts, error: String?, signIn: (email: String, password: String) -> Unit) {
    // The ready sign in form: email and password.
    val form = rememberTureviaForm(::signInForm)
    // The layout of the screen and the name of the app.
    TureviaEntryScreen(texts.title) {
        TureviaSignIn(
            form,
            onSignIn = {
                // Reads what was typed and hands signing in to your app.
                form.read { signIn(field("email").text, field("password").text) }
            },
            error = error,
        )
    }
}

// The screen shown while the app gets ready; on an error a button to try again appears.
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
    // Every language is written with its own name.
    val languages = listOf("tr" to "Türkçe", "en" to "English")
    // The settings card; every row holds one setting.
    TureviaSettingsCard(
        {
            TureviaSetting(Turevia.words.language) {
                // `saveLanguage` is your own function: it keeps the choice and changes the language.
                TureviaLanguageMenu(languages, short = false) { saveLanguage(it) }
            }
        },
    )
    // The name and the version of the app and the licenses of what it uses.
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

```kotlin
package com.example.shop

import androidx.compose.runtime.Composable
import io.github.atifdag.turevia.Day
import io.github.atifdag.turevia.TureviaBoardView
import io.github.atifdag.turevia.TureviaChat
import io.github.atifdag.turevia.rememberTureviaScreen
import java.util.UUID

// `open` is your own function that opens the pressed card.
@Composable
fun Jobs(texts: ShopTexts, open: (String) -> Unit) {
    // Built once with the function in Rust; its texts change with the language.
    val board = rememberTureviaScreen(make = ::jobBoard)
    // The task board. Your app keeps the new place when a card is moved.
    TureviaBoardView(texts.items, board, onOpen = open) { card ->
        saveJob(card, board.core.placeText(card))
    }
}

// `today` is the date of today; the days of the messages are written by it.
@Composable
fun Team(today: Day, deliver: (chat: String, id: String) -> Unit) {
    val chats = rememberTureviaScreen(make = ::teamChats)
    // The chats. `onRetry` sends a message again if it could not be sent.
    TureviaChat(chats, today, onRetry = deliver) { chat, text ->
        // Gives every message its own short name.
        val id = UUID.randomUUID().toString()
        // The message shows at once as being sent.
        chats.change { addMessage(this, chat, id, text) }
        // Your app sends it to the server.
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
