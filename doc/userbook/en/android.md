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

Run this command again when you change the Rust code, the themes or the translation files. While trying things out, building for the emulator only is faster: add `x86_64` to the end of the command.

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

The [form](form.md) sets the fields and the rules in Rust and Kotlin draws the screen. Add the `form` feature to the `turevia` dependency and the texts `email`, `birthday`, `city`, `ankara` and `izmir` to your translation file. Write a function that builds the form in the Rust part:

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
            TureviaField("email", texts.email)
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
            text = texts.tax,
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

- `Turevia.notices` is used from any screen. The time, order and place of a notice are set by themselves; an error shown with `TureviaTone.Danger` stays until the user closes it. The notices stay when the screen is turned.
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
    let money = ColumnKind::Money(Currency::LIRA);
    let chart = Chart::new(ChartKind::Columns, money, ["2025", "2026"])
        .with("İzmir", [18_400_000, 21_500_000])
        .with("Ankara", [14_200_000, 16_900_000]);
    PhoneChart::new(&chart, &language.locale())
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

## Layout

| Component | Purpose |
| --- | --- |
| `TureviaCard` | Groups related content in a column on an opaque background. |
| `TureviaScroll` | Scrolls content that does not fit; its name is read by the screen reader. |
| `TureviaSeparator` | Separates sections with a line. |
| `TureviaIcon` | Draws an icon. Pass a `label` if there is no text next to it. |

Text size and turning motion off come from the phone's settings. If shrinking is on when you release the application, you do not need to write extra rules.
