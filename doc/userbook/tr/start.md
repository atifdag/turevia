# Sıfırdan başlamak

Bu sayfa boş bir klasörden başlar ve çalışan bir uygulamayla biter. Her bölüm tek başına yeter; yalnız ihtiyacınız olanı izleyin:

- [Web sayfası](#web-sayfası)
- [Masaüstü uygulaması](#masaüstü-uygulaması)
- [Telefon uygulaması](#telefon-uygulaması)
- [Var olan projeye eklemek](#var-olan-projeye-eklemek)

Kurmadan denemek isterseniz [canlı örneği](https://atifdag.github.io/turevia/) tarayıcıda açın.

## Gerekenler

- **Rust:** [rustup](https://rustup.rs) ile kurulur. Kuruluysa `rustup update stable` komutuyla güncelleyin.
- **Uçbirim ve kod düzenleyicisi.**
- Telefon uygulaması için gereken öteki araçlar o bölümde yazar.

Örneklerde uygulamanın adı `Shop`'tur. Arayüz bilgisayarın veya telefonun dilinde açılır: Türkçe, İngilizce veya Arapça.

## Web sayfası

Sonunda menüsü, üst çubuğu ve sayfası olan bir web uygulamanız olur.

### 1. Araçları kurun

Rust'a tarayıcı hedefini ekleyin:

```sh
rustup target add wasm32-unknown-unknown
```

Sayfayı derleyip sunan Trunk'ı kurun:

```sh
cargo install trunk --locked
```

### 2. Projeyi kurun

```sh
cargo new shop-web
```

```sh
cd shop-web
```

### 3. Paketleri ekleyin

```sh
cargo add leptos@0.8 --features csr
```

```sh
cargo add turevia --features web
```

### 4. Dosyaları yazın

Projenin ana klasöründe `index.html` dosyasını oluşturun:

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

Aynı yerde `Trunk.toml` dosyasını oluşturun. Bu ayar Safari'nin programı iki kez indirmesini önler:

```toml
[build]
pattern_preload = ""
```

`src/main.rs` dosyasının içini bununla değiştirin:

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

### 5. Çalıştırın

```sh
trunk serve --open
```

Tarayıcıda solda “Notlar” ve “Ayarlar” satırları olan bir menü, üstte bir çubuk, ortada bir kart görürsünüz. “Kaydet” düğmesine basınca sayı artar. Dosyayı kaydettiğinizde sayfa kendiliğinden yenilenir.

Yayımlanacak dosyaları `dist` klasörüne şu komut yazar:

```sh
trunk build --release
```

- Yeni sayfa eklemek için `items` listesine bir `NavItem` ekleyin ve `page` değerine göre başka bir görünüm çizin.
- Ayrıntı paneli, dil menüsü ve giriş ekranı için [Uygulama çerçevesi](shell.md), öteki parçalar için [Web parçaları](web.md) sayfasına bakın.

## Masaüstü uygulaması

Aynı düzen Windows, macOS ve Linux penceresinde açılır.

### 1. Projeyi kurun

```sh
cargo new shop-desktop
```

```sh
cd shop-desktop
```

### 2. Paketleri ekleyin

```sh
cargo add iced@0.14 --no-default-features --features thread-pool
```

```sh
cargo add turevia --features desktop,fonts,gpu
```

### 3. Kodu yazın

`src/main.rs` dosyasının içini bununla değiştirin:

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

### 4. Çalıştırın

```sh
cargo run
```

İlk derleme birkaç dakika sürebilir. Sonra menüsü, üst çubuğu ve kartı olan bir pencere açılır. “Kaydet” düğmesine basınca sayı artar.

Dağıtılacak programı `target/release` klasörüne şu komut yazar:

```sh
cargo build --release
```

- Programı çalışacağı sistemde derleyin: Windows programını Windows'ta, macOS programını Mac'te, Linux programını Linux'ta.
- `Reader` ekran okuyucuyu bağlar. Pencere bu yüzden gizli açılır ve bağlantı kurulunca görünür.
- Öteki parçalar için [Masaüstü parçaları](desktop.md) sayfasına bakın.

## Telefon uygulaması

Telefonda ekranı Kotlin veya Swift çizer. Diller, çeviriler ve kurallar küçük bir Rust paketinde durur; Android ve iPhone aynı paketi kullanır. Telefon parçaları crates.io'da değil, depodadır.

İşin sonunda klasörler şöyle durur:

```text
turevia/        indirdiğiniz depo
shop-mobile/    Rust paketi
shop-android/   Android projesi
Shop/           Xcode projesi
```

### 1. Depoyu indirin

```sh
git clone https://github.com/atifdag/turevia
```

### 2. Rust paketini kurun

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

### 3. Çevirileri ve kodu yazın

`texts` klasörünü açın ve her dil için bir dosya yazın:

```text
texts/tr.ftl    basket = Sepet
texts/en.ftl    basket = Basket
texts/ar.ftl    basket = السلة
```

`Cargo.toml` dosyasının yanına `uniffi.toml` dosyasını koyun:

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

`src/lib.rs` dosyasının içini bununla değiştirin:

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

Telefona gidecek dosyaları hazırlayan programı `examples/phone.rs` dosyasına yazın:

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

### 4. Android uygulamasını kurun

Android SDK, NDK, JDK ve Gradle gerekir. `ANDROID_HOME` değişkeni SDK klasörünü göstermelidir. SDK'nın gereken bölümlerini kurun:

```sh
sdkmanager "platforms;android-37.2" "build-tools;37.0.0" "ndk;30.0.16248370"
```

Rust'a Android hedeflerini ekleyin:

```sh
rustup target add aarch64-linux-android x86_64-linux-android
```

`shop-mobile` klasöründeyken Android dosyalarını hazırlayın:

```sh
cargo run --example phone -- android
```

`shop-mobile` klasörünün yanında `shop-android` klasörünü açın ve içine beş dosya yazın.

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

Telefonu bağlayın veya sanal telefonu açın, sonra `shop-android` klasöründe uygulamayı yükleyin:

```sh
gradle installDebug
```

Telefonda `Shop` uygulamasını açın. Başlığı, kartı ve “Kaydet” düğmesi olan bir ekran görürsünüz. İsterseniz `shop-android` klasörünü Android Studio ile açıp oradan da çalıştırabilirsiniz.

### 5. iPhone uygulamasını kurun

Mac ve Xcode gerekir. Rust'a iPhone hedeflerini ekleyin:

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
```

`shop-mobile` klasöründeyken Swift paketini hazırlayın:

```sh
cargo run --example phone -- ios
```

Sonra Xcode'da:

1. “File”, “New”, “Project” yolundan iOS için “App” seçin. Adını `Shop`, arayüzünü SwiftUI yapın ve projeyi `shop-mobile` klasörünün yanına kaydedin.
2. “File”, “Add Package Dependencies”, “Add Local” yolundan `shop-mobile/target/phone/shop-mobile/ios` klasörünü seçin ve `Turevia` kitaplığını uygulamaya ekleyin.
3. `ContentView.swift` dosyasını silin, `ShopApp.swift` dosyasının içini bununla değiştirin:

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

4. Bir sanal iPhone seçip çalıştırın.

Rust kodunu veya çevirileri değiştirince `cargo run --example phone` komutunu yeniden çalıştırın. Öteki parçalar için [Android parçaları](android.md) ve [iPhone parçaları](ios.md) sayfalarına bakın.

## Var olan projeye eklemek

Projenizin klasöründe yalnız gereken özelliği ekleyin:

| İhtiyacınız | Komut |
| --- | --- |
| Web parçaları | `cargo add turevia --features web` |
| Masaüstü parçaları | `cargo add turevia --features desktop,fonts,gpu` |
| Arayüzsüz doğrulama | `cargo add turevia --features validation` |
| Arayüzsüz form | `cargo add turevia --features form` |
| Arayüzsüz arama, süzme ve sıralama | `cargo add turevia --features data` |
| Dil, sayı ve tarih | `cargo add turevia --features locale` |

- Web projeniz Leptos 0.8, masaüstü projeniz Iced 0.14 kullanmalıdır.
- Web'de bütün parçaları `ThemeRoot` içine alın ve sayfaya `style` metnini ekleyin.
- Hazır yazı tipi için web'de `fonts` özelliğini de açın; dosyaların nasıl sunulacağı [Web parçaları](web.md) sayfasındadır.

## Bundan sonra

- Kendi yazılarınızı çeviri dosyasına koymak: [Dil, sayı ve tarih](locale.md#yazılar-ve-çeviriler)
- Renkleri ve temayı seçmek: [Görünüm](appearance.md)
- Kayıt formu kurmak: [Form](form.md)
- Kayıtları tabloda göstermek: [Veri](data.md)
