# Hata yönetimi

Yapılamayan iş sunucuda, web'de, masaüstünde ve telefonda aynı türle anlatılır. Kullanıcı sade bir cümle ve hata kodu görür; teknik ayrıntı yalnız günlüğe yazılır. Hata kodu isteğin numarasıdır: kullanıcı kodu söyleyince [günlükteki](log.md) bütün satırları onunla bulursunuz.

Sunucu paketleri şimdilik crates.io yerine depodan alınır ve hepsi aynı yerden gelmelidir:

```toml
[dependencies]
turevia-api = { git = "https://github.com/atifdag/turevia" }
turevia-log = { git = "https://github.com/atifdag/turevia" }
turevia-shell = { git = "https://github.com/atifdag/turevia" }
turevia-validation = { git = "https://github.com/atifdag/turevia" }
```

## Türler

| Tür | Ne zaman | Kullanıcının gördüğü |
| --- | --- | --- |
| `InvalidInput` | Bazı alanlar kabul edilmedi | Cümle alanın altında |
| `SignInRequired` | Oturum kapandı | Giriş ekranı |
| `NotAllowed` | Kullanıcının izni yok | Bildirim veya sayfa |
| `NotFound` | Kayıt yok veya kullanıcı göremez | Bildirim veya sayfa |
| `AlreadyExists` | Aynı kayıt var | Bildirim |
| `InUse` | Başka kayıtlar kullandığı için silinemez | Bildirim |
| `ChangedByOther` | Kaydı başkası değiştirdi | Bildirim |
| `TooManyRequests` | Kısa sürede çok istek geldi | Bildirim |
| `Temporary` | Bağlantı koptu veya hizmet kapalı | Bildirim veya “Yeniden dene” düğmeli sayfa |
| `Unexpected` | Kodun beklemediği hata | Bildirim veya hata ekranı |
| `Custom("stock_empty")` | Uygulamanın kendi türü | Cümlesini siz verirsiniz |

Kullanıcının göremediği kaydı da `NotFound` ile bildirin; `NotAllowed`, kaydın var olduğunu söylemiş olur.

## Sunucu

```rust
use turevia_api::{status, write_fault};
use turevia_log::fault;
use turevia_shell::Crash;
use turevia_validation::{Code, Error, Fault, Kind};

// Uygulamanın kendi alan hatası; adı iki uçta da aynıdır.
const TAKEN: Code = Code::Custom("email_taken");

fn save(email: &str) -> Result<(), Fault> {
    if email == "ada@example.com" {
        // Alan hatası: kullanıcı neyi düzelteceğini görür.
        return Err(Fault::new(Kind::InvalidInput).field("email", Error::new(TAKEN)));
    }
    // Ayrıntı günlüğe yazılır; yanıta yalnız tür ve hata kodu girer.
    std::fs::write("/no/such/folder/orders", email).map_err(|cause| fault(Kind::Unexpected, &cause))
}

fn answer(email: &str) -> (u16, String) {
    // Beklenmeyen hata da yakalanır; sunucu kapanmaz.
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

- `write_fault` yanıtın yazısını, `status` durum sayısını verir.
- Hata türünde sorgu, tablo adı ve iç adres için yer yoktur; böyle bir bilgi yanıta karışamaz.

## Web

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

// Sunucunun tanıdığı alan hataları burada da verilir.
const TAKEN: Code = Code::Custom("email_taken");

#[component]
fn Account() -> impl IntoView {
    let (locale, notices) = (use_locale(), use_notices());
    let form = RwSignal::new(Form::new(Locale::TURKISH, [Field::email("email").required()]));
    // İsteği siz gönderirsiniz; yanıt gelmediyse durum 0 ve boş yazı verin.
    let answered = move |status: u16, body: &str| {
        let fault = read_fault(status, body, Own { codes: &[TAKEN], ..Own::default() });
        // Alan hataları kutuların altına yazılır. Yazılacak başka bir şey varsa bildirim çıkar.
        if form.try_update(|form| form.receive(&fault)) == Some(false) {
            notices.show(Notice::fault(&fault, &locale.get_untracked()));
        }
    };
    view! {
        <FormView id="account" form on_submit=move |_| answered(0, "")>
            <FormField name="email" label="E-posta" />
            <Actions>
                <Button label="Kaydet" submit=true />
            </Actions>
        </FormView>
    }
}

#[component]
fn Orders(loaded: RwSignal<Result<Vec<String>, Fault>>, load: Callback<()>) -> impl IntoView {
    move || match loaded.get() {
        Ok(all) => all.into_iter().map(|one| view! { <p>{one}</p> }).collect_view().into_any(),
        // Sayfa yüklenemediyse içeriğin yerinde durur; düğme işi yeniden yapar.
        Err(fault) => view! { <FaultView fault on_retry=load /> }.into_any(),
    }
}

fn start() {
    // Hata saklanır, kodu ekranda görünür; tek düğme sayfayı yeniden açar.
    catch_crashes(|crash| keep_report(&BrowserStore, "shop 1.2 web", crash));
}
```

