<div dir="rtl">

# مكوّنات الويب

كُتبت مكوّنات الويب باستخدام Leptos. يُرسم المكوّن نفسه في المتصفح وعلى الخادم.

</div>

```toml
[dependencies]
leptos = { version = "0.8", features = ["csr"] }
turevia = { version = "0.1", features = ["fonts", "web"] }
```

<div dir="rtl">

للصفحة التي يجهّزها الخادم استخدم الميزة `ssr` على الخادم و`hydrate` في المتصفح بدلًا من `csr`. قدّم ملفات الخط من العنوان الذي تكتبه في `fonts::css`.

إذا كان موقعك يعمل بسياسة أمان تقول `style-src 'self'` فاكتب نص `fonts::css` و`style` في ملف `.css` تقدّمه، لا داخل `<style>`. تضبط المكونات مقاساتها وألوانها بطريقة لا تمنعها هذه السياسة. وفي الصفحة التي يجهّزها الخادم تُطبَّق هذه المقاسات عند بدء البرنامج في المتصفح.

إذا كنت تبني الصفحة باستخدام Trunk فاكتب هذا في `Trunk.toml`، وإلا نزّل Safari البرنامج مرتين:

</div>

```toml
[build]
pattern_preload = ""
```

```rust
use leptos::prelude::*;
use turevia::fonts;
use turevia::messages::Words;
use turevia::theme::{ButtonKind, Icon, Look, Theme};
use turevia::web::{Button, Card, ThemeRoot, style, text};

#[component]
fn App() -> impl IntoView {
    // المظهر الفاتح أو الداكن؛ تتبع القيمة `System` إعداد الحاسوب.
    let look = RwSignal::new(Look::System);
    // تكون صحيحة أثناء الحفظ.
    let saving = RwSignal::new(false);
    view! {
        // الخطوط والألوان والمقاسات.
        <style inner_html=fonts::css(&fonts::ALL, "/fonts") + &style(&Theme::ALL)></style>
        // توضع كل المكوّنات داخل هذا.
        <ThemeRoot theme=Theme::TUREVIA look>
            // صندوق بإطار.
            <Card>
                <Button
                    // نص الزر؛ يتغيّر هو أيضًا مع اللغة.
                    label=text(|w: &Words| w.save)
                    // يظهر ملوّنًا لأنه الإجراء الرئيسي في الشاشة.
                    kind=ButtonKind::Primary
                    icon=Icon::Save
                    // أثناء العمل يعرض الزر أيقونة دوّارة ولا يمكن الضغط عليه ثانية.
                    busy=saving
                    // يعمل عند الضغط على الزر.
                    on_press=move || saving.set(true)
                />
                // الزر بلا نوع يدل على الإجراء الثانوي.
                <Button label=text(|w: &Words| w.cancel) on_press=move || saving.set(false) />
            </Card>
        </ThemeRoot>
    }
}
```

<div dir="rtl">

توضع كل المكوّنات داخل `ThemeRoot`، وهو يحدد السمة والمظهر واللغة واتجاه الكتابة. تغييرها لا يعيد تحميل الصفحة. إذا لم تكتب `locale` تُستخدم لغة المتصفح، أو الإنجليزية إن لم تكن تلك اللغة جاهزة. إذا كنت تجهّز الصفحة على الخادم فاختر اللغة من ترويسة `Accept-Language` بواسطة `Locale::choose` ومرّرها إلى `ThemeRoot`؛ وفي المتصفح تعطي `browser_locale()` اللغة نفسها.

