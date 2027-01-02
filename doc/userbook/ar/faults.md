# إدارة الأخطاء

يوصف العمل الذي تعذر إنجازه بالأنواع نفسها على الخادم والويب وسطح المكتب والهاتف. يرى المستخدم جملة واضحة ورمز الخطأ، أما التفاصيل التقنية فتكتب في السجل فقط. رمز الخطأ هو رقم الطلب: عندما يخبرك المستخدم بالرمز تجد كل أسطره [في السجل](log.md).

تؤخذ حزم الخادم حاليًا من المستودع لا من crates.io، ويجب أن تأتي كلها من المكان نفسه:

```toml
[dependencies]
turevia-api = { git = "https://github.com/atifdag/turevia" }
turevia-log = { git = "https://github.com/atifdag/turevia" }
turevia-shell = { git = "https://github.com/atifdag/turevia" }
turevia-validation = { git = "https://github.com/atifdag/turevia" }
```

## الأنواع

| النوع | متى | ما يراه المستخدم |
| --- | --- | --- |
| `InvalidInput` | لم تقبل بعض الحقول | الجملة تحت الحقل |
| `SignInRequired` | انتهت الجلسة | شاشة الدخول |
| `NotAllowed` | لا يملك المستخدم إذنًا | إشعار أو صفحة |
| `NotFound` | السجل غير موجود أو لا يستطيع المستخدم رؤيته | إشعار أو صفحة |
| `AlreadyExists` | السجل نفسه موجود | إشعار |
| `InUse` | لا يمكن حذفه لأن سجلات أخرى تستخدمه | إشعار |
| `ChangedByOther` | غيّر شخص آخر السجل | إشعار |
| `TooManyRequests` | طلبات كثيرة في وقت قصير | إشعار |
| `Temporary` | انقطع الاتصال أو الخدمة متوقفة | إشعار أو صفحة فيها زر إعادة المحاولة |
| `Unexpected` | خطأ لم تتوقعه الشيفرة | إشعار أو شاشة الخطأ |
| `Custom("stock_empty")` | نوع خاص بالتطبيق | أنت تعطي جملته |

أبلغ عن السجل الذي لا يستطيع المستخدم رؤيته بالنوع `NotFound` أيضًا، لأن `NotAllowed` يكشف أن السجل موجود.

## الخادم

```rust
use turevia_api::{status, write_fault};
use turevia_log::fault;
use turevia_shell::Crash;
use turevia_validation::{Code, Error, Fault, Kind};

// خطأ حقل خاص بالتطبيق، واسمه واحد في الطرفين.
const TAKEN: Code = Code::Custom("email_taken");

fn save(email: &str) -> Result<(), Fault> {
    if email == "ada@example.com" {
        // خطأ حقل: يرى المستخدم ما عليه تصحيحه.
        return Err(Fault::new(Kind::InvalidInput).field("email", Error::new(TAKEN)));
    }
    // تكتب التفاصيل في السجل، ولا يدخل الرد إلا النوع ورمز الخطأ.
    std::fs::write("/no/such/folder/orders", email).map_err(|cause| fault(Kind::Unexpected, &cause))
}

fn answer(email: &str) -> (u16, String) {
    // يلتقط الخطأ غير المتوقع أيضًا ولا يتوقف الخادم.
    let done = Crash::catch(|| save(email)).unwrap_or_else(|_| Err(Fault::new(Kind::Unexpected)));
    match done {
        Ok(()) => (200, String::new()),
        Err(fault) => (status(fault.kind), write_fault(&fault)),
    }
}

fn main() {
    assert_eq!(answer("ada@example.com").0, 422);
    assert!(!answer("bob@example.com").1.contains("folder"));
}
```

- يعطي `write_fault` نص الرد ويعطي `status` رقم حالته.
- لا مكان في نوع الخطأ لاستعلام أو اسم جدول أو عنوان داخلي، فلا يمكن أن تتسرب هذه المعلومات إلى الرد.

## الويب

