<div dir="rtl">

# مكوّنات سطح المكتب

كُتبت مكوّنات سطح المكتب باستخدام Iced، وتعمل على Windows وmacOS وLinux.

</div>

```toml
[dependencies]
iced = "0.14"
turevia = { git = "https://github.com/atifdag/turevia", features = ["desktop", "fonts"] }
```

```rust,no_run
use iced::window::{self, Id};
use iced::{Element, Subscription, Task};
use turevia::desktop::{self, Button, Reader, Ui};
use turevia::fonts;
use turevia::locale::Locale;
use turevia::theme::{ButtonKind, Icon, Theme};

struct Texts {
    title: &'static str,
    save: &'static str,
}

fn texts(locale: Locale) -> Texts {
    match locale.id {
        "tr" => Texts { title: "Kayıt", save: "Kaydet" },
        "ar" => Texts { title: "التسجيل", save: "حفظ" },
        _ => Texts { title: "Record", save: "Save" },
    }
}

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
        .title(|_: &App, _| texts(ui().locale).title.to_owned())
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
        let texts = texts(ui.locale);
        let save = Button::new(&ui, texts.save)
            .kind(ButtonKind::Primary)
            .icon(Icon::Save)
            .busy(self.saving)
            .on_press(Message::Save);
        let content = ui.ground(false, ui.card(save));
        self.reader.screen(texts.title, 1.0, content)
    }
}
```

<div dir="rtl">

- يحمل `Ui` السمة والمظهر الداكن أو الفاتح واللغة، ويأخذه كل مكوّن. اللغة هي لغة نظام التشغيل، أو الإنجليزية إن لم تكن تلك اللغة جاهزة. غيّر الحقل `locale` لاستخدام لغة أخرى.
- تطبيقك هو من يعطي التسميات مثل `حفظ`، والمكتبة لا تترجمها. خذ نصوصك من اللغة المحددة كما في المثال، فتظهر التسميات بلغة الواجهة.
- تطبيقك هو من يحمّل الخط. إذا حمّلت خطك الخاص فاكتب اسمه في الحقل `font` في السمة.

## لوحة المفاتيح وقارئ الشاشة

لا يدعم Iced بنفسه التنقل بمفتاح Tab ولا قارئ الشاشة. يفعّل المثال أعلاه الاثنين:

1. افتح النافذة مخفية وأظهرها بعد انتهاء `Reader::attach`. في Windows لا يمكن ربط نافذة ظاهرة.
2. غلّف الشاشة كلها بواسطة `Reader::screen`. القيمة الثانية هي `scale_factor` التي تعطيها لـ Iced.
3. فعّل الاشتراكين `Reader::requests` و`tabs`. مرّر القيمة القادمة من `tabs` إلى الدالة `tab`.

لكل نافذة قيمة `Reader` خاصة بها. غلّف العنصر الذي ترسمه بنفسك بواسطة `Part`: يقرأ قارئ الشاشة نوعه واسمه، ويمنحه `keys` تركيز لوحة المفاتيح، ويضيف `tip` تلميحًا.

## الأزرار والخيارات

</div>

```rust
use iced::Element;
use turevia::desktop::{Button, Segments, Ui};
use turevia::locale::Locale;
use turevia::theme::{Icon, Look};

struct Texts {
    look: &'static str,
    looks: [&'static str; 3],
    delete: &'static str,
}

fn texts(locale: Locale) -> Texts {
    match locale.id {
        "tr" => Texts {
            look: "Görünüm",
            looks: ["Sistem", "Açık", "Koyu"],
            delete: "Sil",
        },
        "ar" => Texts {
            look: "المظهر",
            looks: ["النظام", "فاتح", "داكن"],
            delete: "حذف",
        },
        _ => Texts {
            look: "Look",
            looks: ["System", "Light", "Dark"],
            delete: "Delete",
        },
    }
}

#[derive(Clone)]
enum Message {
    Look(Look),
    Delete,
}

fn tools<'a>(ui: &Ui, look: Look) -> Element<'a, Message> {
    let texts = texts(ui.locale);
    let options = Look::ALL.into_iter().zip(texts.looks.map(str::to_owned));
    ui.row(vec![
        Segments::new(ui, texts.look, options, &look, Message::Look).into(),
        Button::only_icon(ui, Icon::Delete, texts.delete)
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

## إعدادات جهاز المستخدم

تقرأ `settings` حجم النص وما إذا كانت الحركة مقلّلة. أعطِ حجم النص لإعداد `scale_factor` في Iced، وأعطِ إعداد الحركة للحقل `still` في `Ui`. اقرأ الإعدادات عند فتح النافذة وعند عودة المستخدم إليها. لا يخبر macOS التطبيقات بحجم النص.

للخلفية الزجاجية افتح النافذة مع `transparent: true` و`blur: true`، ومرّر القيمة القادمة من `glass` إلى `ground`. يظهر الزجاج في Windows 11 وmacOS؛ أما في Linux وعندما يوقف المستخدم الشفافية فتكون الخلفية معتمة.

</div>
