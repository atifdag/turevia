<div dir="rtl">

# التحقق من المدخلات

يقرأ ما يُكتب في حقل النموذج، ويحوّله إلى القيمة التي ستُحفظ، ويبيّن السبب عند الخطأ. لا يرسم أي واجهة، لذلك يعمل الكود نفسه على الخادم وسطح المكتب والهاتف وفي المتصفح.

## التثبيت

</div>

```toml
[dependencies]
turevia = { version = "0.1", features = ["messages"] }
```

<div dir="rtl">

إذا كنت تحتاج إلى القواعد فقط فاكتب `validation` بدلًا من `messages`. كلاهما لا يضيف أي حزمة من جهة أخرى.

## قراءة قيمة

في الحقول النصية، تُرجع `read` النتيجة `Ok(Some(value))` للقيمة الصحيحة، و`Ok(None)` للحقل الفارغ، و`Err(error)` للإدخال غير الصحيح. استخدم `CountRule::check` للتحقق من عدد الاختيارات و`FileRule::check` للتحقق من اسم الملف وحجمه.

</div>

```rust
use turevia::locale::Locale;
use turevia::validation::{Code, PhoneRule, Rule};

let locale = Locale::TURKISH;
// يقرأ ما كتبه المستخدم ويحوّله إلى الصيغة الوحيدة التي تُخزَّن.
assert_eq!(PhoneRule.read(&locale, "0312 000 00 00"), Ok(Some("+903120000000".to_owned())));

// الرقم الناقص يعطي خطأ.
let error = PhoneRule.read(&locale, "0312").unwrap_err();
assert_eq!(error.code, Code::InvalidPhone);
// الاسم المختصر الثابت للخطأ؛ وهو للخادم أو للسجل.
assert_eq!(error.code.id(), "invalid_phone");
```

<div dir="rtl">

يُحفظ الرقم عددًا صحيحًا: مع منزلتين عشريتين يصبح `1,234.50` القيمة `123450`، وتُكتب الحدود بالطريقة نفسها. تاريخ اليوم يقدّمه تطبيقك.

</div>

```rust
use turevia::locale::{Date, Locale};
use turevia::validation::{Code, DateRule, Limit, NumberRule, Rule};

// رقم بمنزلتين عشريتين بين 0 و10,000. تُكتب الحدود أيضًا بأصغر وحدة.
let price = NumberRule::new(2).min(0).max(1_000_000);
// يُقرأ الرقم نفسه بطريقة كتابته في كل لغة.
assert_eq!(price.read(&Locale::TURKISH, "1.234,50"), Ok(Some(123_450)));
assert_eq!(price.read(&Locale::ENGLISH, "1,234.50"), Ok(Some(123_450)));

let today = Date::new(2026, 12, 25).unwrap();
// لا يُقبل تاريخ بعد اليوم.
let birthday = DateRule::new().last(today);
let error = birthday.read(&Locale::TURKISH, "26.12.2026").unwrap_err();
assert_eq!(error.code, Code::TooLate);
// يحمل الخطأ الحد الذي تم تجاوزه أيضًا؛ ويظهر في الجملة.
assert_eq!(error.limit, Some(Limit::Date(today)));
```

<div dir="rtl">

## الحقول المطلوبة

</div>

```rust
use turevia::locale::Locale;
use turevia::validation::{Code, EmailRule, Error, Rule, require};

fn email(text: &str) -> Result<String, Error> {
    // تقبل القواعد النص الفارغ؛ وتحوّله `require` إلى خطأ.
    require(EmailRule.read(&Locale::TURKISH, text)?)
}

assert_eq!(email("ada@example.com"), Ok("ada@example.com".to_owned()));
// حقل إلزامي تُرك فارغًا.
assert_eq!(email("").unwrap_err().code, Code::Required);
```

<div dir="rtl">

## التصحيح أثناء الكتابة

