# إطار التطبيق

تحفظ الميزة `shell` حالة قائمة التنقل والقوائم والبحث عن الأوامر والاختصارات واللوحات. وهي لا ترسم شاشة.

`ShopTexts` في الأمثلة هي مجموعة نصوص التطبيق؛ تُعرَّف مرة واحدة كما في صفحة [اللغة والأرقام والتواريخ](locale.md#النصوص-والترجمات).

## السلوك

```rust
use shop::ShopTexts;
use turevia::locale::Locale;
use turevia::messages::Words;
use turevia::shell::{Menu, MenuKey, NavItem, Navigation, Palette, Command, Panel, Shortcut};

let locale = Locale::TURKISH;
let (texts, words) = (ShopTexts::of(&locale), Words::of(&locale));
let items = [
    NavItem::new("/", texts.board_view),
    NavItem::section("sales", texts.sales, [
        NavItem::new("/customers", texts.customers),
        NavItem::new("/orders", texts.order_list),
    ]),
];
let mut navigation = Navigation::at(&items, "/orders");
assert_eq!(navigation.rows(&items).len(), 4);
navigation.search("MÜŞ");
let labels: Vec<_> = navigation.rows(&items).iter().map(|row| row.item.label.as_str()).collect();
assert_eq!(labels, [texts.sales, texts.customers]);

let rows = [(words.copy, true), (words.edit, false), (words.delete, true)];
let mut menu = Menu::new(&rows);
menu.press(MenuKey::Down, &rows);
assert_eq!(menu.at(), 2);

let commands = [Command::new("/orders", texts.order_list), Command::new("dark", words.dark).group(words.look)];
let mut palette = Palette::default();
palette.search("gör koyu");
assert_eq!(palette.found(&commands)[0].id, "dark");

let mut panel = Panel::new(300, 220, 480);
panel.resize(900);
assert_eq!(panel.size(), 480);

assert_eq!(Shortcut::command("k").label(false), "Ctrl+K");
assert_eq!(Shortcut::command("k").label(true), "⌘K");
```

- الاسم القصير للمكان هو عنوان صفحته. تفتح `Navigation::at` قسم المكان الحالي. وعند الانتقال إلى مكان آخر تفتح `show` أقسام ذلك المكان وتغلق غيرها؛ ويبقى القسم المفتوح باستخدام `toggle` مفتوحًا حتى ذلك الحين.
- تتخطى `Menu` الصفوف المعطلة؛ والصف المعطى مع `false` معطل.
- تبحث `Palette` عن كل كلمة في اسم الأمر واسم قسمه، وتضع المستخدم حديثًا في البداية.
- تبقي `Panel` الحجم ضمن حدوده؛ ويمكنك حفظ اختيار المستخدم باستخدام `layout` و`set_layout`.
- تعني `Shortcut::command` مفتاح Ctrl في Windows وLinux ومفتاح Cmd في أجهزة Apple.

## الإطار على الويب

```rust
use leptos::prelude::*;
use shop::ShopTexts;
use turevia::messages::Words;
use turevia::shell::{NavItem, Panel, Shortcut};
use turevia::theme::Icon;
use turevia::web::{AppFrame, FramePane, MenuButton, MenuItem, PageHeader, text, use_locale};

#[component]
fn Shop() -> impl IntoView {
    let locale = use_locale();
    let page = RwSignal::new("/basket".to_owned());
    let items = Signal::derive(move || {
        vec![NavItem::new("/basket", ShopTexts::of(&locale.get()).basket)]
    });
    let pinned = Signal::derive(move || {
        vec![NavItem::new("/settings", Words::of(&locale.get()).settings)]
    });
    let actions = Signal::derive(move || {
        let copy = MenuItem::new(Words::of(&locale.get()).copy, || ());
        vec![copy.icon(Icon::Copy).shortcut(Shortcut::command("C"))]
    });
    let details = RwSignal::new(Panel::DETAILS);
    let chosen = || view! { <p>{text(|t: &ShopTexts| t.basket)}</p> };
    view! {
        <AppFrame
            name=text(|t: &ShopTexts| t.basket)
            items
            pinned
            icon=|id: String| if id == "/settings" { Icon::Settings } else { Icon::Home }
            current=page
            on_go=move |id| page.set(id)
            details=FramePane::new(details, chosen).remember("shop-details")
            remember="shop-menu"
        >
            <PageHeader title=text(|t: &ShopTexts| t.basket) />
            <MenuButton label=text(|w: &Words| w.options) items=actions />
        </AppFrame>
    }
}
```

- أسماء المناطق وهوياتها هي نفسها على سطح المكتب: الشريط العلوي (`title-bar`) ولوحة التنقل (`navigation`) ومساحة العمل (`workspace`) ولوحة التفاصيل (`details`) واللوحة السفلية (`bottom`) وشريط الحالة (`status-bar`). وتوجد الهوية في خاصية `data-region` للمنطقة.
- تظهر اللوحات الثلاث وتختفي بزرها في الشريط العلوي، وتضيق بزرها الخاص، ويتغير حجمها من حافتها. وعند سحب الحافة إلى الداخل تضيق اللوحة أولًا ثم تُغلق، ويعيد النقر المزدوج حجمها الأول. الاختصارات بالترتيب هي Ctrl+B وCtrl+Alt+B وCtrl+J، ويفتح Ctrl+K البحث عن الأوامر.
- يأخذ `details` و`bottom` قيمة `FramePane`، وقيمتاهما الأوليان `Panel::DETAILS` و`Panel::BOTTOM`. وإذا كانت اللوحة تظهر في بعض الصفحات فقط فاكتب `Signal` يعطي `Option<FramePane>`. ويحفظ `remember` الحجم والحالة في المتصفح.
- إذا كانت لوحة التفاصيل مفتوحة وكان عرض الشاشة أقل من 70 rem بقيت لوحة التنقل ضيقة. وتحت 56 rem تفتح اللوحتان الجانبيتان فوق الصفحة واحدة بعد الأخرى، وتُغلقان بمفتاح Esc أو بالضغط خارجهما.
- إذا أعطيت `on_go` فتطبيقك يغيّر الصفحة، وإلا انتقل المتصفح إلى العنوان.
- يضع `switcher` بجانب الاسم قائمة لاختيار المؤسسة أو الفرع أو مساحة العمل؛ ضع فيه `MenuButton` له أيقونة. عند ضيق المكان تبقى أيقونته فقط.
- تصطف عناصر الشريط العلوي تلقائيًا مع المناطق التي تحتها وتنزلق مع اللوحات. عند ضيق المكان تختفي النصوص أولًا وتبقى الأزرار، ويمكنك على الهاتف فتح اللوحات من البحث عن الأوامر.
- تضيف `tools` أزرارًا إلى نهاية الشريط العلوي، وتضيف `status` شريط حالة في الأسفل. وتضيف `commands` و`on_command` أوامرك إلى البحث.
- `LanguageMenu` و`LookMenu` قائمتان جاهزتان للشريط العلوي، فضعهما داخل `tools`. تُختار اللغة من الأولى، ومن الثانية المظهر (النظام، فاتح، داكن) والسمات بنقاط ألوانها. ويحفظ تطبيقك الاختيار.
- يمكنك وضع أزرار أيضًا داخل `tools`. ليبقى الشريط في صف واحد على الهاتف أعطِ الزر أيقونة في الويب: على الشاشة الضيقة تظهر الأيقونة وحدها ويقرأ قارئ الشاشة اسم الزر. وإذا لم يتسع المكان لزر بلا أيقونة نزل الشريط إلى صف ثانٍ.
- تُستخدم `SplitButton` و`ContextMenu` و`Tabs` و`Collapse` و`PanelView` و`Avatar` دون الإطار أيضًا. أعطِ اختصاراتك باستخدام `use_shortcuts`.

## الدخول والتسجيل والبدء

```rust
use leptos::prelude::*;
use shop::ShopTexts;
use turevia::web::{EntryScreen, SignIn, SignInForm, text};

#[component]
fn Enter() -> impl IntoView {
    let busy = RwSignal::new(false);
    let send = move |typed: SignIn| {
        busy.set(true);
        // typed.email, typed.password, typed.stay
    };
    view! {
        <EntryScreen name=text(|t: &ShopTexts| t.basket)>
            <SignInForm busy on_submit=send reset="/reset" sign_up="/sign-up" />
        </EntryScreen>
    }
}
```

- يبيّن النموذج بنفسه الحقول الفارغة والخاطئة؛ ولا تعمل `on_submit` إلا عندما تكون الحقول صحيحة. أما التحقق من كلمة المرور وفتح الجلسة فمن عمل تطبيقك.
- إذا فشل الدخول فأعطِ السبب في `error`، واكتب جملة لا تكشف هل البريد مسجل.
- `SignUpForm` للتسجيل، و`ResetForm` لإعادة تعيين كلمة المرور، و`SplashScreen` للبدء، و`WelcomeScreen` للتعريف بالمنتج. وتبني `SettingsCard` و`SettingRow` و`AboutCard` صفحة الإعدادات.
- يستطيع `WelcomeScreen` تكرار فيديو صامت خلف الشاشة الأولى: `film=Film { video, picture }`. قدّم الملفات من عنوانك أنت. يجب أن يستجيب خادمك للترويسة `Range`، وإلا فلن يشغّل Safari الفيديو. و`picture` هي أول لقطة من الفيديو، ومن طلب تقليل الحركة يراها وحدها.
