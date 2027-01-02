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

#[derive(Default)]
struct App {
    reader: Reader,
    saving: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Opened(Id),
    Reader,
    Tab(bool),
    Save,
    Closed,
}

fn main() -> iced::Result {
    let mut app = iced::daemon(App::open, App::update, App::view)
        .title(|_: &App, _| ShopTexts::of(&ui().locale).basket.to_owned())
        .theme(|_: &App, _| ui().iced())
        .subscription(App::listen);
    for family in fonts::ALL {
        app = app.font(family.regular).font(family.semibold);
    }
    app.run()
}

fn ui() -> Ui {
    Ui::new(Theme::TUREVIA, false)
}

impl App {
    fn open() -> (Self, Task<Message>) {
        let (_, open) = window::open(window::Settings {
            visible: false,
            ..window::Settings::default()
        });
        (Self::default(), open.map(Message::Opened))
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Opened(id) => {
                let show = window::set_mode(id, window::Mode::Windowed);
                return self.reader.attach(id).chain(show);
            }
            Message::Tab(back) => return desktop::tab(back),
            Message::Save => self.saving = true,
            Message::Closed => return iced::exit(),
            Message::Reader => {}
        }
        Task::none()
    }

    fn listen(&self) -> Subscription<Message> {
        Subscription::batch([
            desktop::tabs().map(Message::Tab),
            self.reader.requests().map(|()| Message::Reader),
            window::close_events().map(|_| Message::Closed),
        ])
    }

    fn view(&self, _window: Id) -> Element<'_, Message> {
        let ui = ui();
        let title = ShopTexts::of(&ui.locale).basket;
        let save = Button::new(&ui, Words::of(&ui.locale).save)
            .kind(ButtonKind::Primary)
            .icon(Icon::Save)
            .busy(self.saving)
            .on_press(Message::Save);
        let content = ui.ground(false, ui.card(save));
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

#[derive(Clone)]
enum Message {
    Look(Look),
    Delete,
}