عند الدخول إلى الحقل تزيل `focus` فواصل الآلاف من الرقم. وبعد كل تغيير تأخذ `edit` حالة الحقل السابقة والجديدة، وتعطي النص الذي يظهر فيه وموضع المؤشر. وعند مغادرة الحقل تكتب `tidy` القيمة الصحيحة بشكلها المعتاد، ولا تغيّر النص الذي لا يمكن قراءته. وتظهر الفواصل تلقائيًا أثناء كتابة التاريخ أو الوقت، ولا يُكتب الحرف المضغوط على لوحة المفاتيح في حقل الرقم أو المبلغ. إذا كنت لا تعرف موضع المؤشر فاستخدم `Input::at_end`.

</div>

```rust
use turevia::locale::Locale;
use turevia::validation::{Input, NumberRule, PhoneRule, Rule};

let locale = Locale::TURKISH;
// النص السابق مع موضع المؤشر، ثم ما كتبه المستخدم الآن.
let input = PhoneRule.edit(&locale, &Input::new("0312", 4), Input::new("03125", 5));
// تُضاف المسافة تلقائيًا ويتحرك المؤشر معها.
assert_eq!(input.text, "0312 5");
assert_eq!(input.caret, 6);
// عند مغادرة الحقل يُكتب الرقم بصيغة مرتبة.
assert_eq!(PhoneRule.tidy(&locale, "0312 500 00 00"), "+90 312 500 00 00");

let price = NumberRule::new(2);
// عند دخول الحقل تختفي علامات الآلاف فيسهل التعديل.
assert_eq!(price.focus(&locale, "1.234,50"), "1234,50");
// وتعود عند مغادرة الحقل.
assert_eq!(price.tidy(&locale, "1234,5"), "1.234,50");
```

<div dir="rtl">

عندما يغيّر المستخدم اللغة تحوّل `rewrite` الأرقام والتواريخ إلى طريقة كتابة اللغة الجديدة.

</div>

```rust
use turevia::locale::Locale;
use turevia::validation::{NumberRule, Rule};

let price = NumberRule::new(2);
// عند تغيّر لغة الواجهة يُحوَّل النص في الحقل إلى كتابة اللغة الجديدة.
assert_eq!(price.rewrite("1.234,50", &Locale::TURKISH, &Locale::ENGLISH), "1,234.50");
```

<div dir="rtl">

## رسائل الخطأ

توفّر `turevia::messages` جملة جاهزة لكل خطأ بالتركية والإنجليزية والعربية. لا يحمل الخطأ ما كتبه المستخدم.

</div>

```rust
use turevia::messages::Messages;
use turevia::locale::Locale;
use turevia::validation::{PhoneRule, Rule};

// يُعبَّر عن الخطأ نفسه بجملته في كل لغة.
for locale in [Locale::TURKISH, Locale::ENGLISH, Locale::ARABIC] {
    let error = PhoneRule.read(&locale, "0312").unwrap_err();
    // تأتي الجملة جاهزة وفيها الرقم المثال.
    let message = Messages::of(&locale).text(&error, &locale).unwrap();
    assert!(message.contains("+90 312 000 00 00"));
}
```

<div dir="rtl">

تعطي `Messages::of(&locale)` جمل اللغة، أو الجمل الإنجليزية إن لم توجد جمل بتلك اللغة.

## جملك ولغتك ورموزك الخاصة

يمكنك تغيير أي جملة، وتحديد طريقة كتابة الأرقام والتواريخ في لغة أخرى، وإضافة رموز خطأ خاصة بك. جمل رموزك الخاصة تكتبها أنت.

</div>

