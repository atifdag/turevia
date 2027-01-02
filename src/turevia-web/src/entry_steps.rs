//! Girişin sonraki adımları: doğrulama kodu, kurum seçme, yeni parola, davet ve açık oturumlar.\
//! The later steps of signing in: the verification code, choosing the organization, a new password, the
//! invitation and the open sessions.

use leptos::prelude::*;
use turevia_form::{Field, Form, Values};
use turevia_locale::{Date, DateTime, Time, fill};
use turevia_messages::Words;
use turevia_screens::{CodeWay, QrCode, SignedDevice};
use turevia_theme::{ButtonKind, Icon, Tone};
use turevia_validation::{OneTimeCodeRule, TextRule};

use crate::chat::CopyButton;
use crate::entry::{EntryCard, LEAST, least};
use crate::{Alert, Badge, Button, FormField, IconButton, IconView, text, use_locale};

/// Girişin ikinci adımı: doğrulama kodunu soran kart. Birden çok yol varsa kişi aralarında geçer.\
/// The second step of signing in: the card that asks for the verification code. If there is more than one way the
/// person goes between them.
///
/// ```
/// use leptos::prelude::*;
/// use turevia_screens::CodeWay;
/// use turevia_web::CodeForm;
///
/// #[component]
/// fn Second() -> impl IntoView {
///     let ways = vec![CodeWay::App, CodeWay::Email];
///     view! {
///         <CodeForm
///             ways
///             on_send=move |way: CodeWay| { /* /account/second/send */ let _ = way; }
///             on_submit=move |(way, code): (CodeWay, String)| {
///                 /* /account/second */
///                 let _ = (way, code);
///             }
///             sign_in="/sign-in"
///         />
///     }
/// }
/// ```
#[component]
pub fn CodeForm(
    /// Kişinin kullanabileceği yollar; ilki açık gelir.\
    /// The ways the person can use; the first one is open at the start.
    ways: Vec<CodeWay>,
    /// Kodun SMS veya e-postayla gönderilmesi isteğini alır. İlk yol böyleyse kart açılınca da çalışır.\
    /// Takes the request to send the code by SMS or email. If the first way is one of these it runs when the card
    /// opens too.
    #[prop(into)]
    on_send: Callback<CodeWay>,
    /// Yolu ve yazılan kodu alır.\
    /// Takes the way and the code that was written.
    #[prop(into)]
    on_submit: Callback<(CodeWay, String)>,
    /// Kod gönderildi mi? Öyleyse kartta yazar.\
    /// Was the code sent? If so it is written on the card.
    #[prop(optional, into)]
    sent: Signal<bool>,
    /// Kod denetleniyor mu?\
    /// Is the code being checked?
    #[prop(optional, into)]
    busy: Signal<bool>,
    /// Kodun neden kabul edilmediği.\
    /// Why the code was not accepted.
    #[prop(optional, into)]
    error: MaybeProp<String>,
    /// Giriş sayfasının adresi; kişi baştan başlayabilir.\
    /// The address of the sign-in page; the person can start again.
    #[prop(optional, into)]
    sign_in: Option<String>,
) -> impl IntoView {
    let locale = use_locale();
    let way = RwSignal::new(ways.first().copied().unwrap_or(CodeWay::App));
    let make = move || {
        let code = Field::one_time_code("code", OneTimeCodeRule::new()).required();
        Form::new(locale.get_untracked(), [code])
    };
    let form = RwSignal::new(make());
    // Sayfayı sunucu çizerken kod istenmez; tarayıcıda bir kez istenir.
    // No code is asked for while the server draws the page; it is asked for once in the browser.
    Effect::new(move |_| {
        let first = way.get_untracked();
        if first.is_sent() {
            on_send.run(first);
        }
    });
    let send = move |values: Values| {
        let code = values.text("code").unwrap_or_default().to_owned();
        on_submit.run((way.get_untracked(), code));
    };
    let detail = Signal::derive(move || {
        let words = Words::of(&locale.get());
        let text = match way.get() {
            CodeWay::App => words.code_from_app,
            CodeWay::Sms => words.code_from_sms,
            CodeWay::Email => words.code_from_email,
        };
        text.to_owned()
    });
    let change = move |next: CodeWay| {
        if next != way.get_untracked() {
            form.set(make());
            way.set(next);
        }
        if next.is_sent() {
            on_send.run(next);
        }
    };
    let other = move |one: CodeWay| {
        let label = match one {
            CodeWay::App => text(|w: &Words| w.use_app),
            CodeWay::Sms => text(|w: &Words| w.use_sms),
            CodeWay::Email => text(|w: &Words| w.use_email),
        };
        view! { <Button label kind=ButtonKind::Quiet on_press=move || change(one) /> }
    };
    let others = move || {
        let now = way.get();
        let rest = ways.iter().copied().filter(move |one| *one != now);
        view! {
            {now
                .is_sent()
                .then(|| {
                    view! {
                        <Button
                            label=text(|w: &Words| w.send_code_again)
                            icon=Icon::Refresh
                            kind=ButtonKind::Quiet
                            on_press=move || change(now)
                        />
                    }
                })}
            {rest.map(other).collect_view()}
        }
    };
    let told = move || {
        (way.get().is_sent() && sent.get() && error.get().is_none())
            .then(|| view! { <Alert tone=Tone::Info text=text(|w: &Words| w.code_sent) /> })
    };
    view! {
        <EntryCard
            id="code"
            form
            title=text(|w: &Words| w.second_step)
            detail
            action=text(|w: &Words| w.verify)
            error
            busy
            on_submit=Callback::new(send)
            after=sign_in.map(|href| (Signal::stored(String::new()), text(|w: &Words| w.sign_in), href))
            more=view! {
                {told}
                <div class="tv-entry-more">{others}</div>
            }
            .into_any()
        >
            <FormField name="code" label=text(|w: &Words| w.one_time_code) wide=true />
        </EntryCard>
    }
    .into_any()
}

