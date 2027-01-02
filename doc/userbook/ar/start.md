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
<!-- تتّسع الصفحة لشاشة الهاتف أيضًا. -->
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Shop</title>
<!-- يبني Trunk برنامج Rust ويضيفه إلى الصفحة من هنا. -->
<link data-trunk rel="rust" data-wasm-opt="0" data-no-demangle>
<!-- يزيل هامش المتصفح. -->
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
// يرسم Leptos الصفحة ويحدّثها عند التغيير.
use leptos::mount::mount_to_body;
use leptos::prelude::*;
// Turevia: الكلمات الجاهزة وصفوف القائمة والسمة ومكوّنات الويب.
use turevia::messages::Words;
use turevia::shell::NavItem;
use turevia::theme::{ButtonKind, Icon, Look, Theme};
use turevia::web::{AppFrame, Button, Card, PageHeader, ThemeRoot, style, text, use_locale};

// يرسم الصفحة عند بدء البرنامج.
fn main() {
    mount_to_body(App);
}

// المكوّن الخارجي: يعطي السمة والمظهر واللغة للصفحة كلها.
#[component]
fn App() -> impl IntoView {
    // المظهر الفاتح أو الداكن؛ تتبع القيمة `System` إعداد الحاسوب.
    let look = RwSignal::new(Look::System);
    view! {
        // ألوان المكوّنات ومقاساتها.
        <style inner_html=style(&Theme::ALL)></style>
        // توضع كل المكوّنات داخل هذا.
        <ThemeRoot theme=Theme::TUREVIA look>
            <Shop />
        </ThemeRoot>
    }
}

