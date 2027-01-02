<div dir="rtl">

# مكوّنات سطح المكتب

كُتبت مكوّنات سطح المكتب باستخدام Iced، وتعمل على Windows وmacOS وLinux.

</div>

```toml
[dependencies]
iced = { version = "0.14", default-features = false, features = ["thread-pool"] }
turevia = { version = "0.1", features = ["desktop", "fonts", "gpu"] }
```

```rust,no_run
use iced::window::{self, Id};
use iced::{Element, Subscription, Task};
use shop::ShopTexts;
use turevia::desktop::{self, Button, Reader, Ui};
use turevia::fonts;
use turevia::messages::Words;
use turevia::theme::{ButtonKind, Icon, Theme};

// ما يحتفظ به التطبيق.
#[derive(Default)]
struct App {
    // الاتصال بقارئ الشاشة.
    reader: Reader,
    // تكون صحيحة أثناء الحفظ.
    saving: bool,
}

// الأحداث التي قد تقع في التطبيق. يصل كل حدث إلى الدالة `update`.
#[derive(Debug, Clone)]
enum Message {
    // فُتحت النافذة.
    Opened(Id),
    // طلب قارئ الشاشة شيئًا.
    Reader,
    // ضُغط مفتاح Tab؛ تكون القيمة `true` إذا كان Shift مضغوطًا أيضًا.
    Tab(bool),
    // ضُغط زر «حفظ».
    Save,
    // أُغلقت النافذة.
    Closed,
}

// يُعدّ التطبيق ويشغّله: يستدعي Iced الدوال أدناه عند الحاجة.
fn main() -> iced::Result {
    let mut app = iced::daemon(App::open, App::update, App::view)
        // عنوان النافذة.
        .title(|_: &App, _| ShopTexts::of(&ui().locale).basket.to_owned())
        // يعطي ألوان السمة للنافذة أيضًا.
        .theme(|_: &App, _| ui().iced())
        // الأحداث المطلوب متابعتها.
        .subscription(App::listen);
    // يحمّل الخطوط الجاهزة بشكليها العادي والعريض.
    for family in fonts::ALL {
        app = app.font(family.regular).font(family.semibold);
    }
    app.run()
}

// السمة والمظهر. للمظهر الداكن اكتب `true` بدل `false`. تأتي اللغة من الحاسوب.
fn ui() -> Ui {
    Ui::new(Theme::TUREVIA, false)
}

impl App {
    // البداية: تفتح النافذة وتعطي القيم الأولى.
    fn open() -> (Self, Task<Message>) {
        let (_, open) = window::open(window::Settings {
            // تبقى النافذة مخفية حتى يتصل قارئ الشاشة.
            visible: false,
            ..window::Settings::default()
        });
        // يصل `Message::Opened` عند فتح النافذة.
        (Self::default(), open.map(Message::Opened))
    }

    // تعالج الحدث وتغيّر القيم، ثم تُرسم الشاشة من جديد.
    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            // تصل قارئ الشاشة أولًا ثم تُظهر النافذة.
            Message::Opened(id) => {
                let show = window::set_mode(id, window::Mode::Windowed);
                // تحفظ `chain` الترتيب: لا تظهر النافذة قبل اكتمال الاتصال.
                return self.reader.attach(id).chain(show);
            }
            // تنتقل بلوحة المفاتيح إلى المكوّن التالي أو السابق.
            Message::Tab(back) => return desktop::tab(back),
            // هنا تبدأ الحفظ؛ ينتقل الزر إلى حالة الانتظار.
            Message::Save => self.saving = true,
            // تنهي البرنامج عند إغلاق النافذة.
            Message::Closed => return iced::exit(),
            // لا شيء مطلوب؛ يُجاب الطلب عند إعادة رسم الشاشة.
            Message::Reader => {}
        }
        // لا عمل آخر بعد ذلك.
        Task::none()
    }

    // الأحداث التي يتابعها التطبيق؛ يذهب كل منها إلى الدالة `update`.
    fn listen(&self) -> Subscription<Message> {
        Subscription::batch([
            // مفتاح Tab: للتنقل بين المكوّنات بلوحة المفاتيح.
            desktop::tabs().map(Message::Tab),
            // تصل طلبات قارئ الشاشة من هنا.
            self.reader.requests().map(|()| Message::Reader),
            // إغلاق النافذة: لإنهاء البرنامج.
            window::close_events().map(|_| Message::Closed),
        ])
    }

    // ترسم الشاشة بحسب القيم الحالية.
    fn view(&self, _window: Id) -> Element<'_, Message> {
        // تأخذ كل المكوّنات السمة واللغة من هنا.
        let ui = ui();
        let title = ShopTexts::of(&ui.locale).basket;
        let save = Button::new(&ui, Words::of(&ui.locale).save)
            // يظهر ملوّنًا لأنه الإجراء الرئيسي في الشاشة.
            .kind(ButtonKind::Primary)
            .icon(Icon::Save)
            // أثناء العمل يعرض الزر أيقونة دوّارة ولا يمكن الضغط عليه ثانية.
            .busy(self.saving)
            // من دون هذا السطر لا يمكن الضغط على الزر.
            .on_press(Message::Save);
        // خلفية النافذة وفوقها بطاقة. للخلفية الزجاجية أعطِ `true` بدل `false`.
        let content = ui.ground(false, ui.card(save));
        // تعطي الشاشة للنافذة ولقارئ الشاشة. القيمة `1.0` هي نسبة التكبير.
        self.reader.screen(title, 1.0, content)
    }
}
```

<div dir="rtl">

