<div dir="rtl">

# مكوّنات iPhone

كُتبت مكوّنات iPhone باستخدام SwiftUI، وتعمل على iOS 17 وما بعده. تبقى اللغة والترجمة وكتابة الأرقام في Rust، ويستخدمها Swift عبر دوال جاهزة.

تحتاج إلى جهاز Mac وRust وXcode. أضف هدفين إلى Rust، أحدهما لجهاز iPhone الحقيقي والآخر للجهاز الافتراضي.

</div>

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
git clone https://github.com/atifdag/turevia
```

<div dir="rtl">

في جهاز Mac بمعالج Intel يكون اسم الهدف الثاني `x86_64-apple-ios`. في المثال التالي يقع المجلدان `turevia` و`shop-mobile` (قسم Rust) جنبًا إلى جنب.

## قسم Rust

أنشئ حزمة Rust صغيرة. ملفات الترجمة الخاصة بك موجودة في هذه الحزمة. إذا كان لديك تطبيق Android أيضًا فكلاهما يستخدم الحزمة نفسها.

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
[bindings.swift]
module_name = "ShopCore"
ffi_module_name = "ShopCoreFFI"
generate_immutable_records = true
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

يجهّز هذا البرنامج حزمة Swift. تُستخدم القيمة الأولى في الدالة `texts` على Android فقط.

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
cargo run --example phone -- ios
```

<div dir="rtl">

شغّل هذا الأمر من جديد عندما تغيّر شيفرة Rust أو السمات أو ملفات الترجمة.

- أضف سمتك الخاصة إلى القائمة التي تعطيها بدلًا من `Theme::ALL`. تُستخدم السمة الأولى إذا لم يُختر شيء. السمة التي لا يتميز نصها عن خلفيتها توقف الأمر ويُذكر اسم اللون.
- تأتي الخطوط الجاهزة تلقائيًا. أضف خطك الخاص إلى التطبيق بواسطة Xcode: إذا كان اسمه في السمة `My Font` فالملفان هما `MyFont-Regular.ttf` و`MyFont-SemiBold.ttf`، واسما PostScript للخط هما `MyFont-Regular` و`MyFont-SemiBold`. اكتب الملفين في قائمة «Fonts provided by application» في `Info.plist`.

## مشروع Xcode

افتح في المشروع «Add Package Dependencies» ثم «Add Local»، واختر المجلد `shop-mobile/target/phone/shop-mobile/ios`، وأضف المكتبة `Turevia` إلى التطبيق. غلّف الشاشة بواسطة `TureviaRoot`:

</div>

```swift
import SwiftUI
import Turevia

// الجزء الذي يعمل عند فتح التطبيق.
@main
struct ShopApp: App {
    var body: some Scene {
        // يعطي السمة والمظهر واللغة للشاشة كلها.
        WindowGroup { TureviaRoot { Basket() } }
    }
}

// صفحة السلة.
struct Basket: View {
    // تأتي السمة المختارة واللغة والكلمات الجاهزة من هنا.
    @Environment(\.turevia) private var turevia
    // تكون صحيحة أثناء الحفظ. تتحدّث الشاشة تلقائيًا عند تغيّرها.
    @State private var saving = false

    var body: some View {
        let language = turevia.language
        // نصوصك باللغة المختارة.
        let texts = ShopTexts(shopTexts(language: language))
        let count = ["count": TextValue.number(number: 3)]
        VStack(alignment: .leading) {
            // العنوان بخط السمة.
            Text(texts.basket).font(turevia.font(TureviaSize.title, strong: true))
            TureviaCard {
                // يضع الرقم مكان `count`؛ وتختار اللغة صيغة المفرد أو الجمع.
                Text(fillText(text: texts.items, language: language, values: count))
                // ما دامت `busy` صحيحة يعرض الزر أيقونة دوّارة ولا يمكن الضغط عليه ثانية.
                TureviaButton(turevia.words.save, kind: .primary, icon: .save, busy: saving) {
                    saving = true
                }
            }
        }
        .padding()
    }
}
```

<div dir="rtl">

