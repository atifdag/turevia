# Android parçaları

Android parçaları Jetpack Compose ile yazılmıştır; Android 11 ve üstünde çalışır. Dil, çeviri ve sayı yazımı Rust'ta kalır, Kotlin onları hazır işlevlerle kullanır.

Bilgisayarda Rust, Android SDK, NDK, JDK ve Gradle bulunmalıdır. `ANDROID_HOME` değişkeni SDK klasörünü gösterir. Rust'a iki hedef ekleyin: gerçek telefon ve sanal telefon.

```sh
rustup target add aarch64-linux-android x86_64-linux-android
git clone https://github.com/atifdag/turevia
```

Aşağıdaki örnekte `turevia`, `shop-mobile` (Rust bölümü) ve `shop-android` (Android projesi) klasörleri yan yana durur.

## Rust bölümü

Küçük bir Rust paketi kurun. Çeviri dosyalarınız bu pakettedir.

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

// Rust işlevlerini Kotlin ve Swift'e açar.
uniffi::setup_scaffolding!();

// Uygulamanızın yazıları. Yeni yazı için adını buraya ve üç çeviri dosyasına ekleyin.
turevia::locale::texts! {
    // Her ad, çeviri dosyasındaki bir satırdır.
    pub struct ShopTexts { basket, price, tax_included, items }
    "en" = "texts/en.ftl",
    "tr" = "texts/tr.ftl",
    "ar" = "texts/ar.ftl",
}

// Ekran, yazıları seçili dilde bu işlevden alır.
#[uniffi::export]
pub fn shop_texts(language: &Language) -> HashMap<String, String> {
    texts::<ShopTexts>(language)
}
```

Üretilen Kotlin kodunu ve kitaplığı bu program hazırlar:

```rust,ignore
// examples/phone.rs
use shop_mobile::ShopTexts;
use turevia_phone::Phone;
use turevia_theme::Theme;

fn main() -> std::process::ExitCode {
    // Rust paketinin adı ve kullanılacak temalar.
    Phone::new("shop-mobile", &Theme::ALL)
        // Yazıları Kotlin ve Swift'te kullanılacak `ShopTexts` türüne çevirir.
        .texts::<ShopTexts>("com.example.shop", "ShopTexts")
        // Android veya iPhone dosyalarını hazırlar.
        .run()
}
```

```sh
cargo run --example phone -- android
```

Rust kodunu, temaları veya çeviri dosyalarını değiştirince bu komutu yeniden çalıştırın. Denerken yalnız sanal telefon için derlemek daha hızlıdır: komutun sonuna `x86_64`, Apple işlemcili Mac'te `arm64-v8a` ekleyin.

- Kendi temanızı `Theme::ALL` yerine verdiğiniz listeye ekleyin. İlk tema, seçim yapılmamışsa kullanılır. Yazısı zemininden ayırt edilmeyen tema komutu durdurur ve rengin adını söyler.
- Hazır yazı tipleri kendiliğinden gelir. Kendi yazı tipinizi uygulamanın `assets/fonts` klasörüne koyun: temada adı `My Font` ise dosyalar `MyFont-Regular.ttf` ve `MyFont-SemiBold.ttf` olur.

## Android projesi

Üretilen dosyaların yerini ve parçaların klasörünü projeye tanıtın:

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

Ekranı `Turevia` ile sarın:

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

// Uygulama açılınca çalışan ekran.
class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // Uygulama ekranın tamamını kullanır.
        enableEdgeToEdge()
        // Bütün ekrana temayı, görünümü ve dili verir.
        setContent { Turevia { Basket() } }
    }
}

// Sepet sayfası.
@Composable
fun Basket() {
    val language = Turevia.language
    // Kendi yazılarınız, seçili dilde.
    val texts = remember(language) { ShopTexts(shopTexts(language)) }
    // Kayıt sürerken doğru olur. Değişince ekran kendiliğinden yenilenir.
    var saving by remember { mutableStateOf(false) }
    // Çentiğin ve alt çubuğun altında kalmaz.
    Column(Modifier.safeDrawingPadding()) {
        Text(texts.basket, style = MaterialTheme.typography.titleLarge)
        TureviaCard {
            // Yazıdaki `count` yerine sayıyı koyar; tekil ve çoğul biçimi dil seçer.
            Text(fillText(texts.items, language, mapOf("count" to TextValue.Number(3))))
            TureviaButton(
                Turevia.words.save,
                // Ekrandaki asıl iş olduğu için renkli görünür.
                kind = TureviaButtonKind.Primary,
                icon = TureviaIcon.Save,
                // Doğruyken düğme dönen simge gösterir ve yeniden basılamaz.
                busy = saving,
            ) { saving = true }
        }
    }
}
```

- `Turevia` temayı, görünümü ve dili alır. Vermezseniz ilk tema, telefonun açık veya koyu seçimi ve telefonun dili kullanılır; o dil hazır değilse İngilizce gelir. Kullanıcının seçtiği dili `chooseLanguage("ar")` ile verin.
- `Turevia.words` hazır sözleri ekranın dilinde verir. Çeviri dosyanızdaki her yazı `ShopTexts` içinde bir alandır: `select_all` anahtarı `selectAll` olur.
- `formatNumber` sayıyı dilin yazımıyla yazar.
- Material parçaları da aynı renkleri ve yazı tipini alır. Renk gerekiyorsa `Turevia.colors` kullanın.

Hazır sözü Rust'ta `Words::replace` ile değiştiriyor veya `Locale::offer` ile dil ekliyorsanız, bunu yapan bir Rust işlevini `#[uniffi::export]` ile açın ve `setContent` çağrısından önce çalıştırın.

## Düğme ve seçenek