```rust
use leptos::prelude::*;
use turevia::form::{Field, Form};
use turevia::locale::Locale;
use turevia::validation::{Code, Fault};
use turevia::web::{
    Actions, BrowserStore, Button, FaultView, FormField, FormView, Notice, catch_crashes,
    use_locale, use_notices,
};
use turevia_api::{Own, keep_report, read_fault};

// أخطاء الحقول التي يعرفها الخادم تعطى هنا أيضًا.
const TAKEN: Code = Code::Custom("email_taken");

#[component]
fn Account() -> impl IntoView {
    let (locale, notices) = (use_locale(), use_notices());
    let form = RwSignal::new(Form::new(Locale::ARABIC, [Field::email("email").required()]));
    // أنت ترسل الطلب؛ إن لم يصل رد فأعط الحالة 0 ونصًا فارغًا.
    let answered = move |status: u16, body: &str| {
        let fault = read_fault(status, body, Own { codes: &[TAKEN], ..Own::default() });
        // تكتب أخطاء الحقول تحت الصناديق. إن بقي ما يقال يظهر إشعار.
        if form.try_update(|form| form.receive(&fault)) == Some(false) {
            notices.show(Notice::fault(&fault, &locale.get_untracked()));
        }
    };
    view! {
        <FormView id="account" form on_submit=move |_| answered(0, "")>
            <FormField name="email" label="البريد الإلكتروني" />
            <Actions>
                <Button label="حفظ" submit=true />
            </Actions>
        </FormView>
    }
}

#[component]
fn Orders(loaded: RwSignal<Result<Vec<String>, Fault>>, load: Callback<()>) -> impl IntoView {
    move || match loaded.get() {
        Ok(all) => all.into_iter().map(|one| view! { <p>{one}</p> }).collect_view().into_any(),
        // إن تعذر تحميل الصفحة يقف مكان المحتوى، والزر يعيد العمل.
        Err(fault) => view! { <FaultView fault on_retry=load /> }.into_any(),
    }
}

fn start() {
    // يحفظ الخطأ ويظهر رمزه على الشاشة، والزر الوحيد يعيد فتح الصفحة.
    catch_crashes(|crash| keep_report(&BrowserStore, "shop 1.2 web", crash));
}
```

- يستدعى `catch_crashes` مرة واحدة في بداية التطبيق.
- إن انتهت الجلسة (`SignInRequired`) فافتح شاشة الدخول فوق الصفحة لا مكانها، فيجد المستخدم ما كتبه بعد الدخول. يقبل `FaultView` أيضًا زر الدخول داخله.
- أعط جملة نوعك الخاص بواسطة `text`.

## سطح المكتب

```rust
use iced::{Element, Task};
use turevia::desktop::{FileStore, Ui};
use turevia::shell::Crash;
use turevia::validation::{Fault, Kind};
use turevia_api::keep_report;

#[derive(Clone)]
enum Message {
    Load,
    Reopen,
}

struct App {
    store: FileStore,
    fault: Option<Fault>,
}

impl App {
    fn update(&mut self, message: Message) -> Task<Message> {
        // لا يغلق التطبيق، بل يحفظ الخطأ ويظهر رمزه.
        Crash::catch(|| self.work(&message)).unwrap_or_else(|crash| {
            let code = keep_report(&self.store, "shop 1.2 desktop", &crash);
            self.fault = Some(Fault::new(Kind::Unexpected).code(code));
            Task::none()
        })
    }

    fn work(&mut self, message: &Message) -> Task<Message> {
        if matches!(message, Message::Reopen) {
            self.fault = None;
        }
        Task::none()
    }

    fn view(&self, ui: &Ui) -> Element<'_, Message> {
        match &self.fault {
            Some(fault) => ui.fault(fault, None, Some(Message::Reopen)),
            // إن لم يكن هناك خطأ ترسم صفحة التطبيق نفسها.
            None => ui.text("…").into(),
        }
    }
}
```

## أندرويد وآيفون

```kotlin
package com.example.shop

import androidx.compose.runtime.Composable
import io.github.atifdag.turevia.PhoneFault
import io.github.atifdag.turevia.Turevia
import io.github.atifdag.turevia.TureviaFault
import io.github.atifdag.turevia.TureviaField
import io.github.atifdag.turevia.TureviaFields
import io.github.atifdag.turevia.TureviaFormView
import io.github.atifdag.turevia.rememberTureviaForm
import io.github.atifdag.turevia.show

@Composable
fun Join(texts: ShopTexts, send: () -> Pair<Int, String>) {
    val (notices, language) = Turevia.notices to Turevia.language
    val form = rememberTureviaForm(::joinForm)
    TureviaFormView(form, onSave = {
        // رد الخادم؛ إن لم يصل رد تعطى الحالة 0 ونص فارغ.
        val (status, body) = send()
        val fault = PhoneFault.read(status.toUShort(), body)
        // تكتب أخطاء الحقول تحت الصناديق، ويظهر الباقي في إشعار.
        if (!form.receive(fault)) notices.show(fault, language)
    }) {
        TureviaFields { TureviaField("email", texts.email) }
    }
}

@Composable
fun Lost(fault: PhoneFault, load: () -> Unit) = TureviaFault(fault, onRetry = load)
```