- يأخذ `TureviaRoot` السمة والمظهر واللغة. إذا لم تحددها تُستخدم السمة الأولى وإعداد الهاتف الفاتح أو الداكن ولغة الهاتف، أو الإنجليزية إن لم تكن تلك اللغة جاهزة. مرّر اللغة التي اختارها المستخدم بواسطة `chooseLanguage(languages: "ar")`.
- تعطي `turevia.words` الكلمات الجاهزة بلغة الشاشة. كل نص في ملف الترجمة حقل في `ShopTexts`: المفتاح `select_all` يصبح `selectAll`.
- تكتب `formatNumber` الرقم بطريقة اللغة.
- تأخذ مكوّنات SwiftUI الألوان والخط نفسيهما. إذا احتجت إلى لون فاستخدم `turevia.colors`، وإذا احتجت إلى نص بحجم آخر فاستخدم `turevia.font`.

إذا كنت تغيّر الكلمات الجاهزة في Rust بواسطة `Words::replace` أو تضيف لغة بواسطة `Locale::offer`، فأتح دالة Rust تقوم بذلك مع `#[uniffi::export]` واستدعها في `init` تكتبها في `ShopApp`.

## الأزرار والخيارات

</div>

```swift
import SwiftUI
import Turevia

struct Tools: View {
    @Environment(\.turevia) private var turevia
    // المظهر المحدد؛ تُحفظ قيمته في الجزء الذي يفتح هذه الشاشة.
    @Binding var look: TureviaLook
    // يعمل عند الضغط على زر الحذف.
    let onDelete: () -> Void

    var body: some View {
        let words = turevia.words
        // نصوص الخيارات: النظام وفاتح وداكن.
        let names = [words.system, words.light, words.dark]
        // الخيارات: القيمة المخزّنة أولًا ثم النص الظاهر.
        let options = zip(TureviaLook.allCases, names).map { (value: $0, name: $1) }
        HStack {
            // خيارات متجاورة؛ أحدها محدد دائمًا.
            TureviaSegments(words.look, options: options, selection: $look)
            // زر تظهر أيقونته فقط؛ ويقرأ قارئ الشاشة نصه.
            TureviaIconButton(.delete, label: words.delete, action: onDelete)
        }
    }
}
```

<div dir="rtl">

| النوع | الاستخدام |
| --- | --- |
| `primary` | العمل الأساسي في الشاشة. اجعل في كل شاشة زرًا واحدًا منه. |
| `secondary` | العمل الثاني؛ يُستخدم إذا لم تحدد نوعًا. |
| `quiet` | عمل يبقى في الخلفية مثل «إلغاء» و«التفاصيل». |
| `danger` | عمل يصعب التراجع عنه مثل الحذف. |

- لتعطيل الزر استخدم الإعداد `disabled` في SwiftUI.
- اجعل `busy` صحيحًا أثناء تنفيذ العمل: يتجاهل الزر الضغط ويعرض أيقونة دوّارة ويخبر قارئ الشاشة بأنه ينتظر.
- `tip` شرح إضافي يظهر عند الضغط المطوّل ويقرؤه قارئ الشاشة. لا تضع معلومة ضرورية في التلميح وحده.
- يبقى أحد خيارات `TureviaSegments` محددًا دائمًا. الخيار الذي لا يتسع ينتقل إلى السطر التالي.

## النموذج

يحدد [النموذج](form.md) الحقول والقواعد في Rust، ويرسم Swift الشاشة. أضف الميزة `form` إلى اعتمادية `turevia`، وأضف النصوص `birthday` و`city` و`ankara` و`izmir` إلى ملف الترجمة؛ أما تسمية البريد الإلكتروني فتأتي من الكلمات الجاهزة. اكتب في قسم Rust دالة تبني النموذج:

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

```swift
import SwiftUI
import Turevia

struct Join: View {
    @Environment(\.turevia) private var turevia
    // يُبنى مرة واحدة بدالة Rust؛ وتتغيّر نصوصه مع اللغة.
    @State private var form = TureviaForm(joinForm)
    let texts: ShopTexts
    // يأخذ ما كُتب ويُبلغ بالنتيجة عند الانتهاء.
    let onSave: ([String: FieldValue], @escaping (Bool) -> Void) -> Void

    var body: some View {
        // الخيارات: القيمة المخزّنة أولًا ثم النص الظاهر.
        let cities = [(value: "ankara", name: texts.ankara), (value: "izmir", name: texts.izmir)]
        // صفحة يمكن تمريرها إلى الأسفل؛ ويقرأ قارئ الشاشة اسمها.
        TureviaScroll(texts.basket) {
            // يحفظ فقط إذا كانت كل الحقول صحيحة. وتُبلغ بالنتيجة عبر `finish`.
            TureviaFormView(form, onSave: { onSave(form.core.values(), form.finish) }) {
                // تأتي الحقول متجاورة في الشاشة العريضة.
                TureviaFields {
                    // يحدد الحقل نفسه نوع المربع وخطأه.
                    TureviaField("email", label: turevia.words.email)
                    TureviaField("birthday", label: texts.birthday)
                    // يُبحث في الخيارات بالكتابة.
                    TureviaField("city", label: texts.city, options: cities, widget: .search)
                }
                // الزر الذي يرسل النموذج؛ وينتظر أثناء الإرسال.
                TureviaSubmit(turevia.words.save)
            }
        }
    }
}
```