// التطبيق نفسه: القائمة والعنوان والصفحة.
#[component]
fn Shop() -> impl IntoView {
    let locale = use_locale();
    // الاسم المختصر للصفحة المفتوحة. تتحدّث الشاشة تلقائيًا عند تغيّره.
    let page = RwSignal::new("notes".to_owned());
    // صفوف القائمة. تتغيّر أسماؤها مع اللغة.
    let items = Signal::derive(move || {
        // الكلمات الجاهزة باللغة المختارة.
        let words = Words::of(&locale.get());
        vec![
            // الاسم المختصر للصفحة أولًا، ثم النص الظاهر في القائمة.
            NavItem::new("notes", words.notes),
            // لإضافة صفحة جديدة أضف صفًا آخر هنا.
            NavItem::new("settings", words.settings),
        ]
    });
    // عنوان الصفحة المفتوحة.
    let title = Signal::derive(move || {
        let words = Words::of(&locale.get());
        // يختار العنوان حسب الاسم المختصر للصفحة المفتوحة.
        let title = if page.get() == "settings" { words.settings } else { words.notes };
        title.to_owned()
    });
    // عدد مرات الضغط على الزر.
    let count = RwSignal::new(0);
    view! {
        // يرسم الشريط العلوي والقائمة ومكان الصفحة.
        <AppFrame
            name="Shop"
            items
            icon=|id: String| if id == "settings" { Icon::Settings } else { Icon::Note }
            // الصف الظاهر محددًا في القائمة.
            current=page
            // يعمل عند اختيار صف من القائمة.
            on_go=move |id| page.set(id)
        >
            // يبدأ محتوى الصفحة من هنا.
            <PageHeader title />
            <Card>
                <p>{count}</p>
                <Button
                    // نص الزر؛ يتغيّر هو أيضًا مع اللغة.
                    label=text(|w: &Words| w.save)
                    // يظهر ملوّنًا لأنه الإجراء الرئيسي في الشاشة.
                    kind=ButtonKind::Primary
                    icon=Icon::Save
                    // يعمل عند الضغط على الزر.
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
// يفتح Iced النافذة ويرسم الشاشة.
use iced::window::{self, Id};
use iced::{Element, Subscription, Task};
// Turevia: مكوّنات سطح المكتب والخطوط والكلمات الجاهزة وصفوف القائمة والسمة.
use turevia::desktop::{self, AppFrame, Button, Reader, Ui};
use turevia::fonts;
use turevia::messages::Words;
use turevia::shell::NavItem;
use turevia::theme::{ButtonKind, Icon, Theme};

// الاسم في النافذة والشريط العلوي.
const NAME: &str = "Shop";

// يُعدّ التطبيق ويشغّله: يستدعي Iced الدوال الأربع أدناه عند الحاجة.
fn main() -> iced::Result {
    // بالترتيب: البداية ومعالجة الأحداث والرسم.
    let mut app = iced::daemon(App::open, App::update, App::view)
        .title(|_: &App, _| NAME.to_owned())
        // يعطي ألوان السمة للنافذة أيضًا.
        .theme(|_: &App, _| ui().iced())
        .subscription(App::listen);
    // يحمّل الخطوط الجاهزة.
    for family in fonts::ALL {
        app = app.font(family.regular).font(family.semibold);
    }
    app.run()
}

// السمة والمظهر. للمظهر الداكن اكتب `true` بدل `false`. تأتي اللغة من الحاسوب.
fn ui() -> Ui {
    Ui::new(Theme::TUREVIA, false)
}

// ما يحتفظ به التطبيق.
struct App {
    // الاتصال بقارئ الشاشة.
    reader: Reader,
    // الاسم المختصر للصفحة المفتوحة.
    page: String,
    // عدد مرات الضغط على الزر.
    count: u32,
}

// الأحداث التي قد تقع في التطبيق. يصل كل حدث إلى الدالة `update`.
#[derive(Debug, Clone)]
enum Message {
    // فُتحت النافذة.
    Opened(Id),
    // طلب قارئ الشاشة شيئًا.
    Reader,
    // ضُغط مفتاح Tab؛ تكون القيمة `true` إذا كان Shift مضغوطًا أيضًا.
    Tab(bool),
    // أُغلقت النافذة.
    Closed,
    // اختيرت صفحة من القائمة.
    Go(String),
    // ضُغط زر «حفظ».
    Save,
}

impl App {
    // البداية: تفتح النافذة وتعطي القيم الأولى.
    fn open() -> (Self, Task<Message>) {
        // مهمة فتح النافذة؛ ينفّذها Iced عند بدء البرنامج.
        let (_, open) = window::open(window::Settings {
            // تبقى النافذة مخفية حتى يتصل قارئ الشاشة.
            visible: false,
            // تبقى الإعدادات الأخرى مثل الحجم على قيمها المعتادة.
            ..window::Settings::default()
        });
        // القيم الأولى: صفحة «الملاحظات» مفتوحة والرقم صفر.
        let app = Self {
            reader: Reader::default(),
            page: "notes".to_owned(),
            count: 0,
        };
        // يصل `Message::Opened` عند فتح النافذة.
        (app, open.map(Message::Opened))
    }

    // تعالج ما حدث وتغيّر القيم، ثم تُرسم الشاشة من جديد.
    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            // تصل قارئ الشاشة أولًا ثم تُظهر النافذة.
            Message::Opened(id) => {
                let show = window::set_mode(id, window::Mode::Windowed);
                // تحفظ `chain` الترتيب: لا تظهر النافذة قبل اكتمال الاتصال.
                return self.reader.attach(id).chain(show);
            }
            // تنتقل بلوحة المفاتيح إلى المكوّن التالي أو السابق.
            Message::Tab(back) => return desktop::tab(back),
            // تنهي البرنامج عند إغلاق النافذة.
            Message::Closed => return iced::exit(),
            // تفتح الصفحة المختارة من القائمة.
            Message::Go(page) => self.page = page,
            // تزيد الرقم واحدًا عند الضغط على الزر.
            Message::Save => self.count += 1,
            // لا شيء مطلوب؛ يُجاب الطلب عند إعادة رسم الشاشة.
            Message::Reader => {}
        }
        // لا عمل آخر بعد ذلك.
        Task::none()
    }

    // الأحداث التي يتابعها التطبيق؛ يذهب كل منها إلى الدالة `update`.
    fn listen(&self) -> Subscription<Message> {
        Subscription::batch([
            // مفتاح Tab: للتنقل بين المكوّنات بلوحة المفاتيح.
            desktop::tabs().map(Message::Tab),
            // تصل طلبات قارئ الشاشة من هنا.
            self.reader.requests().map(|()| Message::Reader),
            // إغلاق النافذة: لإنهاء البرنامج.
            window::close_events().map(|_| Message::Closed),
        ])
    }

    // ترسم الشاشة بحسب القيم الحالية.
    fn view(&self, _window: Id) -> Element<'_, Message> {
        // تأخذ كل المكوّنات السمة واللغة من هنا.
        let ui = ui();
        // الكلمات الجاهزة بلغة الواجهة.
        let words = Words::of(&ui.locale);
        // صفوف القائمة وأيقوناتها.
        let items = vec![
            // الاسم المختصر للصفحة أولًا، ثم النص الظاهر في القائمة.
            NavItem::new("notes", words.notes),
            // لإضافة صفحة جديدة أضف صفًا آخر هنا.
            NavItem::new("settings", words.settings),
        ];
        // يختار أيقونة كل صف حسب اسمه المختصر.
        let icon = |id: &str| if id == "settings" { Icon::Settings } else { Icon::Note };
        // زر يرسل `Message::Save` عند الضغط عليه.
        let save = Button::new(&ui, words.save)
            // يظهر ملوّنًا لأنه الإجراء الرئيسي في الشاشة.
            .kind(ButtonKind::Primary)
            .icon(Icon::Save)
            // من دون هذا السطر لا يمكن الضغط على الزر.
            .on_press(Message::Save);
        // محتوى الصفحة: الرقم والزر داخل بطاقة.
        let page = ui.card(ui.column(vec![ui.text(self.count.to_string()).into(), save.into()]));
        // الشريط العلوي والقائمة والصفحة معًا.
        let frame = AppFrame::new(&ui, NAME, items, &self.page, icon, Message::Go, page);
        // تعطي الشاشة للنافذة ولقارئ الشاشة. القيمة `1.0` هي نسبة التكبير.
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
# إعدادات شيفرة Kotlin التي ستُنتج.
[bindings.kotlin]
# اجعله مطابقًا لاسم حزمة تطبيق Android.
package_name = "com.example.shop"
android = true
generate_immutable_records = true
kotlin_target_version = "2.0"

# إعدادات شيفرة Swift التي ستُنتج.
[bindings.swift]
module_name = "ShopCore"
ffi_module_name = "ShopCoreFFI"
generate_immutable_records = true
```

ضع هذا مكان محتوى الملف `src/lib.rs`:

```rust,ignore
use std::collections::HashMap;

use turevia_mobile::{Language, texts};

// يفتح دوال Rust أمام Kotlin وSwift.
uniffi::setup_scaffolding!();

// نصوص تطبيقك. لإضافة نص جديد اكتب اسمه هنا وفي ملفات الترجمة الثلاثة.
turevia::locale::texts! {
    // كل اسم هو سطر في ملف الترجمة.
    pub struct ShopTexts { basket }
    "en" = "texts/en.ftl",
    "tr" = "texts/tr.ftl",
    "ar" = "texts/ar.ftl",
}

// تأخذ الشاشة النصوص باللغة المختارة من هذه الدالة.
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
    // اسم حزمة Rust والسمات المستخدمة.
    Phone::new("shop-mobile", &Theme::ALL)
        // يحوّل النصوص إلى النوع `ShopTexts` المستخدم في Kotlin وSwift.
        .texts::<ShopTexts>("com.example.shop", "ShopTexts")
        // يجهّز ملفات Android أو iPhone.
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
# مكان الملفات التي ينتجها أمر التجهيز.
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
// الأماكن التي تُنزَّل منها المكتبات.
dependencyResolutionManagement {
    repositories {
        google()
        mavenCentral()
    }
}
rootProject.name = "shop"

// تأتي مكوّنات Turevia لنظام Android من المستودع الذي نزّلته.
include(":turevia")
project(":turevia").projectDir = file("../turevia/src/android")
```

`build.gradle.kts`:

```text
buildscript {
    // يجب أن يكون إصدار Kotlin مطابقًا لإضافة Compose أدناه.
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
        // معرّف التطبيق على الهاتف؛ غيّره إلى اسمك.
        applicationId = "com.example.shop"
        // Android 11 وما بعده.
        minSdk = 30
        targetSdk = 36
        // زِده مع كل إصدار جديد.
        versionCode = 1
        versionName = "0.1.0"
    }
    // تُرسم الشاشات باستخدام Compose.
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
    <!-- القيمة `android:label` هي الاسم الظاهر تحت الأيقونة على الهاتف. -->
    <application
        android:label="Shop"
        android:supportsRtl="true"
        android:theme="@android:style/Theme.Material.Light.NoActionBar">
        <activity
            android:name=".MainActivity"
            android:exported="true">
            <!-- يضع التطبيق في قائمة تطبيقات الهاتف. -->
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

// الشاشة التي تعمل عند فتح التطبيق.
class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // يستخدم التطبيق الشاشة كاملة.
        enableEdgeToEdge()
        // يعطي `Turevia` السمة والمظهر واللغة للشاشة كلها.
        setContent { Turevia { Shop() } }
    }
}

