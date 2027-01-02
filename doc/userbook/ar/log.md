# السجل التقني

السجل هو التدوين التقني لما يفعله التطبيق أثناء عمله وأين يتعثر. تكتب الشيفرة بمكتبة `tracing` الشائعة، ويضيف `turevia-log` إلى الأسطر رقم الطلب والمستخدم والمؤسسة والوحدة، ويخفي القيم السرية، ويكتب الأسطر في الأماكن التي تختارها.

تؤخذ الحزم حاليًا من المستودع لا من crates.io، ويجب أن تأتي كلها من المكان نفسه:

```toml
[dependencies]
tracing = "0.1"
turevia-config = { git = "https://github.com/atifdag/turevia" }
turevia-log = { git = "https://github.com/atifdag/turevia" }
```

## الإعداد

```rust
use tracing::{info, warn};
use turevia_config::{Reader, Setting};
use turevia_log::{Format, Levels, Request, RollingFile, Screen, Setup};

// يأتي مستوى التفصيل من إعدادات التشغيل: `info, shop::orders=debug`.
const LEVELS: Setting<Levels> = Setting::new("log.levels", "تفصيل السجل.").default("info");

fn main() {
    let config = Reader::new(&[&LEVELS]).environment("SHOP").read().expect("الإعدادات صحيحة");
    let folder = std::env::temp_dir().join("shop-log");
    // يُحتفظ بـ `log` حتى يُغلق التطبيق؛ وعند تركه تُكتب الأسطر المنتظرة.
    let log = Setup::new(config.get(&LEVELS).clone())
        .to(Screen::new(Format::Plain))
        // يُفتح ملف جديد كل يوم وعند بلوغ 10 ميغابايت، وتبقى آخر 14 ملفًا.
        .to(RollingFile::new(folder, "shop").format(Format::Json))
        // حقل سري خاص بالتطبيق؛ أما الأسماء المعروفة فتُخفى أصلًا.
        .hide(["blood_type"])
        .start()
        .expect("يُعدّ السجل مرة واحدة");

    save_order("42");

    // يتغير المستوى دون إيقاف التطبيق.
    let levels = log.levels().module("shop::orders", tracing::level_filters::LevelFilter::DEBUG);
    log.set_levels(levels);
}

fn save_order(user: &str) {
    // يأخذ كل طلب رقمًا، وتحمله كل الأسطر داخله تلقائيًا.
    let request = Request::new();
    request.span().in_scope(|| {
        // يُكتب رقم سجل الشخص لا اسمه.
        request.user(user);
        request.module("orders");
        info!(order = 7, "order saved");
        // يُكتب *** مكان كلمة المرور.
        warn!(password = "a1b2", "weak password");
    });
}
```

يظهر السطر على الشاشة هكذا:

```text
2027-01-02T10:28:47.773Z INFO  shop request=7K3M9QX2V0AB user=42 module=orders: order saved order=7
```

- لا تُعرض رسائل السجل على المستخدم؛ وتُكتب قصيرة وبلغة واحدة.
- في العمل المنتظر (`async`) ينقل `.instrument(request.span().clone())` معلومات الطلب.
- تابع الرقم القادم من الخادم الأمامي باستخدام `Request::from`. والرقم المكتوب بشكل غير صحيح يُستبدل برقم جديد.
- تعطي `current_request` رقم الطلب الجاري؛ ضعه في رد الخطأ. وعندما يخبرك المستخدم بالرقم تجد به كل أسطره.

## القيم السرية

لا تُكتب قيم الأسماء المعروفة مثل كلمة المرور والمفتاح ورقم البطاقة وIBAN ورقم الهوية. ويُعرف الاسم سواء كُتب `apiKey` أو `api-key` أو `API_KEY`؛ وتُخفى كذلك `token=…` داخل النص وكلمة المرور في العنوان. أضف أسماءك باستخدام `hide`. ولا تعطِ قيمة سرية باسم غير معروف أو داخل جملة عادية؛ فلا أداة تستطيع معرفة ذلك.

## مكان الكتابة

| المكان | متى |
| --- | --- |
| `Screen` | إذا كانت بيئة التشغيل تجمع المخرجات |
| `RollingFile` | إذا كان التطبيق يعمل على حاسوب واحد |
| `Collector` | إذا كان سيُبحث في سجلات عدة خوادم من مكان واحد |
| `Place` خاص بك | إذا كانت الكتابة في مكان آخر |

يمكن استخدام عدة أماكن معًا. يرسل `Collector` بصيغة OpenTelemetry المشتركة بين خدمات المراقبة؛ لجامع في الشبكة نفسها فعّل ميزة `http` واستخدم `Collector::http`، وللخدمة التي تتطلب اتصالًا مشفرًا أعطِ طريقة إرسالك إلى `Collector::new`. وتنتظر الأسطر ما دامت الخدمة مغلقة.
