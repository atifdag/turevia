<div dir="rtl">

# مكوّنات الويب

كُتبت مكوّنات الويب باستخدام Leptos. يُرسم المكوّن نفسه في المتصفح وعلى الخادم.

</div>

```toml
[dependencies]
leptos = { version = "0.8", features = ["csr"] }
turevia = { git = "https://github.com/atifdag/turevia", features = ["fonts", "web"] }
```

<div dir="rtl">

للصفحة التي يجهّزها الخادم استخدم الميزة `ssr` على الخادم و`hydrate` في المتصفح بدلًا من `csr`. قدّم ملفات الخط من العنوان الذي تكتبه في `fonts::css`.

</div>

```rust
use leptos::prelude::*;
use turevia::fonts;
use turevia::locale::Locale;
use turevia::theme::{ButtonKind, Icon, Look, Theme};
use turevia::web::{Button, Card, ThemeRoot, browser_locale, style};

struct Texts {
    save: &'static str,
    cancel: &'static str,
}

fn texts(locale: Locale) -> Texts {
    match locale.id {
        "tr" => Texts { save: "Kaydet", cancel: "Vazgeç" },
        "ar" => Texts { save: "حفظ", cancel: "إلغاء" },
        _ => Texts { save: "Save", cancel: "Cancel" },
    }
}

#[component]
fn App() -> impl IntoView {
    let locale = RwSignal::new(browser_locale());
    let look = RwSignal::new(Look::System);
    let saving = RwSignal::new(false);
    view! {
        <style inner_html=fonts::css(&fonts::ALL, "/fonts") + &style(&Theme::ALL)></style>
        <ThemeRoot theme=Theme::TUREVIA look locale>
            <Card>
                <Button
                    label=Signal::derive(move || texts(locale.get()).save.to_owned())
                    kind=ButtonKind::Primary
                    icon=Icon::Save
                    busy=saving
                    on_press=move || saving.set(true)
                />
                <Button
                    label=Signal::derive(move || texts(locale.get()).cancel.to_owned())
                    on_press=move || saving.set(false)
                />
            </Card>
        </ThemeRoot>
    }
}
```

<div dir="rtl">

توضع كل المكوّنات داخل `ThemeRoot`، وهو يحدد السمة والمظهر واللغة واتجاه الكتابة. تغييرها لا يعيد تحميل الصفحة. إذا لم تكتب `locale` تُستخدم لغة المتصفح، أو الإنجليزية إن لم تكن تلك اللغة جاهزة. إذا كنت تجهّز الصفحة على الخادم فاختر اللغة من ترويسة `Accept-Language` بواسطة `Locale::choose` ومرّرها إلى `ThemeRoot`؛ وفي المتصفح تعطي `browser_locale()` اللغة نفسها.

تطبيقك هو من يعطي التسميات مثل `حفظ`، والمكتبة لا تترجمها. خذ نصوصك من اللغة المحددة كما في المثال، فتتغير التسميات مع تغيّر اللغة.

## الأزرار

| النوع | الاستخدام |
| --- | --- |
| `Primary` | العمل الأساسي في الشاشة. اجعل في كل شاشة زرًا واحدًا منه. |
| `Secondary` | العمل الثاني؛ يُستخدم إذا لم تحدد نوعًا. |
| `Quiet` | عمل يبقى في الخلفية مثل «إلغاء» و«التفاصيل». |
| `Danger` | عمل يصعب التراجع عنه مثل الحذف. |

- اجعل `busy` صحيحًا أثناء تنفيذ العمل: يتجاهل الزر الضغط ويعرض أيقونة دوّارة ويحتفظ بتركيز لوحة المفاتيح.
- `disabled` يعطّل الزر.
- `submit` يجعل الزر يرسل النموذج الذي يوجد فيه.
- `tip` شرح إضافي يظهر في التلميح ويقرؤه قارئ الشاشة.

## الخيارات وزر الأيقونة والتلميح

</div>

```rust
use leptos::prelude::*;
use turevia::locale::Locale;
use turevia::theme::{Icon, Look};
use turevia::web::{IconButton, Segments, Tooltip};

struct Texts {
    look: &'static str,
    looks: [&'static str; 3],
    delete: &'static str,
    price: &'static str,
    tax: &'static str,
}

fn texts(locale: Locale) -> Texts {
    match locale.id {
        "tr" => Texts {
            look: "Görünüm",
            looks: ["Sistem", "Açık", "Koyu"],
            delete: "Sil",
            price: "Fiyat",
            tax: "Vergi dahildir",
        },
        "ar" => Texts {
            look: "المظهر",
            looks: ["النظام", "فاتح", "داكن"],
            delete: "حذف",
            price: "السعر",
            tax: "يشمل الضريبة",
        },
        _ => Texts {
            look: "Look",
            looks: ["System", "Light", "Dark"],
            delete: "Delete",
            price: "Price",
            tax: "Tax included",
        },
    }
}

#[component]
fn Tools(#[prop(into)] locale: Signal<Locale>) -> impl IntoView {
    let look = RwSignal::new(Look::System);
    let text = move |pick: fn(&Texts) -> &'static str| {
        Signal::derive(move || pick(&texts(locale.get())).to_owned())
    };
    let options = Signal::derive(move || {
        let names = texts(locale.get()).looks.map(str::to_owned);
        Look::ALL.into_iter().zip(names).collect::<Vec<_>>()
    });
    view! {
        <Segments
            name="look"
            label=text(|t| t.look)
            options
            selected=look
            on_select=move |value| look.set(value)
        />
        <IconButton icon=Icon::Delete label=text(|t| t.delete) on_press=|| () />
        <Tooltip id="price-tip" text=text(|t| t.tax)>
            <a href="/price" aria-describedby="price-tip">{text(|t| t.price)}</a>
        </Tooltip>
    }
}
```

<div dir="rtl">

- يبقى أحد خيارات `Segments` محددًا دائمًا. يجب أن يكون `name` فريدًا في الصفحة. تغيّر مفاتيح الأسهم الاختيار، وينعكس اتجاهها في اللغات التي تُكتب من اليمين إلى اليسار.
- لا يظهر `label` في `IconButton`، لكن قارئ الشاشة يقرؤه ويعرضه التلميح.
- يضيف `Tooltip` تلميحًا إلى عنصرك. يجب أن يمكن الوصول إلى العنصر بلوحة المفاتيح. لا تضع معلومة ضرورية في التلميح وحده.

## التخطيط

| المكوّن | وظيفته |
| --- | --- |
| `Card` | يجمع المحتوى المترابط على خلفية معتمة. |
| `Glass` | الخلفية الزجاجية لشريط ثابت أعلى الصفحة. يصبح معتمًا عند تقليل الشفافية. |
| `ScrollArea` | يمرّر المحتوى الذي لا يتسع داخل مساحته؛ يقرأ قارئ الشاشة `label`. |
| `Separator` | يفصل الأقسام بخط. |
| `IconView` | يرسم أيقونة وحدها. لا يقرؤها قارئ الشاشة، فضع نصًا بجانبها. |

</div>
