<div dir="rtl">

# البدء من الصفر

تبدأ هذه الصفحة بمجلد فارغ وتنتهي بتطبيق يعمل. كل قسم مستقل بذاته، فاتبع القسم الذي تحتاجه فقط:

- [صفحة ويب](#صفحة-ويب)
- [تطبيق سطح المكتب](#تطبيق-سطح-المكتب)
- [تطبيق الهاتف](#تطبيق-الهاتف)
- [الإضافة إلى مشروع قائم](#الإضافة-إلى-مشروع-قائم)

للتجربة دون تثبيت أي شيء، افتح [المثال الحي](https://atifdag.github.io/turevia/) في المتصفح.

## ما تحتاج إليه

- **Rust:** ثبّته بواسطة [rustup](https://rustup.rs). إن كان مثبتًا فحدّثه بالأمر `rustup update stable`.
- **طرفية ومحرر شيفرة.**
- الأدوات الأخرى اللازمة لتطبيق الهاتف مذكورة في قسمه.

اسم التطبيق في الأمثلة `Shop`. تفتح الواجهة بلغة الحاسوب أو الهاتف: التركية أو الإنجليزية أو العربية.

## صفحة ويب

في النهاية يكون لديك تطبيق ويب له قائمة وشريط علوي وصفحة.

### 1. ثبّت الأدوات

أضف هدف المتصفح إلى Rust:

```sh
rustup target add wasm32-unknown-unknown
```

ثبّت Trunk الذي يبني الصفحة ويعرضها:

```sh
cargo install trunk --locked
```

### 2. أنشئ المشروع

```sh
cargo new shop-web
```

```sh
cd shop-web
```

### 3. أضف الحزم

```sh
cargo add leptos@0.8 --features csr
```

```sh
cargo add turevia --features web
```

### 4. اكتب الملفات

أنشئ الملف `index.html` في المجلد الرئيسي للمشروع:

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

أنشئ الملف `Trunk.toml` في المكان نفسه. يمنع هذا الإعداد Safari من تنزيل البرنامج مرتين:

```toml
[build]
pattern_preload = ""
```

ضع هذا مكان محتوى الملف `src/main.rs`:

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

### 5. شغّله

```sh
trunk serve --open
```

ترى في المتصفح قائمة فيها «الملاحظات» و«الإعدادات»، وشريطًا في الأعلى، وبطاقة في الوسط. يزداد الرقم عند الضغط على «حفظ». تُحدَّث الصفحة تلقائيًا عند حفظ أي ملف.

يكتب هذا الأمر الملفات الجاهزة للنشر في المجلد `dist`:

```sh
trunk build --release
```

- لإضافة صفحة، أضف `NavItem` إلى القائمة `items` وارسم عرضًا مختلفًا حسب قيمة `page`.
- راجع [إطار التطبيق](shell.md) للوحة التفاصيل وقائمة اللغة وشاشة الدخول، و[مكوّنات الويب](web.md) لبقية المكوّنات.

## تطبيق سطح المكتب

يفتح التخطيط نفسه في نافذة على Windows وmacOS وLinux.

### 1. أنشئ المشروع

```sh
cargo new shop-desktop
```

```sh
cd shop-desktop
```

### 2. أضف الحزم

```sh
cargo add iced@0.14 --no-default-features --features thread-pool
```

```sh
cargo add turevia --features desktop,fonts,gpu
```

### 3. اكتب الشيفرة

ضع هذا مكان محتوى الملف `src/main.rs`:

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

### 4. شغّله

```sh
cargo run
```

قد يستغرق البناء الأول بضع دقائق. بعد ذلك تفتح نافذة لها قائمة وشريط علوي وبطاقة. يزداد الرقم عند الضغط على «حفظ».

يكتب هذا الأمر البرنامج الجاهز للتوزيع في المجلد `target/release`:

```sh
cargo build --release
```

- ابنِ البرنامج على النظام الذي سيعمل عليه: برنامج Windows على Windows، وبرنامج macOS على Mac، وبرنامج Linux على Linux.
- يصل `Reader` التطبيق بقارئ الشاشة. لهذا تفتح النافذة مخفية وتظهر بعد اكتمال الاتصال.
- راجع [مكوّنات سطح المكتب](desktop.md) لبقية المكوّنات.

## تطبيق الهاتف

على الهاتف ترسم Kotlin أو Swift الشاشة. أما اللغات والترجمات والقواعد فتبقى في حزمة Rust صغيرة يستخدمها Android وiPhone معًا. مكوّنات الهاتف موجودة في المستودع وليست على crates.io.

في النهاية تكون المجلدات هكذا:

```text
turevia/        المستودع الذي تنزّله
shop-mobile/    حزمة Rust
shop-android/   مشروع Android
Shop/           مشروع Xcode
```

### 1. نزّل المستودع

```sh
git clone https://github.com/atifdag/turevia
```

### 2. أنشئ حزمة Rust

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

### 3. اكتب الترجمات والشيفرة

أنشئ المجلد `texts` واكتب ملفًا لكل لغة:

```text
texts/tr.ftl    basket = Sepet
texts/en.ftl    basket = Basket
texts/ar.ftl    basket = السلة
```

ضع الملف `uniffi.toml` بجانب `Cargo.toml`:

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

ضع هذا مكان محتوى الملف `src/lib.rs`:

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

اكتب البرنامج الذي يجهّز ملفات الهاتف في `examples/phone.rs`:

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

### 4. أنشئ تطبيق Android

تحتاج إلى Android SDK وNDK وJDK وGradle. يجب أن يشير المتغير `ANDROID_HOME` إلى مجلد SDK. ثبّت الأجزاء اللازمة من SDK:

```sh
sdkmanager "platforms;android-37.2" "build-tools;37.0.0" "ndk;30.0.16248370"
```

أضف أهداف Android إلى Rust:

```sh
rustup target add aarch64-linux-android x86_64-linux-android
```

جهّز ملفات Android وأنت في المجلد `shop-mobile`:

```sh
cargo run --example phone -- android
```

أنشئ المجلد `shop-android` بجانب `shop-mobile` واكتب فيه خمسة ملفات.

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

صِل هاتفك أو شغّل هاتفًا افتراضيًا، ثم ثبّت التطبيق من المجلد `shop-android`:

```sh
gradle installDebug
```

افتح تطبيق `Shop` على الهاتف. ترى شاشة فيها عنوان وبطاقة وزر «حفظ». يمكنك أيضًا فتح المجلد `shop-android` في Android Studio وتشغيل التطبيق من هناك.

### 5. أنشئ تطبيق iPhone

تحتاج إلى Mac وXcode. أضف أهداف iPhone إلى Rust:

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
```

جهّز حزمة Swift وأنت في المجلد `shop-mobile`:

```sh
cargo run --example phone -- ios
```

ثم في Xcode:

1. اختر “File” ثم “New” ثم “Project”، واختر “App” لنظام iOS. سمِّه `Shop`، واجعل الواجهة SwiftUI، واحفظ المشروع بجانب المجلد `shop-mobile`.
2. اختر “File” ثم “Add Package Dependencies” ثم “Add Local”، وحدد المجلد `shop-mobile/target/phone/shop-mobile/ios`، وأضف المكتبة `Turevia` إلى التطبيق.
3. احذف `ContentView.swift` وضع هذا مكان محتوى `ShopApp.swift`:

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

4. اختر iPhone افتراضيًا وشغّل التطبيق.

أعد تشغيل `cargo run --example phone` كلما غيّرت شيفرة Rust أو الترجمات. راجع [مكوّنات Android](android.md) و[مكوّنات iPhone](ios.md) لبقية المكوّنات.

## الإضافة إلى مشروع قائم

أضف في مجلد مشروعك الميزة التي تحتاجها فقط:

| ما تحتاجه | الأمر |
| --- | --- |
| مكوّنات الويب | `cargo add turevia --features web` |
| مكوّنات سطح المكتب | `cargo add turevia --features desktop,fonts,gpu` |
| التحقق من المدخلات بلا واجهة | `cargo add turevia --features validation` |
| نموذج بلا واجهة | `cargo add turevia --features form` |
| البحث والتصفية والترتيب بلا واجهة | `cargo add turevia --features data` |
| اللغة والأرقام والتواريخ | `cargo add turevia --features locale` |

- يجب أن يستخدم مشروع الويب Leptos 0.8، ومشروع سطح المكتب Iced 0.14.
- على الويب، ضع كل المكوّنات داخل `ThemeRoot` وأضف نص `style` إلى الصفحة.
- لاستخدام الخط الجاهز على الويب فعّل أيضًا الميزة `fonts`؛ تشرح صفحة [مكوّنات الويب](web.md) كيفية تقديم ملفاته.

## ما بعد ذلك

- وضع نصوصك في ملف ترجمة: [اللغة والأرقام والتواريخ](locale.md#النصوص-والترجمات)
- اختيار الألوان والسمة: [المظهر](appearance.md)
- بناء نموذج تسجيل: [النموذج](form.md)
- عرض السجلات في جدول: [البيانات](data.md)

</div>