fn tools<'a>(ui: &Ui, look: Look) -> Element<'a, Message> {
    let words = Words::of(&ui.locale);
    let names = [words.system, words.light, words.dark].map(str::to_owned);
    let options = Look::ALL.into_iter().zip(names);
    ui.row(vec![
        Segments::new(ui, words.look, options, &look, Message::Look).into(),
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

fn join(locale: Locale) -> Form {
    Form::new(locale, [
        Field::email("email").required(),
        Field::date("birthday", Default::default()),
        Field::choice("city").required(),
    ])
}

fn view<'a>(ui: &Ui, form: &'a Form) -> Element<'a, FormEvent> {
    let texts = ShopTexts::of(&ui.locale);
    let cities = [("ankara", texts.ankara), ("izmir", texts.izmir)];
    let cities = cities.map(|(id, name)| (id.to_owned(), name.to_owned()));
    let view = FormView::new(ui, form, "join", |event| event);
    ui.column(vec![
        view.fields([
            view.field("email", Words::of(&ui.locale).email),
            view.field("birthday", texts.birthday),
            view.field("city", texts.city)
                .options(cities.to_vec())
                .widget(Widget::Search),
        ])
        .into(),
        view.submit(Words::of(&ui.locale).save),
    ])
    .into()
}

fn update(form: &mut Form, event: FormEvent) -> Task<FormEvent> {
    let (answer, task) = event.apply(form);
    match answer {
        Some(FormAnswer::Save(values)) => {
            let _email = values.text("email");
            form.finish(true);
        }
        Some(FormAnswer::Choose { name, .. }) => {
            let chosen = vec!["report.pdf".into()];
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

#[derive(Default)]
struct Basket {
    notices: Notices<Message>,
    asking: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Ask(bool),
    Empty,
    Restore,
    Notice(NoticeEvent),
}

impl Basket {
    fn update(&mut self, ui: &Ui, message: Message) {
        match message {
            Message::Ask(asking) => self.asking = asking,
            Message::Empty => {
                self.asking = false;
                let undo = Words::of(&ui.locale).undo;
                let emptied = Notice::success(ShopTexts::of(&ui.locale).basket);
                self.notices.show(emptied.action(undo, Message::Restore));
            }
            Message::Restore => {}
            Message::Notice(event) => {
                if let Some(message) = self.notices.update(event) {
                    self.update(ui, message);
                }
            }
        }
    }

    fn view(&self, ui: &Ui) -> Element<'_, Message> {
        let (texts, words) = (ShopTexts::of(&ui.locale), Words::of(&ui.locale));
        let page = Button::new(ui, words.delete).on_press(Message::Ask(true));
        let dialog = self.asking.then(|| {
            let delete = Button::new(ui, words.delete).kind(ButtonKind::Danger);
            let delete = delete.on_press(Message::Empty);
            Dialog::confirm(ui, texts.basket, texts.tax_included, delete, Message::Ask(false))
        });
        let page = ui.with_notices(page, &self.notices, Message::Notice);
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

#[derive(Debug, Clone)]
enum Message {}

fn sales(ui: &Ui) -> Element<'_, Message> {
    let texts = ShopTexts::of(&ui.locale);
    let money = ColumnKind::Money(Currency::LIRA);
    let chart = Chart::new(ChartKind::Columns, money, ["2025", "2026"])
        .with(texts.izmir, [18_400_000, 21_500_000])
        .with(texts.ankara, [Some(9_200_000), None]);
    let total = Currency::LIRA.format(21_500_000, ui.locale.numbers);
    let change = Change::between(18_400_000, 21_500_000, "2025");
    ui.column(vec![
        ui.summary("2026", &total, change.as_ref(), &[184, 190, 215]),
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

struct Overview {
    board: Board,
}

impl Overview {
    fn new() -> Self {
        Self {
            board: Board::new([
                Tile::new("sales", 0, 0, 8, 6).least(4, 4),
                Tile::new("orders", 8, 0, 4, 6),
                Tile::new("stock", 0, 6, 12, 4).hidden(),
            ]),
        }
    }

    fn update(&mut self, board: Board) {
        self.board = board;
    }

    fn view(&self, ui: &Ui) -> Element<'_, Board> {
        let texts = ShopTexts::of(&ui.locale);
        let title = move |id: &str| match id {
            "sales" => texts.sales.to_owned(),
            "orders" => texts.order_list.to_owned(),
            _ => texts.stock.to_owned(),
        };
        let own = *ui;
        let draw = move |id: &str| own.text(title(id)).into();
        BoardView::new(ui, texts.board, &self.board, title, draw, |board| board).into()
    }
}
```

- أماكن المربعات وأحجامها والتي تبدأ مخفية كما في [صفحة البيانات](data.md#لوحة-الملخص). توجد `Board` في حالة تطبيقك، وتعطيك الرسالة حالتها الجديدة وتأتي مرة بعد مرة أثناء السحب.
- حوّل التخطيط إلى نص بواسطة `Board::layout` واحفظه في إعدادات تطبيقك، ثم أعده بواسطة `set_layout` عند فتح التطبيق.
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

struct Basket {
    table: Table,
    rows: Vec<Row>,
    deleting: Option<String>,
}

#[derive(Debug, Clone)]
enum Message {
    Table(Table),
    Ask(String),
    Keep,
    Delete,
}

impl Basket {
    fn new() -> Self {
        let name = Column::text("name");
        let price = Column::money("price", Currency::LIRA).filtered();
        Self {
            table: Table::new([name, price]),
            rows: vec![Row::new("A-100", [Cell::from("A-100"), Cell::from(4_550)])],
            deleting: None,
        }
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Table(table) => self.table = table,
            Message::Ask(id) => self.deleting = Some(id),
            Message::Keep => self.deleting = None,
            Message::Delete => {
                let id = self.deleting.take();
                self.rows.retain(|row| Some(&row.id) != id.as_ref());
            }
        }
    }

    fn view(&self, ui: &Ui) -> Element<'_, Message> {
        let texts = ShopTexts::of(&ui.locale);
        let heading = move |column: &str| {
            if column == "price" { texts.price } else { texts.basket }.to_owned()
        };
        let delete = Words::of(&ui.locale).delete;
        let table = TableView::new(
            ui,
            texts.basket,
            &self.table,
            self.rows.as_slice(),
            heading,
            Message::Table,
        )
        .pickable()
        .action(Icon::Delete, delete, |id| Message::Ask(id.to_owned()));
        let page = ui.column(vec![
            FilterBar::new(ui, &self.table, heading, Message::Table).into(),
            table.into(),
        ]);
        let dialog = self.deleting.as_deref().map(|name| {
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
- إذا كانت السجلات تأتي من الخادم صفحةً صفحة فأعطِ عددها كلها بواسطة `total`، ولتكن الصفوف سجلات الصفحة المفتوحة فقط. اطلب الصفحة الجديدة بواسطة `query`، وأعطِ `busy` أثناء الانتظار.
- حوّل إعدادات الأعمدة إلى نص بواسطة `Table::layout` واحفظه في إعدادات تطبيقك، ثم أعده بواسطة `set_layout` عند فتح التطبيق.
- اسأل بواسطة `Dialog::delete` قبل الحذف؛ أعطِ اسم السجل، وتكتب المكتبة الجملة والأزرار.

## جدول البيانات القابل للتحرير

```rust
use iced::Element;
use shop::ShopTexts;
use turevia::data::{Row, Sheet, SheetChanges, SheetColumn, SheetKind};
use turevia::desktop::{SheetView, Ui};
use turevia::locale::Currency;
use turevia::validation::{MoneyRule, TextRule};

struct Prices {
    sheet: Sheet,
}

#[derive(Debug, Clone)]
enum Edited {
    Sheet(Sheet),
    Save(SheetChanges),
}

impl Prices {
    fn new() -> Self {
        let price = MoneyRule::new(Currency::LIRA).min(0);
        let columns = [
            SheetColumn::new("product", SheetKind::Text(TextRule::new())).required(),
            SheetColumn::new("price", SheetKind::Money(price)),
        ];
        let rows = [Row::new("1", ["A-100".into(), 4_250.into()])];
        Self {
            sheet: Sheet::new(columns, rows).growing(),
        }
    }

    fn update(&mut self, edited: Edited) {
        match edited {
            Edited::Sheet(sheet) => self.sheet = sheet,
            Edited::Save(changes) => {
                println!("{}", changes.count());
                let rows = [Row::new("1", ["A-100".into(), 4_500.into()])];
                self.sheet.set_rows(rows);
            }
        }
    }

    fn view(&self, ui: &Ui) -> Element<'_, Edited> {
        let texts = ShopTexts::of(&ui.locale);
        let heading = move |id: &'static str| {
            if id == "price" { texts.price } else { texts.basket }.to_owned()
        };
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

#[derive(Debug, Clone)]
enum Stock {
    Table(Table),
    Export(Export),
}

fn heading(locale: &Locale) -> impl Fn(&str) -> String + 'static {
    let texts = ShopTexts::of(locale);
    move |column| if column == "price" { texts.price } else { texts.basket }.to_owned()
}

fn stock<'a>(ui: &Ui, table: &Table, rows: &'a [Row]) -> Element<'a, Stock> {
    let title = ShopTexts::of(&ui.locale).basket;
    TableView::new(ui, title, table, rows, heading(&ui.locale), Stock::Table)
        .tool(MenuButton::export(ui, Stock::Export))
        .into()
}

fn give(
    export: Export,
    table: &Table,
    rows: &[Row],
    locale: &Locale,
) -> io::Result<Option<PathBuf>> {
    let title = ShopTexts::of(locale).basket;
    let report = Report::of_table(title, table, rows, heading(locale), locale);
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

#[derive(Debug, Clone)]
enum Message {
    Edit,
    Delete,
}

fn actions<'a>(ui: &Ui, name: &str) -> Element<'a, Message> {
    let words = Words::of(&ui.locale);
    let items = vec![
        MenuItem::new(words.edit).icon(Icon::Edit).on_press(Message::Edit),
        MenuItem::new(words.delete)
            .icon(Icon::Delete)
            .danger()
            .separated()
            .on_press(Message::Delete),
    ];
    let label = fill(words.options_of, &ui.locale, &[("name", name.into())]);
    MenuButton::only_icon(ui, Icon::More, label, items).into()
}
```

- الصف الذي لا رسالة له يظهر ولا يمكن الضغط عليه. ضع الصف الذي يحذف السجل في الأسفل وافصله باستعمال `danger` و`separated`.
- استعمل `checked` للصفوف التي يُختار واحد منها، و`shortcut` للإجراء الذي له مفتاح أيضًا. يحتفظ الزر بنفسه بحالة القائمة، مفتوحة أو مغلقة.

## الشجرة ومسار الموقع

```rust
use iced::Element;
use shop::ShopTexts;
use turevia::data::{Tree, TreeItem, path};
use turevia::desktop::{TreeView, Ui};

struct Files {
    items: Vec<TreeItem>,
    tree: Tree,
}

#[derive(Debug, Clone)]
enum Message {
    Tree(Tree),
    Go(String),
    Load(String),
}

impl Files {
    fn update(&mut self, message: Message) {
        match message {
            Message::Tree(tree) => self.tree = tree,
            Message::Go(id) => self.tree.choose(&id, &self.items),
            Message::Load(id) => {
                let found = self.items.iter_mut().find(|item| item.id == id);
                found.map(|item| *item = TreeItem::branch(id.as_str(), item.label.clone(), []));
            }
        }
    }

    fn view(&self, ui: &Ui) -> Element<'_, Message> {
        let found = self.tree.chosen().and_then(|id| path(&self.items, id));
        let step = |item: &&TreeItem| (item.id.clone(), item.label.clone());
        let steps = found.iter().flatten().map(step).collect();
        let files = ShopTexts::of(&ui.locale).documents;
        let tree = TreeView::new(ui, files, self.items.clone(), &self.tree, Message::Tree)
            .on_load(|id| Message::Load(id.to_owned()))
            .max_height(320.0);
        ui.column(vec![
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

struct Shop {
    ui: Ui,
    look: Look,
    page: String,
    navigation: Panel,
    window: Id,
    maximized: bool,
    glass: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Go(String),
    Navigation(Panel),
    Window(WindowWork),
    Language(Locale),
    Look(Look),
    Theme(Theme),
    SignOut,
}

impl Shop {
    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Go(page) => self.page = page,
            Message::Navigation(panel) => self.navigation = panel,
            Message::Window(work) => return work.run(self.window),
            Message::Language(locale) => self.ui.locale = locale,
            Message::Look(look) => self.look = look,
            Message::Theme(theme) => self.ui.theme = theme,
            Message::SignOut => {}
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let (ui, words) = (&self.ui, Words::of(&self.ui.locale));
        let texts = ShopTexts::of(&ui.locale);
        let items = vec![
            NavItem::new("home", texts.board_view),
            NavItem::section("sales", texts.sales, [
                NavItem::new("customers", texts.customers),
                NavItem::new("orders", texts.order_list),
            ]),
        ];
        let icon = |id: &str| match id {
            "home" => Icon::Home,
            "settings" => Icon::Settings,
            _ => Icon::Folder,
        };
        let languages = [(Locale::TURKISH, "Türkçe"), (Locale::ENGLISH, "English")];
        let themes = vec![(Theme::TUREVIA, "Turevia".to_owned())];
        let person = vec![MenuItem::new(words.sign_out).on_press(Message::SignOut)];
        let page = ui.page_header(texts.board_view, None, Vec::new());
        AppFrame::new(ui, texts.title, items, &self.page, icon, Message::Go, page)
            .pinned(vec![NavItem::new("settings", words.settings)])
            .tool(ui.language_menu(languages, Message::Language))
            .tool(ui.look_menu(self.look, Message::Look, themes, Message::Theme))
            .tool(MenuButton::person(ui, "Ada Brook", person))
            .status(vec![ui.on_glass(self.glass).muted(texts.connected).into()])
            .navigation(self.navigation, Message::Navigation)
            .window(self.maximized, Message::Window)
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

struct Order {
    tab: usize,
    panel: Panel,
    address: String,
}

#[derive(Debug, Clone)]
enum Message {
    Tab(usize),
    Panel(Panel),
    Save,
    Copy,
}

fn order<'a>(ui: &Ui, order: &Order) -> Element<'a, Message> {
    let (texts, words) = (ShopTexts::of(&ui.locale), Words::of(&ui.locale));
    let copy = || vec![MenuItem::new(words.copy).on_press(Message::Copy)];
    let save = Button::new(ui, words.save).on_press(Message::Save);
    let page = ui.column(vec![
        SplitButton::new(ui, save, copy()).into(),
        ContextMenu::new(ui, words.options, copy(), ui.text("A-1042")).into(),
        Collapse::new(ui, texts.customer_address, ui.text(order.address.clone())).open().into(),
    ]);
    let help = ui.text(texts.delivered);
    let page = PanelView::new(ui, words.details, order.panel, Message::Panel, page, help);
    let tabs = [(0, texts.orders.to_owned()), (1, texts.past.to_owned())];
    let page = Tabs::new(ui, texts.orders, tabs, &order.tab, Message::Tab, page);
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

struct Enter {
    form: Form,
    wrong: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Form(FormEvent),
    Answer(bool),
    Forgot,
    Retry,
}

impl Enter {
    fn new(ui: &Ui) -> Self {
        let form = SignIn::form(ui.locale);
        Self { form, wrong: false }
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Form(event) => {
                let (answer, work) = event.apply(&mut self.form);
                if let Some(FormAnswer::Save(values)) = answer {
                    let typed = SignIn::read(&values);
                    // typed.email, typed.password, typed.stay
                    return Task::done(Message::Answer(!typed.password.is_empty()));
                }
                return work.map(Message::Form);
            }
            Message::Answer(right) => {
                self.form.finish(right);
                self.wrong = !right;
            }
            Message::Forgot | Message::Retry => {}
        }
        Task::none()
    }

    fn view(&self, ui: &Ui) -> Element<'_, Message> {
        let texts = ShopTexts::of(&ui.locale);
        let card = SignInForm::new(ui, &self.form, Message::Form)
            .error(self.wrong.then(|| texts.sign_in_failed.to_owned()))
            .forgot(Message::Forgot);
        EntryScreen::new(ui, texts.title, card)
            .aside(texts.slogan, texts.slogan_detail)
            .into()
    }
}

fn starting<'a>(ui: &Ui, failed: bool) -> Element<'a, Message> {
    let texts = ShopTexts::of(&ui.locale);
    let screen = SplashScreen::new(ui, texts.title).progress(Some(40));
    if failed {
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

#[derive(Debug, Clone)]
enum Message {
    Board(TaskBoard),
    Read(String),
    Send(String, String),
    Retry(String, String),
    Code(String),
    Run(String),
}

struct Office {
    board: TaskBoard,
    cards: HashMap<String, TaskCard>,
    chats: Vec<Chat>,
    code: String,
    console: Console,
    log: Log,
}

impl Office {
    fn view(&self, ui: &Ui) -> Element<'_, Message> {
        let texts = ShopTexts::of(&ui.locale);
        let title = move |column: &str| {
            if column == "done" { texts.column_done } else { texts.column_todo }.to_owned()
        };
        let card = |id: &str| self.cards.get(id).cloned().unwrap_or_default();
        ui.column(vec![
            TaskBoardView::new(ui, texts.work, &self.board, title, card, Message::Board).into(),
            ChatView::new(ui, &self.chats, Message::Read, Message::Send, Message::Retry).into(),
            CodeEditor::new(ui, texts.code, Language::Sql, &*self.code, Message::Code).into(),
            ConsoleView::new(ui, texts.console, &self.console, Message::Run).into(),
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
