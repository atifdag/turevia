<div dir="rtl">

# المظهر

تمنحك ميزة `theme` السمات والمقاسات والأيقونات، وتمنحك ميزة `fonts` الخط.

## السمات

ست سمات جاهزة: بسيط (`plain`) وTurevia (`turevia`) والربيع (`spring`) والصيف (`summer`) والخريف (`autumn`) والشتاء (`winter`). لكل منها مظهر فاتح ومظهر داكن.

سمة «بسيط» هي الأولى في القائمة وتُستخدم إذا لم يُختر شيء. تظهر بخط نظام التشغيل وبلون التمييز الذي اختاره المستخدم في النظام، وليس لها شريط ملوّن ولا منظر ولا نقش. يعطي المتصفح لون التمييز على الويب. وعلى سطح المكتب اكتب قيمة `accent` التي تعطيها `desktop::settings` في `Theme::with_accent`؛ واللون الذي لا يُقرأ يُغمَّق أو يُفتَّح من تلقاء نفسه. افعل ذلك أيًّا كانت السمة المختارة؛ فقائمة السمات تعرض نقطة سمة «بسيط» بهذا اللون أيضًا.

السمات الجاهزة قيم افتراضية فقط: يمكن لتطبيقك تغيير ألوانها وخطها. ابدأ سمتك الخاصة من سمة جاهزة. تخبرك `check` بالألوان التي لا تُقرأ على خلفيتها؛ لا تستخدم السمة إذا أعادت خطأ.

تنثر سمات الفصول رسومًا صغيرة على خلفية صفحة الويب. اكتب مسارات رسومك في `motifs`؛ وإذا تركته فارغًا بقيت الخلفية سادة.

</div>

```rust
use turevia::theme::{Color, Theme, output};

let mut shop = Theme::SPRING;
shop.id = "shop";
shop.font = Some("Shop Sans");
shop.motifs = &[];
shop.light.accent = Color::hex("#1F6F43");
assert_eq!(shop.check(), Ok(()));

let css = output::css(&[shop, Theme::TUREVIA]);
assert!(css.contains("--tv-font:\"Shop Sans\";"));
assert!(css.contains("--tv-accent:light-dark(#1F6F43,"));
```

<div dir="rtl">

في الويب أضف النص الذي تعيده `css` إلى أنماط الصفحة. تُستخدم أول سمة تكتبها عندما لا يوجد اختيار. يُحفظ اختيار المستخدم في وسم `html`:

</div>

```html
<html lang="tr" dir="ltr" data-theme="shop" data-look="dark">
```

<div dir="rtl">

قيمة `data-look` هي `system` أو `light` أو `dark`. إذا لم تُكتب يُستخدم اختيار النظام. في أنماطك استخدم الألوان بأسماء وظائفها: `var(--tv-surface)` و`var(--tv-text)` و`var(--tv-accent)`.

يظهر منظر السمة أسفل قائمة التنقل. اكتب نص SVG الخاص بك في `scene`؛ وإذا أعطيت `None` بقيت خلفية القائمة سادة. ألوان الشريط العلوي ورسمه في `bar`؛ ونص الشريط الملوّن أبيض، فاختر ألوانًا داكنة. وإذا أعطيت `None` أخذ الشريط لون خلفية الصفحة وأخذ نصه لون النص الرئيسي.

يمكن أن تغطي صورة خلفية صفحة الويب التي لا قائمة فيها أيضًا. أضف نص `output::picture` بعد نص `css`؛ فهو يحسب من ألوان السمة مقدار التفتيح والتعتيم اللازم لقراءة النص فوق الصورة. صورة الربيع الجاهزة في `SPRING_PICTURE`، قدّمها من العنوان الذي تكتبه:

</div>

```rust
use turevia::theme::{SPRING_PICTURE, Theme, output};

let css = output::picture(&Theme::SPRING, "/pictures/spring.webp");
assert!(css.contains("/pictures/spring.webp"));
assert!(!SPRING_PICTURE.is_empty());
```

<div dir="rtl">

## الأيقونات

</div>

```rust
use turevia::theme::Icon;

assert_eq!(Icon::Save.id(), "save");
assert!(Icon::Save.svg().starts_with("<svg"));
```

<div dir="rtl">

تأخذ الأيقونة لون النص المحيط بها. تعرض `Icon::ALL` كل الأيقونات. إذا أعادت `turns` القيمة true فاعكس الأيقونة أفقيًا في اللغات التي تُكتب من اليمين إلى اليسار.

## الخط

</div>

```rust
use turevia::fonts;

let css = fonts::css(&fonts::ALL, "/fonts");
assert!(css.contains("/fonts/TureviaSans-Regular.woff2"));

let (file, bytes) = fonts::TUREVIA_SANS.web[0];
assert_eq!(file, "TureviaSans-Regular.woff2");
assert!(!bytes.is_empty() && !fonts::TUREVIA_SANS.license.is_empty());
```

<div dir="rtl">

السمة هي التي تختار الخط: تستخدم Turevia والربيع والشتاء خط Turevia Sans، ويستخدم الصيف والخريف خط Turevia Serif. يحتوي كلاهما على الأحرف اللاتينية والعربية.

في الويب أضف نص `css` إلى أنماط الصفحة وقدّم ملفات `web` من العنوان الذي كتبته؛ لا ينزّل المتصفح إلا ملفات السمة المختارة. في سطح المكتب والهاتف استخدم ملفي `regular` و`semibold`. التطبيق الذي يوزّع الخط يعرض معه نص `license`.

لاستخدام خطك الخاص اكتب اسمه في الحقل `font` وقدّم ملفه مع تطبيقك: عرّفه بـ `@font-face` في الويب، وأضفه إلى التطبيق في سطح المكتب والهاتف. لا تحتاج عندئذ إلى ميزة `fonts`. القيمة `None` تستخدم خط النظام.

</div>
