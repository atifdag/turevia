//! Oturumu arka planda yenileme.\
//! Renewing the session in the background.

use std::future::Future;
use std::pin::Pin;
use std::time::Duration;

use js_sys::{Function, Promise, Reflect};
use leptos::ev;
use leptos::leptos_dom::helpers::{TimeoutHandle, set_timeout_with_handle};
use leptos::prelude::*;
use leptos::task::spawn_local;
use leptos::wasm_bindgen::{JsCast, JsValue, closure::Closure};
use turevia_shell::{renew_after, renew_again_after};
use turevia_validation::{Fault, Kind};

type Work = Pin<Box<dyn Future<Output = Result<u64, Fault>>>>;

/// Oturumu süresi dolmadan yenileyen parça; [`use_renewal`] kurar.\
/// The part that renews the session before its time runs out; [`use_renewal`] makes it.
#[derive(Clone, Copy)]
pub struct Renewal {
    timer: StoredValue<Option<TimeoutHandle>, LocalStorage>,
    /// Yenilemenin sırası geldiği an; kapalıyken `None`.\
    /// The moment the renewal is due; `None` while it is off.
    due: StoredValue<Option<f64>>,
    tries: StoredValue<u32>,
    renew: StoredValue<Box<dyn Fn() -> Work>, LocalStorage>,
    on_end: Callback<Fault>,
}

/// Oturumu arka planda yeniler. `renew` sunucuya yenileme isteğini gönderir ve yeni anahtarın kalan saniyesini
/// döndürür; anahtarları sayfa görmez, çerezde dururlar. Oturum kapandıysa `on_end` çalışır, uygulama giriş
/// ekranını açar.\
/// Renews the session in the background. `renew` sends the renewal request to the server and returns the seconds
/// left of the new key; the page does not see the keys, they are in cookies. If the session was closed `on_end`
/// runs and the app opens the sign-in screen.
///
/// Açık sekmeler sırayla yeniler: aynı yenileme anahtarını iki sekme birden gönderirse sunucu onu çalınmış
/// sayar. Bilgisayar uykudan uyanınca veya sekmeye dönülünce süresi geçen yenileme hemen yapılır. Sunucuya
/// ulaşılamazsa aralıklarla yeniden denenir.\
/// The open tabs renew in turn: if two tabs send the same renewal key at once the server counts it as stolen.
/// When the computer wakes up or the person comes back to the tab, a renewal that is overdue is done at once. If
/// the server cannot be reached it is tried again at intervals.
///
/// ```
/// use leptos::prelude::*;
/// use turevia_validation::Fault;
/// use turevia_web::use_renewal;
///
/// async fn ask_server() -> Result<u64, Fault> {
///     // `/account/renew` istenir ve yanıttaki süre okunur.
///     // `/account/renew` is asked for and the time in the response is read.
///     Ok(900)
/// }
///
/// #[component]
/// fn Session() -> impl IntoView {
///     let signed_in = RwSignal::new(true);
///     let renewal = use_renewal(ask_server, move |_| signed_in.set(false));
///     // Sayfa açılınca oturumun sürüp sürmediği böyle öğrenilir.
///     // This is how the page learns whether the session goes on when it opens.
///     renewal.now();
///     view! { <p>{move || signed_in.get().to_string()}</p> }
/// }
/// ```
pub fn use_renewal<F>(
    renew: impl Fn() -> F + 'static,
    on_end: impl Fn(Fault) + Send + Sync + 'static,
) -> Renewal
where
    F: Future<Output = Result<u64, Fault>> + 'static,
{
    let own = Renewal {
        timer: StoredValue::new_local(None),
        due: StoredValue::new(None),
        tries: StoredValue::new(0),
        renew: StoredValue::new_local(Box::new(move || Box::pin(renew()) as Work)),
        on_end: Callback::new(on_end),
    };
    if cfg!(target_arch = "wasm32") {
        // Uyuyan bilgisayarda sayaç durur; dönüşte saat karşılaştırılır.
        // The timer stops on a sleeping computer; the clock is compared on the way back.
        let back = window_event_listener(ev::focus, move |_| own.look());
        on_cleanup(move || {
            back.remove();
            own.stop();
        });
    }
    own
}

impl Renewal {
    /// Giriş yapılınca çağrılır; `left`, anahtarın kalan saniyesidir.\
    /// Called after signing in; `left` is the seconds left of the key.
    pub fn start(self, left: u64) {
        self.tries.set_value(0);
        self.wait(renew_after(Duration::from_secs(left)));
    }

    /// Çıkış yapılınca çağrılır; artık yenilenmez.\
    /// Called after signing out; it is not renewed any more.
    pub fn stop(self) {
        self.due.try_set_value(None);
        if let Some(Some(timer)) = self.timer.try_update_value(Option::take) {
            timer.clear();
        }
    }

    /// Hemen yeniler. Sayfa açılınca ve sunucu “giriş gerekli” deyince çağrılır.\
    /// Renews at once. It is called when the page opens and when the server says “sign-in required”.
    pub fn now(self) {
        if !cfg!(target_arch = "wasm32") {
            return;
        }
        self.stop();
        spawn_local(async move {
            in_turn(async move {
                let work = self.renew.try_with_value(|renew| renew());
                if let Some(work) = work {
                    self.done(work.await);
                }
            })
            .await;
        });
    }

    fn done(self, result: Result<u64, Fault>) {
        match result {
            Ok(left) => self.start(left),
            Err(fault) if fault.kind == Kind::SignInRequired => {
                self.on_end.try_run(fault);
            }
            Err(_) => {
                let tries = self.tries.try_update_value(|tries| {
                    *tries += 1;
                    *tries
                });
                if let Some(tries) = tries {
                    self.wait(renew_again_after(tries));
                }
            }
        }
    }

    fn wait(self, time: Duration) {
        self.stop();
        if !cfg!(target_arch = "wasm32") {
            return;
        }
        let at = js_sys::Date::now() + time.as_secs_f64() * 1000.0;
        self.due.try_set_value(Some(at));
        let timer = set_timeout_with_handle(move || self.look(), time).ok();
        self.timer.try_set_value(timer);
    }

    fn look(self) {
        let due = self.due.try_get_value().flatten();
        if due.is_some_and(|due| js_sys::Date::now() >= due - 50.0) {
            self.now();
        }
    }
}

/// İşi, bu sitenin öteki sekmeleri aynı işi bitirince yapar. Tarayıcı sıra tutamıyorsa hemen yapar.\
/// Does the work after the other tabs of this site have finished the same work. If the browser cannot keep a
/// queue it does it at once.
async fn in_turn(work: impl Future<Output = ()> + 'static) {
    let navigator = JsValue::from(window().navigator());
    let locks = Reflect::get(&navigator, &"locks".into()).unwrap_or_default();
    let request = Reflect::get(&locks, &"request".into()).ok();
    let Some(request) = request.and_then(|one| one.dyn_into::<Function>().ok()) else {
        return work.await;
    };
    let start = Closure::once_into_js(move || {
        let mut work = Some(work);
        Promise::new(&mut |done, _| {
            if let Some(work) = work.take() {
                spawn_local(async move {
                    work.await;
                    let _ = done.call0(&JsValue::NULL);
                });
            }
        })
    });
    let _ = request.call2(&locks, &"turevia-renewal".into(), &start);
}
