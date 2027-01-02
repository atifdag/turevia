<div dir="rtl">

# النموذج

تحفظ ميزة `form` قيم الحقول والخطأ الذي يظهر وحالة الإرسال والخطوات. لا ترسم شاشة، وتعرض أجزاء الويب وسطح المكتب والهاتف النموذج نفسه.

## التثبيت

</div>

```toml
[dependencies]
turevia = { version = "0.1", features = ["form", "messages"] }
```

<div dir="rtl">

إذا كنت ستكتب جمل الخطأ بنفسك فلن تحتاج إلى `messages`.

## الاستخدام

</div>

```rust
use turevia::form::{Field, Form, Submit};
use turevia::locale::Locale;
use turevia::validation::Code;

// لغة النموذج وحقوله. تبقى أسماء الحقول داخل التطبيق ولا تظهر على الشاشة.
let mut form = Form::new(Locale::TURKISH, [
    Field::text("name").required(),
    Field::email("email").required(),
    Field::checkbox("news"),
]);

// تستدعي المكوّنات هذا أثناء كتابة المستخدم.
form.write("name", "Ada");
form.write("email", "ada@");
// يُفحص الحقل عندما يغادره المستخدم.
form.leave("email");
assert_eq!(form.error("email").unwrap().code, Code::InvalidEmail);
// لا يُرسل ما دام حقل خاطئًا؛ يُعاد اسم أول حقل خاطئ.
assert_eq!(form.submit(), Submit::Wrong("email"));

// يصحّح المستخدم الخطأ.
form.write("email", "ada@example.com");
// إن صحّت الحقول كلها تصل القيم؛ أرسلها إلى الخادم.
let Submit::Ready(values) = form.submit() else { panic!() };
assert_eq!(values.text("email"), Some("ada@example.com"));
assert!(!values.flag("news"));

// لم يقبل الخادم السجل. يبقى ما كُتب في النموذج.
form.finish(false);
// يعرض الخطأ تحت الحقل المعني.
form.reject("email", Code::Custom("email_taken"));
assert_eq!(form.error("email").unwrap().code.id(), "email_taken");
```

<div dir="rtl">

- لا يظهر خطأ أثناء الكتابة لأول مرة، بل عند مغادرة الحقل، ويختفي عند تصحيحه.
- تخبر `write` بما كُتب، وتخبر `enter` و`leave` بدخول الحقل ومغادرته. إذا كنت تعرف موضع المؤشر أيضًا فاستخدم `edit`.
- تعطي `submit` اسم أول حقل خاطئ أو تعطي القيم. وبعد إعطاء القيم يُقفل النموذج، فأخبره بنتيجة الحفظ عبر `finish`.
- تكتب `reject` خطأً على حقل لم يقبله الخادم، ويختفي عندما يغيّر المستخدم الحقل.
- تعطي `error` رمزًا، وتكتب [`messages`](validation.md) جملته.

## الحقول

| الحقل | تُقرأ قيمته عبر |
| --- | --- |
| `text`، `text_with`، `long_text`، `password`، `email`، `phone`، `identity_number`، `iban`، `tax_number`، `plate`، `postal_code`، `card_number`، `one_time_code`، `color` | `values.text(name)` |
| `number`، `money`، `slider` | `values.number(name)` |
| `date`، `time`، `date_time` | `values.date(name)`، `values.time(name)`، `values.date_time(name)` |
| `checkbox` | `values.flag(name)` |
| `choice`، `choices` | `values.choice(name)`، `values.choices(name)` |
| `files` | `values.files(name)` |

يمكنك استخدام قاعدتك الخاصة عبر `Field::own`. تجعل `required` الحقل مطلوبًا، ومربع الاختيار المطلوب يجب تحديده.

## قواعدك الخاصة والخطوات

تنظر `Field::check` إلى حقل واحد، وتنظر `Form::check` إلى عدة حقول معًا. يظهر الخطأ على الحقل الذي تسميه. تقسم `steps` النموذج إلى خطوات، وتفحص `next_step` حقول تلك الخطوة فقط.

</div>

