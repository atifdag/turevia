use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use turevia_messages::Words;
use turevia_shell::Crash;
use turevia_theme::Icon;
use turevia_validation::{Fault, Kind};
use web_sys::{Element, HtmlElement};

use crate::{Button, EmptyState, browser_locale, use_locale};

/// Yapılamayan işin sayfadaki anlatımı: sade cümlesi, hata kodu ve “Yeniden dene” düğmesi. Sayfa
/// yüklenemediğinde içeriğin yerinde durur.\
/// How work that could not be done is told on the page: its plain sentence, the error code and a
/// “Retry” button. It stands in place of the content when a page could not be loaded.
///
/// ```
/// use leptos::prelude::*;
/// use turevia_validation::{Fault, Kind};
/// use turevia_web::FaultView;
///
/// #[component]
/// fn Orders(orders: RwSignal<Result<Vec<String>, Fault>>) -> impl IntoView {
///     // Sunucuya yeniden sorar.
///     // Asks the server again.
///     let load = move || orders.set(Err(Fault::new(Kind::Temporary)));
///     move || match orders.get() {
///         Ok(all) => all.into_iter().map(|one| view! { <p>{one}</p> }).collect_view().into_any(),
///         Err(fault) => view! { <FaultView fault on_retry=load /> }.into_any(),
///     }
/// }
/// ```
#[component]
pub fn FaultView(
    /// Gösterilecek hata.\
    /// The fault to show.
    #[prop(into)]
    fault: Signal<Fault>,
    /// Hazır cümlenin yerine geçen cümle; uygulamanın kendi türünde verilir.\
    /// The sentence in place of the ready one; it is given for the app's own kind.
    #[prop(optional, into)]
    text: MaybeProp<String>,
    /// İşi yeniden yapar; verilmezse düğme görünmez.\
    /// Does the work again; if it is not given the button is not seen.
    #[prop(optional, into)]
    on_retry: Option<Callback<()>>,
    /// Başka bir düğme, örneğin “Giriş yap”.\
    /// Another button, for example “Sign in”.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let locale = use_locale();
    let title = Signal::derive(move || {
        let words = Words::of(&locale.get());
        let ready = || fault.with(|fault| words.fault(fault.kind));
        let sentence = text.get().or_else(|| ready().map(str::to_owned));
        sentence.unwrap_or_else(|| words.fault_unexpected.to_owned())
    });
    let code = Signal::derive(move || {
        let locale = locale.get();
        fault.with(|fault| Words::of(&locale).fault_line(fault, &locale))
    });
    let icon = match fault.with_untracked(|fault| fault.kind) {
        Kind::SignInRequired | Kind::NotAllowed => Icon::Lock,
        Kind::NotFound => Icon::Search,
        _ => Icon::Warning,
    };
    let retry = crate::text(|w: &Words| w.retry);
    view! {
        <div role="alert">
            <EmptyState title text=code icon>
                {on_retry
                    .map(|retry_now| {
                        view! {
                            <Button
                                label=retry
                                icon=Icon::Refresh
                                on_press=move || retry_now.run(())
                            />
                        }
                    })}
                {children.map(|children| children())}
            </EmptyState>
        </div>
    }
}

/// Beklenmeyen hatada donan sayfanın yerine hata ekranını ve hata kodunu gösterir. Uygulamanın
/// başında bir kez çağrılır. `on_crash` hatayı saklar ve kullanıcıya gösterilecek kodu verir.
/// Sunucuda bir şey yapmaz.\
/// Shows the error screen and the error code in place of a page that froze because of an unexpected
/// error. It is called once at the start of the app. `on_crash` keeps the error and gives the code to
/// show the user. It does nothing on the server.
///
/// Sayfanın kodu hatadan sonra çalışmaz; ekrandaki tek düğme sayfayı yeniden açar.\
/// The code of the page does not run after the error; the only button on the screen opens the page
/// again.
pub fn catch_crashes(on_crash: impl Fn(&Crash) -> String + Send + Sync + 'static) {
    if !cfg!(target_arch = "wasm32") {
        return;
    }
    std::panic::set_hook(Box::new(move |info| {
        let crash = Crash::from_panic(info);
        leptos::logging::error!("{} ({})", crash.text, crash.place);
        let code = on_crash(&crash);
        // Aynı hata birkaç kez düşebilir; ekran bir kez çizilir.
        // The same error can come several times; the screen is drawn once.
        if document()
            .query_selector(".tv-crash")
            .ok()
            .flatten()
            .is_none()
        {
            let _ = draw(&code);
        }
    }));
}

/// Ekranı çizen kütüphane durduğu için öğeler doğrudan eklenir.\
/// The elements are added directly, because the library that draws the screen has stopped.
fn draw(code: &str) -> Option<()> {
    let locale = browser_locale();
    let words = Words::of(&locale);
    let page = document();
    let root = page.query_selector(".tv-root").ok().flatten();
    let root = root.or_else(|| page.body().map(Element::from))?;
    let add = |parent: &Element, tag: &str, class: &str, text: &str| -> Option<Element> {
        let one = page.create_element(tag).ok()?;
        one.set_class_name(class);
        if !text.is_empty() {
            one.set_text_content(Some(text));
        }
        parent.append_child(&one).ok()?;
        Some(one)
    };
    let screen = add(&root, "div", "tv-crash", "")?;
    screen.set_attribute("role", "alertdialog").ok()?;
    screen.set_attribute("aria-modal", "true").ok()?;
    screen
        .set_attribute("aria-label", words.fault_unexpected)
        .ok()?;
    let inside = add(&screen, "div", "tv-empty", "")?;
    add(&inside, "strong", "", words.fault_unexpected)?;
    let fault = Fault::new(Kind::Unexpected).code(code);
    if let Some(line) = words
        .fault_line(&fault, &locale)
        .filter(|_| !code.is_empty())
    {
        add(&inside, "p", "", &line)?;
    }
    // Bağlantı sayfayı tarayıcıya yeniden açtırır; duran koda ve ayrı bir betiğe gerek kalmaz.
    // The link has the browser open the page again; neither the stopped code nor a separate script
    // is needed.
    let link = add(&inside, "a", "tv-button tv-primary", words.reopen)?;
    link.set_attribute("href", "").ok()?;
    link.set_attribute("rel", "external").ok()?;
    link.dyn_into::<HtmlElement>().ok()?.focus().ok()
}
