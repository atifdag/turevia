# Starting from scratch

This page starts in an empty folder and ends with a running app. Each part stands on its own; follow only the one you need:

- [Web page](#web-page)
- [Desktop app](#desktop-app)
- [Phone app](#phone-app)
- [Adding to an existing project](#adding-to-an-existing-project)

To try it without installing anything, open the [live example](https://atifdag.github.io/turevia/) in your browser.

## What you need

- **Rust:** install it with [rustup](https://rustup.rs). If you already have it, update it with `rustup update stable`.
- **A terminal and a code editor.**
- The other tools for a phone app are listed in that part.

The app in the examples is called `Shop`. The interface opens in the language of the computer or the phone: Turkish, English or Arabic.

## Web page

At the end you have a web app with a menu, a title bar and a page.

### 1. Install the tools

Add the browser target to Rust:

```sh
rustup target add wasm32-unknown-unknown
```

Install Trunk, which builds and serves the page:

```sh
cargo install trunk --locked
```

### 2. Create the project

```sh
cargo new shop-web
```

```sh
cd shop-web
```

### 3. Add the packages

```sh
cargo add leptos@0.8 --features csr
```

```sh
cargo add turevia --features web
```

### 4. Write the files

Create `index.html` in the main folder of the project:

```html
<!doctype html>
<html>
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Shop</title>
<link data-trunk rel="rust" data-wasm-opt="0" data-no-demangle>
<style>body { margin: 0; }</style>
</head>
<body></body>
</html>
```

Create `Trunk.toml` in the same place. This setting keeps Safari from downloading the program twice:

```toml
[build]
pattern_preload = ""
```

Replace the contents of `src/main.rs` with this:

```rust,no_run
use leptos::mount::mount_to_body;
use leptos::prelude::*;
use turevia::messages::Words;
use turevia::shell::NavItem;
use turevia::theme::{ButtonKind, Icon, Look, Theme};
use turevia::web::{AppFrame, Button, Card, PageHeader, ThemeRoot, style, text, use_locale};

fn main() {
    mount_to_body(App);
}

#[component]
fn App() -> impl IntoView {
    let look = RwSignal::new(Look::System);
    view! {
        <style inner_html=style(&Theme::ALL)></style>
        <ThemeRoot theme=Theme::TUREVIA look>
            <Shop />
        </ThemeRoot>
    }
}

#[component]
fn Shop() -> impl IntoView {
    let locale = use_locale();
    let page = RwSignal::new("notes".to_owned());
    let items = Signal::derive(move || {
        let words = Words::of(&locale.get());
        vec![
            NavItem::new("notes", words.notes),
            NavItem::new("settings", words.settings),
        ]
    });
    let title = Signal::derive(move || {
        let words = Words::of(&locale.get());
        let title = if page.get() == "settings" { words.settings } else { words.notes };
        title.to_owned()
    });
    let count = RwSignal::new(0);
    view! {
        <AppFrame
            name="Shop"
            items
            icon=|id: String| if id == "settings" { Icon::Settings } else { Icon::Note }
            current=page
            on_go=move |id| page.set(id)
        >
            <PageHeader title />
            <Card>
                <p>{count}</p>
                <Button
                    label=text(|w: &Words| w.save)
                    kind=ButtonKind::Primary
                    icon=Icon::Save
                    on_press=move || count.update(|count| *count += 1)
                />
            </Card>
        </AppFrame>
    }
}
```

### 5. Run it

```sh
trunk serve --open
```

In the browser you see a menu with the rows “Notes” and “Settings” on the left, a bar on top and a card in the middle. The number goes up when you press “Save”. The page reloads by itself when you save a file.

This command writes the files to publish into the `dist` folder:

```sh
trunk build --release
```

- To add a page, add a `NavItem` to the `items` list and draw a different view depending on `page`.
- See [Application frame](shell.md) for the details pane, the language menu and the sign in screen, and [Web components](web.md) for the other components.

## Desktop app

The same layout opens in a window on Windows, macOS and Linux.

### 1. Create the project

```sh
cargo new shop-desktop
```

```sh
cd shop-desktop
```

### 2. Add the packages

```sh
cargo add iced@0.14 --no-default-features --features thread-pool
```

```sh
cargo add turevia --features desktop,fonts,gpu
```

### 3. Write the code

Replace the contents of `src/main.rs` with this:

```rust,no_run
use iced::window::{self, Id};
use iced::{Element, Subscription, Task};
use turevia::desktop::{self, AppFrame, Button, Reader, Ui};
use turevia::fonts;
use turevia::messages::Words;
use turevia::shell::NavItem;
use turevia::theme::{ButtonKind, Icon, Theme};

const NAME: &str = "Shop";

fn main() -> iced::Result {
    let mut app = iced::daemon(App::open, App::update, App::view)
        .title(|_: &App, _| NAME.to_owned())
        .theme(|_: &App, _| ui().iced())
        .subscription(App::listen);
    for family in fonts::ALL {
        app = app.font(family.regular).font(family.semibold);
    }
    app.run()
}

fn ui() -> Ui {
    Ui::new(Theme::TUREVIA, false)
}

struct App {
    reader: Reader,
    page: String,
    count: u32,
}

#[derive(Debug, Clone)]
enum Message {
    Opened(Id),
    Reader,
    Tab(bool),
    Closed,
    Go(String),
    Save,
}

impl App {
    fn open() -> (Self, Task<Message>) {
        let (_, open) = window::open(window::Settings {
            visible: false,
            ..window::Settings::default()
        });
        let app = Self {
            reader: Reader::default(),
            page: "notes".to_owned(),
            count: 0,
        };
        (app, open.map(Message::Opened))
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Opened(id) => {
                let show = window::set_mode(id, window::Mode::Windowed);
                return self.reader.attach(id).chain(show);
            }
            Message::Tab(back) => return desktop::tab(back),
            Message::Closed => return iced::exit(),
            Message::Go(page) => self.page = page,
            Message::Save => self.count += 1,
            Message::Reader => {}
        }
        Task::none()
    }

    fn listen(&self) -> Subscription<Message> {
        Subscription::batch([
            desktop::tabs().map(Message::Tab),
            self.reader.requests().map(|()| Message::Reader),
            window::close_events().map(|_| Message::Closed),
        ])
    }

    fn view(&self, _window: Id) -> Element<'_, Message> {
        let ui = ui();
        let words = Words::of(&ui.locale);
        let items = vec![
            NavItem::new("notes", words.notes),
            NavItem::new("settings", words.settings),
        ];
        let icon = |id: &str| if id == "settings" { Icon::Settings } else { Icon::Note };
        let save = Button::new(&ui, words.save)
            .kind(ButtonKind::Primary)
            .icon(Icon::Save)
            .on_press(Message::Save);
        let page = ui.card(ui.column(vec![ui.text(self.count.to_string()).into(), save.into()]));
        let frame = AppFrame::new(&ui, NAME, items, &self.page, icon, Message::Go, page);
        self.reader.screen(NAME, 1.0, frame)
    }
}
```

### 4. Run it

```sh
cargo run
```

The first build can take a few minutes. Then a window opens with a menu, a title bar and a card. The number goes up when you press “Save”.

This command writes the program to distribute into the `target/release` folder:

```sh
cargo build --release
```

- Build the program on the system it will run on: the Windows program on Windows, the macOS program on a Mac and the Linux program on Linux.
- `Reader` connects the screen reader. This is why the window opens hidden and appears once the connection is made.
- See [Desktop components](desktop.md) for the other components.

## Phone app

On the phone, Kotlin or Swift draws the screen. Languages, translations and rules live in a small Rust package; Android and iPhone use the same one. The phone components are in the repository, not on crates.io.

At the end the folders look like this:

```text
turevia/        the repository you download
shop-mobile/    the Rust package
shop-android/   the Android project
Shop/           the Xcode project
```

### 1. Download the repository

```sh
git clone https://github.com/atifdag/turevia
```

### 2. Create the Rust package

```sh
cargo new --lib shop-mobile
```

```sh
cd shop-mobile
```

```sh
cargo add turevia --path ../turevia/src/turevia --features locale
```

```sh
cargo add turevia-mobile --path ../turevia/src/turevia-mobile
```

```sh
cargo add uniffi@0.33 --no-default-features --features macro-scaffolding
```

```sh
cargo add --dev turevia-phone --path ../turevia/tools/phone
```

```sh
cargo add --dev turevia-theme --path ../turevia/src/turevia-theme
```

### 3. Write the translations and the code

Create the `texts` folder and write one file for each language:

```text
texts/tr.ftl    basket = Sepet
texts/en.ftl    basket = Basket
texts/ar.ftl    basket = السلة
```

Put `uniffi.toml` next to `Cargo.toml`:

```toml
[bindings.kotlin]
package_name = "com.example.shop"
android = true
generate_immutable_records = true
kotlin_target_version = "2.0"

[bindings.swift]
module_name = "ShopCore"
ffi_module_name = "ShopCoreFFI"
generate_immutable_records = true
```

Replace the contents of `src/lib.rs` with this:

```rust,ignore
use std::collections::HashMap;

use turevia_mobile::{Language, texts};

uniffi::setup_scaffolding!();

turevia::locale::texts! {
    pub struct ShopTexts { basket }
    "en" = "texts/en.ftl",
    "tr" = "texts/tr.ftl",
    "ar" = "texts/ar.ftl",
}

#[uniffi::export]
pub fn shop_texts(language: &Language) -> HashMap<String, String> {
    texts::<ShopTexts>(language)
}
```

Write the program that prepares the files for the phone into `examples/phone.rs`:

```rust,ignore
use shop_mobile::ShopTexts;
use turevia_phone::Phone;
use turevia_theme::Theme;

fn main() -> std::process::ExitCode {
    Phone::new("shop-mobile", &Theme::ALL)
        .texts::<ShopTexts>("com.example.shop", "ShopTexts")
        .run()
}
```

### 4. Create the Android app

You need the Android SDK, the NDK, a JDK and Gradle. The `ANDROID_HOME` variable must point to the SDK folder. Install the parts of the SDK you need:

```sh
sdkmanager "platforms;android-37.2" "build-tools;37.0.0" "ndk;30.0.16248370"
```

Add the Android targets to Rust:

```sh
rustup target add aarch64-linux-android x86_64-linux-android
```

Prepare the Android files while you are in the `shop-mobile` folder:

```sh
cargo run --example phone -- android
```

Create the `shop-android` folder next to `shop-mobile` and write five files into it.

`gradle.properties`:

```properties
turevia.generated=../shop-mobile/target/phone/shop-mobile/android
android.useAndroidX=true
```

`settings.gradle.kts`:

```text
pluginManagement {
    repositories {
        google()
        mavenCentral()
    }
}
dependencyResolutionManagement {
    repositories {
        google()
        mavenCentral()
    }
}
rootProject.name = "shop"

include(":turevia")
project(":turevia").projectDir = file("../turevia/src/android")
```

`build.gradle.kts`:

```text
buildscript {
    dependencies { classpath("org.jetbrains.kotlin:kotlin-gradle-plugin:2.4.21") }
}
plugins {
    id("com.android.application") version "9.4.1"
    id("com.android.library") version "9.4.1" apply false
    id("org.jetbrains.kotlin.plugin.compose") version "2.4.21"
}

android {
    namespace = "com.example.shop"
    compileSdk {
        version = release(37) { minorApiLevel = 2 }
    }
    buildToolsVersion = "37.0.0"
    defaultConfig {
        applicationId = "com.example.shop"
        minSdk = 30
        targetSdk = 36
        versionCode = 1
        versionName = "0.1.0"
    }
    buildFeatures { compose = true }
}

dependencies {
    implementation(project(":turevia"))
    implementation("androidx.activity:activity-compose:1.13.0")
}
```

`src/main/AndroidManifest.xml`:

```xml
<?xml version="1.0" encoding="utf-8"?>
<manifest xmlns:android="http://schemas.android.com/apk/res/android">
    <application
        android:label="Shop"
        android:supportsRtl="true"
        android:theme="@android:style/Theme.Material.Light.NoActionBar">
        <activity
            android:name=".MainActivity"
            android:exported="true">
            <intent-filter>
                <action android:name="android.intent.action.MAIN" />
                <category android:name="android.intent.category.LAUNCHER" />
            </intent-filter>
        </activity>
    </application>
</manifest>
```

`src/main/kotlin/com/example/shop/MainActivity.kt`:

```kotlin
package com.example.shop

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import io.github.atifdag.turevia.Turevia
import io.github.atifdag.turevia.TureviaButton
import io.github.atifdag.turevia.TureviaButtonKind
import io.github.atifdag.turevia.TureviaCard
import io.github.atifdag.turevia.TureviaIcon

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent { Turevia { Shop() } }
    }
}

@Composable
fun Shop() {
    val language = Turevia.language
    val texts = remember(language) { ShopTexts(shopTexts(language)) }
    var count by remember { mutableIntStateOf(0) }
    Column(Modifier.safeDrawingPadding().padding(16.dp)) {
        Text(texts.basket, style = MaterialTheme.typography.titleLarge)
        TureviaCard {
            Text(count.toString())
            TureviaButton(
                Turevia.words.save,
                kind = TureviaButtonKind.Primary,
                icon = TureviaIcon.Save,
            ) { count += 1 }
        }
    }
}
```

Connect your phone or start a virtual one, then install the app from the `shop-android` folder:

```sh
gradle installDebug
```

Open the `Shop` app on the phone. You see a screen with a title, a card and a “Save” button. You can also open the `shop-android` folder in Android Studio and run it from there.

### 5. Create the iPhone app

You need a Mac and Xcode. Add the iPhone targets to Rust:

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
```

Prepare the Swift package while you are in the `shop-mobile` folder:

```sh
cargo run --example phone -- ios
```

Then in Xcode:

1. Choose “File”, “New”, “Project” and pick “App” for iOS. Name it `Shop`, set the interface to SwiftUI and save the project next to the `shop-mobile` folder.
2. Choose “File”, “Add Package Dependencies”, “Add Local”, select the `shop-mobile/target/phone/shop-mobile/ios` folder and add the `Turevia` library to the app.
3. Delete `ContentView.swift` and replace the contents of `ShopApp.swift` with this:

```swift
import SwiftUI
import Turevia

@main
struct ShopApp: App {
    var body: some Scene {
        WindowGroup { TureviaRoot { Shop() } }
    }
}

struct Shop: View {
    @Environment(\.turevia) private var turevia
    @State private var count = 0

    var body: some View {
        let texts = ShopTexts(shopTexts(language: turevia.language))
        VStack(alignment: .leading) {
            Text(texts.basket).font(turevia.font(TureviaSize.title, strong: true))
            TureviaCard {
                Text(String(count))
                TureviaButton(turevia.words.save, kind: .primary, icon: .save) { count += 1 }
            }
        }
        .padding()
    }
}
```

4. Pick a virtual iPhone and run the app.

Run `cargo run --example phone` again whenever you change the Rust code or the translations. See [Android components](android.md) and [iPhone components](ios.md) for the other components.

## Adding to an existing project

In the folder of your project, add only the feature you need:

| What you need | Command |
| --- | --- |
| Web components | `cargo add turevia --features web` |
| Desktop components | `cargo add turevia --features desktop,fonts,gpu` |
| Validation without an interface | `cargo add turevia --features validation` |
| A form without an interface | `cargo add turevia --features form` |
| Searching, filtering and sorting without an interface | `cargo add turevia --features data` |
| Language, numbers and dates | `cargo add turevia --features locale` |

- Your web project must use Leptos 0.8 and your desktop project Iced 0.14.
- On the web, put all components inside `ThemeRoot` and add the `style` text to the page.
- For the ready typeface, also turn on the `fonts` feature on the web; [Web components](web.md) explains how to serve the files.

## What comes next

- Putting your own texts into a translation file: [Language, numbers and dates](locale.md#texts-and-translations)
- Choosing the colors and the theme: [Appearance](appearance.md)
- Building a sign up form: [Form](form.md)
- Showing records in a table: [Data](data.md)