```kotlin
package com.example.shop

import androidx.compose.foundation.layout.Row
import androidx.compose.runtime.Composable
import io.github.atifdag.turevia.Turevia
import io.github.atifdag.turevia.TureviaIcon
import io.github.atifdag.turevia.TureviaIconButton
import io.github.atifdag.turevia.TureviaLook
import io.github.atifdag.turevia.TureviaSegments

// `look` seçili görünümdür; `onLook` yeni seçimi bildirir.
@Composable
fun Tools(look: TureviaLook, onLook: (TureviaLook) -> Unit, onDelete: () -> Unit) {
    val words = Turevia.words
    // Seçeneklerin yazıları: Sistem, Açık, Koyu.
    val names = listOf(words.system, words.light, words.dark)
    Row {
        // Yan yana duran seçenekler; biri hep seçilidir.
        TureviaSegments(words.look, TureviaLook.entries.zip(names), look, onSelect = onLook)
        // Yalnız simgesi görünen düğme; yazısını ekran okuyucu okur.
        TureviaIconButton(TureviaIcon.Delete, words.delete, onClick = onDelete)
    }
}
```

| Tür | Kullanımı |
| --- | --- |
| `Primary` | Ekrandaki asıl iş. Bir ekranda bir tane olsun. |
| `Secondary` | İkinci iş; tür yazılmazsa bu kullanılır. |
| `Quiet` | “Vazgeç” ve “Ayrıntılar” gibi geri planda kalan iş. |
| `Danger` | Silme gibi geri dönüşü zor iş. |

- `busy` iş sürerken doğru olsun: düğme basışı yok sayar, dönen simge gösterir ve ekran okuyucuya beklediğini bildirir.
- `tip`, basılı tutunca görünen ve ekran okuyucuda okunan ek açıklamadır. Bilinmesi şart olan bilgiyi yalnız ipucuna yazmayın.
- `TureviaSegments` seçeneklerinden biri hep seçilidir. Sığmayan seçenek alt satıra geçer.

## Form

Alanları ve kuralları Rust'ta [form](form.md) belirler, ekranı Kotlin çizer. `turevia` bağımlılığına `form` özelliğini, çeviri dosyanıza `birthday`, `city`, `ankara` ve `izmir` yazılarını ekleyin; e-posta etiketi hazır sözlerden gelir. Rust bölümüne formu kuran bir işlev yazın:

```rust,ignore
// src/lib.rs
use std::sync::Arc;

use turevia::form::{Field, Form};
use turevia_mobile::PhoneForm;

// Formun dili, alanları ve kuralları. Ekran bunları buradan alır.
#[uniffi::export]
pub fn join_form(language: &Language) -> Arc<PhoneForm> {
    Arc::new(PhoneForm::new(Form::new(language.locale(), [
        // Zorunlu e-posta alanı.
        Field::email("email").required(),
        // İsteğe bağlı tarih alanı.
        Field::date("birthday", Default::default()),
        // Listeden seçilen, zorunlu alan.
        Field::choice("city").required(),
    ])))
}
```

Ekranda `TureviaField` alanın türüne uyan kutuyu çizer; etiketi, açıklamayı ve hatayı ona bağlar:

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

// `onSave`, yazılanları alır ve bitince sonucu bildirir.
@Composable
fun Join(texts: ShopTexts, onSave: (Map<String, FieldValue>, (Boolean) -> Unit) -> Unit) {
    // Rust'taki işlevle bir kez kurulur; dil değişince yazıları da değişir.
    val form = rememberTureviaForm(::joinForm)
    // Seçenekler: önce saklanan değer, sonra görünen yazı.
    val cities = listOf("ankara" to texts.ankara, "izmir" to texts.izmir)
    // Yalnız bütün alanlar doğruysa kaydeder. Sonucu `finish` ile bildirirsiniz.
    TureviaFormView(form, onSave = { onSave(form.core.values(), form::finish) }) {
        // Geniş ekranda alanlar yan yana gelir.
        TureviaFields {
            // Kutunun türünü ve hatasını alanın kendisi belirler.
            TureviaField("email", Turevia.words.email)
            TureviaField("birthday", texts.birthday)
            // Seçenekler yazarak aranır.
            TureviaField("city", texts.city, options = cities, widget = TureviaWidget.Search)
        }
        // Formu gönderen düğme; gönderme sürerken bekler.
        TureviaSubmit(Turevia.words.save)
    }
}
```

- `rememberTureviaForm` formu bir kez kurar; ekran döndürülünce ve dil değişince yazılanlar kalır.
- `onSave` yalnız bütün alanlar doğruysa çalışır. Kayıt sürerken form kilitlidir; bitince `form.finish(true)`, kayıt başarısızsa `form.finish(false)` çağırın.
- Hata varsa ekran ilk hatalı alana kayar ve odak oraya geçer.
- `help` kutunun altındaki açıklama, `unit` yanındaki birimdir. `autofill`, telefonda kayıtlı bilgiden neyin önerileceğini seçer.
- `TureviaFields` alanları genişliğe göre bir ile dört sütuna dizer. Bütün satırı kaplayacak alanı `wide = true` ile seçin.
- Klavye kutuyu örtmesin diye formu kaydırılan bir sütuna koyup sütuna `imePadding` verin.
- Sunucunun kabul etmediği alana hatayı Rust'ta yazın: `form.with(|form| form.reject("email", kod))`. Bu işlevi Kotlin'de `form.change` içinde çağırın; ekran böyle yenilenir. Kendi hata kodlarınızın cümlesini `PhoneForm::explain` ile verin.

Seçim alanının görünüşünü [`widget`](form.md#seçimler-ve-dosyalar) belirler; telefonda adları `TureviaWidget.Radios`, `Search`, `Transfer` ve `Switch` olur.

### Dosyalar ve adımlar

- Dosya düğmesi telefonun dosya penceresini açar; uygulamanız izin istemez. Listeye giren dosyaların numarası ve yeri `onFiles` ile, yeniden denenecek dosyanın numarası `onRetry` ile gelir.
- İlerlemeyi `form.change { setFile("papers", id, Sending.Going(40)) }` ile bildirin; bitince `Sending.Done`, olmazsa `Sending.Failed` verin.
- Adımlı formda `TureviaFields` içine yalnız o adımın alanlarını yazın; bulunulan adım `form.step` değeridir. Adımların adlarını `TureviaSteps` ile gösterin. `TureviaSubmit` son adıma kadar “İleri” yazar ve sonraki adıma geçer. `TureviaBack` ilk adımda görünmez.
- `TureviaDetails`, etiketleri ve değerleri okunur biçimde sıralar.

Kutuları form olmadan da kullanabilirsiniz: `TureviaTextBox`, `TureviaPasswordBox`, `TureviaLongText`, `TureviaCheckbox`, `TureviaRadios`, `TureviaChecks`, `TureviaSelect`, `TureviaSearchSelect`, `TureviaSearchChecks`, `TureviaTransfer`, `TureviaDateBox`, `TureviaRange`, `TureviaColorBox` ve `TureviaFilePicker`. Etiketi, açıklamayı ve hatayı `TureviaNaming` ile verin.

## Geri bildirim

Biten işi bildirimle, sonucu ağır işi onay penceresiyle, süren sorunu uyarı şeridiyle gösterin.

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
    // Ekranda beliren bildirimler.
    val notices = Turevia.notices
    // Onay penceresinin açık olup olmadığı.
    var asking by rememberSaveable { mutableStateOf(false) }
    // Hemen silmez, önce sorar.
    TureviaButton(words.delete) { asking = true }
    if (asking) {
        TureviaConfirm(
            title = texts.basket,
            text = texts.taxIncluded,
            // Onaylayan düğmenin yazısı.
            action = words.delete,
            // Kullanıcı onaylayınca çalışır.
            onConfirm = {
                asking = false
                // Silme işini uygulamanız yapar.
                empty()
                // Bildirimde “Geri al” düğmesi de bulunur.
                notices.show(texts.basket, action = words.undo, onAction = restore)
            },
            // Kullanıcı vazgeçince çalışır.
            onClose = { asking = false },
        )
    }
}
```

