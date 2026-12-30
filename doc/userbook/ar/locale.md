<div dir="rtl">

# اللغة والأرقام والتواريخ

تمنحك ميزة `locale` طريقة كتابة الأرقام والتواريخ واتجاه الكتابة والبحث للتركية والإنجليزية والعربية.

</div>

```rust
use turevia::locale::{Currency, Date, Direction, Locale, Time, search};

let locale = Locale::TURKISH;
let day = Date::new(2026, 12, 25).unwrap();

assert_eq!(locale.dates.format(day), "25.12.2026");
assert_eq!(locale.times.format(Time::new(14, 30).unwrap()), "14:30");
assert_eq!(locale.numbers.format(123_450, 2), "1.234,50");
assert_eq!(Currency::LIRA.format(123_450, locale.numbers), "₺1.234,50");
assert_eq!(Direction::of("مرحبا"), Some(Direction::RightToLeft));

let name = "Işık Yılmaz";
assert_eq!(search::find(name, "yilmaz").map(|at| &name[at]), Some("Yılmaz"));
```

<div dir="rtl">

- يُعطى الرقم عددًا صحيحًا يشمل الخانات العشرية: مع خانتين يعني `123450` القيمة `1.234,50`. وبذلك لا تحدث أخطاء تقريب.
- لا يفرّق البحث بين الأحرف الكبيرة والصغيرة، ويعدّ I وı وİ وi حرفًا واحدًا. البحث الفارغ لا يجد شيئًا.
- يحدد الحرف الأول اتجاه النص. النص الخالي من الأحرف يعيد `None`.
- أنت من يعطي تاريخ اليوم؛ الحزمة لا تقرأ ساعة الجهاز.

## اختيار اللغة

إذا لم تحدد لغة تستخدم المكوّنات لغة البيئة: لغة نظام التشغيل على سطح المكتب ولغة المتصفح في الويب. تُستخدم الإنجليزية للغات غير الجاهزة. إذا كنت تتيح للمستخدم اختيار اللغة فمرّر اختياره إلى المكوّنات بنفسك؛ عندئذ لا تُستخدم لغة البيئة.

</div>

```rust
use turevia::locale::Locale;

assert_eq!(Locale::choose("tr-TR,tr;q=0.9,en;q=0.8"), Locale::TURKISH);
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
turevia::locale::texts! {
    pub struct ShopTexts { basket, price, tax_included, items }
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
assert_eq!(Words::of(&locale).save, "Save");

let texts = ShopTexts::of(&locale);
assert_eq!(texts.basket, "Basket");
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

const GERMAN: Locale = Locale {
    id: "de",
    numbers: NumberStyle { decimal: ',', group: '.' },
    plurals: Plurals::One,
    alphabet: Locale::ENGLISH.alphabet,
    ..Locale::TURKISH
};

static WORDS: [(&str, Words); 2] = [
    ("tr", Words::TURKISH.with(
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/texts/words.tr.ftl")),
    )),
    ("de", Words::ENGLISH.with(
        include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/texts/words.de.ftl")),
    )),
];

fn main() {
    Locale::offer(&[Locale::TURKISH, Locale::ENGLISH, GERMAN]);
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