<div dir="rtl">

- يبني `TureviaForm` النموذج مرة واحدة، ويبقى ما كُتب عند تغيّر اللغة.
- يعمل `onSave` فقط إذا كانت كل الحقول صحيحة. يُقفل النموذج أثناء الحفظ؛ عند انتهائه استدعِ `form.finish(true)`، أو `form.finish(false)` إذا فشل الحفظ.
- عند وجود خطأ ينتقل التركيز إلى أول حقل خاطئ. ضع النموذج داخل `TureviaScroll` كي تنتقل الشاشة إليه وتُغلق لوحة الأرقام عند التمرير.
- `help` هو الشرح أسفل المربع و`unit` هي الوحدة بجانبه. يختار `autofill` ما يُقترح من المعلومات المحفوظة على الهاتف.
- يرتّب `TureviaFields` الحقول في عمود واحد إلى أربعة أعمدة حسب العرض. اختر الحقل الذي يشغل الصف كله بواسطة `wide: true`.
- اكتب خطأ الحقل الذي لم يقبله الخادم في Rust: `form.with(|form| form.reject("email", code))`. استدعِ هذه الدالة في Swift داخل `form.change`، فبذلك تتحدث الشاشة. أعطِ جمل رموز الخطأ الخاصة بك بواسطة `PhoneForm::explain`.

