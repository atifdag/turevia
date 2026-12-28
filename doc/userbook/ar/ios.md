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