/// Kişinin hangi kurumla devam edeceğini soran kart.\
/// The card that asks which organization the person continues with.
///
/// ```
/// use leptos::prelude::*;
/// use turevia_web::TenantChoice;
///
/// #[component]
/// fn Choose() -> impl IntoView {
///     let tenants = vec![("1".to_owned(), "North Ltd.".to_owned())];
///     view! { <TenantChoice tenants on_choose=move |id: String| { let _ = id; } /> }
/// }
/// ```
#[component]
pub fn TenantChoice(
    /// Kurumların numarası ve adı.\
    /// The numbers and the names of the organizations.
    #[prop(into)]
    tenants: Signal<Vec<(String, String)>>,
    /// Seçilen kurumun numarasını alır.\
    /// Takes the number of the chosen organization.
    #[prop(into)]
    on_choose: Callback<String>,
    /// Seçim gönderiliyor mu?\
    /// Is the choice being sent?
    #[prop(optional, into)]
    busy: Signal<bool>,
    /// Neden devam edilemediği.\
    /// Why it could not go on.
    #[prop(optional, into)]
    error: MaybeProp<String>,
) -> impl IntoView {
    let one = move |(id, name): (String, String)| {
        let choose = move || on_choose.run(id.clone());
        view! {
            <li>
                <Button label=Signal::stored(name) icon=Icon::Building disabled=busy on_press=choose />
            </li>
        }
    };
    view! {
        <div class="tv-card tv-entry-card">
            <div class="tv-entry-head">
                <h1 dir="auto">{text(|w: &Words| w.choose_tenant)}</h1>
                <p dir="auto">{text(|w: &Words| w.choose_tenant_detail)}</p>
            </div>
            {move || error.get().map(|error| view! { <Alert tone=Tone::Danger text=error /> })}
            <ul class="tv-entry-list">{move || tenants.get().into_iter().map(one).collect_view()}</ul>
        </div>
    }
    .into_any()
}

/// Yazının karekodu. Zemini her temada beyazdır; telefonlar koyu zemindeki kodu okuyamayabilir.\
/// The QR code of a text. Its ground is white in every theme; phones may not read a code on a dark ground.
///
/// ```
/// use leptos::prelude::*;
/// use turevia_web::QrCodeView;
///
/// #[component]
/// fn Page() -> impl IntoView {
///     view! { <QrCodeView value="https://example.com" label="Address of the page" /> }
/// }
/// ```
#[component]
pub fn QrCodeView(
    /// Koda yazılan.\
    /// What is written in the code.
    #[prop(into)]
    value: Signal<String>,
    /// Ekran okuyucunun söylediği ad.\
    /// The name a screen reader says.
    #[prop(into)]
    label: Signal<String>,
) -> impl IntoView {
    move || {
        let code = QrCode::new(&value.get())?;
        let size = code.size() + 8;
        Some(view! {
            <svg
                class="tv-qr"
                viewBox=format!("0 0 {size} {size}")
                role="img"
                aria-label=move || label.get()
                shape-rendering="crispEdges"
            >
                <path d=code.path() />
            </svg>
        })
    }
}