تعطي `text` النص بلغة الواجهة ويتغير بتغيّرها. تضم `Words` الكلمات الجاهزة. ضع نصوصك في ملفات الترجمة ولا تكتب التسمية بلغة واحدة في الشيفرة. `ShopTexts` في الأمثلة هي مجموعة نصوص التطبيق؛ تُعرَّف مرة واحدة كما في صفحة [اللغة والأرقام والتواريخ](locale.md#النصوص-والترجمات).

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
use shop::ShopTexts;
use turevia::messages::Words;
use turevia::theme::{Icon, Look};
use turevia::web::{IconButton, Segments, Tooltip, text, use_locale};

#[component]
fn Tools() -> impl IntoView {
    // لغة الواجهة الحالية.
    let locale = use_locale();
    let look = RwSignal::new(Look::System);
    // الخيارات: القيمة أولًا ثم النص الظاهر على الشاشة.
    let options = Signal::derive(move || {
        // الكلمات الجاهزة بلغة الواجهة.
        let words = Words::of(&locale.get());
        let names = [words.system, words.light, words.dark].map(str::to_owned);
        Look::ALL.into_iter().zip(names).collect::<Vec<_>>()
    });
    view! {
        // خيارات متجاورة؛ أحدها محدد دائمًا.
        <Segments
            name="look"
            label=text(|w: &Words| w.look)
            options
            // القيمة المختارة.
            selected=look
            // يعمل عندما يضغط المستخدم على خيار آخر.
            on_select=move |value| look.set(value)
        />
        // زر تظهر أيقونته فقط؛ ويقرأ قارئ الشاشة نصه.
        <IconButton icon=Icon::Delete label=text(|w: &Words| w.delete) on_press=|| () />
        // تلميح يُفتح عند المرور فوقه أو الوصول إليه بلوحة المفاتيح.
        <Tooltip id="price-tip" text=text(|t: &ShopTexts| t.tax_included)>
            // تربط `aria-describedby` التلميح بقارئ الشاشة.
            <a href="/price" aria-describedby="price-tip">{text(|t: &ShopTexts| t.price)}</a>
        </Tooltip>
    }
}
```

<div dir="rtl">

- يبقى أحد خيارات `Segments` محددًا دائمًا. يجب أن يكون `name` فريدًا في الصفحة. تغيّر مفاتيح الأسهم الاختيار، وينعكس اتجاهها في اللغات التي تُكتب من اليمين إلى اليسار.
- تضع `icon` الاختيارية أيقونة قبل نص الخيار: `icon=|folder| Icon::Folder`.
- لا يظهر `label` في `IconButton`، لكن قارئ الشاشة يقرؤه ويعرضه التلميح.
- يضيف `Tooltip` تلميحًا إلى عنصرك. يجب أن يمكن الوصول إلى العنصر بلوحة المفاتيح. لا تضع معلومة ضرورية في التلميح وحده.

## النموذج

يعرض `FormView` [النموذج](form.md) في الصفحة. يرسم `FormField` المربع المناسب لنوع الحقل ويربط به التسمية والشرح والخطأ. يأخذ النموذج لغة الواجهة تلقائيًا.

</div>

```rust
use leptos::prelude::*;
use shop::ShopTexts;
use turevia::form::{Field, Form, Values, Widget};
use turevia::locale::Locale;
use turevia::messages::Words;
use turevia::theme::ButtonKind;
use turevia::web::{Actions, Button, FormField, FormView, text};

#[component]
fn Join() -> impl IntoView {
    // لغة النموذج وحقوله وقواعده.
    let form = RwSignal::new(Form::new(Locale::ENGLISH, [
        // حقل بريد إلكتروني إلزامي.
        Field::email("email").required(),
        // حقل تاريخ اختياري.
        Field::date("birthday", Default::default()),
        // حقل إلزامي يُختار من قائمة.
        Field::choice("city").required(),
    ]));
    let ankara = text(|t: &ShopTexts| t.ankara);
    let izmir = text(|t: &ShopTexts| t.izmir);
    // الخيارات: القيمة المخزّنة أولًا ثم النص الظاهر.
    let cities = Signal::derive(move || {
        vec![("ankara".to_owned(), ankara.get()), ("izmir".to_owned(), izmir.get())]
    });
    view! {
        // يعمل فقط إذا كانت كل الحقول صحيحة.
        <FormView id="join" form on_submit=move |values: Values| {
            // هنا ترسل القيمة إلى الخادم.
            let _email = values.text("email");
            // يُبلغ بانتهاء الحفظ؛ أعطِ `false` إن فشل.
            form.update(|form| form.finish(true));
        }>
            // يحدد الحقل نفسه نوع المربع وتسميته وخطأه.
            <FormField name="email" label=text(|w: &Words| w.email) />
            <FormField name="birthday" label=text(|t: &ShopTexts| t.birthday) />
            <FormField
                name="city"
                label=text(|t: &ShopTexts| t.city)
                options=cities
                // يُبحث في الخيارات بالكتابة.
                widget=Widget::Search
            />
            // الأزرار في أسفل النموذج.
            <Actions>
                <Button
                    label=text(|w: &Words| w.save)
                    kind=ButtonKind::Primary
                    // يرسل هذا الزر ومفتاح Enter النموذج.
                    submit=true
                    // ينتظر الزر أثناء الإرسال.
                    busy=Signal::derive(move || form.with(Form::is_sending))
                />
            </Actions>
        </FormView>
    }
}
```

<div dir="rtl">

- عند الإرسال تُفحص الحقول. إن وُجد خطأ انتقل التركيز إلى أول حقل خاطئ، وإلا تسلّم `on_submit` القيم.
- يُقفل النموذج أثناء الحفظ. عند انتهائه أبلغ عن النتيجة بواسطة `finish`. يبقى ما كُتب في الحقول، ويعدّه `finish(true)` محفوظًا.
- أعطِ جمل رموز الخطأ الخاصة بك بواسطة `explain`.
- `help` هو الشرح أسفل المربع و`unit` هي الوحدة بجانبه. يحدد `autocomplete` ما يمكن للمتصفح ملؤه: `name` و`new-password`.
- تُرتَّب الحقول في عمود واحد إلى أربعة أعمدة حسب عرض الصفحة. يشغل النص الطويل والآيبان والملفات والاختيار المتعدد الصف كله، ويمكنك تغيير ذلك بواسطة `wide`. ضع الأزرار داخل `Actions` واكتب زر الإجراء الأساسي في النهاية.
- تظهر كلمة «اختياري» تلقائيًا في تسمية الحقل غير المطلوب.

يحدد [`widget`](form.md#الاختيارات-والملفات) شكل حقول الاختيار.

### الملفات والخطوات

- يعطي `on_file` كل ملف يدخل القائمة ورقمه. ترسل أنت الملف وتبلّغ عن التقدم بواسطة `Form::set_file`. يُستدعى `on_retry` عند إعادة محاولة ملف تعذّر إرساله.
- في النموذج ذي الخطوات ضع حقول كل خطوة داخل `FormStep` واعرض أسماء الخطوات بواسطة `FormSteps`. ينتقل زر `submit` إلى الخطوة التالية حتى الخطوة الأخيرة. استدعِ `Form::back` للرجوع.
- يعرض `Details` التسميات والقيم للقراءة.

يمكنك استخدام المربعات دون نموذج أيضًا: `TextBox` و`Checkbox` و`Radios` و`Checks` و`Select` و`SearchSelect` و`SearchChecks` و`Transfer` و`Calendar` و`TimeList` و`Range` و`ColorBox` و`FilePicker`. ضعها داخل `FieldFrame` لربط التسمية والخطأ.

## الملاحظات

أظهر العمل المنتهي بإشعار، والإجراء ذا النتائج الكبيرة بنافذة تأكيد، والمشكلة المستمرة بشريط تنبيه.

</div>

```rust
use leptos::prelude::*;
use shop::ShopTexts;
use turevia::messages::Words;
use turevia::theme::Icon;
use turevia::web::{Button, Confirm, Notice, text, use_locale, use_notices};

#[component]
fn EmptyBasket() -> impl IntoView {
    let locale = use_locale();
    // الإشعارات التي تظهر في زاوية الشاشة.
    let notices = use_notices();
    // هل نافذة التأكيد مفتوحة.
    let asking = RwSignal::new(false);
    // يعمل عندما يؤكد المستخدم.
    let empty = move || {
        asking.set(false);
        // تُقرأ اللغة في تلك اللحظة ويُكتب الإشعار بها.
        let undo = Words::of(&locale.get_untracked()).undo;
        let basket = ShopTexts::of(&locale.get_untracked()).basket;
        // إشعار بانتهاء العمل؛ اكتب عمل زر التراجع مكان `|| ()`.
        notices.show(Notice::success(basket).action(undo, || ()));
    };
    view! {
        <Button
            label=text(|w: &Words| w.delete)
            icon=Icon::Delete
            // لا يحذف فورًا بل يسأل أولًا.
            on_press=move || asking.set(true)
        />
        // نافذة التأكيد.
        <Confirm
            open=asking
            title=text(|t: &ShopTexts| t.basket)
            text=text(|t: &ShopTexts| t.tax_included)
            // نص زر التأكيد.
            action=text(|w: &Words| w.delete)
            on_confirm=empty
            // يعمل عند الإلغاء أو الضغط على Esc.
            on_close=move || asking.set(false)
        />
    }
}
```

<div dir="rtl">

- تُضبط مدة الإشعار وترتيبه تلقائيًا. يبقى الخطأ المعروض بواسطة `Notice::error` حتى يغلقه المستخدم.
- تقف الإشعارات في أسفل اليمين. غيّر مكانها ومظهرها الممتلئ أو ذا الإطار أو الهادئ بواسطة `notices.set_style(NoticeStyle::new(NoticePlace::Top, NoticeLook::Soft))`. يزيل `without_close` علامة الإغلاق، لكنها تبقى في الخطأ لأنه لا يُغلق تلقائيًا.
- اكتب الإجراء والسجل في عنوان `Confirm`، واسم الإجراء في زر `action`. أعطِ `busy` أثناء العمل؛ فلا تُغلق النافذة ولا يمكن الضغط على الزر مرة أخرى.
- يسأل `ConfirmDelete` قبل حذف سجل لا يمكن استرجاعه. ويُفتح عندما تكتب في `asked` الاسم القصير للسجل واسمه على الشاشة؛ ونصوصه جاهزة.
- يعرض `Dialog` أي محتوى في نافذة أمامية. يُستدعى `on_close` عندما يريد المستخدم إغلاقها، وأنت من يغيّر `open`.

| الجزء | متى |
| --- | --- |
| `Alert` | مشكلة مستمرة تؤثر في الصفحة. ضع زر الحل داخله. |
| `Progress` | عمل طويل. إن لم تعرف النسبة فلا تعطِ `value`، فيتحرك الخط. |
| `Loading` | انتظار قصير. لا يظهر في عمل أقصر من 0.3 ثانية. |
| `Skeleton` | قائمة تُحمَّل أول مرة. |
| `EmptyState` | لا يوجد ما يُعرض. ضع زر ما يمكن فعله داخله. |
| `Badge` | حالة السجل: «مدفوع»، «مسودة». أعطِ `active` للسجل النشط فتمتلئ الشارة باللون الأساسي للسمة. |
| `CountBadge` | الرقم أو النقطة في زاوية العنصر. أعطِ اسمه الكامل بواسطة `label`: «3 رسائل غير مقروءة». |

## التخطيط

| المكوّن | وظيفته |
| --- | --- |
| `Card` | يجمع المحتوى المترابط على خلفية معتمة. |
| `Glass` | الخلفية الزجاجية لشريط ثابت أعلى الصفحة. يصبح معتمًا عند تقليل الشفافية. |
| `ScrollArea` | يمرّر المحتوى الذي لا يتسع داخل مساحته؛ يقرأ قارئ الشاشة `label`. |
| `Separator` | يفصل الأقسام بخط. |
| `IconView` | يرسم أيقونة وحدها. لا يقرؤها قارئ الشاشة، فضع نصًا بجانبها. |

</div>

<div dir="rtl">

## اختبار تطبيقك

تقدّم المكوّنات دورها واسمها الظاهر لقارئ الشاشة وللاختبارات بالطريقة نفسها. في اختبار المتصفح اعثر على العنصر بدوره واسمه لا بصنف CSS، فقد تتغير الأصناف بين الإصدارات. باستخدام Playwright:

</div>

```js
import { expect, test } from "@playwright/test";

test.use({ locale: "en-US" });

test("an empty form is not sent", async ({ page }) => {
  await page.goto("/");
  await page.getByRole("button", { name: "Save" }).click();
  const email = page.getByRole("textbox", { name: "Email" });
  await expect(email).toBeFocused();
  await expect(email).toHaveAttribute("aria-invalid", "true");
});
```

<div dir="rtl">

- تُفتح الواجهة بلغة المتصفح. اختر اللغة في الاختبار باستخدام `locale` واكتب الأسماء بتلك اللغة.
- يحمل مربع الحقل المعرّف `<معرّف النموذج>-<اسم الحقل>`، مثل `#join-email` في النموذج `join`.

</div>
