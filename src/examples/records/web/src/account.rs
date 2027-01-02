//! Girişin ekranı: parola, doğrulama kodu, kurum, uygulamayı kurma ve parola yenileme.
//! The screen of signing in: the password, the verification code, the organization, setting up the app and
//! resetting the password.

use gallery_common::GalleryTexts;
use leptos::ev;
use leptos::prelude::*;
use leptos::task::spawn_local;
use turevia::locale::Locale;
use turevia::messages::Words;
use turevia::screens::{CodeWay, SignedDevice, device_name, is_phone};
use turevia::theme::{Icon, Tone};
use turevia::validation::{Fault, Kind};
use turevia::web::{
    Alert, AuthenticatorSetup, Button, CodeForm, DeviceList, EntryScreen, NewPasswordForm, Notice,
    ResetForm, SignIn, SignInForm, TenantChoice, local_time, text, use_locale, use_notices,
};
use turevia_api::{Fields, SignInStep};

use crate::server::account;

/// Sayfa adresinin `#` işaretinden sonrası; giriş ekranının hangi sayfada olduğunu söyler.
/// What comes after the `#` in the address; it tells which page the sign-in screen is on.
fn use_place() -> RwSignal<String> {
    let read = || window().location().hash().unwrap_or_default();
    let place = RwSignal::new(read());
    let change = window_event_listener(ev::hashchange, move |_| place.set(read()));
    on_cleanup(move || change.remove());
    place
}

fn sentence(fault: &Fault, locale: &Locale) -> String {
    Words::of(locale).reason(fault, locale)
}

/// Kişi girene kadar görünen ekran. `on_open`, oturum açılınca anahtarın kalan saniyesini alır.
/// The screen seen until the person is signed in. `on_open` takes the seconds left of the key once the session
/// is open.
#[component]
pub fn Entry(#[prop(into)] on_open: Callback<u64>) -> impl IntoView {
    let (locale, place) = (use_locale(), use_place());
    let (busy, error) = (RwSignal::new(false), RwSignal::new(None::<String>));
    let step = RwSignal::new(None::<SignInStep>);
    let (sent, changed) = (RwSignal::new(false), RwSignal::new(false));
    // Kurulacak doğrulama uygulamasının bağlantısı ve anahtarı.
    // The link and the key of the authenticator app to be set up.
    let setup = RwSignal::new(None::<(String, String)>);

    Effect::new(move |_| {
        place.track();
        error.set(None);
        sent.set(false);
    });
    // Her istekte düğme bekler, olmazsa nedeni kartta yazar.
    // With every request the button waits, and if it fails the reason is written on the card.
    let ask = move |path: &'static str, fields: Fields, work: Callback<String>| {
        busy.set(true);
        error.set(None);
        spawn_local(async move {
            let answer = account(path, fields, locale.get_untracked()).await;
            busy.set(false);
            match answer {
                Ok(body) => work.run(body),
                Err(fault) => {
                    // Yarım girişin süresi dolduysa baştan başlanır.
                    // If the time of the unfinished sign-in ran out, it starts again.
                    if fault.kind == Kind::SignInRequired {
                        step.set(None);
                    }
                    error.set(Some(sentence(&fault, &locale.get_untracked())));
                }
            }
        });
    };
    let next = Callback::new(move |body: String| match turevia_api::read_step(&body) {
        Ok(SignInStep::Open(open)) => on_open.run(open.left),
        Ok(SignInStep::SetUp { key }) => {
            let fields = Fields::new().with("key", &key).with("way", "authenticator");
            step.set(Some(SignInStep::SetUp { key }));
            let ready = move |body: String| {
                let new = Fields::read(&body).unwrap_or_default();
                setup.set(Some((
                    new.text("link").to_owned(),
                    new.text("text").to_owned(),
                )));
            };
            ask("second/set-up", fields, Callback::new(ready));
        }
        Ok(one) => step.set(Some(one)),
        Err(fault) => error.set(Some(sentence(&fault, &locale.get_untracked()))),
    });
    let second = move |key: String, way: CodeWay, code: String| {
        let fields = Fields::new().with("key", key).with("way", way.id());
        ask("second", fields.with("code", code), next);
    };
    let password = move |typed: SignIn| {
        changed.set(false);
        let fields = Fields::new()
            .with("email", typed.email)
            .with("password", typed.password)
            .with("stay", typed.stay.to_string());
        ask("sign-in", fields, next);
    };

    let card = move || match step.get() {
        Some(SignInStep::Choose { key, tenants }) => {
            let choose = move |tenant: String| {
                let fields = Fields::new().with("key", &key).with("tenant", tenant);
                ask("choose", fields, next);
            };
            view! { <TenantChoice tenants on_choose=choose busy error /> }.into_any()
        }
        Some(SignInStep::Second { key, ways }) => {
            let ways: Vec<_> = ways.iter().filter_map(|id| CodeWay::from_id(id)).collect();
            let again = key.clone();
            let send = move |way: CodeWay| {
                let fields = Fields::new().with("key", &again).with("way", way.id());
                ask(
                    "second/send",
                    fields,
                    Callback::new(move |_| sent.set(true)),
                );
            };
            let check = move |(way, code): (CodeWay, String)| second(key.clone(), way, code);
            view! { <CodeForm ways on_send=send on_submit=check sent busy error /> }.into_any()
        }
        Some(SignInStep::SetUp { key }) => view! {
            {move || {
                let key = key.clone();
                let (link, setup_key) = setup.get()?;
                let check = move |code: String| second(key.clone(), CodeWay::App, code);
                Some(view! { <AuthenticatorSetup link setup_key on_submit=check busy error /> })
            }}
        }
        .into_any(),
        _ => match place.get().as_str() {
            "#forgot" => {
                let send = move |email: String| {
                    let fields = Fields::new().with("email", email);
                    ask("forgot", fields, Callback::new(move |_| sent.set(true)));
                };
                view! { <ResetForm on_submit=send busy error sent sign_in="#" /> }.into_any()
            }
            other if other.starts_with("#reset=") => {
                let key = other.trim_start_matches("#reset=").to_owned();
                let save = move |password: String| {
                    let fields = Fields::new().with("key", &key).with("password", password);
                    let done = move |_| {
                        changed.set(true);
                        let _ = window().location().set_hash("");
                    };
                    ask("reset", fields, Callback::new(done));
                };
                view! { <NewPasswordForm on_submit=save busy error sign_in="#" /> }.into_any()
            }
            _ => view! {
                {move || {
                    changed
                        .get()
                        .then(|| {
                            let text = text(|w: &Words| w.password_changed);
                            view! { <Alert tone=Tone::Success text /> }
                        })
                }}
                <SignInForm on_submit=password busy error reset="#forgot" />
            }
            .into_any(),
        },
    };
    view! { <EntryScreen name=text(|t: &GalleryTexts| t.title)>{card}</EntryScreen> }
}