/// Doğrulama uygulamasını kuran kart: karekod, elle yazılacak anahtar ve ilk kod.\
/// The card that sets up the authenticator app: the QR code, the key to be typed and the first code.
#[component]
pub fn AuthenticatorSetup(
    /// Karekoda konan bağlantı.\
    /// The link put in the QR code.
    #[prop(into)]
    link: Signal<String>,
    /// Elle yazılacak anahtar.\
    /// The key to be typed.
    #[prop(into)]
    setup_key: String,
    /// Uygulamanın gösterdiği ilk kodu alır.\
    /// Takes the first code shown by the app.
    #[prop(into)]
    on_submit: Callback<String>,
    /// Kod denetleniyor mu?\
    /// Is the code being checked?
    #[prop(optional, into)]
    busy: Signal<bool>,
    /// Kodun neden kabul edilmediği.\
    /// Why the code was not accepted.
    #[prop(optional, into)]
    error: MaybeProp<String>,
) -> impl IntoView {
    let locale = use_locale();
    let code = Field::one_time_code("code", OneTimeCodeRule::new()).required();
    let form = RwSignal::new(Form::new(locale.get_untracked(), [code]));
    let send = move |values: Values| {
        on_submit.run(values.text("code").unwrap_or_default().to_owned());
    };
    // Okunurken karışmasın diye anahtar dörderli kümelerle yazılır.
    // The key is written in groups of four so that it is not mixed up while reading.
    let letters: Vec<char> = setup_key
        .chars()
        .filter(|one| !one.is_whitespace())
        .collect();
    let groups: Vec<String> = letters
        .chunks(4)
        .map(|four| four.iter().collect())
        .collect();
    view! {
        <EntryCard
            id="set-up"
            form
            title=text(|w: &Words| w.set_up_app)
            detail=text(|w: &Words| w.set_up_app_detail)
            action=text(|w: &Words| w.verify)
            error
            busy
            on_submit=Callback::new(send)
            after=None
            more=().into_any()
        >
            <QrCodeView value=link label=text(|w: &Words| w.qr_code) />
            <div class="tv-setup-key">
                <span>{text(|w: &Words| w.setup_key)}</span>
                <code dir="ltr">{groups.join(" ")}</code>
                <CopyButton value=setup_key />
            </div>
            <FormField name="code" label=text(|w: &Words| w.one_time_code) wide=true />
        </EntryCard>
    }
    .into_any()
}

fn password_field() -> Field {
    Field::password("password", TextRule::new().min(LEAST).max(128)).required()
}

/// E-postadaki bağlantıdan gelen kişinin yeni parolasını yazdığı kart.\
/// The card where a person who came from the link in an email writes the new password.
#[component]
pub fn NewPasswordForm(
    /// Yeni parolayı alır.\
    /// Takes the new password.
    #[prop(into)]
    on_submit: Callback<String>,
    /// Gönderiliyor mu?\
    /// Is it being sent?
    #[prop(optional, into)]
    busy: Signal<bool>,
    /// Parolanın neden kabul edilmediği.\
    /// Why the password was not accepted.
    #[prop(optional, into)]
    error: MaybeProp<String>,
    /// Giriş sayfasının adresi.\
    /// The address of the sign in page.
    #[prop(into)]
    sign_in: String,
) -> impl IntoView {
    let locale = use_locale();
    let form = RwSignal::new(Form::new(locale.get_untracked(), [password_field()]));
    let send = move |values: Values| {
        on_submit.run(values.text("password").unwrap_or_default().to_owned());
    };
    view! {
        <EntryCard
            id="new-password"
            form
            title=text(|w: &Words| w.new_password)
            detail=text(|w: &Words| w.new_password_detail)
            action=text(|w: &Words| w.save)
            error
            busy
            on_submit=Callback::new(send)
            after=Some((
                text(|w: &Words| w.remembered_password),
                text(|w: &Words| w.sign_in),
                sign_in,
            ))
            more=().into_any()
        >
            <FormField
                name="password"
                label=text(|w: &Words| w.new_password)
                help=least()
                wide=true
                autocomplete="new-password"
            />
        </EntryCard>
    }
    .into_any()
}