- `catch_crashes` uygulamanın başında bir kez çağrılır.
- Oturum düştüyse (`SignInRequired`) giriş ekranını sayfanın yerine değil üstüne açın; kullanıcı girince yazdıklarını bulur. Sayfada `FaultView`, çocuk olarak “Giriş yap” düğmesi de alır.
- Kendi türünüzün cümlesini `text` ile verin.

## Masaüstü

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
        // Uygulama kapanmaz; hata saklanır ve kodu gösterilir.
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
            // Hata yoksa uygulamanın kendi sayfası çizilir.
            None => ui.text("…").into(),
        }
    }
}
```

## Android ve iPhone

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
        // Sunucunun yanıtı; yanıt hiç gelmediyse durum 0 ve boş yazı verilir.
        val (status, body) = send()
        val fault = PhoneFault.read(status.toUShort(), body)
        // Alan hataları kutuların altına yazılır; gerisi bildirimde görünür.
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
            // Sunucunun yanıtı; yanıt hiç gelmediyse durum 0 ve boş yazı verilir.
            let (status, text) = send()
            let fault = PhoneFault.read(status: status, text: text)
            // Alan hataları kutuların altına yazılır; gerisi bildirimde görünür.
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

- `TureviaCrashes`, telefonda oluşan hataları saklar. Uygulamanın başında `watch()` çağırın; kapanan uygulamanın hata kodunu sonraki açılışta `last` verir.
- Telefon, beklenmeyen hatada uygulamayı yine kapatır. iPhone'da Swift'in kendi durdurmaları (`fatalError` gibi) uygulamaya haber verilmeden olur ve saklanamaz; onlar App Store Connect'teki çökme kayıtlarındadır.
- Yakaladığınız hatayı `keep(hata)` saklar ve gösterilecek kodu verir.

## Cihazdaki hatayı sunucuya göndermek

Saklanan hatalar siz gönderene kadar cihazda durur; en çok 20 tanesi tutulur, yenisi en eskinin yerini alır. Uygulama açılınca ve bağlantı gelince bekleyeni gönderin. Kullanıcının gördüğü kod, sunucunun günlüğünde de aynıdır.

```rust
use turevia_api::{read_reports, reports_sent, waiting_reports};
use turevia_log::write_report;
use turevia_shell::Store;

// Cihaz: bekleyeni alır, gönderir ve ancak gönderilince siler.
fn send_reports(store: &dyn Store, post: impl Fn(&str) -> bool) {
    if let Some(waiting) = waiting_reports(store)
        && post(&waiting)
    {
        reports_sent(store, &waiting);
    }
}

// Sunucu: gelen yazı dışarıdandır; uzun ve bozuk yazı okunmaz.
fn receive_reports(body: &str) {
    for report in read_reports(body) {
        // Günlük satırı, kullanıcının gördüğü kodla bulunur.
        write_report(&report);
    }
}
```

Telefonda aynı işi `waiting()` ve `sent(…)` yapar. Kullanıcıya hata bilgisinin gönderildiğini gizlilik metninizde söyleyin.

## Yeniden denemek

`Retry` ne kadar bekleneceğini söyler: yalnız geçici hatada, her seferinde daha uzun ve sınırlı sayıda. Kayıt ekleyen isteği kendiliğinden yeniden denemeden önce ona `new_request_key` ile bir anahtar verin; sunucu aynı anahtarla ikinci kez gelen isteği yeni kayıt saymaz.

```rust
use std::time::Duration;
use turevia_api::new_request_key;
use turevia_validation::{Fault, Kind, Retry};

fn add(send: impl Fn(&str) -> Result<(), Fault>, random: u64) -> Result<(), Fault> {
    // Anahtar iş başlarken bir kez üretilir, her denemede aynı gider.
    let key = new_request_key();
    let mut tried = 0;
    loop {
        let Err(fault) = send(&key) else { return Ok(()) };
        tried += 1;
        // Yeniden denenmeyecekse boş döner; o zaman hata kullanıcıya gösterilir.
        let Some(wait) = Retry::default().wait(tried, &fault, random) else { return Err(fault) };
        std::thread::sleep(wait.min(Duration::from_millis(1)));
    }
}

fn main() {
    assert!(add(|_| Err(Fault::new(Kind::Temporary)), 7).is_err());
}
```
