<div dir="rtl">

# مكوّنات Android

كُتبت مكوّنات Android باستخدام Jetpack Compose، وتعمل على Android 11 وما بعده. تبقى اللغة والترجمة وكتابة الأرقام في Rust، ويستخدمها Kotlin عبر دوال جاهزة.

يحتاج جهازك إلى Rust وAndroid SDK وNDK وJDK وGradle. يشير المتغير `ANDROID_HOME` إلى مجلد SDK. أضف هدفين إلى Rust، أحدهما للهاتف الحقيقي والآخر للهاتف الافتراضي.

</div>

```sh
rustup target add aarch64-linux-android x86_64-linux-android
git clone https://github.com/atifdag/turevia
```

<div dir="rtl">

في المثال التالي تقع المجلدات `turevia` و`shop-mobile` (قسم Rust) و`shop-android` (مشروع Android) جنبًا إلى جنب.

## قسم Rust

أنشئ حزمة Rust صغيرة. ملفات الترجمة الخاصة بك موجودة في هذه الحزمة.

</div>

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

// يفتح دوال Rust أمام Kotlin وSwift.
uniffi::setup_scaffolding!();

// نصوص تطبيقك. لإضافة نص جديد اكتب اسمه هنا وفي ملفات الترجمة الثلاثة.
turevia::locale::texts! {
    // كل اسم هو سطر في ملف الترجمة.
    pub struct ShopTexts { basket, price, tax_included, items }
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

<div dir="rtl">

يجهّز هذا البرنامج شيفرة Kotlin المولّدة والمكتبة:

</div>

```rust,ignore
// examples/phone.rs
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

```sh
cargo run --example phone -- android
```

<div dir="rtl">

شغّل هذا الأمر من جديد عندما تغيّر شيفرة Rust أو السمات أو ملفات الترجمة. أثناء التجربة يكون البناء للهاتف الافتراضي وحده أسرع: أضف إلى نهاية الأمر `x86_64`، أو `arm64-v8a` على Mac بمعالج Apple.

- أضف سمتك الخاصة إلى القائمة التي تعطيها بدلًا من `Theme::ALL`. تُستخدم السمة الأولى إذا لم يُختر شيء. السمة التي لا يتميز نصها عن خلفيتها توقف الأمر ويُذكر اسم اللون.
- تأتي الخطوط الجاهزة تلقائيًا. ضع خطك الخاص في المجلد `assets/fonts` في التطبيق: إذا كان اسمه في السمة `My Font` فالملفان هما `MyFont-Regular.ttf` و`MyFont-SemiBold.ttf`.

## مشروع Android

عرّف المشروع بمكان الملفات المولّدة ومجلد المكوّنات:

</div>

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

<div dir="rtl">

غلّف الشاشة بواسطة `Turevia`:

</div>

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

// الشاشة التي تعمل عند فتح التطبيق.
class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // يستخدم التطبيق الشاشة كاملة.
        enableEdgeToEdge()
        // يعطي السمة والمظهر واللغة للشاشة كلها.
        setContent { Turevia { Basket() } }
    }
}

// صفحة السلة.
@Composable
fun Basket() {
    val language = Turevia.language
    // نصوصك باللغة المختارة.
    val texts = remember(language) { ShopTexts(shopTexts(language)) }
    // تكون صحيحة أثناء الحفظ. تتحدّث الشاشة تلقائيًا عند تغيّرها.
    var saving by remember { mutableStateOf(false) }
    // يبقى بعيدًا عن النتوء والشريط السفلي.
    Column(Modifier.safeDrawingPadding()) {
        Text(texts.basket, style = MaterialTheme.typography.titleLarge)
        TureviaCard {
            // يضع الرقم مكان `count`؛ وتختار اللغة صيغة المفرد أو الجمع.
            Text(fillText(texts.items, language, mapOf("count" to TextValue.Number(3))))
            TureviaButton(
                Turevia.words.save,
                // يظهر ملوّنًا لأنه الإجراء الرئيسي في الشاشة.
                kind = TureviaButtonKind.Primary,
                icon = TureviaIcon.Save,
                // ما دامت صحيحة يعرض الزر أيقونة دوّارة ولا يمكن الضغط عليه ثانية.
                busy = saving,
            ) { saving = true }
        }
    }
}
```

<div dir="rtl">

- يأخذ `Turevia` السمة والمظهر واللغة. إذا لم تحددها تُستخدم السمة الأولى وإعداد الهاتف الفاتح أو الداكن ولغة الهاتف، أو الإنجليزية إن لم تكن تلك اللغة جاهزة. مرّر اللغة التي اختارها المستخدم بواسطة `chooseLanguage("ar")`.
- تعطي `Turevia.words` الكلمات الجاهزة بلغة الشاشة. كل نص في ملف الترجمة حقل في `ShopTexts`: المفتاح `select_all` يصبح `selectAll`.
- تكتب `formatNumber` الرقم بطريقة اللغة.
- تأخذ مكوّنات Material الألوان والخط نفسيهما. إذا احتجت إلى لون فاستخدم `Turevia.colors`.

إذا كنت تغيّر الكلمات الجاهزة في Rust بواسطة `Words::replace` أو تضيف لغة بواسطة `Locale::offer`، فأتح دالة Rust تقوم بذلك مع `#[uniffi::export]` واستدعها قبل `setContent`.

## الأزرار والخيارات

</div>

```kotlin
package com.example.shop

import androidx.compose.foundation.layout.Row
import androidx.compose.runtime.Composable
import io.github.atifdag.turevia.Turevia
import io.github.atifdag.turevia.TureviaIcon
import io.github.atifdag.turevia.TureviaIconButton
import io.github.atifdag.turevia.TureviaLook
import io.github.atifdag.turevia.TureviaSegments

// القيمة `look` هي المظهر المحدد؛ وتُبلغ `onLook` بالاختيار الجديد.
@Composable
fun Tools(look: TureviaLook, onLook: (TureviaLook) -> Unit, onDelete: () -> Unit) {
    val words = Turevia.words
    // نصوص الخيارات: النظام وفاتح وداكن.
    val names = listOf(words.system, words.light, words.dark)
    Row {
        // خيارات متجاورة؛ أحدها محدد دائمًا.
        TureviaSegments(words.look, TureviaLook.entries.zip(names), look, onSelect = onLook)
        // زر تظهر أيقونته فقط؛ ويقرأ قارئ الشاشة نصه.
        TureviaIconButton(TureviaIcon.Delete, words.delete, onClick = onDelete)
    }
}
```

<div dir="rtl">

| النوع | الاستخدام |
| --- | --- |
| `Primary` | العمل الأساسي في الشاشة. اجعل في كل شاشة زرًا واحدًا منه. |
| `Secondary` | العمل الثاني؛ يُستخدم إذا لم تحدد نوعًا. |
| `Quiet` | عمل يبقى في الخلفية مثل «إلغاء» و«التفاصيل». |
| `Danger` | عمل يصعب التراجع عنه مثل الحذف. |

- اجعل `busy` صحيحًا أثناء تنفيذ العمل: يتجاهل الزر الضغط ويعرض أيقونة دوّارة ويخبر قارئ الشاشة بأنه ينتظر.
- `tip` شرح إضافي يظهر عند الضغط المطوّل ويقرؤه قارئ الشاشة. لا تضع معلومة ضرورية في التلميح وحده.
- يبقى أحد خيارات `TureviaSegments` محددًا دائمًا. الخيار الذي لا يتسع ينتقل إلى السطر التالي.

## النموذج

يحدد [النموذج](form.md) الحقول والقواعد في Rust، ويرسم Kotlin الشاشة. أضف الميزة `form` إلى اعتمادية `turevia`، وأضف النصوص `birthday` و`city` و`ankara` و`izmir` إلى ملف الترجمة؛ أما تسمية البريد الإلكتروني فتأتي من الكلمات الجاهزة. اكتب في قسم Rust دالة تبني النموذج:

</div>

```rust,ignore
// src/lib.rs
use std::sync::Arc;

use turevia::form::{Field, Form};
use turevia_mobile::PhoneForm;

// لغة النموذج وحقوله وقواعده. تأخذها الشاشة من هنا.
#[uniffi::export]
pub fn join_form(language: &Language) -> Arc<PhoneForm> {
    Arc::new(PhoneForm::new(Form::new(language.locale(), [
        // حقل بريد إلكتروني إلزامي.
        Field::email("email").required(),
        // حقل تاريخ اختياري.
        Field::date("birthday", Default::default()),
        // حقل إلزامي يُختار من قائمة.
        Field::choice("city").required(),
    ])))
}
```

<div dir="rtl">

يرسم `TureviaField` على الشاشة المربع المناسب لنوع الحقل ويربط به التسمية والشرح والخطأ:

</div>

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

// تأخذ `onSave` ما كُتب وتُبلغ بالنتيجة عند الانتهاء.
@Composable
fun Join(texts: ShopTexts, onSave: (Map<String, FieldValue>, (Boolean) -> Unit) -> Unit) {
    // يُبنى مرة واحدة بدالة Rust؛ وتتغيّر نصوصه مع اللغة.
    val form = rememberTureviaForm(::joinForm)
    // الخيارات: القيمة المخزّنة أولًا ثم النص الظاهر.
    val cities = listOf("ankara" to texts.ankara, "izmir" to texts.izmir)
    // يحفظ فقط إذا كانت كل الحقول صحيحة. وتُبلغ بالنتيجة عبر `finish`.
    TureviaFormView(form, onSave = { onSave(form.core.values(), form::finish) }) {
        // تأتي الحقول متجاورة في الشاشة العريضة.
        TureviaFields {
            // يحدد الحقل نفسه نوع المربع وخطأه.
            TureviaField("email", Turevia.words.email)
            TureviaField("birthday", texts.birthday)
            // يُبحث في الخيارات بالكتابة.
            TureviaField("city", texts.city, options = cities, widget = TureviaWidget.Search)
        }
        // الزر الذي يرسل النموذج؛ وينتظر أثناء الإرسال.
        TureviaSubmit(Turevia.words.save)
    }
}
```

<div dir="rtl">

- يبني `rememberTureviaForm` النموذج مرة واحدة، ويبقى ما كُتب عند تدوير الشاشة وعند تغيّر اللغة.
- يعمل `onSave` فقط إذا كانت كل الحقول صحيحة. يُقفل النموذج أثناء الحفظ؛ عند انتهائه استدعِ `form.finish(true)`، أو `form.finish(false)` إذا فشل الحفظ.
- عند وجود خطأ تنتقل الشاشة إلى أول حقل خاطئ وينتقل التركيز إليه.
- `help` هو الشرح أسفل المربع و`unit` هي الوحدة بجانبه. يختار `autofill` ما يُقترح من المعلومات المحفوظة على الهاتف.
- يرتّب `TureviaFields` الحقول في عمود واحد إلى أربعة أعمدة حسب العرض. اختر الحقل الذي يشغل الصف كله بواسطة `wide = true`.
- كي لا تغطي لوحة المفاتيح المربع، ضع النموذج في عمود قابل للتمرير وأعطِ العمود `imePadding`.
- اكتب خطأ الحقل الذي لم يقبله الخادم في Rust: `form.with(|form| form.reject("email", code))`. استدعِ هذه الدالة في Kotlin داخل `form.change`، فبذلك تتحدث الشاشة. أعطِ جمل رموز الخطأ الخاصة بك بواسطة `PhoneForm::explain`.

يحدد [`widget`](form.md#الاختيارات-والملفات) شكل حقل الاختيار؛ أسماؤه على الهاتف هي `TureviaWidget.Radios` و`Search` و`Transfer` و`Switch`.

### الملفات والخطوات

- يفتح زر الملفات نافذة الملفات في الهاتف، ولا يطلب تطبيقك أي إذن. تصل أرقام الملفات التي دخلت القائمة وأماكنها مع `onFiles`، ويصل رقم الملف المراد إعادة محاولته مع `onRetry`.
- أبلغ عن التقدم بواسطة `form.change { setFile("papers", id, Sending.Going(40)) }`؛ أعطِ `Sending.Done` عند الانتهاء و`Sending.Failed` عند الفشل.
- في النموذج ذي الخطوات اكتب حقول الخطوة الحالية فقط داخل `TureviaFields`؛ والخطوة الحالية هي `form.step`. اعرض أسماء الخطوات بواسطة `TureviaSteps`. يكتب `TureviaSubmit` «التالي» وينتقل إلى الخطوة التالية حتى الخطوة الأخيرة. لا يظهر `TureviaBack` في الخطوة الأولى.
- يعرض `TureviaDetails` التسميات والقيم للقراءة.

يمكنك استخدام المربعات دون نموذج أيضًا: `TureviaTextBox` و`TureviaPasswordBox` و`TureviaLongText` و`TureviaCheckbox` و`TureviaRadios` و`TureviaChecks` و`TureviaSelect` و`TureviaSearchSelect` و`TureviaSearchChecks` و`TureviaTransfer` و`TureviaDateBox` و`TureviaRange` و`TureviaColorBox` و`TureviaFilePicker`. أعطِ التسمية والشرح والخطأ بواسطة `TureviaNaming`.

## الملاحظات

أظهر العمل المنتهي بإشعار، والإجراء ذا النتائج الكبيرة بنافذة تأكيد، والمشكلة المستمرة بشريط تنبيه.

</div>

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
    // الإشعارات التي تظهر على الشاشة.
    val notices = Turevia.notices
    // هل نافذة التأكيد مفتوحة.
    var asking by rememberSaveable { mutableStateOf(false) }
    // لا يحذف فورًا بل يسأل أولًا.
    TureviaButton(words.delete) { asking = true }
    if (asking) {
        TureviaConfirm(
            title = texts.basket,
            text = texts.taxIncluded,
            // نص زر التأكيد.
            action = words.delete,
            // يعمل عندما يؤكد المستخدم.
            onConfirm = {
                asking = false
                // تطبيقك هو الذي ينفّذ الحذف.
                empty()
                // في الإشعار زر «تراجع» أيضًا.
                notices.show(texts.basket, action = words.undo, onAction = restore)
            },
            // يعمل عندما يلغي المستخدم.
            onClose = { asking = false },
        )
    }
}
```

<div dir="rtl">

- يُستخدم `Turevia.notices` من أي شاشة. تُضبط مدة الإشعار وترتيبه تلقائيًا، ويبقى الخطأ المعروض بواسطة `TureviaTone.Danger` حتى يغلقه المستخدم. وتبقى الإشعارات عند تدوير الشاشة.
- تقف الإشعارات في الأسفل. ينقلها `notices.place = NoticePlace.TOP` إلى الأعلى، ويرسمها `notices.look = NoticeLook.SOFT` بلون هادئ. يزيل `notices.closable = false` علامة الإغلاق، لكنها تبقى في الخطأ لأنه لا يُغلق تلقائيًا.
- يعمل `onAction` بعد مغادرة الشاشة أيضًا؛ فغيّر سجل تطبيقك لا قيمة الشاشة.
- ارسم النافذة فقط وهي مفتوحة. تستدعي حركة الرجوع وعلامة الإغلاق `onClose`، ولا يغلقها اللمس خارجها.
- اكتب الإجراء والسجل في العنوان، واسم الإجراء على الزر. أعطِ `busy` أثناء العمل؛ فلا تُغلق النافذة ولا يمكن الضغط على الزر مرة أخرى.
- يسأل `TureviaConfirmDelete` قبل حذف سجل لا يمكن استرجاعه، ونصوصه جاهزة.
- يعرض `TureviaDialog` أي محتوى في نافذة أمامية. اكتب الأزرار في `actions`؛ فتبقى ظاهرة عند تمرير المحتوى.

| الجزء | متى |
| --- | --- |
| `TureviaAlert` | مشكلة مستمرة تؤثر في الشاشة. ضع زر الحل داخله. |
| `TureviaProgress` | عمل طويل. إن لم تعرف النسبة فلا تعطِ `percent`، فيتحرك الخط. |
| `TureviaLoading` | انتظار قصير. لا يظهر في عمل أقصر من 0.3 ثانية. |
| `TureviaSkeleton` | قائمة تُحمَّل أول مرة. |
| `TureviaEmpty` | لا يوجد ما يُعرض. ضع زر ما يمكن فعله داخله. |
| `TureviaBadge` | حالة السجل: «مدفوع»، «مسودة». أعطِ `active` للسجل النشط فتمتلئ الشارة باللون الأساسي للسمة. |
| `TureviaCountBadge` | الرقم أو النقطة في زاوية العنصر. أعطِ اسمه الكامل بواسطة `label`: «3 رسائل غير مقروءة». |

## المخطط وبطاقة الملخص

حدد نوع [المخطط](data.md#المخطط-وبطاقة-الملخص) وقيمه في Rust، ويرسمه الهاتف. أضف الميزة `data` إلى اعتمادية `turevia`، وأضف النص `last_year` إلى ملف الترجمة. اكتب في قسم Rust دالة تبني المخطط:

</div>

```rust,ignore
// src/lib.rs
use turevia::data::{Chart, ChartKind, ColumnKind};
use turevia::locale::Currency;
use turevia_mobile::PhoneChart;

// تجهّز Rust المخطط ويرسمه الهاتف.
#[uniffi::export]
pub fn sales_chart(language: &Language) -> PhoneChart {
    let locale = language.locale();
    // نصوص التطبيق بلغة الواجهة.
    let texts = ShopTexts::of(&locale);
    // تُكتب الأرقام على أنها مبالغ مالية.
    let money = ColumnKind::Money(Currency::LIRA);
    // مخطط يعرض سنتين في أعمدة متجاورة.
    let chart = Chart::new(ChartKind::Columns, money, ["2025", "2026"])
        // مبيعات كل مدينة في السنتين بأصغر وحدة نقدية.
        .with(texts.izmir, [18_400_000, 21_500_000])
        .with(texts.ankara, [14_200_000, 16_900_000]);
    // يجهّز الأرقام أيضًا بكتابة اللغة المختارة.
    PhoneChart::new(&chart, &locale)
}
```

<div dir="rtl">

أعد بناء المخطط عند تغير لغة الشاشة؛ فالأرقام والمبالغ تُكتب بتلك اللغة:

</div>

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
    // يُجهَّز المخطط من جديد فقط عند تغيّر اللغة.
    val chart = remember(language) { salesChart(language) }
    // بطاقة الملخص: رقم كبير والتغيّر وخط صغير.
    TureviaSummary(
        texts.items,
        value = "384",
        // يحسب الفرق كنسبة مئوية؛ ويكون الإعداد الأخير صحيحًا لقيمة يُستحسن انخفاضها.
        change = changeBetween(before = 326, now = 384, about = texts.lastYear, lowerIsBetter = false),
        // نقاط الخط الصغير.
        values = listOf(298, 326, 384),
    )
    // يرسم المخطط المُعدّ في Rust.
    TureviaCard { TureviaChart(texts.items, chart) }
}
```

<div dir="rtl">

- عندما يلمس المستخدم المخطط أو يمرر إصبعه جانبًا تُقرأ كل القيم في ذلك الموضع. أما التمرير إلى أعلى وأسفل فيحرك الصفحة.
- يعرض الزر في الزاوية القيم نفسها في جدول؛ ومنه يقرأ من لا يميز الألوان أو يستخدم خطًا كبيرًا جدًا.
- يتنقل قارئ الشاشة في المخطط بمفتاحي الصوت وينطق قيم كل موضع. ويُقرأ أولًا الاسم الذي تعطيه للمخطط.
- تحسب `changeBetween` الفرق بين قيمتين نسبةً مئوية؛ فإن كانت القيمة السابقة صفرًا لا تعيد شيئًا ولا تكتب البطاقة تغيرًا. وللقيمة التي يكون انخفاضها أفضل أعط `lowerIsBetter` القيمة `true`.

## الجدول وشريط التصفية

يظهر الجدول على الهاتف قائمةً: العمود الأول عنوان السجل، والأعمدة الأخرى أسطر تحته مع أسمائها. أعطِ الأعمدة والسجلات في Rust كما في [صفحة البيانات](data.md#الجدول). فعّل الميزة `data` في اعتمادية `turevia`، واكتب في قسم Rust دالتين، إحداهما تبني الجدول والأخرى تحذف سجلًا:

</div>

```rust,ignore
// src/lib.rs
use std::sync::Arc;

use turevia::data::{Cell, Column, Row, Table};
use turevia::locale::Currency;
use turevia_mobile::PhoneTable;

// أعمدة الجدول وعناوينه وسجلاته.
#[uniffi::export]
pub fn basket_table(language: &Language) -> Arc<PhoneTable> {
    let name = Column::text("name");
    // يظهر العمود `filtered` في شريط التصفية.
    let price = Column::money("price", Currency::LIRA).filtered();
    let table = Table::new([name, price]);
    // يحوّل الاسم المختصر للعمود إلى العنوان الظاهر في الشاشة.
    let table = PhoneTable::new(table, language.locale(), |column, locale| {
        let texts = ShopTexts::of(locale);
        if column == "price" { texts.price } else { texts.basket }
    });
    // يُعطى المبلغ بأصغر وحدة: 4_550 تعني 45.50 ليرة.
    table.fill(vec![Row::new("A-100", [Cell::from("A-100"), Cell::from(4_550)])]);
    Arc::new(table)
}

// يستدعي زر الحذف في الشاشة هذه الدالة.
#[uniffi::export]
pub fn delete_item(table: &PhoneTable, id: &str) {
    // تبقى كل السجلات ما عدا السجل المعطى.
    table.with(|_, rows| rows.retain(|row| row.id != id));
}
```

<div dir="rtl">

البحث والتصفية والترتيب والصفحات جاهزة على الشاشة:

</div>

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
    // يُبنى مرة واحدة بدالة Rust؛ وتتغيّر نصوصه مع اللغة.
    val table = rememberTureviaTable(::basketTable)
    // السجل المطلوب حذفه؛ ومن دونه تكون النافذة مغلقة.
    var deleting by rememberSaveable { mutableStateOf<String?>(null) }
    // الإجراء في قائمة الصف؛ تُظهره `danger` بالأحمر.
    val delete = TureviaRowAction(Turevia.words.delete, TureviaIcon.Delete, danger = true) { deleting = it }
    // مربع البحث وعوامل التصفية؛ تستخدم حالة الجدول نفسها.
    TureviaFilterBar(table)
    // الجدول نفسه؛ تضع `pickable` مربع اختيار في الصفوف.
    TureviaTableView(texts.basket, table, actions = listOf(delete), pickable = true)
    // تُفتح نافذة التأكيد إذا اختير سجل للحذف.
    table.state.records.firstOrNull { it.id == deleting }?.let { record ->
        // يأتي العنوان والشرح والأزرار جاهزة.
        TureviaConfirmDelete(
            record.title,
            onDelete = {
                // يحذف السجل بدالة Rust ويحدّث الشاشة.
                table.change { deleteItem(this, record.id) }
                deleting = null
            },
            onClose = { deleting = null },
        )
    }
}
```

<div dir="rtl">

- `table.state` هو ما يظهر من السجلات على الشاشة. استدعِ دالتك التي تغيّر السجلات داخل `table.change`؛ فهكذا تتحدث الشاشة. وتعطي `table.core.picked()` السجلات المحددة.
- أعطِ نصوص عمود الخيارات في Rust بواسطة `PhoneTable::options`؛ ويستخدمها المرشح أيضًا.
- يضع `actions` أزرارًا بجانب السجل؛ وإذا زادت على اثنين جُمعت في قائمة زر واحد. يجعل `onOpen` عنوان السجل زرًا. ويضع `tools` زرًا مثل «إضافة» فوق القائمة.
- يتيح لك `draw` رسم القيمة بمكوّن آخر مثل الشارة؛ والقيمة التي تعيد لها `null` تظهر نصًا.
- إذا كانت السجلات تأتي من الخادم صفحة بعد صفحة فاستخدم في Rust ‏`from_server` بدلًا من `fill`، فتطلب الشاشة الصفحات بنفسها. التفاصيل في صفحة [ربط الجدول والنموذج بالخادم](records.md).
- لكي تعود الأعمدة التي اختارها المستخدم عند الفتح التالي أعطِ الجدول اسمًا: `rememberTureviaTable("basket", ::basketTable)`. التفاصيل في [التفضيلات والمسودات](store.md).

## الشجرة وشريط الموقع

ابنِ صفوف الشجرة في Rust كما في [صفحة البيانات](data.md#الشجرة-وشريط-الموقع). أعطِ الفرع الذي يأتي محتواه لاحقًا بواسطة `TreeItem::later`، واكتب دالة تملؤه:

</div>

```rust,ignore
// src/lib.rs
use std::sync::Arc;

use turevia::data::{Tree, TreeItem};
use turevia_mobile::PhoneTree;

// الحالة الأولى للشجرة.
#[uniffi::export]
pub fn file_tree(_language: &Language) -> Arc<PhoneTree> {
    // مجلد فيه ملف واحد.
    let year = TreeItem::branch("2026", "2026", [TreeItem::leaf("bill", "bill.pdf")]);
    // مجلد يُحمَّل محتواه عندما يفتحه المستخدم.
    let items = vec![year, TreeItem::later("2025", "2025")];
    Arc::new(PhoneTree::new(Tree::default(), items))
}

// تضع الملفات التي تصل لاحقًا في المجلد.
#[uniffi::export]
pub fn fill_folder(tree: &PhoneTree, id: &str, files: Vec<String>) {
    tree.with(|_, items| {
        // يحوّل كل اسم إلى صف ملف في الشجرة.
        let files = files.into_iter().map(|name| TreeItem::leaf(name.as_str(), name.as_str()));
        // يجد المجلد الذي فُتح ويملؤه.
        if let Some(folder) = items.iter_mut().find(|item| item.id == id) {
            *folder = TreeItem::branch(id, folder.label.as_str(), files);
        }
    });
}
```

<div dir="rtl">

على الشاشة تعرض `TureviaTreeView` الشجرة، وتعرض `TureviaPath` موقع الصف المختار:

</div>

```kotlin
package com.example.shop

import androidx.compose.runtime.Composable
import androidx.compose.runtime.rememberCoroutineScope
import io.github.atifdag.turevia.TureviaCard
import io.github.atifdag.turevia.TureviaPath
import io.github.atifdag.turevia.TureviaTreeView
import io.github.atifdag.turevia.rememberTureviaTree
import kotlinx.coroutines.launch

// الدالة `load` هي دالتك التي تجلب ملفات المجلد.
@Composable
fun Files(texts: ShopTexts, load: suspend (String) -> List<String>) {
    // يُبنى مرة واحدة بدالة Rust؛ وتتغيّر نصوصه مع اللغة.
    val tree = rememberTureviaTree(::fileTree)
    // يبدأ الأعمال التي تجري في الخلفية.
    val scope = rememberCoroutineScope()
    TureviaCard {
        // الطريق إلى الصف المحدد؛ يمكن الضغط على الأسماء.
        TureviaPath(tree)
        // الشجرة. يعمل ما بين القوسين عند فتح المجلد أول مرة.
        TureviaTreeView(texts.items, tree) { folder ->
            scope.launch {
                // يجلب المحتوى؛ ولا تتجمد الشاشة أثناء ذلك.
                val files = load(folder)
                // يضع الملفات في المجلد بدالة Rust.
                tree.change { fillFolder(this, folder, files) }
            }
        }
    }
}
```

<div dir="rtl">

- الضغط على الصف يختاره، والضغط على سهم الفرع يفتحه ويغلقه. ويُعرف الصف المختار من قيمة `chosen` في `lines`.
- عند فتح فرع لم يُحمّل محتواه بعد يصل اسمه القصير عبر `onLoad` ويدور تحته رمز الانتظار. أعطِ المحتوى داخل `tree.change`.
- لرموز غير المجلد والملف أعطِ `icon`.
- إذا لم يتسع المكان للمسار دخلت الخطوات الوسطى في قائمة، وتبقى الخطوة الأولى والأخيرة ظاهرتين دائمًا.
- إذا كانت نصوص الصفوف تتغير مع اللغة فأعطِ الصفوف من جديد بواسطة `PhoneTree::fill` عند تغير لغة الشاشة؛ وتبقى الفروع المفتوحة والاختيار كما هي.

## جدول البيانات القابل للتحرير

على الهاتف يظهر كل صف بخلاياه واحدة تحت الأخرى، وتُحرَّر الخلايا واحدة واحدة. أعطِ الأعمدة والسجلات في Rust كما في [صفحة البيانات](data.md#جدول-البيانات-القابل-للتحرير)، واكتب في قسم Rust دالة تبني الجدول وأخرى تحفظ التغييرات:

</div>

```rust,ignore
// src/lib.rs
use std::sync::Arc;

use turevia::data::{Cell, Row, Sheet, SheetColumn, SheetKind};
use turevia::locale::Currency;
use turevia::validation::{MoneyRule, TextRule};
use turevia_mobile::PhoneSheet;

// أعمدة الجدول القابل للتحرير وسجلاته.
#[uniffi::export]
pub fn stock_sheet(language: &Language) -> Arc<PhoneSheet> {
    // لا يمكن أن يقل السعر عن صفر.
    let price = MoneyRule::new(Currency::LIRA).min(0);
    let columns = [
        // عمود نصي لا يمكن تركه فارغًا.
        SheetColumn::new("name", SheetKind::Text(TextRule::new())).required(),
        SheetColumn::new("price", SheetKind::Money(price)),
    ];
    // يُعطى المبلغ بأصغر وحدة: 4_550 تعني 45.50 ليرة.
    let rows = [Row::new("A-100", [Cell::from("A-100"), Cell::from(4_550)])];
    // تضع `growing` صفًا فارغًا في النهاية لسجل جديد.
    let sheet = Sheet::new(columns, rows).growing();
    // يحوّل الاسم المختصر للعمود إلى العنوان الظاهر في الشاشة.
    let heading = |column: &str, locale: &_| {
        let texts = ShopTexts::of(locale);
        if column == "price" { texts.price } else { texts.basket }
    };
    Arc::new(PhoneSheet::new(sheet, language.locale(), heading))
}

// تعمل عندما يحفظ المستخدم.
#[uniffi::export]
pub fn keep_stock(sheet: &PhoneSheet) {
    sheet.with(|sheet| {
        let changes = sheet.changes();
        // عدد التغييرات. هنا ترسلها إلى الخادم.
        println!("{}", changes.count());
        // بعد الحفظ أعطِ الجدول السجلات القادمة من الخادم، فتُمحى علامات التغيير.
        sheet.set_rows([Row::new("A-100", [Cell::from("A-100"), Cell::from(5_000)])]);
    });
}
```

<div dir="rtl">

أزرار الإضافة والتراجع وتجاهل التغييرات والحفظ جاهزة على الشاشة:

</div>

```kotlin
package com.example.shop

import androidx.compose.runtime.Composable
import io.github.atifdag.turevia.TureviaSheetView
import io.github.atifdag.turevia.rememberTureviaSheet

@Composable
fun Stock(texts: ShopTexts) {
    // يُبنى مرة واحدة بدالة Rust؛ وتتغيّر نصوصه مع اللغة.
    val sheet = rememberTureviaSheet(::stockSheet)
    // الجدول القابل للتحرير. الضغط على القيمة يحرّر تلك الخلية.
    TureviaSheetView(texts.items, sheet) {
        // يعطي التغييرات لدالة Rust عندما يحفظ المستخدم.
        sheet.change { keepStock(this) }
    }
}
```

<div dir="rtl">

- الضغط على القيمة يفتح في الأسفل مربع تلك الخلية. أما خلية التشغيل والإيقاف فتتغير في مكانها.
- تظهر الخلية المتغيرة على خلفية ملونة وتحتها قيمتها السابقة. ويبقى الصف المحذوف مشطوبًا حتى الحفظ ويمكن استعادته.
- لا يستدعي زر الحفظ دالتك `onSave` إلا عندما تكون الخلايا كلها صحيحة؛ وإن وُجد خطأ فُتح مربع تلك الخلية.
- يعطي `Sheet::changes` الصفوف المضافة والمتغيرة والمحذوفة معًا. بعد الحفظ جدّد السجلات بواسطة `Sheet::set_rows`، وأعطِ `busy` أثناء الحفظ.
- نصوص عمود الخيارات موجودة في `SheetKind::Choice`. قبل مغادرة الشاشة اسأل `sheet.state.changed` هل توجد تغييرات غير محفوظة.

## التصدير

‏`TureviaExport` هو الزر الذي يفتح خياري Excel وPDF. ضعه في قسم `tools` من القائمة أو من جدول البيانات:

</div>

```kotlin
package com.example.shop

import androidx.compose.runtime.Composable
import io.github.atifdag.turevia.TureviaExport
import io.github.atifdag.turevia.TureviaTableView
import io.github.atifdag.turevia.rememberTureviaTable

@Composable
fun Report(texts: ShopTexts) {
    // يُبنى مرة واحدة بدالة Rust؛ وتتغيّر نصوصه مع اللغة.
    val table = rememberTureviaTable(::basketTable)
    TureviaTableView(
        texts.basket,
        table,
        // زر التصدير؛ يُجهَّز التقرير عند اختيار Excel أو PDF.
        tools = { TureviaExport { table.core.report(texts.basket) } },
    )
}
```

<div dir="rtl">

- تدخل في التقرير السجلات المختارة، أو كل ما يمر من المرشحات إذا لم يُختر شيء. ولجدول البيانات استعمل `sheet.core.report`. وما يدخل في التقرير مذكور في [صفحة البيانات](data.md#التصدير).
- يختار المستخدم مكان ملف Excel في نافذة ملفات الهاتف. وتظهر النتيجة في [إشعارات](#الملاحظات) التطبيق.
- لملف PDF تُفتح نافذة الطباعة في الهاتف، ويختار المستخدم منها «حفظ بتنسيق PDF».
- إذا كانت السجلات تأتي من الخادم صفحة بعد صفحة فأعطِ الزر الجدول نفسه: `TureviaExport(texts.basket, table)`. وإذا لم يُحدد شيء طُلبت من الخادم كل السجلات التي تمر من المرشحات.

## إطار التطبيق

ينشئ `TureviaApp` الشريط العلوي والتنقل، وتعطيه أنت الأماكن والصفحة.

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
    // الاسم المختصر للصفحة المفتوحة.
    var page by rememberSaveable { mutableStateOf("basket") }
    // الشريط العلوي والقائمة والصفحة معًا.
    TureviaApp(
        texts.title,
        // صفوف القائمة؛ الصف الذي يحوي صفوفًا يُفتح ويُغلق.
        items = listOf(
            NavItem("basket", texts.basket),
            NavItem("stock", texts.items, listOf(NavItem("report", words.details))),
        ),
        current = page,
        // يختار أيقونة كل صف حسب اسمه المختصر.
        icon = { if (it == "settings") TureviaIcon.Settings else TureviaIcon.Folder },
        // يعمل عند اختيار صف من القائمة.
        onGo = { page = it },
        // الصفوف في أسفل القائمة تمامًا.
        pinned = listOf(NavItem("settings", words.settings)),
        tools = {
            // قائمة المستخدم؛ يظهر على زرها الحرفان الأولان من الاسم.
            TureviaPersonMenu(
                "Ada Brook",
                listOf(TureviaMenuItem(words.signOut, TureviaIcon.SignOut, onPress = signOut)),
            )
        },
    ) {
        // يرسم الصفحة المختارة من القائمة.
        when (page) {
            "settings" -> Settings(texts)
            else -> TureviaPageHeader(texts.basket)
        }
    }
}
```

- إذا كان عدد الأماكن من اثنين إلى خمسة بلا أقسام فإنها تظهر في الشريط أسفل الشاشة. وإذا وُجد قسم أو زاد العدد فتح الزر في الشريط العلوي القائمة. وتُحسب الأماكن المثبتة أيضًا. وعلى الشاشة العريضة مثل الجهاز اللوحي تظهر القائمة دائمًا في البداية.
- إيماءة الرجوع تغلق القائمة المفتوحة أولًا، ثم تعود إلى المكان الأول، ومنه تخرج من التطبيق.
- عند تغيير المكان يبقى موضع التمرير في الصفحة السابقة وكل ما حُفظ باستخدام `rememberSaveable`.
- إذا أعطيت `logo` ظهر رسمك بقياس 32 وحدة مكان الاسم، ويظل قارئ الشاشة يقرأ الاسم.
- ليظهر اسم الشخص وعنوانه في أعلى قائمة الحساب اكتب `TureviaMenuItem.heading("Ada Brook", "ada@example.com")` في الصف الأول، ولا يُضغط هذا الصف.
- أعطِ `fixed` للصفحة التي تتحرك داخل نفسها.

## علامات التبويب والقوائم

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
    // علامة التبويب المفتوحة.
    var tab by rememberSaveable { mutableIntStateOf(0) }
    // تُستخدم الصفوف نفسها في قائمتين.
    val more = listOf(TureviaMenuItem(words.copy, TureviaIcon.Copy, onPress = copy))
    // علامات التبويب: القيمة أولًا ثم النص.
    TureviaTabs(texts.basket, listOf(0 to texts.items, 1 to words.details), tab, { tab = it }) {
        // الإجراء الرئيسي على الزر والبقية خلف السهم بجانبه.
        TureviaSplitButton(words.save, more, onClick = save)
        // القائمة التي تُفتح بالضغط المطوّل.
        TureviaContextMenu(more) { Text("A-1042") }
        // قسم يُفتح ويُغلق عند الضغط على عنوانه.
        TureviaCollapse(texts.taxIncluded) { Text("%20") }
    }
}
```

- أعطِ `inner` لمجموعة علامات التبويب الثانية داخل علامة تبويب.
- تُفتح `TureviaContextMenu` بالضغط المطوّل أو بالنقر الأيمن بالفأرة أو بمفتاح القائمة في لوحة المفاتيح. ويعرض قارئ الشاشة الأعمال نفسها كأعمال العنصر. واجعل الوصول إلى العمل ممكنًا بزر ظاهر أيضًا.
- يفتح `TureviaMenuButton` القائمة من زر مكتوب، ويفتحها `TureviaIconMenu` من زر برمز.

## تسجيل الدخول والبدء والإعدادات

```kotlin
package com.example.shop

import androidx.compose.runtime.Composable
import io.github.atifdag.turevia.TureviaEntryScreen
import io.github.atifdag.turevia.TureviaSignIn
import io.github.atifdag.turevia.TureviaSplash
import io.github.atifdag.turevia.rememberTureviaForm
import io.github.atifdag.turevia.signInForm

// تخبر `error` بسبب فشل الدخول؛ أعطِ `null` إن لم يوجد.
@Composable
fun Enter(texts: ShopTexts, error: String?, signIn: (email: String, password: String) -> Unit) {
    // نموذج الدخول الجاهز: البريد وكلمة المرور.
    val form = rememberTureviaForm(::signInForm)
    // تخطيط الشاشة واسم التطبيق.
    TureviaEntryScreen(texts.title) {
        TureviaSignIn(
            form,
            onSignIn = {
                // يقرأ ما كُتب ويسلّم الدخول إلى تطبيقك.
                form.read { signIn(field("email").text, field("password").text) }
            },
            error = error,
        )
    }
}

// الشاشة الظاهرة أثناء تجهيز التطبيق؛ وعند الخطأ يظهر زر إعادة المحاولة.
@Composable
fun Starting(texts: ShopTexts, error: String?, retry: () -> Unit) {
    TureviaSplash(texts.title, error = error, onRetry = retry)
}
```

- لا يعمل `onSignIn` ما دام أحد الحقول فارغًا. استدعِ `form.finish` عندما يجيب الخادم، ويظل الزر منتظرًا حتى ذلك الحين. ويملأ مدير كلمات المرور في الهاتف المربعات.
- اكتب في الخطأ جملة لا تكشف هل العنوان مسجل أم لا. أعطِ `others` لطرق الدخول الأخرى، و`onForgot` لكلمة المرور المنسية، و`onSignUp` للتسجيل.
- يعرض `TureviaSplash` التقدم ما دام لا يوجد خطأ، ويعرض السبب وزر «إعادة المحاولة» عند وجوده.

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
    // تُكتب كل لغة باسمها.
    val languages = listOf("tr" to "Türkçe", "en" to "English")
    // بطاقة الإعدادات؛ في كل صف إعداد واحد.
    TureviaSettingsCard(
        {
            TureviaSetting(Turevia.words.language) {
                // الدالة `saveLanguage` هي دالتك: تحفظ الاختيار وتغيّر اللغة.
                TureviaLanguageMenu(languages, short = false) { saveLanguage(it) }
            }
        },
    )
    // اسم التطبيق وإصداره ورخص ما يستخدمه.
    TureviaAbout(texts.title, copyright = "© 2026 Example", licenses = listOf("Turevia, MIT" to "…"))
}
```

- ليُطبَّق الإعداد فور اختياره، ولا تضف زر حفظ. والدالة `saveLanguage` دالتك أنت: تحفظ الاختيار وتعطيه للدالة `Turevia`.
- يجمع `TureviaLookMenu` المظهر والسمة في قائمة واحدة.
- يقرأ `TureviaAbout` الإصدار من التطبيق المثبت على الهاتف، وتعطيه أنت النص الكامل للتراخيص.

## شاشات جاهزة

تعمل لوحة الأعمال والتقويم والنشاط ومسار الموافقة والمحادثة والبريد والملاحظات وفق [السلوك المشترك](screens.md). أنشئ السجلات في Rust، وعالج ما يفعله المستخدم بدوال تطبيقك. الدالة `now` دالتك التي تعطي الوقت. فعّل ميزة `screens` في حزمة `turevia`:

</div>

```rust,ignore
// src/lib.rs
use std::sync::Arc;

use turevia::locale::DateTime;
use turevia::screens::{Chat, ChatMessage, Delivery, TaskBoard, TaskCard};
use turevia_mobile::{PhoneBoard, PhoneChats};

// أعمدة لوحة المهام وعناوينها وبطاقاتها.
#[uniffi::export]
pub fn job_board(language: &Language) -> Arc<PhoneBoard> {
    let texts = ShopTexts::of(&language.locale());
    // الأعمدة والمهام التي فيها بأسمائها المختصرة.
    let board = TaskBoard::new([("todo", vec!["offer"]), ("done", vec![])]);
    // أسماء الأعمدة الظاهرة على الشاشة.
    let titles = [("todo", texts.column_todo), ("done", texts.column_done)];
    let titles = titles.map(|(id, title)| (id.to_owned(), title.to_owned()));
    // ما يظهر على بطاقة المهمة؛ يبقى ما لم يُكتب فارغًا.
    let card = TaskCard { title: texts.task_offer.to_owned(), ..TaskCard::default() };
    Arc::new(PhoneBoard::new(board, titles, [("offer".to_owned(), card)]))
}

// المحادثات. في التطبيق الحقيقي تأتي من الخادم.
#[uniffi::export]
pub fn team_chats(_language: &Language) -> Arc<PhoneChats> {
    let (id, name) = ("lina".to_owned(), "Lina Noor".to_owned());
    Arc::new(PhoneChats::new(vec![Chat { id, name, messages: Vec::new(), unread: 0 }]))
}

// تضيف الرسالة المكتوبة إلى المحادثة.
#[uniffi::export]
pub fn add_message(chats: &PhoneChats, chat: &str, id: String, text: String) {
    let at: DateTime = now();
    // تعني `from: None` أن المستخدم هو من كتب الرسالة.
    let message = ChatMessage { id, from: None, text, at, delivery: Delivery::Sending };
    chats.with(|chats| {
        // تُضاف الرسالة إلى المحادثة المفتوحة فقط.
        for one in chats.iter_mut().filter(|one| one.id == chat) {
            one.messages.push(message.clone());
        }
    });
}
```

<div dir="rtl">

على الشاشة:

</div>

```kotlin
package com.example.shop

import androidx.compose.runtime.Composable
import io.github.atifdag.turevia.Day
import io.github.atifdag.turevia.TureviaBoardView
import io.github.atifdag.turevia.TureviaChat
import io.github.atifdag.turevia.rememberTureviaScreen
import java.util.UUID

// الدالة `open` هي دالتك التي تفتح البطاقة المضغوطة.
@Composable
fun Jobs(texts: ShopTexts, open: (String) -> Unit) {
    // يُبنى مرة واحدة بدالة Rust؛ وتتغيّر نصوصه مع اللغة.
    val board = rememberTureviaScreen(make = ::jobBoard)
    // لوحة المهام. يحفظ تطبيقك الموضع الجديد عند نقل البطاقة.
    TureviaBoardView(texts.items, board, onOpen = open) { card ->
        saveJob(card, board.core.placeText(card))
    }
}

// القيمة `today` هي تاريخ اليوم؛ وتُكتب أيام الرسائل وفقًا لها.
@Composable
fun Team(today: Day, deliver: (chat: String, id: String) -> Unit) {
    val chats = rememberTureviaScreen(make = ::teamChats)
    // المحادثات. تعيد `onRetry` إرسال الرسالة التي لم تُرسل.
    TureviaChat(chats, today, onRetry = deliver) { chat, text ->
        // يعطي كل رسالة اسمًا مختصرًا خاصًا بها.
        val id = UUID.randomUUID().toString()
        // تظهر الرسالة فورًا على أنها قيد الإرسال.
        chats.change { addMessage(this, chat, id, text) }
        // يرسلها تطبيقك إلى الخادم.
        deliver(chat, id)
    }
}
```

<div dir="rtl">

- تنشئ `rememberTureviaScreen` البيانات مرة واحدة وتحفظها عند تدوير الشاشة. غيّر البيانات داخل `change` فتتجدد الشاشة. وإذا كانت نصوصك تتغير مع اللغة فأعط دالة Rust التي تعيد كتابتها بوصفها الدالة الأولى.
- `TureviaBoardView`: تُسحب البطاقة بالضغط عليها مطولًا، وتتحرك اللوحة تلقائيًا عند الحافة. وتنفذ قائمة البطاقة وأوامر قارئ الشاشة النقل نفسه. ولتصفية البطاقات حسب الأشخاص استخدم `TureviaPeopleFilter` مع `PhoneBoard.showPeople`.
- تعرض `TureviaAgendaView` أحداث الشهر، وتحمل `PhoneAgenda` البيانات. ويغيّر السحب الجانبي الشهر. تُكتب أحداث اليوم المختار في الأسفل على الشاشة الضيقة، وفي نافذة على الشاشة العريضة.
- تعرض `TureviaStream` ما حدث مقسمًا إلى أيام. جهّز الأيام في Rust باستخدام `turevia_mobile::stream_days`، واستخدم `onMore` للسجلات الأقدم و`onOpen` للسجل المضغوط.
- تحرر `TureviaFlowEditor` النقاط التي يمر بها المستند، وتحمل `PhoneFlow` البيانات. تُفتح إعدادات النقطة في نافذة وتُطبق عند الضغط على حفظ. وللعرض فقط أعط `locked`.
- تغطي `TureviaChat` و`TureviaMail` الصفحة كلها، فأعط `fixed` في الإطار. على الشاشة العريضة تظهر القائمة والعنصر المفتوح جنبًا إلى جنب، وعلى الضيقة تعيد حركة الرجوع إلى القائمة. وتُنسخ الرسالة بالضغط عليها مطولًا.
- تخبر `TureviaMail` و`TureviaNotes` بما حدث عبر `onAct`. الفتح والتمييز والحذف وتغييرات الملاحظات مطبقة في البيانات، أما شاشة كتابة البريد فهي لك.
- ترسم `TureviaSlides` البطاقات المنزلقة، وترسم `TureviaPersonCard` و`TureviaPeople` و`TureviaTags` الأشخاص والوسوم.
- مع `beside = true` تقف البطاقات المتحركة جنبًا إلى جنب بقدر ما يتسع العرض. ومع `every = 6.seconds` تنتقل من تلقاء نفسها، وتنتظر ما دام المستخدم عليها أو فيها، ويوقفها زر. وتبدأ متوقفة لمن يطلب حركة أقل.
- لصور الأشخاص غلّف التطبيق بـ`TureviaPictures`؛ وأنت تعطي الدالة التي تحمّل الصورة وترسمها. وإن لم تُعط كُتبت الأحرف الأولى.

## التخطيط

| المكوّن | وظيفته |
| --- | --- |
| `TureviaCard` | يجمع المحتوى المترابط عموديًا على خلفية معتمة. |
| `TureviaScroll` | يمرّر المحتوى الذي لا يتسع. عند الوصول إليه بلوحة المفاتيح يُقرأ اسمه وتمرّره مفاتيح الأسهم؛ وعند تشغيل TalkBack لا يكون محطة، بل يُقرأ ما بداخله بالترتيب. |
| `TureviaSeparator` | يفصل الأقسام بخط. |
| `TureviaIcon` | يرسم أيقونة. أعطه `label` إذا لم يكن بجانبه نص. |

يأتي حجم النص وإيقاف الحركة من إعدادات الهاتف. إذا كان التصغير مفعّلًا عند نشر التطبيق فلا تحتاج إلى كتابة قواعد إضافية.

</div>