```rust
use turevia::form::{Field, Form};
use turevia::locale::Locale;
use turevia::validation::{Code, TextRule};

// 8 أحرف على الأقل.
let password = TextRule::new().min(8);
// قواعد الحقول نفسها.
let mut form = Form::new(Locale::TURKISH, [
    Field::email("email").required(),
    Field::password("password", password).required(),
    Field::password("again", password).required(),
])
// قاعدتك التي تفحص حقلين معًا. يظهر الخطأ على الحقل “again”.
.check("again", |values| {
    let same = values.text("password") == values.text("again");
    // إن اختلفت كلمتا المرور يُعاد رمز الخطأ هذا؛ وتكتب أنت جملته.
    (!same).then_some(Code::Custom("passwords_differ"))
})
// تسأل الخطوة الأولى عن البريد والثانية عن كلمتي المرور.
.steps([vec!["email"], vec!["password", "again"]]);

// لا يُنتقل إلى الخطوة الثانية والبريد فارغ.
assert_eq!(form.next_step(), Err("email"));
// تُفتح الخطوة التالية بعد ملء الحقل.
form.write("email", "ada@example.com");
assert_eq!(form.next_step(), Ok(()));
// الخطوة الحالية وعدد الخطوات. يبدأ العدّ من الصفر.
assert_eq!((form.step(), form.step_count()), (1, 2));
```

<div dir="rtl">

## الاختيارات والملفات

أنت من يحفظ محتوى الملف ويرسله، ويعرض النموذج اسمه وحجمه وحالته. الملف غير المناسب لا يدخل القائمة ويظهر السبب على الحقل.

</div>

```rust
use turevia::form::{Field, FileState, Form};
use turevia::locale::Locale;
use turevia::validation::{Code, CountRule, FileRule};

// ملفات PDF لا تتجاوز 5 ميغابايت.
let papers = FileRule::new().max_size(5 * 1024 * 1024).kinds(&["pdf"]);
let mut form = Form::new(Locale::TURKISH, [
    // اختيار واحد.
    Field::choice("city").required(),
    // يجب اختيار يومين على الأقل.
    Field::choices("days", CountRule::new().min(2)),
    // يمكن إضافة ثلاثة ملفات على الأكثر.
    Field::files("papers", papers, CountRule::new().max(3)),
]);

// يختار مدينة من القائمة.
form.choose("city", Some("ankara"));
// يختار اليوم؛ وإن استُدعي مرة أخرى يلغي الاختيار.
form.toggle("days", "monday");
form.toggle("days", "friday");

// يضيف الملف باسمه وحجمه؛ وترسل المحتوى أنت.
let id = form.add_file("papers", "report.pdf", 2048).unwrap();
// أُرسل 40 بالمئة من الملف.
form.set_file("papers", id, FileState::Sending(40));

// لا يُضاف الملف الذي ليس PDF؛ ويظهر خطؤه تحت الحقل.
assert_eq!(form.add_file("papers", "photo.png", 2048), None);
assert_eq!(form.error("papers").unwrap().code, Code::WrongFileType);
```

<div dir="rtl">

يحدد `widget` شكل حقول الاختيار:

| `widget` | شكله |
| --- | --- |
| إذا لم يُكتب | قائمة تُفتح للاختيار الواحد، ومربعات تأشير للاختيار المتعدد |
| `Radios` | اختيار واحد تظهر كل خياراته |
| `Search` | قائمة تضيق أثناء الكتابة؛ استخدمها عند كثرة الخيارات |
| `Transfer` | النقل بين قائمتين في الاختيار المتعدد |
| `Switch` | مفتاح تشغيل وإيقاف بدل مربع التأشير |

الصف الفارغ في أول القائمة يلغي الاختيار. إذا كان أحد الخيارات محددًا دائمًا فأخفِ هذا الصف باستخدام `empty_row`. ولكتابة نصك الخاص، مثل «كل الفروع»، بدل الكلمة التي تظهر عند عدم الاختيار استخدم `empty_text`. اسمهما في Android وiPhone هو `emptyRow` و`emptyText`؛ وهناك لا يظهر الصف الفارغ إلا في الحقل غير الإلزامي ما لم تحدد غير ذلك.

## عند تغيير اللغة

تعيد `change_locale` كتابة الأرقام والتواريخ والأوقات المقروءة بطريقة اللغة الجديدة. النص الذي لا يمكن قراءته يبقى كما هو، ويبقى خطؤه حتى يغيّره المستخدم.

## النموذج غير المكتمل

إذا خرج المستخدم قبل إكمال النموذج يمكن حفظ ما كتبه. يعطي `draft` النص الذي يُحفظ، ويعرضه `offer_draft` على المستخدم عند الفتح التالي. مكان الحفظ وأمثلة المنصات الأربع في [التفضيلات والمسودات](store.md).

## الحدود

- إذا استخدمت اسمًا غير موجود في النموذج يتوقف البرنامج ويذكر الاسم.
- يجب أن يفحص خادمك القيم أيضًا.
- لا يظهر ما كُتب ولا أسماء الملفات في مخرجات تتبع الأخطاء. وعدم كتابة القيم التي تأخذها من `values` في السجلات مسؤوليتك.

</div>