- `Turevia.notices` her ekrandan kullanılır. Bildirimin süresi ve sırası kendiliğinden ayarlanır; `TureviaTone.Danger` ile gösterilen hata, kullanıcı kapatana kadar kalır. Ekran döndürülünce bildirimler durur.
- Bildirimler altta durur. `notices.place = NoticePlace.TOP` onları üste alır, `notices.look = NoticeLook.SOFT` yumuşak renkle çizer. `notices.closable = false` çarpıyı kaldırır; kendiliğinden kapanmayan hatada çarpı yine durur.
- `onAction` ekrandan çıkılmışken de çalışır; ekranın değerini değil, uygulamanızın kaydını değiştirin.
- Pencereyi yalnız açıkken çizin. Geri hareketi ve çarpı `onClose` çağırır; dışına dokunmak kapatmaz.
- Başlıkta işi ve kaydı, düğmede işin adını yazın. İş sürerken `busy` verin; pencere kapanmaz ve düğmeye yeniden basılamaz.
- `TureviaConfirmDelete` geri getirilemeyen kaydı silmeden önce sorar; yazıları hazırdır.
- `TureviaDialog` her içeriği öne açılan pencerede gösterir. Düğmeleri `actions` içine yazın; içerik kayınca da görünürler.

| Parça | Ne zaman |
| --- | --- |
| `TureviaAlert` | Sorun sürüyor ve ekranı etkiliyor. Çözüm düğmesini içine koyun. |
| `TureviaProgress` | Uzun iş. Yüzdesini bilmiyorsanız `percent` vermeyin, çizgi hareket eder. |
| `TureviaLoading` | Kısa bekleme. 0,3 saniyeden kısa işte görünmez. |
| `TureviaSkeleton` | Liste ilk kez yükleniyor. |
| `TureviaEmpty` | Gösterilecek kayıt yok. Yapılabilecek işin düğmesini içine koyun. |
| `TureviaBadge` | Kaydın durumu: “Ödendi”, “Taslak”. Etkin kayıtta `active` verin; rozet temanın ana rengiyle dolar. |
| `TureviaCountBadge` | Bir öğenin köşesindeki sayı veya nokta. `label` ile tam adını verin: “3 okunmamış ileti”. |

## Grafik ve özet kartı