/// Daveti kabul ederken yazılanlar. Kişinin hesabı varsa ikisi de boştur.\
/// What is written while accepting an invitation. Both are empty if the person has an account.
#[derive(Clone, PartialEq, Eq)]
pub struct Accepted {
    /// Ad ve soyad.\
    /// The full name.
    pub name: String,
    /// Parola.\
    /// The password.
    pub password: String,
}

// Parola günlüğe yazılmasın.
// So that the password is not written to a log.
impl std::fmt::Debug for Accepted {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Accepted")
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

/// Davet bağlantısından gelen kişinin kartı. Hesabı yoksa adını ve parolasını yazar, varsa yalnız kabul eder.\
/// The card of a person who came from an invitation link. Without an account the name and the password are
/// written, with one it is only accepted.
#[component]
pub fn InvitationForm(
    /// Davet edilen adres; değişmez.\
    /// The invited address; it does not change.
    #[prop(into)]
    email: String,
    /// Davet eden kurumun adı.\
    /// The name of the organization that invites.
    #[prop(optional, into)]
    tenant: Option<String>,
    /// Kişinin hesabı var mı?\
    /// Does the person have an account?
    #[prop(optional)]
    has_account: bool,
    /// Yazılanları alır.\
    /// Takes what was written.
    #[prop(into)]
    on_submit: Callback<Accepted>,
    /// Gönderiliyor mu?\
    /// Is it being sent?
    #[prop(optional, into)]
    busy: Signal<bool>,
    /// Neden kabul edilemediği.\
    /// Why it could not be accepted.
    #[prop(optional, into)]
    error: MaybeProp<String>,
) -> impl IntoView {
    let locale = use_locale();
    let fields = if has_account {
        Vec::new()
    } else {
        let name = Field::text_with("name", TextRule::new().max(100)).required();
        vec![name, password_field()]
    };
    let form = RwSignal::new(Form::new(locale.get_untracked(), fields));
    let send = move |values: Values| {
        let text = |name| {
            let text = (!has_account).then(|| values.text(name)).flatten();
            text.unwrap_or_default().to_owned()
        };
        on_submit.run(Accepted {
            name: text("name"),
            password: text("password"),
        });
    };
    let detail = Signal::derive(move || {
        let locale = locale.get();
        let words = Words::of(&locale);
        let invited = tenant.as_deref().map(|tenant| {
            let tenant = [("tenant", tenant.into())];
            fill(words.invited_by, &locale, &tenant)
        });
        let known = has_account.then(|| words.invite_has_account.to_owned());
        let parts = [invited, known].into_iter().flatten();
        parts.collect::<Vec<_>>().join(" ")
    });
    view! {
        <EntryCard
            id="invitation"
            form
            title=text(|w: &Words| w.accept_invite)
            detail
            action=text(|w: &Words| w.accept_invite)
            error
            busy
            on_submit=Callback::new(send)
            after=None
            more=().into_any()
        >
            <p class="tv-invited">
                <IconView icon=Icon::Mail />
                <bdi>{email}</bdi>
            </p>
            {(!has_account)
                .then(|| {
                    view! {
                        <FormField
                            name="name"
                            label=text(|w: &Words| w.full_name)
                            wide=true
                            autocomplete="name"
                        />
                        <FormField
                            name="password"
                            label=text(|w: &Words| w.password)
                            help=least()
                            wide=true
                            autocomplete="new-password"
                        />
                    }
                })}
        </EntryCard>
    }
    .into_any()
}

/// 1970'ten bu yana geçen milisaniyenin tarayıcının saatindeki karşılığı. Sunucuda `None`.\
/// The milliseconds since 1970 in the time of the browser. `None` on the server.
#[must_use]
pub fn local_time(milliseconds: i64) -> Option<DateTime> {
    if !cfg!(target_arch = "wasm32") {
        return None;
    }
    let at = js_sys::Date::new(&(milliseconds as f64).into());
    let part = |value: u32| u8::try_from(value).ok();
    let year = i32::try_from(at.get_full_year()).ok()?;
    let day = Date::new(year, part(at.get_month() + 1)?, part(at.get_date())?)?;
    let time = Time::new(part(at.get_hours())?, part(at.get_minutes())?)?;
    Some(DateTime::new(day, time))
}

/// Kişinin girdiği cihazlar. Tanımadığı cihazı tek tek veya hepsini birden çıkarır.\
/// The devices the person is signed in on. One that is not recognized is signed out alone, or all at once.
///
/// ```
/// use leptos::prelude::*;
/// use turevia_screens::{SignedDevice, device_name, is_phone};
/// use turevia_web::{DeviceList, local_time};
///
/// // Sunucudan gelen oturum ekranın satırına çevrilir.
/// // A session from the server is turned into a row of the screen.
/// fn row(id: &str, agent: &str, seen: i64) -> SignedDevice {
///     SignedDevice {
///         id: id.to_owned(),
///         name: device_name(agent),
///         is_phone: is_phone(agent),
///         address: "203.0.113.7".to_owned(),
///         seen: local_time(seen),
///         is_own: false,
///     }
/// }
///
/// #[component]
/// fn Sessions() -> impl IntoView {
///     let devices = RwSignal::new(vec![row("1", "Kiosk 7", 1_767_344_400_000)]);
///     view! {
///         <DeviceList
///             devices
///             on_close=move |id: String| devices.update(|all| all.retain(|one| one.id != id))
///             on_close_others=move || devices.update(|all| all.retain(|one| one.is_own))
///         />
///     }
/// }
/// ```
#[component]
pub fn DeviceList(
    /// Cihazlar.\
    /// The devices.
    #[prop(into)]
    devices: Signal<Vec<SignedDevice>>,
    /// Kapatılacak oturumun numarasını alır.\
    /// Takes the number of the session to close.
    #[prop(into)]
    on_close: Callback<String>,
    /// Bu cihaz dışındaki oturumları kapatır.\
    /// Closes the sessions of the other devices.
    #[prop(into)]
    on_close_others: Callback<()>,
    /// İstek sürüyor mu?\
    /// Is a request going on?
    #[prop(optional, into)]
    busy: Signal<bool>,
) -> impl IntoView {
    let locale = use_locale();
    let row = move |one: SignedDevice| {
        let locale = locale.get();
        let words = Words::of(&locale);
        let name = if one.name.is_empty() {
            words.unknown_device.to_owned()
        } else {
            one.name
        };
        let seen = one.seen.map(|seen| {
            let seen = locale.format_date_time(seen);
            fill(words.last_used, &locale, &[("when", seen.as_str().into())])
        });
        let address = Some(one.address).filter(|address| !address.is_empty());
        let close = fill(
            words.close_session,
            &locale,
            &[("device", name.as_str().into())],
        );
        let (id, own) = (one.id, one.is_own);
        let icon = if one.is_phone {
            Icon::Phone
        } else {
            Icon::Computer
        };
        view! {
            <li class="tv-device">
                <IconView icon />
                <div class="tv-device-text">
                    <strong dir="auto">{name}</strong>
                    <small>
                        {address.map(|address| view! { <bdi>{address}</bdi> })}
                        {seen.map(|seen| view! { <span dir="auto">{seen}</span> })}
                    </small>
                </div>
                {if own {
                    view! { <Badge label=words.this_device active=true /> }.into_any()
                } else {
                    view! {
                        <IconButton
                            icon=Icon::SignOut
                            label=close
                            disabled=busy
                            on_press=move || on_close.run(id.clone())
                        />
                    }
                    .into_any()
                }}
            </li>
        }
    };
    let others = move || {
        devices
            .with(|all| all.iter().any(|one| !one.is_own))
            .then(|| {
                view! {
                    <Button
                        label=text(|w: &Words| w.close_other_sessions)
                        icon=Icon::SignOut
                        disabled=busy
                        on_press=on_close_others
                    />
                }
            })
    };
    view! {
        <div class="tv-card tv-devices">
            <h2>{text(|w: &Words| w.open_sessions)}</h2>
            <ul>{move || devices.get().into_iter().map(row).collect_view()}</ul>
            {others}
        </div>
    }
    .into_any()
}