```rust
use turevia::messages::Messages;
use turevia::locale::{DateOrder, DateStyle, Direction, Locale, NumberStyle, Plurals};
use turevia::locale::{TimeStyle, Weekday};
use turevia::validation::{Code, Error};

// لغتك الخاصة مع طريقة كتابة الأرقام والتواريخ والأوقات.
const GERMAN: Locale = Locale {
    id: "de",
    // اتجاه الكتابة.
    direction: Direction::LeftToRight,
    // علامة الكسر فاصلة وعلامة الآلاف نقطة.
    numbers: NumberStyle { decimal: ',', group: '.' },
    // يُكتب التاريخ بترتيب اليوم ثم الشهر ثم السنة.
    dates: DateStyle { order: DateOrder::DayMonthYear, separator: '.' },
    // صيغة 24 ساعة؛ بلا تمييز بين الصباح والمساء.
    times: TimeStyle { separator: ':', halves: None },
    // أول يوم في الأسبوع.
    week_start: Weekday::Monday,
    plurals: Plurals::One,
    alphabet: Locale::ENGLISH.alphabet,
};
// تبقى الجمل التي لا تكتبها بالإنجليزية.
const MESSAGES: Messages = Messages {
    required: "Bitte ausfüllen.",
    ..Messages::ENGLISH
};

assert_eq!(MESSAGES.text(&Error::new(Code::Required), &GERMAN).unwrap(), "Bitte ausfüllen.");

// رمز خطأ خاص بك؛ مثلًا لم يقبل الخادم هذا الاسم.
let taken = Error::new(Code::Custom("name_taken"));
assert_eq!(taken.code.id(), "name_taken");
// ليس لرمزك جملة جاهزة؛ يكتبها تطبيقك.
assert_eq!(MESSAGES.text(&taken, &GERMAN), None);
```

<div dir="rtl">

## القواعد

| القاعدة | ما تقبله | ما تعطيه |
| --- | --- | --- |
| `TextRule` | نص يقع عدد أحرفه بين الحدّين الأدنى والأقصى | النص دون مسافات في أوله وآخره |
| `EmailRule` | عنوان لا يزيد على 254 حرفًا وفي نطاقه نقطة | العنوان كما كُتب |
| `PhoneRule` | رقم مع رمز البلد، ومن دونه يُعدّ رقمًا تركيًا | `+903120000000` |
| `IdentityNumberRule` | رقم هوية تركي من 11 رقمًا يتوافق آخر رقمين فيه مع بقية الأرقام | 11 رقمًا |
| `IbanRule` | رقم آيبان يوافق طوله بلده وتصح أرقام التحقق فيه | الآيبان بأحرف كبيرة دون مسافات |
| `TaxNumberRule` | رقم ضريبي تركي من 10 أرقام؛ ورقم الهوية التركي أيضًا إن أردت | 10 أو 11 رقمًا |
| `PlateRule` | لوحة مركبة تركية | `34ABC123` |
| `PostalCodeRule` | رمز بريدي تركي من 5 أرقام يبدأ برمز المحافظة | 5 أرقام |
| `CardNumberRule` | رقم بطاقة يصح رقمه الأخير؛ لا تحفظ القيمة | الأرقام دون مسافات |
| `OneTimeCodeRule` | رمز يصل برسالة نصية أو بالبريد أو من تطبيق المصادقة؛ ست خانات ما لم تغيّرها | الأرقام دون مسافات |
| `NumberRule` | رقم مكتوب بعلامات اللغة | عدد صحيح يشمل المنازل العشرية |
| `MoneyRule` | مبلغ مكتوب مع علامة العملة أو من دونها | عدد صحيح بأصغر وحدة، مثل القرش |
| `DateRule` | يوم موجود في التقويم، وسنته من أربعة أرقام | السنة والشهر واليوم |
| `TimeRule` | نظام 24 ساعة، وتقرأ لغات نظام 12 ساعة أيضًا `2:30 PM` | الساعة والدقيقة |
| `DateTimeRule` | تاريخ ووقت بينهما مسافة | كلاهما معًا |
| `ColorRule` | `#1A2B3C` أو `1a2b3c` أو `#abc` | `#1A2B3C` |

تفحص `CountRule` عدد الاختيارات، وتفحص `FileRule` حجم الملف وامتداده، وكلتاهما عبر `check`.

تُقرأ الأرقام العربية المشرقية والفارسية في الأعداد والتواريخ وأرقام الهاتف والهوية والآيبان والرمز لمرة واحدة.

## رمز تطبيق المصادقة

ينتج تطبيق المصادقة في هاتف المستخدم رمزًا من ست خانات كل 30 ثانية. يحسب `AuthenticatorKey` الرمز نفسه على الخادم ويتحقق مما كتبه المستخدم. أما الرمز الذي ترسله برسالة نصية أو بالبريد فأنت تنشئه وتقارنه.