/// Açık oturumlar ve doğrulama uygulaması.
/// The open sessions and the authenticator app.
#[component]
pub fn Security() -> impl IntoView {
    let (locale, notices) = (use_locale(), use_notices());
    let (busy, error) = (RwSignal::new(false), RwSignal::new(None::<String>));
    let devices = RwSignal::new(Vec::<SignedDevice>::new());
    let has_app = RwSignal::new(None::<bool>);
    let setup = RwSignal::new(None::<(String, String)>);

    let ask = move |path: &'static str, fields: Fields, work: Callback<String>| {
        busy.set(true);
        error.set(None);
        spawn_local(async move {
            let now = locale.get_untracked();
            let answer = account(path, fields, now).await;
            busy.set(false);
            match answer {
                Ok(body) => work.run(body),
                Err(fault) if setup.with_untracked(Option::is_some) => {
                    error.set(Some(sentence(&fault, &now)));
                }
                Err(fault) => {
                    notices.show(Notice::fault(&fault, &now));
                }
            }
        });
    };
    let load = move || {
        spawn_local(async move {
            let now = locale.get_untracked();
            match crate::server::sessions(now).await {
                Ok(all) => devices.set(all.into_iter().map(device).collect()),
                Err(fault) => {
                    notices.show(Notice::fault(&fault, &now));
                }
            }
            if let Ok(steps) = crate::server::steps(now).await {
                has_app.set(Some(steps.flag(CodeWay::App.id())));
            }
        });
    };
    load();
    let reload = Callback::new(move |_: String| load());
    let way = || Fields::new().with("way", CodeWay::App.id());
    let start = move || {
        let ready = move |body: String| {
            let new = Fields::read(&body).unwrap_or_default();
            setup.set(Some((
                new.text("link").to_owned(),
                new.text("text").to_owned(),
            )));
        };
        ask("steps/add", way(), Callback::new(ready));
    };
    let check = move |code: String| {
        let done = move |_| {
            setup.set(None);
            load();
        };
        ask(
            "steps/confirm",
            way().with("code", code),
            Callback::new(done),
        );
    };
    view! {
        <div style="display: grid; gap: 1rem; justify-items: start">
        <DeviceList
            devices
            busy
            on_close=move |id: String| ask("sessions/close", Fields::new().with("id", id), reload)
            on_close_others=move || ask("sessions/close-others", Fields::new(), reload)
        />
        {move || match (setup.get(), has_app.get()) {
            (Some((link, setup_key)), _) => {
                Some(view! { <AuthenticatorSetup link setup_key on_submit=check busy error /> }.into_any())
            }
            (None, Some(false)) => {
                let label = text(|w: &Words| w.set_up_app);
                Some(view! { <p><Button label icon=Icon::Shield busy on_press=start /></p> }.into_any())
            }
            _ => None,
        }}
        </div>
    }
}

/// Sunucudan gelen oturumu ekranın satırına çevirir.
/// Turns a session from the server into a row of the screen.
fn device(one: turevia_api::SessionInfo) -> SignedDevice {
    SignedDevice {
        id: one.id,
        name: device_name(&one.device),
        is_phone: is_phone(&one.device),
        address: one.address,
        seen: local_time(one.seen),
        is_own: one.is_own,
    }
}