يحدد [`widget`](form.md#الاختيارات-والملفات) شكل حقل الاختيار؛ أسماؤه في Swift هي `.radios` و`.search` و`.transfer` و`.switch`.

### الملفات والخطوات

- يفتح زر الملفات نافذة الملفات في الهاتف. تصل أرقام الملفات التي دخلت القائمة وأماكنها مع `onFiles`، ويصل رقم الملف المراد إعادة محاولته مع `onRetry`. قبل قراءة الملف استدعِ الدالة `startAccessingSecurityScopedResource` من مكانه، وعند الانتهاء `stopAccessingSecurityScopedResource`.
- أبلغ عن التقدم بواسطة `form.change { $0.setFile(name: "papers", id: id, state: .going(percent: 40)) }`؛ أعطِ `.done` عند الانتهاء و`.failed` عند الفشل.
- في النموذج ذي الخطوات اكتب حقول الخطوة الحالية فقط داخل `TureviaFields`؛ والخطوة الحالية هي `form.step`. اعرض أسماء الخطوات بواسطة `TureviaSteps`. يكتب `TureviaSubmit` «التالي» وينتقل إلى الخطوة التالية حتى الخطوة الأخيرة. لا يظهر `TureviaBack` في الخطوة الأولى.
- يعرض `TureviaDetails` التسميات والقيم للقراءة.

يمكنك استخدام المربعات دون نموذج أيضًا: `TureviaTextBox` و`TureviaPasswordBox` و`TureviaLongText` و`TureviaCheckbox` و`TureviaRadios` و`TureviaChecks` و`TureviaSelect` و`TureviaSearchSelect` و`TureviaSearchChecks` و`TureviaTransfer` و`TureviaDateBox` و`TureviaRange` و`TureviaColorBox` و`TureviaFilePicker`. أعطِ التسمية والشرح والخطأ بواسطة `TureviaNaming`، واقفل المربع بواسطة `disabled`.

## الملاحظات

أظهر العمل المنتهي بإشعار، والإجراء ذا النتائج الكبيرة بنافذة تأكيد، والمشكلة المستمرة بشريط تنبيه.

</div>

```swift
import SwiftUI
import Turevia

struct EmptyBasket: View {
    @Environment(\.turevia) private var turevia
    // هل نافذة التأكيد مفتوحة.
    @State private var asking = false
    let texts: ShopTexts
    // دالتاك اللتان تفرغان السلة وتستعيدانها.
    let empty: () -> Void
    let restore: () -> Void

    var body: some View {
        let words = turevia.words
        // لا يحذف فورًا بل يسأل أولًا.
        TureviaButton(words.delete) { asking = true }
            // نافذة التأكيد.
            .tureviaConfirm(
                texts.basket,
                text: texts.taxIncluded,
                action: words.delete,
                isPresented: $asking
            ) {
                // يعمل عندما يؤكد المستخدم.
                asking = false
                empty()
                // في الإشعار زر «تراجع» أيضًا.
                turevia.notices.show(texts.basket, action: words.undo, onAction: restore)
            }
    }
}
```

<div dir="rtl">

- يُستخدم `turevia.notices` من أي شاشة. تُضبط مدة الإشعار وترتيبه تلقائيًا، ويبقى الخطأ المعروض بواسطة `.danger` حتى يغلقه المستخدم.
- تقف الإشعارات في الأسفل. ينقلها `notices.place = .top` إلى الأعلى، ويرسمها `notices.look = .soft` بلون هادئ. يزيل `notices.closable = false` علامة الإغلاق، لكنها تبقى في الخطأ لأنه لا يُغلق تلقائيًا.
- يعمل `onAction` بعد مغادرة الشاشة أيضًا؛ فغيّر سجل تطبيقك لا قيمة الشاشة.
- تغلق علامة الإغلاق وحركة الإغلاق في قارئ الشاشة النافذة، ولا يغلقها اللمس خارجها.
- اكتب الإجراء والسجل في العنوان، واسم الإجراء على الزر. أعطِ `busy` أثناء العمل؛ فلا تُغلق النافذة ولا يمكن الضغط على الزر مرة أخرى.
- يسأل `tureviaConfirmDelete` قبل حذف سجل لا يمكن استرجاعه، ونصوصه جاهزة.
- يعرض `tureviaDialog` أي محتوى في نافذة أمامية. اكتب الأزرار في `actions`؛ فتبقى ظاهرة عند تمرير المحتوى.

| الجزء | متى |
| --- | --- |
| `TureviaAlert` | مشكلة مستمرة تؤثر في الشاشة. ضع زر الحل داخله. |
| `TureviaProgress` | عمل طويل. إن لم تعرف النسبة فلا تعطِ `percent`، فيتحرك الخط. |
| `TureviaLoading` | انتظار قصير. لا يظهر في عمل أقصر من 0.3 ثانية. |
| `TureviaSkeleton` | قائمة تُحمَّل أول مرة. |
| `TureviaEmpty` | لا يوجد ما يُعرض. ضع زر ما يمكن فعله داخله. |
| `TureviaBadge` | حالة السجل: «مدفوع»، «مسودة». أعطِ `active` للسجل النشط فتمتلئ الشارة باللون الأساسي للسمة. |
| `tureviaCount` | الرقم أو النقطة في زاوية العنصر. أعطِ اسمه الكامل بواسطة `label`: «3 رسائل غير مقروءة». |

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

تعيد الشاشة بناء المخطط عند تغير اللغة؛ فالأرقام والمبالغ تُكتب بتلك اللغة:

</div>

```swift
import SwiftUI
import Turevia

struct Sales: View {
    @Environment(\.turevia) private var turevia
    let texts: ShopTexts

    var body: some View {
        // بطاقة الملخص: رقم كبير والتغيّر وخط صغير.
        TureviaSummary(
            texts.items,
            value: "384",
            // يحسب الفرق كنسبة مئوية؛ ويكون الإعداد الأخير صحيحًا لقيمة يُستحسن انخفاضها.
            change: changeBetween(before: 326, now: 384, about: texts.lastYear, lowerIsBetter: false),
            // نقاط الخط الصغير.
            values: [298, 326, 384]
        )
        TureviaCard {
            // يرسم المخطط المُعدّ في Rust.
            TureviaChart(texts.items, salesChart(language: turevia.language))
        }
    }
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

```swift
import SwiftUI
import Turevia

struct Items: View {
    @Environment(\.turevia) private var turevia
    // يُبنى مرة واحدة بدالة Rust؛ وتتغيّر نصوصه مع اللغة.
    @State private var table = TureviaTable { basketTable(language: $0) }
    // السجل المطلوب حذفه؛ ومن دونه تكون النافذة مغلقة.
    @State private var deleting: TableRecord?
    let texts: ShopTexts

    var body: some View {
        // الإجراء في قائمة الصف؛ تُظهره `danger` بالأحمر.
        let delete = TureviaRowAction(turevia.words.delete, icon: .delete, danger: true) { id in
            deleting = table.state.records.first { $0.id == id }
        }
        // تبقى النافذة مفتوحة ما دام هناك سجل للحذف.
        let asking = Binding(get: { deleting != nil }, set: { if !$0 { deleting = nil } })
        // مربع البحث وعوامل التصفية؛ تستخدم حالة الجدول نفسها.
        TureviaFilterBar(table)
        // الجدول نفسه؛ تضع `pickable` مربع اختيار في الصفوف.
        TureviaTableView(texts.basket, table: table, actions: [delete], pickable: true)
            // يأتي العنوان والشرح والأزرار جاهزة.
            .tureviaConfirmDelete(deleting?.title ?? "", isPresented: asking) {
                // يحذف السجل بدالة Rust ويحدّث الشاشة.
                if let id = deleting?.id { table.change { deleteItem(table: $0, id: id) } }
                deleting = nil
            }
    }
}
```

<div dir="rtl">

- `table.state` هو ما يظهر من السجلات على الشاشة. استدعِ دالتك التي تغيّر السجلات داخل `table.change`؛ فهكذا تتحدث الشاشة. وتعطي `table.core.picked()` السجلات المحددة.
- أعطِ نصوص عمود الخيارات في Rust بواسطة `PhoneTable::options`؛ ويستخدمها المرشح أيضًا.
- يضع `actions` أزرارًا بجانب السجل؛ وإذا زادت على اثنين جُمعت في قائمة زر واحد. يجعل `onOpen` عنوان السجل زرًا. ويضع `tools` زرًا مثل «إضافة» فوق القائمة.
- يتيح لك `draw` رسم القيمة بمكوّن آخر مثل الشارة؛ والقيمة التي تعيد لها `nil` تظهر نصًا.
- إذا كانت السجلات تأتي من الخادم صفحة بعد صفحة فاستخدم في Rust ‏`from_server` بدلًا من `fill`، فتطلب الشاشة الصفحات بنفسها. التفاصيل في صفحة [ربط الجدول والنموذج بالخادم](records.md).
- لكي تعود الأعمدة التي اختارها المستخدم عند الفتح التالي أعطِ الجدول اسمًا: `TureviaTable(name: "basket") { … }`. التفاصيل في [التفضيلات والمسودات](store.md).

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

```swift
import SwiftUI
import Turevia

struct Files: View {
    // يُبنى مرة واحدة بدالة Rust؛ وتتغيّر نصوصه مع اللغة.
    @State private var tree = TureviaTree { fileTree(language: $0) }
    let texts: ShopTexts
    // دالتك التي تجلب ملفات المجلد.
    let load: (String) async -> [String]

    var body: some View {
        TureviaCard {
            // الطريق إلى الصف المحدد؛ يمكن الضغط على الأسماء.
            TureviaPath(tree)
            // الشجرة؛ تعمل `onLoad` عند فتح المجلد أول مرة.
            TureviaTreeView(texts.items, tree: tree, onLoad: { folder in
                Task {
                    // يجلب المحتوى؛ ولا تتجمد الشاشة أثناء ذلك.
                    let files = await load(folder)
                    // يضع الملفات في المجلد بدالة Rust.
                    tree.change { fillFolder(tree: $0, id: folder, files: files) }
                }
            })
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

```swift
import SwiftUI
import Turevia

struct Stock: View {
    // يُبنى مرة واحدة بدالة Rust؛ وتتغيّر نصوصه مع اللغة.
    @State private var sheet = TureviaSheet { stockSheet(language: $0) }
    let texts: ShopTexts

    var body: some View {
        // الجدول القابل للتحرير. الضغط على القيمة يحرّر تلك الخلية.
        TureviaSheetView(texts.items, sheet: sheet) {
            // يعطي التغييرات لدالة Rust عندما يحفظ المستخدم.
            sheet.change { keepStock(sheet: $0) }
        }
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

```swift
import SwiftUI
import Turevia

struct Report: View {
    // يُبنى مرة واحدة بدالة Rust؛ وتتغيّر نصوصه مع اللغة.
    @State private var table = TureviaTable { basketTable(language: $0) }
    let texts: ShopTexts

    var body: some View {
        TureviaTableView(texts.basket, table: table, tools: {
            // زر التصدير؛ يُجهَّز التقرير عند اختيار Excel أو PDF.
            TureviaExport { table.core.report(title: texts.basket) }
        })
    }
}
```

<div dir="rtl">

- تدخل في التقرير السجلات المختارة، أو كل ما يمر من المرشحات إذا لم يُختر شيء. ولجدول البيانات استعمل `sheet.core.report`. وما يدخل في التقرير مذكور في [صفحة البيانات](data.md#التصدير).
- يختار المستخدم مكان ملف Excel في نافذة ملفات الهاتف. وتظهر النتيجة في [إشعارات](#الملاحظات) التطبيق.
- لملف PDF تُفتح نافذة الطباعة في الهاتف، ويحفظ المستخدم ملف PDF أو يرسله منها بزر المشاركة.
- إذا كانت السجلات تأتي من الخادم صفحة بعد صفحة فأعطِ الزر الجدول نفسه: `TureviaExport(texts.basket, table: table)`. وإذا لم يُحدد شيء طُلبت من الخادم كل السجلات التي تمر من المرشحات.

## إطار التطبيق

ينشئ `TureviaApp` الشريط العلوي والتنقل، وتعطيه أنت الأماكن والصفحات.

```swift
import SwiftUI
import Turevia

struct Shop: View {
    @Environment(\.turevia) private var turevia
    // الاسم المختصر للصفحة المفتوحة.
    @State private var page = "basket"
    let texts: ShopTexts
    let signOut: () -> Void

    var body: some View {
        let words = turevia.words
        // الشريط العلوي والقائمة والصفحة معًا.
        TureviaApp(
            texts.title,
            // صفوف القائمة؛ الصف الذي يحوي صفوفًا يُفتح ويُغلق.
            items: [
                NavItem(id: "basket", label: texts.basket),
                NavItem(
                    id: "stock", label: texts.items,
                    items: [NavItem(id: "report", label: words.details)]),
            ],
            // تتغيّر هذه القيمة عند اختيار صف من القائمة.
            current: $page,
            // الصفوف في أسفل القائمة تمامًا.
            pinned: [NavItem(id: "settings", label: words.settings)],
            // يختار أيقونة كل صف حسب اسمه المختصر.
            icon: { $0 == "settings" ? .settings : .folder }
        ) { place in
            // يرسم الصفحة المختارة من القائمة.
            switch place {
            case "settings": Settings(texts: texts)
            default: TureviaPageHeader(texts.basket)
            }
        } tools: {
            // قائمة المستخدم؛ يظهر على زرها الحرفان الأولان من الاسم.
            TureviaPersonMenu("Ada Brook", items: [TureviaMenuItem(words.signOut, icon: .signOut, action: signOut)])
        }
    }
}
```

- إذا كان عدد الأماكن من اثنين إلى خمسة بلا أقسام فإنها تظهر في الشريط أسفل الشاشة. وإذا وُجد قسم أو زاد العدد فتح الزر في الشريط العلوي القائمة. وتُحسب الأماكن المثبتة أيضًا. وعلى الشاشة العريضة مثل iPad تظهر القائمة دائمًا في البداية.
- تُغلق القائمة المفتوحة بالضغط خارجها، أو بسحبها نحو حافتها، أو بإيماءة الرجوع في قارئ الشاشة.
- عند تغيير المكان تبقى الصفحة السابقة وما كُتب فيها.
- إذا أعطيت `logo` ظهر رسمك بقياس 32 وحدة مكان الاسم، ويظل قارئ الشاشة يقرأ الاسم.
- ليظهر اسم الشخص وعنوانه في أعلى قائمة الحساب اكتب `.heading("Ada Brook", detail: "ada@example.com")` في الصف الأول، ولا يُضغط هذا الصف.
- أعطِ الأسماء القصيرة للصفحات التي تتحرك داخل نفسها في `fixed`.

## علامات التبويب والقوائم

```swift
import SwiftUI
import Turevia

struct Order: View {
    @Environment(\.turevia) private var turevia
    // علامة التبويب المفتوحة.
    @State private var tab = 0
    let texts: ShopTexts
    let save: () -> Void
    let copy: () -> Void

    var body: some View {
        let words = turevia.words
        // تُستخدم الصفوف نفسها في قائمتين.
        let more = [TureviaMenuItem(words.copy, icon: .copy, action: copy)]
        // علامات التبويب: القيمة أولًا ثم النص.
        let tabs = [(value: 0, name: texts.items), (value: 1, name: words.details)]
        TureviaTabs(texts.basket, tabs: tabs, selection: $tab) {
            // الإجراء الرئيسي على الزر والبقية خلف السهم بجانبه.
            TureviaSplitButton(words.save, items: more, action: save)
            // القائمة التي تُفتح بالضغط المطوّل.
            TureviaContextMenu(more) { Text("A-1042") }
            // قسم يُفتح ويُغلق عند الضغط على عنوانه.
            TureviaCollapse(texts.taxIncluded) { Text("%20") }
        }
    }
}
```

- أعطِ `inner` لمجموعة علامات التبويب الثانية داخل علامة تبويب.
- الهاتف نفسه هو الذي يرسم القوائم.
- تُفتح `TureviaContextMenu` بالضغط المطوّل أو بالنقر الأيمن بالفأرة. ويعرض قارئ الشاشة الأعمال نفسها كأعمال العنصر. واجعل الوصول إلى العمل ممكنًا بزر ظاهر أيضًا.
- يفتح `TureviaMenuButton` القائمة من زر مكتوب، ويفتحها `TureviaIconMenu` من زر برمز.

## تسجيل الدخول والبدء والإعدادات

```swift
import SwiftUI
import Turevia

struct Enter: View {
    let texts: ShopTexts
    // نموذج الدخول الجاهز: البريد وكلمة المرور.
    @State private var form = TureviaForm { signInForm(language: $0) }
    // يخبر بسبب فشل الدخول؛ أعطِ `nil` إن لم يوجد.
    let error: String?
    let signIn: (_ email: String, _ password: String) -> Void

    var body: some View {
        // تخطيط الشاشة واسم التطبيق.
        TureviaEntryScreen(texts.title) {
            TureviaSignIn(form, error: error, onSignIn: {
                // يقرأ ما كُتب ويسلّم الدخول إلى تطبيقك.
                let (email, password) = form.read {
                    ($0.field(name: "email").text, $0.field(name: "password").text)
                }
                signIn(email, password)
            })
        }
    }
}

struct Starting: View {
    let texts: ShopTexts
    let error: String?
    let retry: () -> Void

    var body: some View {
        // الشاشة الظاهرة أثناء تجهيز التطبيق؛ وعند الخطأ يظهر زر إعادة المحاولة.
        TureviaSplash(texts.title, error: error, onRetry: retry)
    }
}
```

- لا يعمل `onSignIn` ما دام أحد الحقول فارغًا. استدعِ `form.finish` عندما يجيب الخادم، ويظل الزر منتظرًا حتى ذلك الحين. ويملأ مدير كلمات المرور في الهاتف المربعات.
- اكتب في الخطأ جملة لا تكشف هل العنوان مسجل أم لا. أعطِ `others` لطرق الدخول الأخرى، و`onForgot` لكلمة المرور المنسية، و`onSignUp` للتسجيل.
- يعرض `TureviaSplash` التقدم ما دام لا يوجد خطأ، ويعرض السبب وزر «إعادة المحاولة» عند وجوده.

```swift
import SwiftUI
import Turevia

struct Settings: View {
    let texts: ShopTexts
    @Environment(\.turevia) private var turevia

    var body: some View {
        // تُكتب كل لغة باسمها.
        let languages = [(value: "tr", name: "Türkçe"), (value: "en", name: "English")]
        // بطاقة الإعدادات؛ في كل صف إعداد واحد.
        TureviaSettingsCard {
            TureviaSetting(turevia.words.language) {
                // الدالة `saveLanguage` هي دالتك: تحفظ الاختيار وتغيّر اللغة.
                TureviaLanguageMenu(languages, short: false) { saveLanguage($0) }
            }
        }
        // اسم التطبيق وإصداره ورخص ما يستخدمه.
        TureviaAbout(texts.title, copyright: "© 2026 Example", licenses: [(title: "Turevia, MIT", text: "…")])
    }
}
```

- ليُطبَّق الإعداد فور اختياره، ولا تضف زر حفظ. والدالة `saveLanguage` دالتك أنت: تحفظ الاختيار وتعطيه إلى `TureviaRoot`.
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

```swift
import SwiftUI
import Turevia

struct Jobs: View {
    // يُبنى مرة واحدة بدالة Rust؛ وتتغيّر نصوصه مع اللغة.
    @State private var board = TureviaScreenData { jobBoard(language: $0) }
    let texts: ShopTexts
    // دالتك التي تفتح البطاقة المضغوطة.
    let open: (String) -> Void

    var body: some View {
        // لوحة المهام. يحفظ تطبيقك الموضع الجديد عند نقل البطاقة.
        TureviaBoardView(texts.items, board: board, onOpen: open) { card in
            saveJob(card, board.core.placeText(card: card))
        }
    }
}

struct Team: View {
    @State private var chats = TureviaScreenData { teamChats(language: $0) }
    // تاريخ اليوم؛ وتُكتب أيام الرسائل وفقًا له.
    let today: Day
    // يرسلها تطبيقك إلى الخادم.
    let deliver: (_ chat: String, _ id: String) -> Void

    var body: some View {
        // المحادثات. تعيد `onRetry` إرسال الرسالة التي لم تُرسل.
        TureviaChat(chats, today: today, onRetry: deliver) { chat, text in
            // يعطي كل رسالة اسمًا مختصرًا خاصًا بها.
            let id = UUID().uuidString
            // تظهر الرسالة فورًا على أنها قيد الإرسال.
            chats.change { addMessage(chats: $0, chat: chat, id: id, text: text) }
            deliver(chat, id)
        }
    }
}
```

<div dir="rtl">

- تنشئ `TureviaScreenData` البيانات مرة واحدة بلغة الهاتف. غيّر البيانات داخل `change` فتتجدد الشاشة. وإذا كانت نصوصك تتغير مع اللغة فأعط دالة Rust التي تعيد كتابتها في `rewrite`.
- `TureviaBoardView`: تُسحب البطاقة بالضغط عليها مطولًا، وتتحرك اللوحة تلقائيًا عند الحافة. وتنفذ قائمة البطاقة وأوامر قارئ الشاشة النقل نفسه. ولتصفية البطاقات حسب الأشخاص استخدم `TureviaPeopleFilter` مع `PhoneBoard.showPeople`.
- تعرض `TureviaAgendaView` أحداث الشهر، وتحمل `PhoneAgenda` البيانات. ويغيّر السحب الجانبي الشهر. تُكتب أحداث اليوم المختار في الأسفل على الشاشة الضيقة، وفي نافذة على الشاشة العريضة.
- تعرض `TureviaStream` ما حدث مقسمًا إلى أيام. جهّز الأيام في Rust باستخدام `turevia_mobile::stream_days`، واستخدم `onMore` للسجلات الأقدم و`onOpen` للسجل المضغوط.
- تحرر `TureviaFlowEditor` النقاط التي يمر بها المستند، وتحمل `PhoneFlow` البيانات. تُفتح إعدادات النقطة في نافذة وتُطبق عند الضغط على حفظ. وللعرض فقط أعط `locked`.
- تغطي `TureviaChat` و`TureviaMail` الصفحة كلها، فأعط الاسم القصير لصفحتيهما في `fixed` في الإطار. على الشاشة العريضة تظهر القائمة والعنصر المفتوح جنبًا إلى جنب، وعلى الضيقة يعيد السحب من الحافة إلى القائمة. وتُنسخ الرسالة بالضغط عليها مطولًا.
- تخبر `TureviaMail` و`TureviaNotes` بما حدث عبر `onAct`. الفتح والتمييز والحذف وتغييرات الملاحظات مطبقة في البيانات، أما شاشة كتابة البريد فهي لك.
- ترسم `TureviaSlides` البطاقات المنزلقة، وترسم `TureviaPersonCard` و`TureviaPeople` و`TureviaTags` الأشخاص والوسوم.
- مع `beside: true` تقف البطاقات المتحركة جنبًا إلى جنب بقدر ما يتسع العرض. ومع `every: .seconds(6)` تنتقل من تلقاء نفسها، وتنتظر ما دام المستخدم عليها أو فيها، ويوقفها زر. وتبدأ متوقفة لمن يطلب حركة أقل.
- لصور الأشخاص أضف `tureviaPictures` إلى الصفحة؛ وأنت تعطي الدالة التي تحمّل الصورة وترسمها. وإن لم تُعط كُتبت الأحرف الأولى.

## التخطيط

| المكوّن | وظيفته |
| --- | --- |
| `TureviaCard` | يجمع المحتوى المترابط عموديًا على خلفية معتمة. |
| `TureviaScroll` | يمرّر المحتوى الذي لا يتسع، ويقرأ قارئ الشاشة اسمه. |
| `TureviaWrap` | يضع العناصر جنبًا إلى جنب وينقل ما لا يتسع إلى السطر التالي. |
| `TureviaSeparator` | يفصل الأقسام بخط. |
| `TureviaSymbol` | يرسم أيقونة. أعطه `label` إذا لم يكن بجانبه نص. |

يأتي حجم النص وتقليل الحركة من إعدادات الهاتف. لاستخدام لوحة مفاتيح متصلة يفعّل المستخدم إعداد الوصول الكامل بلوحة المفاتيح في الهاتف.

</div>