</div>

```rust
use turevia::locale::Locale;
use turevia::validation::{AuthenticatorKey, OneTimeCodeRule, Rule};

// أنشئ لكل مستخدم 20 بايتًا عشوائيًا من مصدر آمن؛ هذا مثال فقط.
let key = AuthenticatorKey::new(b"12345678901234567890").unwrap();
// اعرض هذا الرابط رمزَ استجابة سريعة؛ يمسحه المستخدم بتطبيق هاتفه.
let link = key.link("Örnek Mağaza", "ada@example.com");
assert!(link.starts_with("otpauth://totp/"));

// الرمز الذي كتبه المستخدم؛ وتُحذف المسافة منه.
let typed = OneTimeCodeRule::new().read(&Locale::TURKISH, "287 082").unwrap().unwrap();
// وقت الخادم: عدد الثواني منذ 1970.
let now = 59;
let used = key.check(&typed, now, None);
assert_eq!(used, Some(1));
// احفظ الرقم العائد؛ فلا يُقبل الرمز نفسه مرة ثانية.
assert_eq!(key.check(&typed, now, used), None);
```

<div dir="rtl">

- احفظ المفتاح مشفّرًا ولا تكتبه في السجل.
- حدّد بنفسك عدد المحاولات الخاطئة؛ فالحزمة لا تعدّها.
- قد تنحرف ساعة الهاتف قليلًا، ولذلك يُقبل الرمز السابق والتالي أيضًا.

## رموز الخطأ

| الرمز | السبب |
| --- | --- |
| `required` | حقل مطلوب فارغ |
| `too_short`، `too_long` | النص قصير أو طويل |
| `invalid_email`، `invalid_phone`، `invalid_identity_number` | العنوان أو الرقم مكتوب بشكل غير صحيح |
| `invalid_iban` | رقم الآيبان ناقص أو مكتوب بشكل خاطئ |
| `invalid_tax_number`، `invalid_plate`، `invalid_postal_code`، `invalid_card_number` | الرقم الضريبي أو اللوحة أو الرمز البريدي أو رقم البطاقة مكتوب بشكل خاطئ |
| `invalid_one_time_code` | خانات الرمز لمرة واحدة ناقصة أو زائدة |
| `wrong_one_time_code` | الرمز لمرة واحدة خاطئ أو انتهت صلاحيته، والخادم هو من يبلّغ بذلك |
| `invalid_number` | الرقم لا يتبع طريقة الكتابة في هذه اللغة |
| `too_small`، `too_large` | الرقم خارج الحدود |
| `invalid_date` | اليوم غير موجود أو مكتوب بشكل غير صحيح |
| `invalid_time`، `invalid_date_time` | تعذّرت قراءة الوقت أو التاريخ مع الوقت |
| `too_early`، `too_late` | التاريخ أو الوقت خارج الحدود |
| `invalid_color` | تعذّرت قراءة اللون |
| `too_few`، `too_many` | عدد الخيارات أو الملفات المختارة قليل أو كثير |
| `file_too_large`، `wrong_file_type` | الملف كبير أو نوعه غير مناسب |
| `not_accepted` | لم يقبله الخادم، وهذا الإصدار لا يعرف السبب |

قد تضيف الإصدارات الجديدة رموزًا أخرى، لذلك أبقِ الفرع `_` عند استخدام `match`.

## الحدود

- يُفحص الشكل فقط، ولا يمكن معرفة ما إذا كان العنوان أو الرقم أو الشخص موجودًا فعلًا.
- يجب أن يفحص الخادم أيضًا القيم التي تصله.
- خارج تركيا وأمريكا الشمالية يُفحص طول رقم الهاتف فقط. الأرقام القصيرة مثل 112 غير مقبولة.
- الرقم المكتوب بعلامات لغة أخرى يُرفض ولا يُحوَّل. في التركية تعني `1.234` ألفًا ومئتين وأربعة وثلاثين.

</div>