```swift
import SwiftUI
import Turevia

struct Join: View {
    @Environment(\.turevia) private var turevia
    @State private var form = TureviaForm { joinForm(language: $0) }
    let texts: ShopTexts
    let send: () -> (UInt16, String)

    var body: some View {
        TureviaFormView(form, onSave: {
            // رد الخادم؛ إن لم يصل رد تعطى الحالة 0 ونص فارغ.
            let (status, text) = send()
            let fault = PhoneFault.read(status: status, text: text)
            // تكتب أخطاء الحقول تحت الصناديق، ويظهر الباقي في إشعار.
            if !form.receive(fault) { turevia.notices.show(fault, language: turevia.language) }
        }) {
            TureviaField("email", label: texts.email)
        }
    }
}

struct Lost: View {
    let fault: PhoneFault
    let load: () -> Void

    var body: some View { TureviaFault(fault, onRetry: load) }
}
```

- يحفظ `TureviaCrashes` الأخطاء التي تحدث على الهاتف. استدع `watch()` في بداية التطبيق؛ ويعطي `last` في الفتح التالي رمز الخطأ الذي أغلق التطبيق.
- يغلق الهاتف التطبيق عند الخطأ غير المتوقع في كل الأحوال. وعلى آيفون تحدث توقفات Swift نفسها (مثل `fatalError`) دون إخبار التطبيق فلا يمكن حفظها، وتجدها في سجلات الأعطال في App Store Connect.
- يحفظ `keep(error)` الخطأ الذي التقطته ويعطي الرمز الذي تعرضه.

## إرسال خطأ الجهاز إلى الخادم

تبقى الأخطاء المحفوظة على الجهاز حتى ترسلها؛ يحفظ منها 20 على الأكثر ويأخذ الجديد مكان الأقدم. أرسل المنتظر عند فتح التطبيق وعند عودة الاتصال. الرمز الذي رآه المستخدم هو نفسه في سجل الخادم.

```rust
use turevia_api::{read_reports, reports_sent, waiting_reports};
use turevia_log::write_report;
use turevia_shell::Store;

// الجهاز: يأخذ المنتظر ويرسله ولا يحذفه إلا بعد إرساله.
fn send_reports(store: &dyn Store, post: impl Fn(&str) -> bool) {
    if let Some(waiting) = waiting_reports(store)
        && post(&waiting)
    {
        reports_sent(store, &waiting);
    }
}

// الخادم: النص قادم من الخارج، فلا يقرأ نص طويل أو تالف.
fn receive_reports(body: &str) {
    for report in read_reports(body) {
        // يعثر على سطر السجل بالرمز الذي رآه المستخدم.
        write_report(&report);
    }
}
```

على الهاتف يقوم `waiting()` و`sent(…)` بالعمل نفسه. اذكر في نص الخصوصية أن معلومات الأخطاء ترسل.

## إعادة المحاولة

يخبرك `Retry` كم تنتظر: في الخطأ المؤقت فقط، ومدة أطول كل مرة، وعددًا محدودًا من المرات. قبل أن تعيد تلقائيًا طلبًا يضيف سجلًا، أعطه مفتاحًا بواسطة `new_request_key`؛ فلا يعد الخادم الطلب الذي يأتي ثانية بالمفتاح نفسه سجلًا جديدًا.

```rust
use std::time::Duration;
use turevia_api::new_request_key;
use turevia_validation::{Fault, Kind, Retry};

fn add(send: impl Fn(&str) -> Result<(), Fault>, random: u64) -> Result<(), Fault> {
    // ينشأ المفتاح مرة واحدة عند بدء العمل ويرسل نفسه في كل محاولة.
    let key = new_request_key();
    let mut tried = 0;
    loop {
        let Err(fault) = send(&key) else { return Ok(()) };
        tried += 1;
        // يكون فارغًا إن لم تكن هناك إعادة، وعندها يعرض الخطأ للمستخدم.
        let Some(wait) = Retry::default().wait(tried, &fault, random) else { return Err(fault) };
        std::thread::sleep(wait.min(Duration::from_millis(1)));
    }
}

fn main() {
    assert!(add(|_| Err(Fault::new(Kind::Temporary)), 7).is_err());
}
```
