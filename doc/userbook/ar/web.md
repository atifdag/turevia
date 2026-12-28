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
use turevia::web::{Button, Card, ThemeRoot, style};

#[component]
fn App() -> impl IntoView {
    let look = RwSignal::new(Look::System);
    let saving = RwSignal::new(false);
    view! {
        <style inner_html=fonts::css(&fonts::ALL, "/fonts") + &style(&Theme::ALL)></style>
        <ThemeRoot theme=Theme::TUREVIA look locale=Locale::TURKISH>
            <Card>
                <Button
                    label="Kaydet"
                    kind=ButtonKind::Primary
                    icon=Icon::Save
                    busy=saving
                    on_press=move || saving.set(true)
                />
                <Button label="Vazgeç" on_press=move || saving.set(false) />
            </Card>
        </ThemeRoot>
    }
}
```

<div dir="rtl">

توضع كل المكوّنات داخل `ThemeRoot`، وهو يحدد السمة والمظهر واللغة واتجاه الكتابة. تغييرها لا يعيد تحميل الصفحة.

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
use turevia::theme::{Icon, Look};
use turevia::web::{IconButton, Segments, Tooltip};

#[component]
fn Tools() -> impl IntoView {
    let look = RwSignal::new(Look::System);
    let options = vec![
        (Look::System, "Sistem".to_owned()),
        (Look::Light, "Açık".to_owned()),
        (Look::Dark, "Koyu".to_owned()),
    ];
    view! {
        <Segments
            name="look"
            label="Görünüm"
            options
            selected=look
            on_select=move |value| look.set(value)
        />
        <IconButton icon=Icon::Delete label="Sil" on_press=|| () />
        <Tooltip id="price-tip" text="Vergi dahildir">
            <a href="/price" aria-describedby="price-tip">"Fiyat"</a>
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
