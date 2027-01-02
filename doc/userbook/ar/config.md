# إعدادات التشغيل

هي القيم التي يقرؤها التطبيق عند فتحه: المنفذ الذي يستمع إليه، وعنوان قاعدة البيانات، ومكان الملفات. يُعاد تشغيل التطبيق لتغييرها. يُعرَّف كل إعداد مرة واحدة في الشيفرة، ويعطي من يثبّت التطبيق قيمته في ملف أو في البيئة أو في سطر الأوامر.

هذا الجزء في حزمة مستقلة، ويؤخذ حاليًا من المستودع لا من crates.io. ويجب أن يأتي السطران من المكان نفسه:

```toml
[dependencies]
turevia = { git = "https://github.com/atifdag/turevia", features = ["messages"] }
turevia-config = { git = "https://github.com/atifdag/turevia" }
```

## التعريف والقراءة

```rust
use std::time::Duration;

use turevia::locale::Locale;
use turevia_config::{Define, Reader, Secret, Setting};

// إذا لم يُعطَ إعداد له قيمة افتراضية تُستخدم هذه القيمة.
const PORT: Setting<u16> =
    Setting::new("server.port", "المنفذ الذي يستمع إليه الخادم.").default("8080");
const WAIT: Setting<Duration> =
    Setting::new("server.wait", "أطول مدة لانتظار الرد.").default("30s");
// الإعداد الذي ليس له قيمة افتراضية مطلوب. يخفي `Secret` القيمة في كل المخرجات.
const ADDRESS: Setting<Secret> = Setting::new("database.address", "عنوان قاعدة البيانات.");
// الإعداد الذي يمكن تركه يُكتب باستخدام `Option`.
const NOTICE: Setting<Option<String>> = Setting::new("notice", "الإعلان الظاهر عند الدخول.");

const SETTINGS: &[&dyn Define] = &[&PORT, &WAIT, &ADDRESS, &NOTICE];

fn main() {
    // لا مشكلة إن لم يوجد الملف؛ فقد تأتي القيم من البيئة أو من سطر الأوامر.
    let read = Reader::new(SETTINGS)
        .file("shop.toml")
        .environment("SHOP")
        .command_line()
        .read();
    let config = match read {
        Ok(config) => config,
        Err(problems) => {
            // تُكتب كل القيم الناقصة والخاطئة معًا؛ ولا يُفتح التطبيق ناقصًا.
            eprintln!("{}", problems.text(&Locale::ARABIC));
            return;
        }
    };
    // الأسماء المكتوبة خطأً لا توقف الفتح، لكن يجب أن تُرى.
    for unknown in config.unknown() {
        eprintln!("{}", unknown.text(&Locale::ARABIC));
    }
    println!("{} {:?}", config.get(&PORT), config.get(&WAIT));
    // لا تُكشف القيمة السرية إلا حيث تُستخدم.
    let _address: &str = config.get(&ADDRESS).reveal();
}
```

## من أين تأتي القيمة

الترتيب هو المبيّن أدناه، وتُستخدم أول قيمة موجودة.

| المكان | كيف يُكتب `server.port` |
| --- | --- |
| سطر الأوامر | `--server.port 9000` أو `--server.port=9000` |
| البيئة | `SHOP_SERVER_PORT=9000` |
| خدمة الأسرار | تُسأل عن الإعدادات السرية فقط |
| ملف الإعدادات | `port = 9000` في قسم `[server]` |
| الشيفرة | `default("8080")` |

- يتغير مكان ملف الإعدادات باستخدام `--config` أو `SHOP_CONFIG`. وإذا لم يوجد الملف المعطى بهذه الطريقة فلا يُفتح التطبيق.
- تُكتب المدة مثل `30s` أو `5m` أو `2h`. وتُكتب القائمة `["a", "b"]` في الملف و`a,b` في الأماكن الأخرى.
- لنوع خاص بك اكتب `Read`؛ ومع `Expected::Choice` تُعدَّد القيم الصالحة في رسالة الخطأ وفي الملف النموذجي.

## القيم السرية

- لا تُعطى القيمة السرية في سطر الأوامر لأن مستخدمي الحاسوب الآخرين قد يرونها.
- لحفظ القيمة في ملف مستقل أضف `_file` إلى آخر الاسم: `address_file = "address.txt"` أو `SHOP_DATABASE_ADDRESS_FILE`. ويُقرأ المكان المكتوب في ملف الإعدادات نسبةً إلى مجلد ذلك الملف.
- اربط خدمة الأسرار باستخدام `vault`. تأخذ الدالة اسم الإعداد، وتعيد `Ok(None)` إن لم توجد قيمة، والسبب إن تعذر الوصول إلى الخدمة.

## الملف النموذجي

تكتب `sample` كل الإعدادات مع شرحها ونوعها وقيمتها الافتراضية. أضفها إلى تطبيقك كأمر، فيبقى الملف مطابقًا للشيفرة.

```rust
use turevia::locale::Locale;
use turevia_config::{Define, Setting, sample};

const PORT: Setting<u16> =
    Setting::new("server.port", "المنفذ الذي يستمع إليه الخادم.").default("8080");
const SETTINGS: &[&dyn Define] = &[&PORT];

fn main() {
    // ينشئ الأمر `shop sample-config > shop.toml` الملف.
    if std::env::args().nth(1).as_deref() == Some("sample-config") {
        print!("{}", sample(SETTINGS, "SHOP", &Locale::ARABIC));
    }
}
```
