<div dir="rtl">

# اللغة والأرقام والتواريخ

تمنحك ميزة `locale` طريقة كتابة الأرقام والتواريخ واتجاه الكتابة والبحث للتركية والإنجليزية والعربية.

</div>

```rust
use turevia::locale::{Currency, Date, Direction, Locale, Time, search};

// تحمل هذه القيمة طريقة اللغة في كتابة الأرقام والتواريخ والأوقات.
let locale = Locale::TURKISH;
// إذا أُعطي يوم غير موجود مثل 30 فبراير تُعاد `None`.
let day = Date::new(2026, 12, 25).unwrap();

assert_eq!(locale.dates.format(day), "25.12.2026");
assert_eq!(locale.times.format(Time::new(14, 30).unwrap()), "14:30");
// القيمة الثانية هي عدد المنازل العشرية: تصبح 123_450 هكذا 1.234,50.
assert_eq!(locale.numbers.format(123_450, 2), "1.234,50");
// يُعطى المبلغ بأصغر وحدة ويُكتب مع رمزه.
assert_eq!(Currency::LIRA.format(123_450, locale.numbers), "₺1.234,50");
// يعرف اتجاه النص من حرفه الأول.
assert_eq!(Direction::of("مرحبا"), Some(Direction::RightToLeft));

let name = "Işık Yılmaz";
// يتجاهل البحث حالة الحروف والحروف التركية؛ ويعطي نطاق الموضع المطابق.
assert_eq!(search::find(name, "yilmaz").map(|at| &name[at]), Some("Yılmaz"));
```

<div dir="rtl">

- يُعطى الرقم عددًا صحيحًا يشمل الخانات العشرية: مع خانتين يعني `123450` القيمة `1.234,50`. وبذلك لا تحدث أخطاء تقريب.
- لا يفرّق البحث بين الأحرف الكبيرة والصغيرة، ويعدّ I وı وİ وi حرفًا واحدًا. البحث الفارغ لا يجد شيئًا.
- يحدد الحرف الأول اتجاه النص. النص الخالي من الأحرف يعيد `None`.
- أنت من يعطي تاريخ اليوم؛ الحزمة لا تقرأ ساعة الجهاز.

## حساب المال

يحمل `Money` المبلغ مع عملته. الحساب دقيق حتى أصغر وحدة؛ والنتيجة التي لا تتسع لا تُقتطع بل يعود خطأ.

</div>

```rust
use turevia::locale::{Currency, Factor, Locale, Money, MoneyError, Rounding};

# fn main() -> Result<(), MoneyError> {
// سعر الواحدة 33.33 ليرة؛ ويُعطى المبلغ بالقرش.
let price = Money::new(3_333, Currency::LIRA);
// تُشترى ثلاث قطع وتُضاف ضريبة 20 بالمئة.
let net = price.times(3)?;
let tax = net.times(Factor::percent(20))?;
assert_eq!(net.plus(tax)?.format(Locale::TURKISH.numbers), "₺119,99");

// لا يضيع أي قرش عند قسمة 100 ليرة على ثلاثة.
let parts = Money::new(10_000, Currency::LIRA).split(3)?;
assert_eq!(parts.iter().map(|part| part.value).collect::<Vec<_>>(), [3_334, 3_333, 3_333]);

// 250 دولارًا حين يساوي الدولار 43.1275 ليرة.
let rate = Factor::new(431_275, 4);
let lira = Money::new(25_000, Currency::DOLLAR).converted(rate, Currency::LIRA, Rounding::HalfUp)?;
assert_eq!(lira.value, 1_078_188);

// لا تُجمع عملتان مختلفتان؛ حوّل إحداهما أولًا.
let mixed = price.plus(Money::new(100, Currency::DOLLAR));
assert_eq!(mixed, Err(MoneyError::DifferentCurrency));
# Ok(())
# }
```

<div dir="rtl">