[Grafiğin](data.md#grafik-ve-özet-kartı) türünü ve değerlerini Rust'ta verin; telefon çizer. `turevia` bağımlılığına `data` özelliğini, çeviri dosyanıza `last_year` yazısını ekleyin. Rust bölümüne grafiği kuran bir işlev yazın:

```rust,ignore
// src/lib.rs
use turevia::data::{Chart, ChartKind, ColumnKind};
use turevia::locale::Currency;
use turevia_mobile::PhoneChart;

// Grafiği Rust hazırlar, telefon çizer.
#[uniffi::export]
pub fn sales_chart(language: &Language) -> PhoneChart {
    let locale = language.locale();
    // Uygulamanın kendi yazıları, arayüzün dilinde.
    let texts = ShopTexts::of(&locale);
    // Sayılar para olarak yazılır.
    let money = ColumnKind::Money(Currency::LIRA);
    // İki yılı yan yana sütunlarla gösteren grafik.
    let chart = Chart::new(ChartKind::Columns, money, ["2025", "2026"])
        // Her şehrin iki yıldaki satışı, kuruş olarak.
        .with(texts.izmir, [18_400_000, 21_500_000])
        .with(texts.ankara, [14_200_000, 16_900_000]);
    // Sayıları da seçili dilin yazımıyla hazırlar.
    PhoneChart::new(&chart, &locale)
}
```

Grafiği ekranın dili değişince yeniden kurun; sayılar ve paralar o dilde yazılır:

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
    // Grafik yalnız dil değişince yeniden hazırlanır.
    val chart = remember(language) { salesChart(language) }
    // Özet kartı: büyük sayı, değişim ve küçük çizgi.
    TureviaSummary(
        texts.items,
        value = "384",
        // Farkı yüzde olarak hesaplar; azalması iyi olan değerde son ayar doğru olur.
        change = changeBetween(before = 326, now = 384, about = texts.lastYear, lowerIsBetter = false),
        // Küçük çizginin noktaları.
        values = listOf(298, 326, 384),
    )
    // Rust'ta hazırlanan grafiği çizer.
    TureviaCard { TureviaChart(texts.items, chart) }
}
```

- Kullanıcı grafiğe dokununca veya parmağını yana kaydırınca oradaki bütün değerler okunur. Yukarı aşağı kaydırma sayfayı kaydırır.
- Köşedeki düğme aynı değerleri tablo olarak gösterir; renkleri ayırt edemeyen veya çok büyük yazı kullanan kişi oradan okur.
- Ekran okuyucu grafikte ses tuşuyla ilerler ve her yerin değerlerini söyler. Grafiğe verdiğiniz ad ilk o okunur.
- `changeBetween` iki değerin yüzde farkını bulur; önceki değer sıfırsa boş döner ve kart değişimi yazmaz. Azalmasının iyi olduğu değerde `lowerIsBetter` için `true` verin.

## Tablo ve filtre çubuğu

Telefonda tablo liste olur: ilk sütun kaydın başlığıdır, öteki sütunlar adlarıyla altında birer satırdır. Sütunları ve kayıtları [veri sayfasındaki](data.md#tablo) gibi Rust'ta verin. `turevia` bağımlılığında `data` özelliği açık olsun; Rust bölümüne tabloyu kuran ve kaydı silen birer işlev yazın:

```rust,ignore
// src/lib.rs
use std::sync::Arc;

use turevia::data::{Cell, Column, Row, Table};
use turevia::locale::Currency;
use turevia_mobile::PhoneTable;

// Tablonun sütunları, başlıkları ve kayıtları.
#[uniffi::export]
pub fn basket_table(language: &Language) -> Arc<PhoneTable> {
    let name = Column::text("name");
    // `filtered` olan sütun filtre çubuğunda görünür.
    let price = Column::money("price", Currency::LIRA).filtered();
    let table = Table::new([name, price]);
    // Sütunun kısa adını, ekranda görünen başlığa çevirir.
    let table = PhoneTable::new(table, language.locale(), |column, locale| {
        let texts = ShopTexts::of(locale);
        if column == "price" { texts.price } else { texts.basket }
    });
    // Para kuruş olarak verilir: 4_550, 45,50 TL demektir.
    table.fill(vec![Row::new("A-100", [Cell::from("A-100"), Cell::from(4_550)])]);
    Arc::new(table)
}

// Ekrandaki silme düğmesi bu işlevi çağırır.
#[uniffi::export]
pub fn delete_item(table: &PhoneTable, id: &str) {
    // Verilen kayıt dışındakiler kalır.
    table.with(|_, rows| rows.retain(|row| row.id != id));
}
```

Arama, filtreler, sıralama ve sayfalar ekranda hazırdır:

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
    // Rust'taki işlevle bir kez kurulur; dil değişince yazıları da değişir.
    val table = rememberTureviaTable(::basketTable)
    // Silinmesi sorulan kayıt; yoksa pencere kapalıdır.
    var deleting by rememberSaveable { mutableStateOf<String?>(null) }
    // Satırın menüsündeki iş; `danger` onu kırmızı gösterir.
    val delete = TureviaRowAction(Turevia.words.delete, TureviaIcon.Delete, danger = true) { deleting = it }
    // Arama kutusu ve filtreler; tabloyla aynı bilgiyi kullanır.
    TureviaFilterBar(table)
    // Tablonun kendisi; `pickable` satırlara seçme kutusu koyar.
    TureviaTableView(texts.basket, table, actions = listOf(delete), pickable = true)
    // Silinecek kayıt seçildiyse onay penceresi açılır.
    table.state.records.firstOrNull { it.id == deleting }?.let { record ->
        // Başlık, açıklama ve düğmeler hazır gelir.
        TureviaConfirmDelete(
            record.title,
            onDelete = {
                // Kaydı Rust'taki işlevle siler ve ekranı yeniler.
                table.change { deleteItem(this, record.id) }
                deleting = null
            },
            onClose = { deleting = null },
        )
    }
}
```

- `table.state` kayıtların ekranda görünen hâlidir. Kayıtları değiştiren işlevinizi `table.change` içinde çağırın; ekran böyle yenilenir. Seçilenleri `table.core.picked()` verir.
- Seçenek sütununun yazılarını Rust'ta `PhoneTable::options` ile verin; filtre de onları kullanır.
- `actions` kaydın yanına düğme koyar; ikiden çok iş tek düğmenin menüsünde durur. `onOpen` kaydın başlığını düğme yapar. `tools` listenin üstüne “Ekle” gibi bir düğme koyar.
- `draw` bir değeri rozet gibi başka bir parçayla çizmenizi sağlar; `null` döndürdüğünüz değer yazı olarak görünür.
- Kayıtlar sunucudan sayfa sayfa geliyorsa Rust'ta `fill` yerine `from_server` kullanın; ekran sayfaları kendisi ister. Ayrıntısı [Tabloyu ve formu sunucuya bağlamak](records.md#android-ve-iphone) sayfasındadır.
- Kullanıcının seçtiği sütunların sonraki açılışta gelmesi için tabloya ad verin: `rememberTureviaTable("basket", ::basketTable)`. Ayrıntısı [Tercihler ve taslaklar](store.md) sayfasındadır.