// صفحة التطبيق.
@Composable
fun Shop() {
    val language = Turevia.language
    // نصوصك باللغة المختارة.
    val texts = remember(language) { ShopTexts(shopTexts(language)) }
    // تتحدّث الشاشة تلقائيًا عند تغيّر هذه القيمة.
    var count by remember { mutableIntStateOf(0) }
    // يبقى بعيدًا عن النتوء والشريط السفلي ويترك هامشًا.
    Column(Modifier.safeDrawingPadding().padding(16.dp)) {
        Text(texts.basket, style = MaterialTheme.typography.titleLarge)
        TureviaCard {
            Text(count.toString())
            TureviaButton(
                // كلمة جاهزة تأتي ترجمتها تلقائيًا.
                Turevia.words.save,
                // يظهر ملوّنًا لأنه الإجراء الرئيسي في الشاشة.
                kind = TureviaButtonKind.Primary,
                icon = TureviaIcon.Save,
                // يعمل عند الضغط على الزر.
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

// الجزء الذي يعمل عند فتح التطبيق.
@main
struct ShopApp: App {
    var body: some Scene {
        // يعطي `TureviaRoot` السمة والمظهر واللغة للشاشة كلها.
        WindowGroup { TureviaRoot { Shop() } }
    }
}

// صفحة التطبيق.
struct Shop: View {
    // تأتي السمة المختارة واللغة والكلمات الجاهزة من هنا.
    @Environment(\.turevia) private var turevia
    // تتحدّث الشاشة تلقائيًا عند تغيّر هذه القيمة.
    @State private var count = 0

    var body: some View {
        // نصوصك باللغة المختارة.
        let texts = ShopTexts(shopTexts(language: turevia.language))
        VStack(alignment: .leading) {
            Text(texts.basket).font(turevia.font(TureviaSize.title, strong: true))
            TureviaCard {
                Text(String(count))
                // نصه كلمة جاهزة؛ ويزداد الرقم عند الضغط عليه.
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