- للنسبة الكسرية مثل 18.5 بالمئة اكتب `Factor::new(185, 3)`.
- يطبّق `times_with` عدة عوامل معًا ويقرّب مرة واحدة. تقريب الكمية والخصم كلٍّ على حدة يسبب فرق قرش.
- يوزّع `share` المبلغ حسب الأوزان، مثل توزيع أجرة الشحن على المنتجات. مجموع الحصص يساوي المبلغ دائمًا.
- أنت تختار طريقة التقريب. الافتراضي `HalfUp` يرفع النصف تمامًا؛ وهناك أيضًا `HalfEven` و`Down` و`Up`.
- تعرّف بنفسك، باستخدام `Currency`، العملات التي لا وحدة أصغر لها أو ذات الخانات الثلاث.

## أيام العمل وتاريخ الاستحقاق

يحمل `WorkDays` عطلة نهاية الأسبوع والعطل الخاصة بالمؤسسة؛ وبه تحسب التسليم والاستحقاق وأيام الإجازة.

</div>

```rust
use turevia::locale::{Date, WorkDays};

// العطل الرسمية ذات اليوم الثابت جاهزة؛ وأنت تضيف الأعياد الدينية.
let days = WorkDays::turkish().holiday(Date::new(2027, 3, 9).unwrap());

// يُشحن طلب يوم الاثنين خلال ثلاثة أيام عمل؛ والثلاثاء عطلة.
let order = Date::new(2027, 3, 8).unwrap();
assert_eq!(days.add(order, 3), Date::new(2027, 3, 12));

// تقع فاتورة مدتها 30 يومًا في 23 أبريل فتنتقل إلى يوم العمل التالي.
let invoice = Date::new(2027, 3, 24).unwrap();
assert_eq!(days.due(invoice, 30), Date::new(2027, 4, 26));

// لا يُحسب يوم البداية، ويُحسب يوم النهاية.
assert_eq!(days.between(order, Date::new(2027, 3, 12).unwrap()), 3);
```

<div dir="rtl">

- حدّد نهاية الأسبوع بواسطة `weekend` والعطلة السنوية المتكررة بواسطة `yearly`.
- تعود `None` إذا لم يوجد يوم عمل أو انتهى التقويم.

## اختيار اللغة

إذا لم تحدد لغة تستخدم المكوّنات لغة البيئة: لغة نظام التشغيل على سطح المكتب ولغة المتصفح في الويب. تُستخدم الإنجليزية للغات غير الجاهزة. إذا كنت تتيح للمستخدم اختيار اللغة فمرّر اختياره إلى المكوّنات بنفسك؛ عندئذ لا تُستخدم لغة البيئة.

</div>

```rust
use turevia::locale::Locale;

// يقرأ ترتيب اللغات في المتصفح ويختار أول لغة مناسبة.
assert_eq!(Locale::choose("tr-TR,tr;q=0.9,en;q=0.8"), Locale::TURKISH);
// تُستخدم الإنجليزية لأن الألمانية غير جاهزة.
assert_eq!(Locale::choose("de-DE"), Locale::ENGLISH);
```

<div dir="rtl">

تقرأ `Locale::choose` ترويسة `Accept-Language` من المتصفح وطريقة كتابة اللغات في أنظمة التشغيل.

## النصوص والترجمات

الكلمات الشائعة مثل «حفظ» و«إلغاء» و«اليوم» جاهزة بثلاث لغات في `Words`. لنصوصك الخاصة أضف ملفًا لكل لغة وعرّف مجموعة النصوص مرة واحدة في الحزمة المشتركة لتطبيقك. النص الذي تنساه في إحدى اللغات يوقف البناء.

</div>

```text
# texts/en.ftl
basket = Basket
price = Price
tax_included = Tax included
items = { $count ->
    [0] Your basket is empty
    [one] { $count } item
   *[other] { $count } items
}
```

```rust,ignore
// src/lib.rs
// يقرأ ملفات الترجمة ويحوّل كل نص إلى حقل.
turevia::locale::texts! {
    // كل اسم هو سطر في ملف الترجمة. الترجمة الناقصة توقف البناء.
    pub struct ShopTexts { basket, price, tax_included, items }
    // الاسم المختصر لكل لغة وملفها.
    "en" = "texts/en.ftl",
    "tr" = "texts/tr.ftl",
    "ar" = "texts/ar.ftl",
}
```

تستعمل أجزاء سطح المكتب والويب والهاتف المجموعة نفسها؛ والأمثلة في هذا الكتاب تأخذها من حزمة `shop` الخاصة بالتطبيق:

```rust
use shop::ShopTexts;
use turevia::locale::{Locale, fill};
use turevia::messages::Words;

let locale = Locale::ENGLISH;
// كلمة جاهزة تأتي مع Turevia.
assert_eq!(Words::of(&locale).save, "Save");

// نصوصك باللغة المختارة.
let texts = ShopTexts::of(&locale);
assert_eq!(texts.basket, "Basket");
// يضع الرقم مكان `count`؛ وتختار اللغة صيغة المفرد أو الجمع.
assert_eq!(fill(texts.items, &locale, &[("count", 3.into())]), "3 items");
```

<div dir="rtl">

تضع `fill` القيمة مكان `{ $count }` وتختار الصيغة المناسبة للعدد. الملفات بصيغة Fluent التي تفتحها أدوات الترجمة. لا يُدعم منها إلا `{ $name }` والاختيار حسب العدد.

- يوضع النص في ملف واحد. لا تكتب الكلمة نفسها في مجموعة ثانية؛ فالترجمات تتباعد مع الوقت.
- لا تُعد كتابة كلمة جاهزة في `Words` في ملفك. إن أردت قول الكلمة الجاهزة بصيغة أخرى فغيّرها كما في الأسفل.

## تغيير النصوص الجاهزة وإضافة لغة

اكتب الكلمات التي تغيّرها فقط، والباقي يأتي من اللغة التي تنطلق منها. تحدد `Locale::offer` اللغات التي يقدمها تطبيقك، ولا يُنظر إلا إليها عند اختيار اللغة تلقائيًا. استدعِ الاثنتين مرة واحدة عند بدء البرنامج. تتغير رسائل الخطأ بالطريقة نفسها بواسطة `Messages::replace`.

</div>

```rust
use turevia::locale::{Locale, NumberStyle, Plurals};
use turevia::messages::Words;

// لغة جديدة: تُكتب الفروق فقط ويؤخذ الباقي من التركية.
const GERMAN: Locale = Locale {
    id: "de",
    // علامة الكسر فاصلة وعلامة الآلاف نقطة.
    numbers: NumberStyle { decimal: ',', group: '.' },
    // تُستخدم صيغة المفرد للعدد واحد فقط.
    plurals: Plurals::One,
    alphabet: Locale::ENGLISH.alphabet,
    ..Locale::TURKISH
};

// الكلمات الجاهزة المعدّلة والمضافة. تبقى الكلمة غير المكتوبة في الملف كما هي.
static WORDS: [(&str, Words); 2] = [
    ("tr", Words::TURKISH.with(
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/texts/words.tr.ftl")),
    )),
    ("de", Words::ENGLISH.with(
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/texts/words.de.ftl")),
    )),
];

fn main() {
    // اللغات التي يقدّمها التطبيق. يُستدعى مرة واحدة عند بدء البرنامج.
    Locale::offer(&[Locale::TURKISH, Locale::ENGLISH, GERMAN]);
    // يضع كلماتك مكان الكلمات الجاهزة.
    Words::replace(&WORDS);

    assert_eq!(Locale::choose("de-DE"), GERMAN);
    assert_eq!(Words::of(&GERMAN).save, "Speichern");
    assert_eq!(Words::of(&Locale::TURKISH).save, "Sakla");
}
```

<div dir="rtl">

## اللغات

| اللغة | الاسم المختصر | الرقم | التاريخ | الوقت |
| --- | --- | --- | --- | --- |
| التركية | `tr` | `1.234,50` | `25.12.2026` | `14:30` |
| الإنجليزية | `en` | `1,234.50` | `12/25/2026` | `2:30 PM` |
| العربية | `ar` | `1,234.50` | `25/12/2026` | `2:30 م` |

للغة أخرى اكتب قيمة `Locale` خاصة بك: يكفي الاسم المختصر والاتجاه وعلامات الأرقام وترتيب التاريخ وشكل الوقت وأول أيام الأسبوع وصيغ العدد. تحمل `CalendarWords` أسماء الأشهر والأيام، فأضف أسماء لغتك عبر `CalendarWords::replace`.

</div>
