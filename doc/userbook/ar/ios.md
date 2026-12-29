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
[bindings.swift]
module_name = "ShopCore"
ffi_module_name = "ShopCoreFFI"
generate_immutable_records = true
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

<div dir="rtl">

يجهّز هذا البرنامج حزمة Swift. تُستخدم القيمة الأولى في الدالة `texts` على Android فقط.

</div>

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

@main
struct ShopApp: App {
    var body: some Scene {
        WindowGroup { TureviaRoot { Basket() } }
    }
}

struct Basket: View {
    @Environment(\.turevia) private var turevia
    @State private var saving = false

    var body: some View {
        let language = turevia.language
        let texts = ShopTexts(shopTexts(language: language))
        let count = ["count": TextValue.number(number: 3)]
        VStack(alignment: .leading) {
            Text(texts.basket).font(turevia.font(TureviaSize.title, strong: true))
            TureviaCard {
                Text(fillText(text: texts.items, language: language, values: count))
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
    @Binding var look: TureviaLook
    let onDelete: () -> Void

    var body: some View {
        let words = turevia.words
        let names = [words.system, words.light, words.dark]
        let options = zip(TureviaLook.allCases, names).map { (value: $0, name: $1) }
        HStack {
            TureviaSegments(words.look, options: options, selection: $look)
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

يحدد [النموذج](form.md) الحقول والقواعد في Rust، ويرسم Swift الشاشة. أضف الميزة `form` إلى اعتمادية `turevia`، وأضف النصوص `email` و`birthday` و`city` و`ankara` و`izmir` إلى ملف الترجمة. اكتب في قسم Rust دالة تبني النموذج:

</div>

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

<div dir="rtl">

يرسم `TureviaField` على الشاشة المربع المناسب لنوع الحقل ويربط به التسمية والشرح والخطأ:

</div>

```swift
import SwiftUI
import Turevia

struct Join: View {
    @Environment(\.turevia) private var turevia
    @State private var form = TureviaForm(joinForm)
    let texts: ShopTexts
    let onSave: ([String: FieldValue], @escaping (Bool) -> Void) -> Void

    var body: some View {
        let cities = [(value: "ankara", name: texts.ankara), (value: "izmir", name: texts.izmir)]
        TureviaScroll(texts.basket) {
            TureviaFormView(form, onSave: { onSave(form.core.values(), form.finish) }) {
                TureviaFields {
                    TureviaField("email", label: texts.email)
                    TureviaField("birthday", label: texts.birthday)
                    TureviaField("city", label: texts.city, options: cities, widget: .search)
                }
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
    @State private var asking = false
    let texts: ShopTexts
    let empty: () -> Void
    let restore: () -> Void

    var body: some View {
        let words = turevia.words
        TureviaButton(words.delete) { asking = true }
            .tureviaConfirm(
                texts.basket,
                text: texts.tax,
                action: words.delete,
                isPresented: $asking
            ) {
                asking = false
                empty()
                turevia.notices.show(texts.basket, action: words.undo, onAction: restore)
            }
    }
}
```

<div dir="rtl">

- يُستخدم `turevia.notices` من أي شاشة. تُضبط مدة الإشعار وترتيبه ومكانه تلقائيًا، ويبقى الخطأ المعروض بواسطة `.danger` حتى يغلقه المستخدم.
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

#[uniffi::export]
pub fn sales_chart(language: &Language) -> PhoneChart {
    let money = ColumnKind::Money(Currency::LIRA);
    let chart = Chart::new(ChartKind::Columns, money, ["2025", "2026"])
        .with("İzmir", [18_400_000, 21_500_000])
        .with("Ankara", [14_200_000, 16_900_000]);
    PhoneChart::new(&chart, &language.locale())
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
        TureviaSummary(
            texts.items,
            value: "384",
            change: changeBetween(before: 326, now: 384, about: texts.lastYear, lowerIsBetter: false),
            values: [298, 326, 384]
        )
        TureviaCard {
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