## Ağaç ve konum yolu

Ağacın satırlarını Rust'ta [veri sayfasındaki](data.md#ağaç-ve-konum-yolu) gibi kurun. İçeriği sonra gelecek dalı `TreeItem::later` ile verin ve onu dolduran bir işlev yazın:

```rust,ignore
// src/lib.rs
use std::sync::Arc;

use turevia::data::{Tree, TreeItem};
use turevia_mobile::PhoneTree;

// Ağacın ilk durumu.
#[uniffi::export]
pub fn file_tree(_language: &Language) -> Arc<PhoneTree> {
    // İçinde bir dosya olan klasör.
    let year = TreeItem::branch("2026", "2026", [TreeItem::leaf("bill", "bill.pdf")]);
    // İçeriği, kullanıcı açınca yüklenecek klasör.
    let items = vec![year, TreeItem::later("2025", "2025")];
    Arc::new(PhoneTree::new(Tree::default(), items))
}

// Sonradan gelen dosyaları klasöre koyar.
#[uniffi::export]
pub fn fill_folder(tree: &PhoneTree, id: &str, files: Vec<String>) {
    tree.with(|_, items| {
        // Gelen her adı ağaçta bir dosya satırına çevirir.
        let files = files.into_iter().map(|name| TreeItem::leaf(name.as_str(), name.as_str()));
        // Açılan klasörü bulur ve içini doldurur.
        if let Some(folder) = items.iter_mut().find(|item| item.id == id) {
            *folder = TreeItem::branch(id, folder.label.as_str(), files);
        }
    });
}
```

Ekranda `TureviaTreeView` ağacı, `TureviaPath` seçili satırın yerini gösterir:

```kotlin
package com.example.shop

import androidx.compose.runtime.Composable
import androidx.compose.runtime.rememberCoroutineScope
import io.github.atifdag.turevia.TureviaCard
import io.github.atifdag.turevia.TureviaPath
import io.github.atifdag.turevia.TureviaTreeView
import io.github.atifdag.turevia.rememberTureviaTree
import kotlinx.coroutines.launch

// `load`, klasörün dosyalarını getiren kendi işlevinizdir.
@Composable
fun Files(texts: ShopTexts, load: suspend (String) -> List<String>) {
    // Rust'taki işlevle bir kez kurulur; dil değişince yazıları da değişir.
    val tree = rememberTureviaTree(::fileTree)
    // Arkada çalışacak işleri başlatır.
    val scope = rememberCoroutineScope()
    TureviaCard {
        // Seçili satıra giden yol; adlara basılabilir.
        TureviaPath(tree)
        // Ağaç. Süslü ayraçtaki iş, klasör ilk açıldığında çalışır.
        TureviaTreeView(texts.items, tree) { folder ->
            scope.launch {
                // İçeriği getirir; bu sırada ekran donmaz.
                val files = load(folder)
                // Gelen dosyaları Rust'taki işlevle klasöre koyar.
                tree.change { fillFolder(this, folder, files) }
            }
        }
    }
}
```

- Satıra basmak seçer, dalın okuna basmak açar ve kapatır. Seçili satır `lines` içinde `chosen` değeriyle belli olur.
- İçeriği daha yüklenmemiş dal açılınca kısa adı `onLoad` ile gelir ve altında bekleme simgesi döner. İçeriği `tree.change` içinde verin.
- Klasör ve dosya yerine başka simge için `icon` verin.
- Yol sığmayınca ortadaki adımlar menüye girer; ilk ve son adım hep görünür.
- Satırların yazıları dile göre değişiyorsa ekranın dili değişince satırları `PhoneTree::fill` ile yeniden verin; açık dallar ve seçim korunur.

## Hesap tablosu

