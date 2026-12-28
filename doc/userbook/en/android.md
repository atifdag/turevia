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

## Layout

| Component | Purpose |
| --- | --- |
| `TureviaCard` | Groups related content in a column on an opaque background. |
| `TureviaScroll` | Scrolls content that does not fit; its name is read by the screen reader. |
| `TureviaSeparator` | Separates sections with a line. |
| `TureviaIcon` | Draws an icon. Pass a `label` if there is no text next to it. |

Text size and turning motion off come from the phone's settings. If shrinking is on when you release the application, you do not need to write extra rules.