- يحمل `Ui` السمة والمظهر الداكن أو الفاتح واللغة، ويأخذه كل مكوّن. اللغة هي لغة نظام التشغيل، أو الإنجليزية إن لم تكن تلك اللغة جاهزة. غيّر الحقل `locale` لاستخدام لغة أخرى.
- تعطي `Words` الكلمات الجاهزة بلغة الواجهة. ضع نصوصك في ملفات الترجمة ولا تكتب التسمية بلغة واحدة في الشيفرة. `ShopTexts` في الأمثلة هي مجموعة نصوص التطبيق؛ تُعرَّف مرة واحدة كما في صفحة [اللغة والأرقام والتواريخ](locale.md#النصوص-والترجمات).
- تطبيقك هو من يحمّل الخط. إذا حمّلت خطك الخاص فاكتب اسمه في الحقل `font` في السمة. السمة التي لا تحدد خطًا تُرسم بخط النظام؛ وفي Linux تقرؤه `window_settings`، لذا افتح النافذة بهذه الإعدادات.
- السمات الجاهزة قيم افتراضية فقط. أعطِ سمتك الخاصة أيضًا إلى `Ui::new`، وأضفها باسمها إلى القائمة التي تعطيها إلى `look_menu` ليتمكن المستخدم من اختيارها. طريقة كتابة السمة في صفحة [المظهر](appearance.md#السمات).

## لوحة المفاتيح وقارئ الشاشة

لا يدعم Iced بنفسه التنقل بمفتاح Tab ولا قارئ الشاشة. يفعّل المثال أعلاه الاثنين:

1. افتح النافذة مخفية وأظهرها بعد انتهاء `Reader::attach`. في Windows لا يمكن ربط نافذة ظاهرة.
2. غلّف الشاشة كلها بواسطة `Reader::screen`. القيمة الثانية هي `scale_factor` التي تعطيها لـ Iced.
3. فعّل الاشتراكين `Reader::requests` و`tabs`. مرّر القيمة القادمة من `tabs` إلى الدالة `tab`.

لكل نافذة قيمة `Reader` خاصة بها. غلّف العنصر الذي ترسمه بنفسك بواسطة `Part`: يقرأ قارئ الشاشة نوعه واسمه، ويمنحه `keys` تركيز لوحة المفاتيح، ويضيف `tip` تلميحًا. أعطِ حالته بواسطة `selected` و`checked` و`expanded` و`value` و`level` و`disabled`. واستقبل ما يكتبه قارئ الشاشة أو الإملاء بواسطة `on_write`؛ أما `TextBox` و`LongText` ومربع الشفرة فتستقبله بنفسها.

## الأزرار والخيارات

</div>

```rust
use iced::Element;
use turevia::desktop::{Button, Segments, Ui};
use turevia::messages::Words;
use turevia::theme::{Icon, Look};

// الأحداث التي قد تقع في الشاشة.
#[derive(Clone)]
enum Message {
    // اختير مظهر: النظام أو فاتح أو داكن.
    Look(Look),
    // ضُغط زر الحذف.
    Delete,
}

// القيمة `look` هي المظهر المحدد الآن.
fn tools<'a>(ui: &Ui, look: Look) -> Element<'a, Message> {
    let words = Words::of(&ui.locale);
    // نصوص الخيارات بترتيب `Look::ALL` نفسه.
    let names = [words.system, words.light, words.dark].map(str::to_owned);
    let options = Look::ALL.into_iter().zip(names);
    // يضع المكوّنات جنبًا إلى جنب.
    ui.row(vec![
        // خيارات متجاورة؛ أحدها محدد دائمًا.
        Segments::new(ui, words.look, options, &look, Message::Look).into(),
        // زر تظهر أيقونته فقط؛ ويقرأ قارئ الشاشة نصه.
        Button::only_icon(ui, Icon::Delete, words.delete)
            .on_press(Message::Delete)
            .into(),
    ])
    .into()
}
```

<div dir="rtl">

| النوع | الاستخدام |
| --- | --- |
| `Primary` | العمل الأساسي في الشاشة. اجعل في كل شاشة زرًا واحدًا منه. |
| `Secondary` | العمل الثاني؛ يُستخدم إذا لم تحدد نوعًا. |
| `Quiet` | عمل يبقى في الخلفية مثل «إلغاء» و«التفاصيل». |
| `Danger` | عمل يصعب التراجع عنه مثل الحذف. |

- الزر الذي لا تعطيه `on_press` معطّل.
- اجعل `busy` صحيحًا أثناء تنفيذ العمل: يتجاهل الزر الضغط ويعرض أيقونة دوّارة ويحتفظ بتركيز لوحة المفاتيح.
- `tip` شرح إضافي يظهر في التلميح ويقرؤه قارئ الشاشة. لا تضع معلومة ضرورية في التلميح وحده.
- يبقى أحد خيارات `Segments` محددًا دائمًا. تغيّر مفاتيح الأسهم الاختيار، وينعكس اتجاهها في اللغات التي تُكتب من اليمين إلى اليسار.

## النموذج

يعرض `FormView` [النموذج](form.md) في النافذة. يرسم `field` المربع المناسب لنوع الحقل ويربط به التسمية والشرح والخطأ. يحتفظ تطبيقك بالنموذج، ويطبّق الحدث عليه بواسطة `apply` ثم يشغّل المهمة التي تعود منه.

</div>

```rust
use iced::{Element, Task};
use shop::ShopTexts;
use turevia::desktop::{FormAnswer, FormEvent, FormView, Ui, add_files};
use turevia::form::{Field, Form, Widget};
use turevia::locale::Locale;
use turevia::messages::Words;

// لغة النموذج وحقوله وقواعده.
fn join(locale: Locale) -> Form {
    Form::new(locale, [
        // حقل بريد إلكتروني إلزامي.
        Field::email("email").required(),
        // حقل تاريخ اختياري.
        Field::date("birthday", Default::default()),
        // حقل إلزامي يُختار من قائمة.
        Field::choice("city").required(),
    ])
}

// ترسم الشاشة بحسب القيم الحالية.
fn view<'a>(ui: &Ui, form: &'a Form) -> Element<'a, FormEvent> {
    let texts = ShopTexts::of(&ui.locale);
    // الخيارات: القيمة المخزّنة أولًا ثم النص الظاهر.
    let cities = [("ankara", texts.ankara), ("izmir", texts.izmir)];
    let cities = cities.map(|(id, name)| (id.to_owned(), name.to_owned()));
    // “join” هو الاسم المختصر للنموذج؛ يميّز بين نموذجين في النافذة نفسها.
    let view = FormView::new(ui, form, "join", |event| event);
    // يضع المكوّنات بعضها تحت بعض.
    ui.column(vec![
        // تأتي الحقول متجاورة إن اتّسع المكان.
        view.fields([
            // يحدد الحقل نفسه نوع المربع وخطأه.
            view.field("email", Words::of(&ui.locale).email),
            view.field("birthday", texts.birthday),
            view.field("city", texts.city)
                .options(cities.to_vec())
                // يُبحث في الخيارات بالكتابة.
                .widget(Widget::Search),
        ])
        .into(),
        // الزر الذي يرسل النموذج.
        view.submit(Words::of(&ui.locale).save),
    ])
    .into()
}

// تعالج الأحداث القادمة من النموذج.
fn update(form: &mut Form, event: FormEvent) -> Task<FormEvent> {
    // `answer` هو العمل المتبقي عليك؛ و`task` ينقل التركيز إلى الحقل المناسب.
    let (answer, task) = event.apply(form);
    match answer {
        // كل الحقول صحيحة؛ القيم جاهزة للإرسال.
        Some(FormAnswer::Save(values)) => {
            // هنا ترسل القيمة إلى الخادم.
            let _email = values.text("email");
            // يُبلغ بانتهاء الحفظ؛ أعطِ `false` إن فشل.
            form.finish(true);
        }
        // يريد المستخدم إضافة ملف؛ هنا تفتح نافذة اختيار الملفات.
        Some(FormAnswer::Choose { name, .. }) => {
            let chosen = vec!["report.pdf".into()];
            // يضيف الملفات المختارة إلى النموذج؛ ولا يُضاف ما يخالف القواعد.
            let _added = add_files(form, name, chosen);
        }
        _ => {}
    }
    task
}
```

<div dir="rtl">

- يعطيك `apply` العمل المتبقي عليك: احفظ القيم عند `Save`، ودع المستخدم يختار الملفات عند `Choose`، وأرسل الملفات التي دخلت القائمة عند `Added`، وأعد محاولة الملف عند `Retry`.
- إذا لم تشغّل المهمة التي تعود فلن ينتقل التركيز إلى الحقل الخاطئ.
- يُقفل النموذج أثناء الحفظ. عند انتهائه أبلغ عن النتيجة بواسطة `finish`.
- استدعِ `Form::change_locale` عند تغيّر لغة الواجهة.
- `help` هو الشرح أسفل المربع و`unit` هي الوحدة بجانبه. أعطِ جمل رموز الخطأ الخاصة بك بواسطة `explain`.
- يرتّب `fields` الحقول في عمود واحد إلى أربعة أعمدة حسب العرض. اختر الحقل الذي يشغل الصف كله بواسطة `wide`. اكتب زر الإجراء الأساسي في النهاية.
- إذا وُجد أكثر من نموذج في النافذة فأعطِ كلًا منها معرّفًا خاصًا، وهو `join` في المثال.

يحدد [`widget`](form.md#الاختيارات-والملفات) شكل حقل الاختيار.

### الملفات والخطوات

- يفتح التطبيق نافذة اختيار الملفات. أضف الأماكن المختارة إلى النموذج بواسطة `add_files`؛ يضيف المثال ملفًا واحدًا كأنه اختير. تُضاف الملفات المُفلتة على الحقل تلقائيًا وتصل مع `Added`.
- أبلغ عن التقدم بواسطة `Form::set_file`.
- في النموذج ذي الخطوات اكتب حقول الخطوة الحالية فقط داخل `fields` واعرض أسماء الخطوات بواسطة `steps`. يكتب زر `submit` «التالي» وينتقل إلى الخطوة التالية حتى الخطوة الأخيرة. لا يعطي `back` زرًا في الخطوة الأولى.
- يعرض `Ui::details` التسميات والقيم للقراءة.

يمكنك استخدام المربعات دون نموذج أيضًا: `TextBox` و`PasswordBox` و`LongText` و`Checkbox` و`Radios` و`Checks` و`Select` و`SearchSelect` و`SearchChecks` و`Transfer` و`DateBox` و`Range` و`ColorBox` و`FilePicker`. أعطِ التسمية والشرح والخطأ بواسطة `Naming`. إذا كانت التسمية مكتوبة بجانب المربع فاستخدم `bare`، ولمربع نص أو اختيار بارتفاع الأزرار في شريط الأدوات استخدم `compact`. في الحالتين لا تُكتب التسمية بل يقرؤها قارئ الشاشة.

يفتح النقر الأيمن على مربع النص قائمة فيها القص والنسخ واللصق وتحديد الكل، ويفتحها أيضًا مفتاح القائمة وShift+F10. لا يمكن قص كلمة المرور أو نسخها. إذا غلّفت المربع بواسطة `ContextMenu` فتُفتح فوقه قائمته هو.

يقرأ قارئ الشاشة اسم مربع النص وقيمته وخطأه، ولا يقرأ مكان المؤشر والحروف المحددة إلا في Windows وLinux.

## الملاحظات

أظهر العمل المنتهي بإشعار، والإجراء ذا النتائج الكبيرة بنافذة تأكيد، والمشكلة المستمرة بشريط تنبيه.

</div>

```rust
use iced::Element;
use shop::ShopTexts;
use turevia::desktop::{Button, Dialog, Notice, NoticeEvent, Notices, Ui};
use turevia::messages::Words;
use turevia::theme::ButtonKind;

// ما تحتفظ به الشاشة.
#[derive(Default)]
struct Basket {
    // الإشعارات التي تظهر في زاوية الشاشة.
    notices: Notices<Message>,
    // هل نافذة التأكيد مفتوحة.
    asking: bool,
}

// الأحداث التي قد تقع في الشاشة.
#[derive(Debug, Clone)]
enum Message {
    // فتح نافذة التأكيد أو إغلاقها.
    Ask(bool),
    // أكّد المستخدم الحذف.
    Empty,
    // ضغط المستخدم زر «تراجع».
    Restore,
    // أحداث الإشعار نفسه، مثل انتهاء مدته.
    Notice(NoticeEvent),
}

impl Basket {
    // تعالج الحدث وتغيّر القيم، ثم تُرسم الشاشة من جديد.
    fn update(&mut self, ui: &Ui, message: Message) {
        match message {
            Message::Ask(asking) => self.asking = asking,
            Message::Empty => {
                self.asking = false;
                let undo = Words::of(&ui.locale).undo;
                // إشعار بانتهاء العمل.
                let emptied = Notice::success(ShopTexts::of(&ui.locale).basket);
                // يضيف زر «تراجع» إلى الإشعار ويعرضه.
                self.notices.show(emptied.action(undo, Message::Restore));
            }
            // هنا تستعيد ما حُذف.
            Message::Restore => {}
            Message::Notice(event) => {
                // إذا ضُغط زر الإشعار تُعالج رسالته.
                if let Some(message) = self.notices.update(event) {
                    self.update(ui, message);
                }
            }
        }
    }

    // ترسم الشاشة بحسب القيم الحالية.
    fn view(&self, ui: &Ui) -> Element<'_, Message> {
        let (texts, words) = (ShopTexts::of(&ui.locale), Words::of(&ui.locale));
        // لا يحذف فورًا بل يسأل أولًا.
        let page = Button::new(ui, words.delete).on_press(Message::Ask(true));
        // توجد النافذة فقط أثناء طرح السؤال.
        let dialog = self.asking.then(|| {
            // يظهر بالأحمر لأن الإجراء يصعب التراجع عنه.
            let delete = Button::new(ui, words.delete).kind(ButtonKind::Danger);
            let delete = delete.on_press(Message::Empty);
            // العنوان والشرح وزر التأكيد والرسالة المرسلة عند الإلغاء.
            Dialog::confirm(ui, texts.basket, texts.tax_included, delete, Message::Ask(false))
        });
        // يعرض الإشعارات في زاوية الصفحة.
        let page = ui.with_notices(page, &self.notices, Message::Notice);
        // يفتح نافذة التأكيد فوق الصفحة.
        ui.with_dialog(page, dialog)
    }
}
```

<div dir="rtl">

- يحيط `with_notices` و`with_dialog` بالنافذة كلها؛ استدعهما حتى عندما لا يوجد إشعار ولا نافذة مفتوحة. لا يمكن استخدام ما خلف النافذة المفتوحة، وعند إغلاقها يعود التركيز إلى العنصر الذي فتحها.
- يبقى `Notices` في حالة تطبيقك. يعطي `update` رسالة الإشعار الذي ضُغط زره. تُضبط مدة الإشعار وترتيبه تلقائيًا، ويبقى الخطأ المعروض بواسطة `Notice::error` حتى يغلقه المستخدم.
- تقف الإشعارات في أسفل اليمين. غيّر مكانها ومظهرها الممتلئ أو ذا الإطار أو الهادئ بواسطة `notices.set_style(NoticeStyle::new(NoticePlace::Top, NoticeLook::Soft))`. يزيل `without_close` علامة الإغلاق، لكنها تبقى في الخطأ لأنه لا يُغلق تلقائيًا.
- اكتب الإجراء والسجل في عنوان `Dialog::confirm`، واسم الإجراء على زره. أعطِ الزر `busy` أثناء العمل؛ فلا تُغلق النافذة ولا يمكن الضغط على الزر مرة أخرى.
- يعرض `Dialog::new` أي محتوى في نافذة أمامية. تصل الرسالة التي أعطيتها عندما يريد المستخدم إغلاقها، وأنت من يغلق النافذة. استدعِ `wide` للمحتوى ذي الأعمدة، ورتّب الأزرار السفلية بواسطة `Ui::actions`.

| دالة `Ui` | متى |
| --- | --- |
| `alert` | مشكلة مستمرة تؤثر في الصفحة. أعطِ زر الحل بواسطة `action`. |
| `progress` | عمل طويل. إن لم تعرف النسبة فأعطِ `None`، فيتحرك الخط. |
| `loading` | انتظار قصير. لا يظهر في عمل أقصر من 0.3 ثانية. |
| `skeleton` | قائمة تُحمَّل أول مرة. |
| `empty` | لا يوجد ما يُعرض. أعطِ زر ما يمكن فعله. |
| `badge` و`active_badge` | حالة السجل: «مدفوع»، «مسودة». يمتلئ `active_badge` للسجل النشط باللون الأساسي للسمة. |
| `count_badge` و`dot_badge` | الرقم أو النقطة في زاوية العنصر. أعطِ اسمه الكامل: «3 رسائل غير مقروءة». |

## المخطط وبطاقة الملخص

```rust
use iced::Element;
use shop::ShopTexts;
use turevia::data::{Change, Chart, ChartKind, ColumnKind};
use turevia::desktop::{ChartView, Ui};
use turevia::locale::Currency;

// لا شيء يُضغط عليه في هذه الشاشة.
#[derive(Debug, Clone)]
enum Message {}

fn sales(ui: &Ui) -> Element<'_, Message> {
    let texts = ShopTexts::of(&ui.locale);
    // تُكتب الأرقام على أنها مبالغ مالية.
    let money = ColumnKind::Money(Currency::LIRA);
    // مخطط يعرض سنتين في أعمدة متجاورة.
    let chart = Chart::new(ChartKind::Columns, money, ["2025", "2026"])
        // مبيعات كل مدينة في السنتين بأصغر وحدة نقدية.
        .with(texts.izmir, [18_400_000, 21_500_000])
        // تُكتب القيمة المجهولة `None` وتبقى فارغة في المخطط.
        .with(texts.ankara, [Some(9_200_000), None]);
    // يجهّز المبلغ بطريقة كتابة لغة الواجهة.
    let total = Currency::LIRA.format(21_500_000, ui.locale.numbers);
    // يحسب الفرق عن السنة السابقة كنسبة مئوية.
    let change = Change::between(18_400_000, 21_500_000, "2025");
    ui.column(vec![
        // بطاقة الملخص: رقم كبير والتغيّر ونقاط الخط الصغير.
        ui.summary("2026", &total, change.as_ref(), &[184, 190, 215]),
        // المخطط داخل بطاقة؛ يمكن فتح القيم نفسها كجدول أيضًا.
        ui.card(ChartView::new(ui, texts.sales, chart)),
    ])
    .into()
}
```

- أنواع المخطط وطريقة كتابة القيم كما في [صفحة البيانات](data.md#المخطط-وبطاقة-الملخص).
- يتنقل المستخدم بالفأرة أو بمفاتيح الأسهم؛ يحتفظ المخطط بنفسه بالقيمة التي تُقرأ، فلا تنتظر رسالة.
- يملأ المخطط عرض مكانه. في صندوق معروف الارتفاع استدعِ `fill` فيمتد بطول الصندوق.

## لوحة الملخص

```rust
use iced::Element;
use shop::ShopTexts;
use turevia::data::{Board, Tile};
use turevia::desktop::{BoardView, Ui};

// ما تحتفظ به الشاشة.
struct Overview {
    board: Board,
}

impl Overview {
    // الترتيب الأول للوحة.
    fn new() -> Self {
        Self {
            board: Board::new([
                // بالترتيب: الاسم المختصر والموضع من اليسار ومن الأعلى والعرض والارتفاع. للوحة 12 عمودًا.
                Tile::new("sales", 0, 0, 8, 6).least(4, 4),
                Tile::new("orders", 8, 0, 4, 6),
                // يبدأ مخفيًا؛ يضيفه المستخدم بزر «إضافة مربع».
                Tile::new("stock", 0, 6, 12, 4).hidden(),
            ]),
        }
    }

    // يصل الترتيب الجديد عندما ينقل المستخدم صندوقًا. احفظه هنا إن أردت.
    fn update(&mut self, board: Board) {
        self.board = board;
    }

    // ترسم الشاشة بحسب القيم الحالية.
    fn view(&self, ui: &Ui) -> Element<'_, Board> {
        let texts = ShopTexts::of(&ui.locale);
        // يحوّل الاسم المختصر للصندوق إلى العنوان الظاهر عليه.
        let title = move |id: &str| match id {
            "sales" => texts.sales.to_owned(),
            "orders" => texts.order_list.to_owned(),
            _ => texts.stock.to_owned(),
        };
        // تحصل الدالة التي ترسم الصناديق على نسخة من السمة واللغة.
        let own = *ui;
        // ترسم محتوى الصندوق؛ يمكنك وضع مخطط أو جدول هنا.
        let draw = move |id: &str| own.text(title(id)).into();
        BoardView::new(ui, texts.board, &self.board, title, draw, |board| board).into()
    }
}
```

- أماكن المربعات وأحجامها والتي تبدأ مخفية كما في [صفحة البيانات](data.md#لوحة-الملخص). توجد `Board` في حالة تطبيقك، وتعطيك الرسالة حالتها الجديدة وتأتي مرة بعد مرة أثناء السحب.
- خذ التخطيط بواسطة `Board::layout` واحفظه بواسطة `FileStore`، ثم أعده بواسطة `set_layout` عند فتح التطبيق. المثال في [التفضيلات والمسودات](store.md).
- استدعِ `fill` على المخطط داخل المربع فيمتد إلى ارتفاعه. وضع المحتوى الطويل الذي قد لا يتسع داخل `Ui::scroll`.
- في النافذة الضيقة تنزل المربعات بعضها تحت بعض ولا تُنقل إلا من القائمة، ولا يلزمك فعل شيء لذلك.

## الجدول وشريط التصفية

```rust
use iced::Element;
use shop::ShopTexts;
use turevia::data::{Cell, Column, Row, Table};
use turevia::desktop::{Dialog, FilterBar, TableView, Ui};
use turevia::locale::Currency;
use turevia::messages::Words;
use turevia::theme::Icon;

// ما تحتفظ به الشاشة.
struct Basket {
    // الترتيب والتصفية والصفحة.
    table: Table,
    // السجلات.
    rows: Vec<Row>,
    // الاسم المختصر للسجل المطلوب حذفه.
    deleting: Option<String>,
}

// الأحداث التي قد تقع في الشاشة.
#[derive(Debug, Clone)]
enum Message {
    // رتّب المستخدم أو صفّى أو غيّر الصفحة.
    Table(Table),
    // طُلب حذف سجل.
    Ask(String),
    // تراجع المستخدم.
    Keep,
    // أكّد المستخدم الحذف.
    Delete,
}

impl Basket {
    fn new() -> Self {
        let name = Column::text("name");
        // يظهر العمود `filtered` في شريط التصفية.
        let price = Column::money("price", Currency::LIRA).filtered();
        Self {
            table: Table::new([name, price]),
            // يُعطى المبلغ بأصغر وحدة: 4_550 تعني 45.50 ليرة.
            rows: vec![Row::new("A-100", [Cell::from("A-100"), Cell::from(4_550)])],
            deleting: None,
        }
    }

    // تعالج الحدث وتغيّر القيم، ثم تُرسم الشاشة من جديد.
    fn update(&mut self, message: Message) {
        match message {
            Message::Table(table) => self.table = table,
            Message::Ask(id) => self.deleting = Some(id),
            Message::Keep => self.deleting = None,
            Message::Delete => {
                let id = self.deleting.take();
                // تبقى كل السجلات ما عدا السجل المؤكد حذفه.
                self.rows.retain(|row| Some(&row.id) != id.as_ref());
            }
        }
    }

    // ترسم الشاشة بحسب القيم الحالية.
    fn view(&self, ui: &Ui) -> Element<'_, Message> {
        let texts = ShopTexts::of(&ui.locale);
        // يحوّل الاسم المختصر للعمود إلى العنوان الظاهر في الشاشة.
        let heading = move |column: &str| {
            if column == "price" { texts.price } else { texts.basket }.to_owned()
        };
        let delete = Words::of(&ui.locale).delete;
        // الجدول نفسه: اسمه وحالته وسجلاته وعناوينه.
        let table = TableView::new(
            ui,
            texts.basket,
            &self.table,
            self.rows.as_slice(),
            heading,
            Message::Table,
        )
        // يوجد مربع اختيار في بداية الصفوف.
        .pickable()
        // الإجراء في القائمة عند نهاية كل صف.
        .action(Icon::Delete, delete, |id| Message::Ask(id.to_owned()));
        let page = ui.column(vec![
            // مربع البحث وعوامل التصفية؛ تستخدم حالة الجدول نفسها.
            FilterBar::new(ui, &self.table, heading, Message::Table).into(),
            table.into(),
        ]);
        // تُجهَّز نافذة التأكيد إن وُجد سجل للحذف.
        let dialog = self.deleting.as_deref().map(|name| {
            // يأتي العنوان والشرح والأزرار جاهزة.
            Dialog::delete(ui, name, Message::Delete, Message::Keep)
        });
        ui.with_dialog(page, dialog)
    }
}
```

- البحث والتصفية والترتيب والصفحات كما في [صفحة البيانات](data.md#الجدول). توجد `Table` في حالة تطبيقك، ويعطي الجدول وشريط التصفية حالتها الجديدة بالرسالة نفسها.
- لتصفية عمود الخيارات أعطِ `FilterBar` قيمة `options`.
- يضع `action` زرًا في آخر الصف. يجعل `on_open` اسم الصف زرًا، ويرسل النقر المزدوج على الصف الرسالة نفسها. ويسمح `on_move` بنقل الصفوف؛ لا تُنقل الصفوف والجدول مرتب.
- يتيح لك `draw` رسم الخلية شارةً، ويضع `tool` زرًا مثل «إضافة» في آخر الشريط العلوي. ويعطي `Table::picked` الصفوف المحددة.
- إذا كانت السجلات تأتي من الخادم صفحة بعد صفحة فأعطها بواسطة `remote`، فيأتي الانتظار والخطأ والصفحات جاهزة. التفاصيل في صفحة [ربط الجدول والنموذج بالخادم](records.md).
- خذ إعدادات الأعمدة بواسطة `Table::layout` واحفظها بواسطة `FileStore`، ثم أعدها بواسطة `set_layout` عند فتح التطبيق. المثال في [التفضيلات والمسودات](store.md).
- اسأل بواسطة `Dialog::delete` قبل الحذف؛ أعطِ اسم السجل، وتكتب المكتبة الجملة والأزرار.

## جدول البيانات القابل للتحرير

```rust
use iced::Element;
use shop::ShopTexts;
use turevia::data::{Row, Sheet, SheetChanges, SheetColumn, SheetKind};
use turevia::desktop::{SheetView, Ui};
use turevia::locale::Currency;
use turevia::validation::{MoneyRule, TextRule};

// ما تحتفظ به الشاشة.
struct Prices {
    sheet: Sheet,
}

// الأحداث التي قد تقع في الشاشة.
#[derive(Debug, Clone)]
enum Edited {
    // غيّر المستخدم خلية.
    Sheet(Sheet),
    // يريد المستخدم الحفظ.
    Save(SheetChanges),
}

impl Prices {
    fn new() -> Self {
        // لا يمكن أن يقل السعر عن صفر.
        let price = MoneyRule::new(Currency::LIRA).min(0);
        // الاسم المختصر لكل عمود والقيمة التي يقبلها.
        let columns = [
            // عمود نصي لا يمكن تركه فارغًا.
            SheetColumn::new("product", SheetKind::Text(TextRule::new())).required(),
            SheetColumn::new("price", SheetKind::Money(price)),
        ];
        // يُعطى المبلغ بأصغر وحدة: 4_550 تعني 45.50 ليرة.
        let rows = [Row::new("1", ["A-100".into(), 4_250.into()])];
        Self {
            // تضع `growing` صفًا فارغًا في النهاية لسجل جديد.
            sheet: Sheet::new(columns, rows).growing(),
        }
    }

    // تعالج الحدث وتغيّر القيم، ثم تُرسم الشاشة من جديد.
    fn update(&mut self, edited: Edited) {
        match edited {
            Edited::Sheet(sheet) => self.sheet = sheet,
            Edited::Save(changes) => {
                // عدد التغييرات. هنا ترسلها إلى الخادم.
                println!("{}", changes.count());
                let rows = [Row::new("1", ["A-100".into(), 4_500.into()])];
                // بعد الحفظ أعطِ الجدول السجلات القادمة من الخادم، فتُمحى علامات التغيير.
                self.sheet.set_rows(rows);
            }
        }
    }

    // ترسم الشاشة بحسب القيم الحالية.
    fn view(&self, ui: &Ui) -> Element<'_, Edited> {
        let texts = ShopTexts::of(&ui.locale);
        // يحوّل الاسم المختصر للعمود إلى العنوان الظاهر في الشاشة.
        let heading = move |id: &'static str| {
            if id == "price" { texts.price } else { texts.basket }.to_owned()
        };
        // الرسائل المرسلة عند التغيير وعند الحفظ.
        let (change, save) = (Edited::Sheet, Edited::Save);
        SheetView::new(ui, texts.basket, &self.sheet, heading, change, save).into()
    }
}
```

- أنواع الأعمدة و`growing` و`required` و`locked` كما في [صفحة البيانات](data.md#جدول-البيانات-القابل-للتحرير). يبقى `Sheet` في حالة تطبيقك، وتعطي الرسالة حالته الجديدة.
- تحمل `Edited::Save` الصفوف المضافة والمتغيرة والمحذوفة معًا. بعد الحفظ جدّد السجلات بواسطة `Sheet::set_rows`، وأعطِ `busy(true)` أثناء الحفظ. لا تصل هذه الرسالة ما دامت هناك خلية فيها خطأ، ويُنقل المستخدم إلى تلك الخلية.
- يُمرَّر الجدول الطويل داخل نفسه وتبقى عناوينه في الأعلى. غيّر ارتفاع المساحة بواسطة `height`.
- عند إغلاق النافذة اسأل `Sheet::changes` هل توجد صفوف غير محفوظة.
- يضع `tool` زرًّا خاصًّا بك في الشريط العلوي.

## التصدير

```rust
use shop::ShopTexts;
use std::io;
use std::path::PathBuf;

use iced::Element;
use turevia::data::{Row, Table};
use turevia::desktop::{Export, MenuButton, TableView, Ui};
use turevia::export::Report;
use turevia::locale::Locale;

// الأحداث التي قد تقع في الشاشة.
#[derive(Debug, Clone)]
enum Stock {
    // رتّب المستخدم أو صفّى أو غيّر الصفحة.
    Table(Table),
    // طُلب التصدير: Excel أو PDF.
    Export(Export),
}

// يحوّل الاسم المختصر للعمود إلى العنوان الظاهر في الشاشة.
fn heading(locale: &Locale) -> impl Fn(&str) -> String + 'static {
    let texts = ShopTexts::of(locale);
    move |column| if column == "price" { texts.price } else { texts.basket }.to_owned()
}

// الجدول وقائمة التصدير فوقه.
fn stock<'a>(ui: &Ui, table: &Table, rows: &'a [Row]) -> Element<'a, Stock> {
    let title = ShopTexts::of(&ui.locale).basket;
    TableView::new(ui, title, table, rows, heading(&ui.locale), Stock::Table)
        // يضع قائمة التصدير الجاهزة فوق الجدول.
        .tool(MenuButton::export(ui, Stock::Export))
        .into()
}

// تجهّز التقرير وتقدّمه للمستخدم.
fn give(
    export: Export,
    table: &Table,
    rows: &[Row],
    locale: &Locale,
) -> io::Result<Option<PathBuf>> {
    let title = ShopTexts::of(locale).basket;
    // تدخل التقريرَ الأعمدةُ الظاهرة والسجلاتُ التي تجتاز التصفية.
    let report = Report::of_table(title, table, rows, heading(locale), locale);
    // يُكتب ملف Excel في مجلد التنزيلات؛ ولملف PDF تُفتح صفحة الطباعة.
    export.give(&report, locale)
}
```

- يُكتب ملف Excel في مجلد التنزيلات الخاص بالمستخدم، ويعطي `give` مكان الملف. أظهر هذا المكان للمستخدم بإشعار. وإن وُجد ملف بالاسم نفسه أُضيف رقم إلى الاسم.
- لملف PDF يُفتح التقرير في المتصفح وتظهر نافذة الطباعة، ويختار المستخدم هناك «حفظ بتنسيق PDF». ويعطي `give` عندئذ `None`.
- إن أردت كتابة الملف في مكان آخر فخذ محتواه بواسطة `Report::xlsx` واسمه بواسطة `Report::file_name`.
- تُفعَّل خاصية `export` على حدة إلى جانب `desktop`. وما يدخل في التقرير مذكور في [صفحة البيانات](data.md#التصدير).

## القائمة

إذا كان للسجل عدة إجراءات فاجمعها في قائمة بدل صف من الأزرار.

```rust
use iced::Element;
use turevia::desktop::{MenuButton, MenuItem, Ui};
use turevia::locale::fill;
use turevia::messages::Words;
use turevia::theme::Icon;

// الأحداث التي قد تقع في الشاشة.
#[derive(Debug, Clone)]
enum Message {
    Edit,
    Delete,
}

// القيمة `name` هي اسم السجل الذي تخصه القائمة.
fn actions<'a>(ui: &Ui, name: &str) -> Element<'a, Message> {
    // الكلمات الجاهزة بلغة الواجهة.
    let words = Words::of(&ui.locale);
    // صفوف القائمة.
    let items = vec![
        // نص الصف وأيقونته والرسالة المرسلة عند الضغط عليه.
        MenuItem::new(words.edit).icon(Icon::Edit).on_press(Message::Edit),
        MenuItem::new(words.delete)
            .icon(Icon::Delete)
            // يظهر صف الحذف بالأحمر.
            .danger()
            // يُفصل عن الصفوف الأخرى بخط.
            .separated()
            .on_press(Message::Delete),
    ];
    // الاسم الذي يقرؤه قارئ الشاشة؛ يخبر لأي سجل هذه القائمة.
    let label = fill(words.options_of, &ui.locale, &[("name", name.into())]);
    // الزر ذو النقاط الثلاث.
    MenuButton::only_icon(ui, Icon::More, label, items).into()
}
```

- الصف الذي لا رسالة له يظهر ولا يمكن الضغط عليه. ضع الصف الذي يحذف السجل في الأسفل وافصله باستعمال `danger` و`separated`.
- استعمل `checked` للصفوف التي يُختار واحد منها، و`shortcut` للإجراء الذي له مفتاح أيضًا. يحتفظ الزر بنفسه بحالة القائمة، مفتوحة أو مغلقة.
- استعمل `MenuItem::heading` لعنوان لا يُضغط، و`detail` لسطر صغير تحت النص. هكذا يُكتب اسم الشخص وعنوانه في أعلى قائمة الحساب.

## الشجرة ومسار الموقع

```rust
use iced::Element;
use shop::ShopTexts;
use turevia::data::{Tree, TreeItem, path};
use turevia::desktop::{TreeView, Ui};

// ما تحتفظ به الشاشة.
struct Files {
    // صفوف الشجرة.
    items: Vec<TreeItem>,
    // أي مجلد مفتوح وأي صف محدد.
    tree: Tree,
}

// الأحداث التي قد تقع في الشاشة.
#[derive(Debug, Clone)]
enum Message {
    // فتح المستخدم مجلدًا أو أغلقه أو اختار صفًا.
    Tree(Tree),
    // ضُغط اسم في المسار.
    Go(String),
    // فُتح مجلد لم يُحمَّل محتواه بعد.
    Load(String),
}

impl Files {
    // تعالج الحدث وتغيّر القيم، ثم تُرسم الشاشة من جديد.
    fn update(&mut self, message: Message) {
        match message {
            Message::Tree(tree) => self.tree = tree,
            Message::Go(id) => self.tree.choose(&id, &self.items),
            Message::Load(id) => {
                // يجد المجلد الذي فُتح.
                let found = self.items.iter_mut().find(|item| item.id == id);
                // في التطبيق الحقيقي يأتي المحتوى من القرص أو الخادم؛ هنا يوضع مجلد فارغ.
                found.map(|item| *item = TreeItem::branch(id.as_str(), item.label.clone(), []));
            }
        }
    }

    // ترسم الشاشة بحسب القيم الحالية.
    fn view(&self, ui: &Ui) -> Element<'_, Message> {
        // يجد الطريق إلى الصف المحدد.
        let found = self.tree.chosen().and_then(|id| path(&self.items, id));
        let step = |item: &&TreeItem| (item.id.clone(), item.label.clone());
        // خطوات المسار: الاسم المختصر والنص الظاهر.
        let steps = found.iter().flatten().map(step).collect();
        let files = ShopTexts::of(&ui.locale).documents;
        let tree = TreeView::new(ui, files, self.items.clone(), &self.tree, Message::Tree)
            // يطلب المحتوى عند فتح المجلد أول مرة.
            .on_load(|id| Message::Load(id.to_owned()))
            // تتمرر الشجرة الأطول داخل نفسها.
            .max_height(320.0);
        ui.column(vec![
            // شريط المسار؛ تدخل الخطوات التي لا تتسع في قائمة.
            ui.path(steps, |id| Message::Go(id.to_owned())),
            tree.into(),
        ])
        .into()
    }
}
```

- توجد `Tree` في حالة تطبيقك، وتحتفظ بالفروع المفتوحة والصف المختار. تعطيك الرسالة حالتها الجديدة.
- يُطلب محتوى الفرع المعطى مع `TreeItem::later` عبر `on_load` عند فتحه أول مرة. بعد تحميله استبدل الفرع باستعمال `TreeItem::branch`.
- أعطِ الشجرة الطويلة `max_height`، فتتحرك الصفوف داخلها ويبقى الصف الذي تقف عليه لوحة المفاتيح ظاهرًا. يعطي `icon` رمزًا غير المجلد والملف.
- إذا لم يتسع المكان لمسار الموقع نقل الخطوات الوسطى إلى قائمة من تلقاء نفسه.

## إطار التطبيق

يقسم `AppFrame` النافذة إلى مناطق، وتعطيه أنت الأماكن والصفحة.

| المنطقة | مكانها | ما تعرضه | كيف تُعطى |
| --- | --- | --- | --- |
| الشريط العلوي | الأعلى | الاسم والبحث عن الأوامر والأزرار وأزرار النافذة | `tool` و`switcher` و`window` |
| لوحة التنقل | البداية | الأماكن التي يُنتقل إليها | `new` و`pinned` و`navigation` |
| مساحة العمل | الوسط | الصفحة | `new` |
| لوحة التفاصيل | النهاية | معلومات السجل المختار | `details` |
| اللوحة السفلية | أسفل مساحة العمل | نتيجة العمل المنجز | `bottom` |
| شريط الحالة | أسفل النافذة | معلومات قصيرة مثل الاتصال | `status` |

```rust,no_run
use iced::Element;
use iced::window::Id;
use iced::Task;
use shop::ShopTexts;
use turevia::desktop::{AppFrame, MenuButton, MenuItem, Ui, WindowWork};
use turevia::locale::Locale;
use turevia::messages::Words;
use turevia::shell::{NavItem, Panel};
use turevia::theme::{Icon, Look, Theme};

// ما يحتفظ به التطبيق.
struct Shop {
    // السمة واللغة.
    ui: Ui,
    // المظهر المختار: النظام أو فاتح أو داكن.
    look: Look,
    // الاسم المختصر للصفحة المفتوحة.
    page: String,
    // عرض القائمة وهل هي مفتوحة.
    navigation: Panel,
    // نافذة التطبيق.
    window: Id,
    // هل تملأ النافذة الشاشة كلها.
    maximized: bool,
    // هل يظهر ما خلف النافذة ضبابيًا.
    glass: bool,
}

// الأحداث التي قد تقع في الشاشة.
#[derive(Debug, Clone)]
enum Message {
    // اختيرت صفحة من القائمة.
    Go(String),
    // وُسّعت القائمة أو ضُيّقت أو أُخفيت.
    Navigation(Panel),
    // نُقلت النافذة أو كُبّرت أو صُغّرت أو أُغلقت.
    Window(WindowWork),
    Language(Locale),
    Look(Look),
    Theme(Theme),
    // يريد المستخدم تسجيل الخروج.
    SignOut,
}

impl Shop {
    // تعالج الحدث وتغيّر القيم، ثم تُرسم الشاشة من جديد.
    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Go(page) => self.page = page,
            Message::Navigation(panel) => self.navigation = panel,
            // يجعل نظام التشغيل ينفّذ العمل على النافذة.
            Message::Window(work) => return work.run(self.window),
            // يتغيّر اتجاه التخطيط مع اللغة.
            Message::Language(locale) => self.ui.locale = locale,
            Message::Look(look) => self.look = look,
            Message::Theme(theme) => self.ui.theme = theme,
            // هنا تنهي الجلسة.
            Message::SignOut => {}
        }
        Task::none()
    }

    // ترسم الشاشة بحسب القيم الحالية.
    fn view(&self) -> Element<'_, Message> {
        let (ui, words) = (&self.ui, Words::of(&self.ui.locale));
        let texts = ShopTexts::of(&ui.locale);
        // صفوف القائمة.
        let items = vec![
            NavItem::new("home", texts.board_view),
            // قسم يُفتح ويُغلق وفيه صفحاته.
            NavItem::section("sales", texts.sales, [
                NavItem::new("customers", texts.customers),
                NavItem::new("orders", texts.order_list),
            ]),
        ];
        // يختار أيقونة كل صف حسب اسمه المختصر.
        let icon = |id: &str| match id {
            "home" => Icon::Home,
            "settings" => Icon::Settings,
            _ => Icon::Folder,
        };
        // في قائمة اللغات تُكتب كل لغة باسمها.
        let languages = [(Locale::TURKISH, "Türkçe"), (Locale::ENGLISH, "English")];
        let themes = vec![(Theme::TUREVIA, "Turevia".to_owned())];
        // صفوف قائمة المستخدم.
        let person = vec![
            MenuItem::new(words.sign_out).icon(Icon::SignOut).on_press(Message::SignOut),
        ];
        // محتوى الصفحة؛ فيه هنا العنوان فقط.
        let page = ui.page_header(texts.board_view, None, Vec::new());
        // الشريط العلوي والقائمة والصفحة معًا.
        AppFrame::new(ui, texts.title, items, &self.page, icon, Message::Go, page)
            // الصفوف في أسفل القائمة تمامًا.
            .pinned(vec![NavItem::new("settings", words.settings)])
            // الأزرار في نهاية الشريط العلوي: اللغة والمظهر والمستخدم.
            .tool(ui.language_menu(languages, Message::Language))
            .tool(ui.look_menu(self.look, Message::Look, themes, Message::Theme))
            .tool(MenuButton::person(ui, "Ada Brook", person))
            // شريط الحالة في الأسفل. تُبقي `on_glass` النص مقروءًا على الزجاج.
            .status(vec![ui.on_glass(self.glass).muted(texts.connected).into()])
            // يرسل رسالة عند تغيّر حجم القائمة.
            .navigation(self.navigation, Message::Navigation)
            // يرسم الإطار عنوان النافذة وأزرارها أيضًا.
            .window(self.maximized, Message::Window)
            // إذا كانت الخلفية الزجاجية مفعّلة يُرسم الإطار وفقًا لها.
            .glass(self.glass)
            .into()
    }
}
```

- افتح النافذة باستعمال `window::open(desktop::window_settings())`. يرسم الإطار شريط العنوان: تُنقل النافذة من المكان الفارغ في الشريط، وتكبر بالنقر المزدوج، ويتغير حجمها من حوافها. وفي macOS يرسم النظام أزرار النافذة.
- من أجل `window` اقرأ بواسطة `window::is_maximized` هل تملأ النافذة الشاشة كلما تغيّر حجمها. يرسل إليك زر الإغلاق `WindowWork::Close`؛ فإن كان هناك عمل غير محفوظ فاسأل قبل استدعاء `run`. واستمع إلى طلب الإغلاق القادم من النظام بواسطة `window::close_requests` واربطه بالرسالة نفسها.
- تُستعمل لوحة التنقل ولوحة التفاصيل واللوحة السفلية بالطريقة نفسها. يُظهر زر اللوحة في الشريط العلوي اللوحة ويخفيها، ويضيّقها زرها الخاص ويوسّعها، وتغيّر حافتها حجمها. وعند سحب الحافة إلى الداخل تضيق اللوحة أولًا ثم تُغلق، ويعيد النقر المزدوج حجمها الأول. الاختصارات بالترتيب هي Ctrl+B وCtrl+Alt+B وCtrl+J، ويفتح Ctrl+K البحث عن الأوامر؛ وفي macOS يُضغط Cmd.
- إذا كان عرض النافذة أقل من 1120 بكسل وكانت لوحة التفاصيل مفتوحة بقيت لوحة التنقل ضيقة. وتحت 896 بكسل تفتح اللوحتان الجانبيتان فوق الصفحة واحدة بعد الأخرى. وعندما تكبر النافذة يعود اختيار المستخدم.
- تدخل أماكن القائمة في البحث عن الأوامر من تلقاء نفسها، وأضف أوامرك باستعمال `commands`.
- أعطِ النافذة الحوارية التي تفتحها للإطار باستعمال `dialog` كي يبقى الشريط والقائمة خلفها أيضًا. وأعطِ النوافذ التي تفتح بعضها فوق بعض بالترتيب.
- استدعِ `fixed` لصفحة تتحرك داخل نفسها.
- يأخذ `navigation` و`details` و`bottom` قيمة `Panel` والرسالة التي تُرسل عند تغيّرها ومحتوى اللوحة؛ وتحتفظ أنت بحجمها وحالتها. القيم الأولى هي `Panel::NAVIGATION` و`Panel::DETAILS` و`Panel::BOTTOM`؛ واستدعِ `closed` لتبدأ مغلقة. يضيف الإطار اسم اللوحة وأزرارها واختصارها وصفها في البحث. وعندما ينتهي عمل بدأه المستخدم افتح اللوحة السفلية بنفسك.
- لكل منطقة هوية لا تتغير: `title-bar` و`navigation` و`workspace` و`details` و`bottom` و`status-bar`. لا تتعلق الهوية باللغة، ويُبلَّغ بها قارئ الشاشة أيضًا؛ فابحث عن المنطقة بها في الاختبارات الآلية. ويقابلها في الشيفرة `turevia::shell::Region`.
- ضع اختيارًا مثل المؤسسة أو الفرع أو مساحة العمل بجانب الاسم باستخدام `switcher`: أعطه `MenuButton` له أيقونة. عند ضيق المكان تبقى أيقونته فقط.

## التبويبات واللوحات والقوائم الأخرى

```rust
use iced::Element;
use shop::ShopTexts;
use turevia::desktop::{Button, Collapse, ContextMenu, MenuItem, PanelView, SplitButton, Tabs, Ui};
use turevia::messages::Words;
use turevia::shell::{Panel, Shortcut};

// ما تحتفظ به الشاشة.
struct Order {
    // علامة التبويب المفتوحة.
    tab: usize,
    // حجم لوحة المساعدة.
    panel: Panel,
    address: String,
}

// الأحداث التي قد تقع في الشاشة.
#[derive(Debug, Clone)]
enum Message {
    Tab(usize),
    Panel(Panel),
    Save,
    Copy,
}

fn order<'a>(ui: &Ui, order: &Order) -> Element<'a, Message> {
    let (texts, words) = (ShopTexts::of(&ui.locale), Words::of(&ui.locale));
    // تُستخدم الصفوف نفسها في قائمتين.
    let copy = || vec![MenuItem::new(words.copy).on_press(Message::Copy)];
    let save = Button::new(ui, words.save).on_press(Message::Save);
    let page = ui.column(vec![
        // الإجراء الرئيسي على الزر والبقية خلف السهم بجانبه.
        SplitButton::new(ui, save, copy()).into(),
        // القائمة التي تُفتح بالنقر بالزر الأيمن.
        ContextMenu::new(ui, words.options, copy(), ui.text("A-1042")).into(),
        // قسم يُفتح ويُغلق عند الضغط على عنوانه؛ ويبدأ مفتوحًا مع `open`.
        Collapse::new(ui, texts.customer_address, ui.text(order.address.clone())).open().into(),
    ]);
    let help = ui.text(texts.delivered);
    // الصفحة وبجانبها لوحة يمكن تغيير حجمها.
    let page = PanelView::new(ui, words.details, order.panel, Message::Panel, page, help);
    // علامات التبويب: القيمة أولًا ثم النص.
    let tabs = [(0, texts.orders.to_owned()), (1, texts.past.to_owned())];
    let page = Tabs::new(ui, texts.orders, tabs, &order.tab, Message::Tab, page);
    // يكون الاختصار Ctrl+S على Windows وLinux و⌘S على Mac.
    ui.with_shortcuts(page, [(Shortcut::command("S"), Message::Save)])
}
```

- أعطِ `inner` لمجموعة تبويبات ثانية داخل تبويب. يفتح السهمان الأيمن والأيسر التبويب المجاور.
- تفتح قائمة النقر الأيمن من لوحة المفاتيح فوق العنصر الذي عليه التركيز بمفتاح القائمة أو Shift+F10.
- تُسحب حافة اللوحة، وتتحرك بالأسهم عندما يكون التركيز عليها، ويغلق Enter اللوحة، ويعيد النقر المزدوج حجمها الأول. استدعِ `below` للوحة السفلية. ويمكنك حفظ اختيار المستخدم بواسطة `Panel::layout`.
- لا تعمل الاختصارات وفوق الصفحة نافذة حوارية مفتوحة.

## الدخول والبدء والإعدادات

```rust
use iced::{Element, Task};
use shop::ShopTexts;
use turevia::desktop::{
    EntryScreen, FormAnswer, FormEvent, SignIn, SignInForm, SplashScreen, Ui,
};
use turevia::form::Form;

// ما تحتفظ به الشاشة.
struct Enter {
    form: Form,
    // تكون صحيحة إذا كان البريد أو كلمة المرور خطأ.
    wrong: bool,
}

// الأحداث التي قد تقع في الشاشة.
#[derive(Debug, Clone)]
enum Message {
    // حدث من النموذج.
    Form(FormEvent),
    // ردّ الخادم: هل قُبل الدخول.
    Answer(bool),
    // ضُغط زر نسيان كلمة المرور.
    Forgot,
    // طُلبت إعادة المحاولة في شاشة البدء.
    Retry,
}

impl Enter {
    fn new(ui: &Ui) -> Self {
        // نموذج الدخول الجاهز: البريد وكلمة المرور وخيار البقاء متصلًا.
        let form = SignIn::form(ui.locale);
        Self { form, wrong: false }
    }

    // تعالج الحدث وتغيّر القيم، ثم تُرسم الشاشة من جديد.
    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Form(event) => {
                let (answer, work) = event.apply(&mut self.form);
                if let Some(FormAnswer::Save(values)) = answer {
                    // يعطي ما كُتب كحقول منفصلة.
                    let typed = SignIn::read(&values);
                    // typed.email, typed.password, typed.stay
                    // يقبل المثال أي كلمة مرور. في التطبيق الحقيقي يأتي الرد من الخادم.
                    return Task::done(Message::Answer(!typed.password.is_empty()));
                }
                return work.map(Message::Form);
            }
            Message::Answer(right) => {
                // تنتهي حالة انتظار الزر.
                self.form.finish(right);
                self.wrong = !right;
            }
            Message::Forgot | Message::Retry => {}
        }
        Task::none()
    }

    // ترسم الشاشة بحسب القيم الحالية.
    fn view(&self, ui: &Ui) -> Element<'_, Message> {
        let texts = ShopTexts::of(&ui.locale);
        let card = SignInForm::new(ui, &self.form, Message::Form)
            // اكتب جملة لا تكشف هل البريد مسجّل.
            .error(self.wrong.then(|| texts.sign_in_failed.to_owned()))
            .forgot(Message::Forgot);
        EntryScreen::new(ui, texts.title, card)
            // التعريف بجانب النموذج في النافذة العريضة.
            .aside(texts.slogan, texts.slogan_detail)
            .into()
    }
}

// شاشة البدء الظاهرة أثناء تجهيز التطبيق.
fn starting<'a>(ui: &Ui, failed: bool) -> Element<'a, Message> {
    let texts = ShopTexts::of(&ui.locale);
    // اكتمل 40 بالمئة من العمل. أعطِ `None` إن لم يكن معروفًا.
    let screen = SplashScreen::new(ui, texts.title).progress(Some(40));
    if failed {
        // يخبر بما حدث ويضع زر إعادة المحاولة.
        screen.failed(texts.splash_failed, Message::Retry).into()
    } else {
        screen.into()
    }
}
```

- يخبر النموذج بنفسه عن الحقل الفارغ أو الخاطئ. أما التحقق من كلمة المرور وفتح الجلسة فمن عمل تطبيقك. اكتب للخطأ جملة لا تكشف هل البريد الإلكتروني مسجّل.
- يضيف `other` طريقة أخرى للدخول مثل حساب المؤسسة، ويضيف `sign_up` زر التسجيل. ولا يظهر التعريف المعطى مع `aside` إلا في نافذة عريضة.
- أنشئ صفحة الإعدادات باستعمال `Ui::settings_card` و`Ui::setting`، وقسم «حول» باستعمال `Ui::about_card`. وينبغي أن يُطبَّق الإعداد فور اختياره.

## الشاشات الجاهزة

تعمل لوحة المهام والتقويم والنشاط ومسار الاعتماد والمحادثة والبريد والملاحظات والبطاقات المتحركة بـ[السلوك المشترك](screens.md) في ميزة `screens`. يحفظ تطبيقك السجلات، وتخبرك العناصر بما فعله المستخدم. محرر الشيفرة ووحدة التحكم وقائمة السجل متاحة على سطح المكتب فقط.

```rust
use shop::ShopTexts;
use std::collections::HashMap;

use iced::Element;
use turevia::desktop::{ChatView, CodeEditor, ConsoleView, LogView, TaskBoardView, Ui};
use turevia::screens::{Chat, Console, Language, Log, TaskBoard, TaskCard};

// الأحداث التي قد تقع في الشاشة.
#[derive(Debug, Clone)]
enum Message {
    // نقل المستخدم مهمة على اللوحة.
    Board(TaskBoard),
    // فُتحت محادثة؛ تُعدّ مقروءة.
    Read(String),
    // أُرسلت رسالة: الاسم المختصر للمحادثة والنص.
    Send(String, String),
    // إعادة محاولة رسالة لم تُرسل: المحادثة والرسالة.
    Retry(String, String),
    // تغيّر النص في محرر الشيفرة.
    Code(String),
    // كُتب أمر في الطرفية.
    Run(String),
}

// يحتفظ تطبيقك بالسجلات؛ وترسمها الشاشات.
struct Office {
    board: TaskBoard,
    // من الاسم المختصر للمهمة إلى ما يظهر على بطاقتها.
    cards: HashMap<String, TaskCard>,
    chats: Vec<Chat>,
    code: String,
    console: Console,
    log: Log,
}

impl Office {
    // ترسم الشاشة بحسب القيم الحالية.
    fn view(&self, ui: &Ui) -> Element<'_, Message> {
        let texts = ShopTexts::of(&ui.locale);
        // يحوّل الاسم المختصر للعمود إلى عنوانه.
        let title = move |column: &str| {
            if column == "done" { texts.column_done } else { texts.column_todo }.to_owned()
        };
        // تُرسم المهمة التي لا بطاقة لها ببطاقة فارغة.
        let card = |id: &str| self.cards.get(id).cloned().unwrap_or_default();
        ui.column(vec![
            // لوحة المهام.
            TaskBoardView::new(ui, texts.work, &self.board, title, card, Message::Board).into(),
            // قائمة المحادثات والمحادثة المفتوحة.
            ChatView::new(ui, &self.chats, Message::Read, Message::Send, Message::Retry).into(),
            // محرر شيفرة ملوّن؛ هنا لكتابة SQL.
            CodeEditor::new(ui, texts.code, Language::Sql, &*self.code, Message::Code).into(),
            // طرفية تُكتب فيها الأوامر وتظهر النتائج.
            ConsoleView::new(ui, texts.console, &self.console, Message::Run).into(),
            // سجل تُضاف أسطر جديدة إلى نهايته.
            LogView::new(ui, texts.server_log, &self.log).height(240.0).into(),
        ])
        .into()
    }
}
```

- يعطي `TaskBoardView` اللوحة بعد تغييرها. تُسحب البطاقة، أو تُنقل بالأسهم مع Ctrl أو Cmd، أو تُرسل إلى عمود آخر من قائمتها. يعرض `filter` البطاقات التي تحقق الشرط فقط، ويخبر `on_open` و`on_add` بالبطاقة المضغوطة وبطلب الإضافة.
- يعرض `AgendaView` أحداث الشهر، ويعرض `Timeline` ما حدث. إذا لم تعطِ `today` فكلاهما يستعمل يوم الحاسوب.
- يعطي `FlowEditor` المسار بعد تغييره. استعمل `locked(true)` للعرض فقط.
- تخبر `ChatView` و`MailView` و`NotesView` بالأمور نفسها كما في الويب. في المحادثة يرسل Enter، وينتقل Shift+Enter إلى سطر جديد.
- يتيح `PeopleFilter` اختيار الأشخاص. ترسم `ui.people` و`ui.person` و`ui.tags` الأشخاص والتصنيفات؛ وعلى سطح المكتب تُكتب الأحرف الأولى بدل صورة الشخص.
- يتولى `CodeEditor` بنفسه أرقام الأسطر والألوان والتراجع (Ctrl+Z) والبحث (Ctrl+F). لا يُكتب Tab في الشيفرة، بل ينقل التركيز. تُلوَّن SQL وJSON وRust؛ وللغات الأخرى أعطِ `Language::Plain`.
- يعطي `ConsoleView` الأمر المكتوب. أضف الأمر بـ`Console::run` واكتب ناتجه بـ`Console::write`. أعطِ `running(true)` ما دام الأمر يعمل. يعيد السهمان الأعلى والأسفل الأوامر السابقة.
- يحتفظ `Log::new(1000)` بألف سطر على الأكثر ويحذف القديم. لا تُرسم إلا الأسطر الظاهرة، فلا يبطئ السجل الطويل الشاشة. إذا كان المستخدم في النهاية تحركت القائمة مع كل سطر جديد، وإذا كان أعلى بقيت مكانها.

## التخطيط

| دالة `Ui` | وظيفتها |
| --- | --- |
| `row` و`column` | ترتّب العناصر باتجاه القراءة؛ ينعكس الترتيب والمحاذاة تلقائيًا في اللغات التي تُكتب من اليمين إلى اليسار. |
| `text` و`muted` و`strong_text` و`title` | نص بخط السمة ولونها |
| `card` | يجمع المحتوى المترابط على خلفية معتمة. |
| `scroll` | يمرّر المحتوى الذي لا يتسع. يأخذ التركيز بمفتاح Tab ويتحرك بمفاتيح الأسهم، ويقرأ قارئ الشاشة اسمه. |
| `separator` | يفصل الأقسام بخط. |
| `icon` | يرسم أيقونة وحدها. لا يقرؤها قارئ الشاشة، فضع نصًا بجانبها. |
| `ground` | خلفية النافذة، وتكون زجاجية إذا أردت. |

## بطاقة الرسوم والتوزيع

تجعل الميزة `gpu` بطاقة الرسوم ترسم الشاشة. لا يحمل البرنامج إلا برامج تشغيل النظام الذي بُني عليه: Vulkan وDirectX 12 في Windows، وMetal في macOS، وVulkan وOpenGL في Linux. إذا تعذر استخدام البطاقة يرسم المعالج. أوقف الإعدادات الافتراضية في Iced؛ فإن بقيت دخلت البرنامجَ برامج تشغيل لا تُستخدم. إذا لم تختر `gpu` ففعّل بنفسك ميزة `wgpu` أو `tiny-skia` في Iced.

إذا كان في الحاسوب بطاقتان تُختار الأقوى. لتوفير البطارية شغّل البرنامج مع متغير البيئة `WGPU_POWER_PREF=low`، ولتجربة الرسم بالمعالج شغّله مع `ICED_BACKEND=tiny-skia`. لا تظهر ظلال للأجزاء عند الرسم بالمعالج.

ابنِ البرنامج الذي توزعه على كل نظام بنفسه. للحصول على ناتج سريع وصغير أضف هذا الملف التعريفي إلى `Cargo.toml` في تطبيقك وشغّل `cargo build --profile dist`؛ تجد البرنامج في المجلد `target/dist`.

</div>

```toml
[profile.dist]
inherits = "release"
lto = "thin"
strip = true
```

<div dir="rtl">

## إعدادات جهاز المستخدم

تقرأ `settings` حجم النص وما إذا كانت الحركة مقلّلة. أعطِ حجم النص لإعداد `scale_factor` في Iced، وأعطِ إعداد الحركة للحقل `still` في `Ui`. اقرأ الإعدادات عند فتح النافذة وعند عودة المستخدم إليها. لا يخبر macOS التطبيقات بحجم النص.

للخلفية الزجاجية افتح النافذة مع `transparent: true` و`blur: true`، ومرّر القيمة القادمة من `glass` إلى `ground`؛ تفتح `window_settings` النافذة هكذا في Windows وmacOS، ويأخذ `AppFrame` القيمة بدالته `glass`. استدعِ `glass` عند فتح النافذة، وعند عودة المستخدم إليها، وعند انتقاله إلى نافذة أخرى؛ فإن Windows يحوّل زجاج النافذة التي تبقى في الخلف إلى لون مصمت في كل مرة. يظهر الزجاج في Windows 11 وmacOS؛ أما في Linux، وفي Windows من دون Vulkan، وعندما يوقف المستخدم الشفافية فتكون الخلفية معتمة. لا تفتح النافذة شفافة في Linux؛ فهي لا تظهر تحت X11 عندما يتعذر استخدام بطاقة الرسوميات.

السمة هي التي تحدد مقدار تغطية الزجاج: بالقدر الذي يبقى معه النص الرئيسي مقروءًا مهما كانت الصورة خلفه. وسمتك الخاصة تأخذ قيمتها أيضًا؛ تعطيها `Theme::glass_cover`. داخل `AppFrame` للوحة التنقل خلفية شفافة قليلًا، ولمساحة العمل ولوحة التفاصيل واللوحة السفلية خلفية معتمة؛ أما شريط الحالة فيقف على زجاج النافذة. الزجاج يضمن لون النص الرئيسي فقط: اكتب النصوص التي تقف مباشرة على الزجاج، مثل نصوص شريط الحالة وعنوان صفحة بلا إطار، بواسطة `ui.on_glass(glass)`؛ فيأخذ النص الثانوي هناك لون النص الرئيسي. ولا تحتاج الصفحة داخل الإطار إلى ذلك.

</div>