Telefonda her satır alt alta duran hücreleriyle görünür ve hücreler tek tek düzenlenir. Sütunları ve kayıtları [veri sayfasındaki](data.md#hesap-tablosu) gibi Rust'ta verin; Rust bölümüne tabloyu kuran ve değişiklikleri kaydeden birer işlev yazın:

```rust,ignore
// src/lib.rs
use std::sync::Arc;

use turevia::data::{Cell, Row, Sheet, SheetColumn, SheetKind};
use turevia::locale::Currency;
use turevia::validation::{MoneyRule, TextRule};
use turevia_mobile::PhoneSheet;

// Düzenlenen tablonun sütunları ve kayıtları.
#[uniffi::export]
pub fn stock_sheet(language: &Language) -> Arc<PhoneSheet> {
    // Fiyat sıfırdan küçük olamaz.
    let price = MoneyRule::new(Currency::LIRA).min(0);
    let columns = [
        // Boş bırakılamayan metin sütunu.
        SheetColumn::new("name", SheetKind::Text(TextRule::new())).required(),
        SheetColumn::new("price", SheetKind::Money(price)),
    ];
    // Para kuruş olarak verilir: 4_550, 45,50 TL demektir.
    let rows = [Row::new("A-100", [Cell::from("A-100"), Cell::from(4_550)])];
    // `growing`, sona yeni kayıt için boş bir satır koyar.
    let sheet = Sheet::new(columns, rows).growing();
    // Sütunun kısa adını, ekranda görünen başlığa çevirir.
    let heading = |column: &str, locale: &_| {
        let texts = ShopTexts::of(locale);
        if column == "price" { texts.price } else { texts.basket }
    };
    Arc::new(PhoneSheet::new(sheet, language.locale(), heading))
}

// Kullanıcı kaydedince çalışır.
#[uniffi::export]
pub fn keep_stock(sheet: &PhoneSheet) {
    sheet.with(|sheet| {
        let changes = sheet.changes();
        // Değişikliklerin sayısı. Burada onları sunucuya gönderirsiniz.
        println!("{}", changes.count());
        // Kaydettikten sonra sunucudan gelen kayıtları tabloya verin; değişiklik işaretleri silinir.
        sheet.set_rows([Row::new("A-100", [Cell::from("A-100"), Cell::from(5_000)])]);
    });
}
```

Ekleme, geri alma, vazgeçme ve kaydetme düğmeleri ekranda hazırdır:

```kotlin
package com.example.shop

import androidx.compose.runtime.Composable
import io.github.atifdag.turevia.TureviaSheetView
import io.github.atifdag.turevia.rememberTureviaSheet

@Composable
fun Stock(texts: ShopTexts) {
    // Rust'taki işlevle bir kez kurulur; dil değişince yazıları da değişir.
    val sheet = rememberTureviaSheet(::stockSheet)
    // Düzenlenen tablo. Değere basınca o kutu düzenlenir.
    TureviaSheetView(texts.items, sheet) {
        // Kullanıcı kaydedince değişiklikleri Rust'taki işleve verir.
        sheet.change { keepStock(this) }
    }
}
```

- Değere basınca altta o hücrenin kutusu açılır. Açma kapama hücresi yerinde değişir.
- Değişen hücre renkli zeminde durur ve altında önceki değeri yazar. Silinen satır kaydedilene kadar üstü çizili kalır ve geri alınabilir.
- Kaydet düğmesi `onSave` işlevinizi yalnız bütün hücreler doğruyken çağırır; hata varsa o hücrenin kutusu açılır.
- Eklenen, değişen ve silinen satırları `Sheet::changes` birlikte verir. Kaydettikten sonra kayıtları `Sheet::set_rows` ile yenileyin; kayıt sürerken `busy` verin.
- Seçenek sütununun yazıları `SheetKind::Choice` içindedir. Ekrandan çıkmadan önce kaydedilmemiş değişiklik olup olmadığını `sheet.state.changed` ile sorun.

## Dışa aktarma

`TureviaExport` Excel ve PDF seçeneklerini açan düğmedir. Listenin veya hesap tablosunun `tools` bölümüne koyun:

```kotlin
package com.example.shop

import androidx.compose.runtime.Composable
import io.github.atifdag.turevia.TureviaExport
import io.github.atifdag.turevia.TureviaTableView
import io.github.atifdag.turevia.rememberTureviaTable

@Composable
fun Report(texts: ShopTexts) {
    // Rust'taki işlevle bir kez kurulur; dil değişince yazıları da değişir.
    val table = rememberTureviaTable(::basketTable)
    TureviaTableView(
        texts.basket,
        table,
        // Dışa aktarma düğmesi; rapor, Excel veya PDF seçilince hazırlanır.
        tools = { TureviaExport { table.core.report(texts.basket) } },
    )
}
```

- Rapora seçili kayıtlar, seçim yoksa süzülenlerin hepsi girer. Hesap tablosu için `sheet.core.report` kullanın. Rapora nelerin girdiği [veri sayfasında](data.md#dışa-aktarma) yazar.
- Excel dosyasının yerini kullanıcı telefonun dosya penceresinde seçer. Sonuç, uygulamanın [bildirimlerinde](#geri-bildirim) görünür.
- PDF için telefonun yazdırma penceresi açılır; kullanıcı orada “PDF olarak kaydet” seçer.
- Kayıtlar sunucudan sayfa sayfa geliyorsa düğmeye tablonun kendisini verin: `TureviaExport(texts.basket, table)`. Seçim yoksa filtreden geçen bütün kayıtlar sunucudan istenir.

## Uygulama çerçevesi

`TureviaApp` üst çubuğu ve gezinmeyi kurar; siz yerleri ve sayfayı verirsiniz.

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
    // Açık olan sayfanın kısa adı.
    var page by rememberSaveable { mutableStateOf("basket") }
    // Üst çubuk, menü ve sayfa bir arada.
    TureviaApp(
        texts.title,
        // Menünün satırları; içinde satır bulunan satır açılıp kapanır.
        items = listOf(
            NavItem("basket", texts.basket),
            NavItem("stock", texts.items, listOf(NavItem("report", words.details))),
        ),
        current = page,
        // Her satırın simgesini kısa adına göre seçer.
        icon = { if (it == "settings") TureviaIcon.Settings else TureviaIcon.Folder },
        // Menüden bir satır seçilince çalışır.
        onGo = { page = it },
        // Menünün en altında duran satırlar.
        pinned = listOf(NavItem("settings", words.settings)),
        tools = {
            // Kullanıcının menüsü; düğmesinde adının baş harfleri yazar.
            TureviaPersonMenu(
                "Ada Brook",
                listOf(TureviaMenuItem(words.signOut, TureviaIcon.SignOut, onPress = signOut)),
            )
        },
    ) {
        // Menüden seçilen sayfayı çizer.
        when (page) {
            "settings" -> Settings(texts)
            else -> TureviaPageHeader(texts.basket)
        }
    }
}
```

- Bölümsüz iki ile beş yer ekranın altındaki çubukta durur. Bölüm varsa veya yer daha çoksa üst çubuktaki düğme menüyü açar. Sabit yerler de sayılır. Tablet gibi geniş ekranda menü başta hep görünür.
- Geri hareketi önce açık menüyü kapatır, sonra ilk yere döner, oradan uygulamadan çıkar.
- Yer değişince önceki sayfanın kaydırılan yeri ve `rememberSaveable` ile tutulanlar korunur.
- `logo` verirseniz adın yerine 32 birimlik çiziminiz durur; ekran okuyucu yine adı okur.
- Hesap menüsünün üstünde kişinin adı ve adresi dursun diye ilk satıra `TureviaMenuItem.heading("Ada Brook", "ada@example.com")` yazın; bu satıra basılmaz.
- Kendi içinde kayan bir sayfa için `fixed` verin.

## Sekmeler ve menüler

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
    // Açık olan sekme.
    var tab by rememberSaveable { mutableIntStateOf(0) }
    // Aynı satırlar iki menüde kullanılır.
    val more = listOf(TureviaMenuItem(words.copy, TureviaIcon.Copy, onPress = copy))
    // Sekmeler: önce değeri, sonra yazısı.
    TureviaTabs(texts.basket, listOf(0 to texts.items, 1 to words.details), tab, { tab = it }) {
        // Asıl iş düğmede, öteki işler yanındaki okta.
        TureviaSplitButton(words.save, more, onClick = save)
        // Basılı tutunca açılan menü.
        TureviaContextMenu(more) { Text("A-1042") }
        // Başlığına basınca açılıp kapanan bölüm.
        TureviaCollapse(texts.taxIncluded) { Text("%20") }
    }
}
```

- Sekme içindeki ikinci sekme takımına `inner` verin.
- `TureviaContextMenu` basılı tutunca, fareyle sağ tıklayınca veya klavyenin menü tuşuyla açılır. Ekran okuyucu aynı işleri öğenin kendi işleri olarak sunar. Oradaki işe görünen bir düğmeyle de ulaşılsın.
- `TureviaMenuButton` yazılı, `TureviaIconMenu` simgeli düğmeden menü açar.

## Giriş, açılış ve ayarlar

```kotlin
package com.example.shop

import androidx.compose.runtime.Composable
import io.github.atifdag.turevia.TureviaEntryScreen
import io.github.atifdag.turevia.TureviaSignIn
import io.github.atifdag.turevia.TureviaSplash
import io.github.atifdag.turevia.rememberTureviaForm
import io.github.atifdag.turevia.signInForm

// `error`, girişin neden olmadığını söyler; yoksa `null` verin.
@Composable
fun Enter(texts: ShopTexts, error: String?, signIn: (email: String, password: String) -> Unit) {
    // Hazır giriş formu: e-posta ve parola.
    val form = rememberTureviaForm(::signInForm)
    // Ekranın düzeni ve uygulamanın adı.
    TureviaEntryScreen(texts.title) {
        TureviaSignIn(
            form,
            onSignIn = {
                // Yazılanları okur ve giriş işini uygulamanıza verir.
                form.read { signIn(field("email").text, field("password").text) }
            },
            error = error,
        )
    }
}

// Uygulama hazırlanırken görünen ekran; hata varsa yeniden deneme düğmesi çıkar.
@Composable
fun Starting(texts: ShopTexts, error: String?, retry: () -> Unit) {
    TureviaSplash(texts.title, error = error, onRetry = retry)
}
```

- Boş alan varken `onSignIn` çalışmaz. Sunucu yanıt verince `form.finish` çağırın; o ana kadar düğme bekler. Kutuları telefonun parola yöneticisi doldurur.
- Hatada adresin kayıtlı olup olmadığını belli etmeyen bir cümle yazın. Başka giriş yolları için `others`, unutulan parola için `onForgot`, kayıt için `onSignUp` verin.
- `TureviaSplash` hata yokken ilerlemeyi, hata varken nedeni ve “Yeniden dene” düğmesini gösterir.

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
    // Her dil kendi adıyla yazılır.
    val languages = listOf("tr" to "Türkçe", "en" to "English")
    // Ayarlar kartı; her satırda bir ayar durur.
    TureviaSettingsCard(
        {
            TureviaSetting(Turevia.words.language) {
                // `saveLanguage` sizin işlevinizdir: seçimi saklar ve dili değiştirir.
                TureviaLanguageMenu(languages, short = false) { saveLanguage(it) }
            }
        },
    )
    // Uygulamanın adı, sürümü ve kullandıklarının lisansları.
    TureviaAbout(texts.title, copyright = "© 2026 Example", licenses = listOf("Turevia, MIT" to "…"))
}
```

- Ayar seçilir seçilmez uygulansın; ayrıca Kaydet düğmesi koymayın. `saveLanguage` sizin işlevinizdir: seçimi saklar ve `Turevia` işlevine verir.
- `TureviaLookMenu` görünüm ve temayı tek menüde toplar.
- `TureviaAbout` sürümü telefondaki kurulu uygulamadan okur; lisansların tam metnini siz verirsiniz.

## Hazır ekranlar

İş panosu, takvim, akış, onay akışı, sohbet, e-posta ve notlar [ortak davranışla](screens.md) çalışır. Kayıtları Rust'ta kurun; kullanıcının yaptığını uygulamanın kendi işlevleriyle işleyin. `now`, saati veren kendi işlevinizdir. `turevia` paketinde `screens` özelliğini açın:

```rust,ignore
// src/lib.rs
use std::sync::Arc;

use turevia::locale::DateTime;
use turevia::screens::{Chat, ChatMessage, Delivery, TaskBoard, TaskCard};
use turevia_mobile::{PhoneBoard, PhoneChats};

// İş panosunun sütunları, başlıkları ve kartları.
#[uniffi::export]
pub fn job_board(language: &Language) -> Arc<PhoneBoard> {
    let texts = ShopTexts::of(&language.locale());
    // Sütunlar ve içlerindeki işler, kısa adlarıyla.
    let board = TaskBoard::new([("todo", vec!["offer"]), ("done", vec![])]);
    // Sütunların ekranda görünen adları.
    let titles = [("todo", texts.column_todo), ("done", texts.column_done)];
    let titles = titles.map(|(id, title)| (id.to_owned(), title.to_owned()));
    // İşin kartında görünenler; yazılmayanlar boş kalır.
    let card = TaskCard { title: texts.task_offer.to_owned(), ..TaskCard::default() };
    Arc::new(PhoneBoard::new(board, titles, [("offer".to_owned(), card)]))
}

// Sohbetler. Gerçek uygulamada sunucudan gelir.
#[uniffi::export]
pub fn team_chats(_language: &Language) -> Arc<PhoneChats> {
    let (id, name) = ("lina".to_owned(), "Lina Noor".to_owned());
    Arc::new(PhoneChats::new(vec![Chat { id, name, messages: Vec::new(), unread: 0 }]))
}

// Yazılan iletiyi sohbete ekler.
#[uniffi::export]
pub fn add_message(chats: &PhoneChats, chat: &str, id: String, text: String) {
    let at: DateTime = now();
    // `from: None`, iletiyi kullanıcının kendisinin yazdığını söyler.
    let message = ChatMessage { id, from: None, text, at, delivery: Delivery::Sending };
    chats.with(|chats| {
        // İleti yalnız açık olan sohbete eklenir.
        for one in chats.iter_mut().filter(|one| one.id == chat) {
            one.messages.push(message.clone());
        }
    });
}
```

Ekranda:

```kotlin
package com.example.shop

import androidx.compose.runtime.Composable
import io.github.atifdag.turevia.Day
import io.github.atifdag.turevia.TureviaBoardView
import io.github.atifdag.turevia.TureviaChat
import io.github.atifdag.turevia.rememberTureviaScreen
import java.util.UUID

// `open`, basılan kartı açan kendi işlevinizdir.
@Composable
fun Jobs(texts: ShopTexts, open: (String) -> Unit) {
    // Rust'taki işlevle bir kez kurulur; dil değişince yazıları da değişir.
    val board = rememberTureviaScreen(make = ::jobBoard)
    // İş panosu. Kart taşınınca yeni yerini uygulamanız saklar.
    TureviaBoardView(texts.items, board, onOpen = open) { card ->
        saveJob(card, board.core.placeText(card))
    }
}

// `today` bugünün tarihidir; iletilerin günü ona göre yazılır.
@Composable
fun Team(today: Day, deliver: (chat: String, id: String) -> Unit) {
    val chats = rememberTureviaScreen(make = ::teamChats)
    // Sohbetler. `onRetry`, gönderilemeyen iletiyi yeniden gönderir.
    TureviaChat(chats, today, onRetry = deliver) { chat, text ->
        // Her iletiye ayrı bir kısa ad verir.
        val id = UUID.randomUUID().toString()
        // İleti hemen “gönderiliyor” olarak görünür.
        chats.change { addMessage(this, chat, id, text) }
        // Sunucuya uygulamanız gönderir.
        deliver(chat, id)
    }
}
```

- `rememberTureviaScreen` veriyi bir kez kurar ve ekran dönünce korur. Veriyi `change` içinde değiştirin; ekran yenilenir. Yazılarınız dile göre değişiyorsa ilk işleve, onları yeniden yazan Rust işlevini verin.
- `TureviaBoardView`: kart basılı tutulup sürüklenir, kenarda pano kendiliğinden kayar. Kartın menüsü ve ekran okuyucunun işleri aynı taşımayı yapar. Kartları kişilere göre süzmek için `TureviaPeopleFilter` ile `PhoneBoard.showPeople` işlevini birlikte kullanın.
- `TureviaAgendaView` ayın olaylarını gösterir; veriyi `PhoneAgenda` taşır. Yana kaydırmak ayı değiştirir. Dar ekranda seçili günün olayları altta, geniş ekranda pencerede yazar.
- `TureviaStream` olan biteni günlere bölerek gösterir. Günleri Rust'ta `turevia_mobile::stream_days` ile hazırlayıp verin; eski kayıtlar için `onMore`, basılan kayıt için `onOpen` kullanın.
- `TureviaFlowEditor` belgenin geçeceği noktaları düzenler; veriyi `PhoneFlow` taşır. Noktanın ayarları pencerede açılır ve Kaydet'e basınca işlenir. Yalnız göstermek için `locked` verin.
- `TureviaChat` ve `TureviaMail` bütün sayfayı kaplar; çerçevede `fixed` verin. Geniş ekranda liste ile açılan yan yana durur, dar ekranda geri hareketi listeye döner. İletiyi kopyalamak için basılı tutulur.
- `TureviaMail` ve `TureviaNotes` ne yapıldığını `onAct` ile bildirir. Açma, yıldızlama, silme ve not değişiklikleri veriye işlenmiştir; e-posta yazma ekranı sizindir.
- `TureviaSlides` kayan kartları, `TureviaPersonCard`, `TureviaPeople` ve `TureviaTags` kişileri ve etiketleri çizer.
- Kayan kartlara `beside = true` verince genişliğe sığdığı kadarı yan yana durur. `every = 6.seconds` verince kendiliğinden geçerler; kullanıcı üstündeyken veya içindeyken bekler, bir düğmeyle durdurulur. Az hareket isteyen kullanıcıda durmuş başlarlar.
- Kişi resimleri için uygulamayı `TureviaPictures` ile sarın; resmi indirip çizen işlevi siz verirsiniz. Verilmezse baş harfler yazar.

## Yerleşim

| Parça | Görevi |
| --- | --- |
| `TureviaCard` | İlgili içeriği opak bir zeminde alt alta toplar. |
| `TureviaScroll` | Sığmayan içeriği kaydırır. Klavyeyle gelinince adı okunur ve ok tuşları kaydırır; TalkBack açıkken durak olmaz, içindekiler sırayla okunur. |
| `TureviaSeparator` | Bölümleri çizgiyle ayırır. |
| `TureviaIcon` | Simge çizer. Yanında yazı yoksa `label` verin. |

Yazı boyutu ve hareketlerin kapatılması telefonun ayarından gelir. Uygulamayı yayımlarken küçültme açıksa ek kural yazmanız gerekmez.
