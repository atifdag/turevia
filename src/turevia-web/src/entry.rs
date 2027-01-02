use leptos::prelude::*;
use turevia_form::{Field, Form, Values};
use turevia_messages::Words;
use turevia_theme::{ButtonKind, Icon, Tone};
use turevia_validation::TextRule;

use crate::{Alert, Button, Checkbox, FormField, FormView, IconView, Progress, text, use_locale};

/// Uygulamanın dışındaki sayfaların düzeni: başta logo, ad ve ortada kart, yanda tanıtım yazısı.
/// Dar ekranda tanıtım yazısı görünmez.\
/// The layout of the pages outside the app: the logo, the name and a card in the middle at the
/// start and an introduction beside it. The introduction is not seen on a narrow screen.
#[component]
pub fn EntryScreen(
    /// Uygulamanın adı.\
    /// The name of the app.
    #[prop(into)]
    name: Signal<String>,
    /// Adın önünde duran logo. Yüksekliği sabittir, eni kendi biçimine göre büyür.\
    /// The logo in front of the name. Its height is fixed and its width grows with its own shape.
    #[prop(optional, into)]
    logo: Option<ViewFn>,
    /// Üstte sonda duran düğmeler, örneğin dil seçimi.\
    /// The buttons at the top end, for example the choice of language.
    #[prop(optional, into)]
    tools: Option<ViewFn>,
    /// Tanıtımın başlığı.\
    /// The heading of the introduction.
    #[prop(optional, into)]
    title: MaybeProp<String>,
    /// Tanıtımın cümlesi.\
    /// The sentence of the introduction.
    #[prop(optional, into)]
    detail: MaybeProp<String>,
    /// Ortadaki bölüm; `SignInForm`, `CodeForm` veya `ResetForm` gibi.\
    /// The part in the middle, such as `SignInForm`, `CodeForm` or `ResetForm`.
    children: Children,
) -> impl IntoView {
    let aside = move || {
        title.get().map(|title| {
            view! {
                <aside class="tv-entry-aside">
                    <h2 dir="auto">{title}</h2>
                    {detail.get().map(|detail| view! { <p dir="auto">{detail}</p> })}
                </aside>
            }
        })
    };
    view! {
        <div class="tv-entry">
            <div class="tv-entry-main">
                <header class="tv-entry-bar">
                    <span class="tv-brand">
                        {logo.map(|logo| logo.run())} <span dir="auto">{move || name.get()}</span>
                    </span>
                    <div class="tv-tools">{tools.map(|tools| tools.run())}</div>
                </header>
                <main class="tv-entry-middle">{children()}</main>
            </div>
            {aside}
        </div>
    }
    .into_any()
}

/// Giriş formuna yazılanlar.\
/// What was written in the sign in form.
#[derive(Clone, PartialEq, Eq)]
pub struct SignIn {
    /// E-posta adresi.\
    /// The email address.
    pub email: String,
    /// Parola.\
    /// The password.
    pub password: String,
    /// Oturum açık kalsın mı?\
    /// Should the session stay open?
    pub stay: bool,
}

/// Kayıt formuna yazılanlar.\
/// What was written in the sign up form.
#[derive(Clone, PartialEq, Eq)]
pub struct SignUp {
    /// Ad ve soyad.\
    /// The full name.
    pub name: String,
    /// E-posta adresi.\
    /// The email address.
    pub email: String,
    /// Parola.\
    /// The password.
    pub password: String,
}

// Parola günlüğe yazılmasın.
// So that the password is not written to a log.
impl std::fmt::Debug for SignIn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SignIn")
            .field("email", &self.email)
            .finish_non_exhaustive()
    }
}

impl std::fmt::Debug for SignUp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SignUp")
            .field("email", &self.email)
            .finish_non_exhaustive()
    }
}

/// Üç formun ortak kartı: başlık, uyarı, alanlar, düğme ve altındaki bağlantı.\
/// The card shared by the three forms: heading, warning, fields, button and the link below.
#[component]
pub(crate) fn EntryCard(
    id: &'static str,
    form: RwSignal<Form>,
    title: Signal<String>,
    detail: Signal<String>,
    action: Signal<String>,
    error: MaybeProp<String>,
    busy: Signal<bool>,
    on_submit: Callback<Values>,
    /// Kartın altındaki soru ve bağlantı.\
    /// The question and the link below the card.
    after: Option<(Signal<String>, Signal<String>, String)>,
    /// Düğmenin altında duran öteki yollar.\
    /// The other ways below the button.
    more: AnyView,
    children: Children,
) -> impl IntoView {
    let send = move |values: Values| {
        on_submit.run(values);
        if !busy.get_untracked() {
            form.update(|form| form.finish(false));
        }
    };
    Effect::new(move |before: Option<bool>| {
        let busy = busy.get();
        if before == Some(true) && !busy {
            form.update(|form| form.finish(false));
        }
        busy
    });
    let warning = move || {
        let error = error.get()?;
        Some(view! { <Alert tone=Tone::Danger text=error /> })
    };
    view! {
        <div class="tv-card tv-entry-card">
            <div class="tv-entry-head">
                <h1 dir="auto">{move || title.get()}</h1>
                <p dir="auto">{move || detail.get()}</p>
            </div>
            {warning}
            <FormView id form on_submit=send>
                {children()}
                <Button label=action kind=ButtonKind::Primary submit=true busy />
            </FormView>
            {more}
        </div>
        {after
            .map(|(question, label, href)| {
                view! {
                    <p class="tv-entry-after">
                        <span dir="auto">{move || question.get()}</span>
                        " "
                        <a href=href dir="auto">
                            {move || label.get()}
                        </a>
                    </p>
                }
            })}
    }
    .into_any()
}

/// Giriş formu.\
/// The sign in form.
#[component]
pub fn SignInForm(
    /// Yazılanlar uygun olunca yapılacak iş.\
    /// What to do when what was written is fine.
    #[prop(into)]
    on_submit: Callback<SignIn>,
    /// Giriş sürüyor mu?\
    /// Is signing in going on?
    #[prop(optional, into)]
    busy: Signal<bool>,
    /// Girişin neden olmadığı. Adresin kayıtlı olup olmadığını belli etmeyen bir cümle yazın.\
    /// Why signing in failed. Write a sentence that does not reveal whether the address is known.
    #[prop(optional, into)]
    error: MaybeProp<String>,
    /// Parola yenileme sayfasının adresi.\
    /// The address of the password reset page.
    #[prop(optional, into)]
    reset: Option<String>,
    /// Kayıt sayfasının adresi.\
    /// The address of the sign up page.
    #[prop(optional, into)]
    sign_up: Option<String>,
    /// Öteki giriş yollarının düğmeleri, örneğin kurum hesabı.\
    /// The buttons of the other ways to sign in, for example a company account.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let locale = use_locale();
    let form = RwSignal::new(Form::new(
        locale.get_untracked(),
        [
            Field::email("email").required(),
            Field::password("password", TextRule::new()).required(),
            Field::checkbox("stay"),
        ],
    ));
    let send = move |values: Values| {
        on_submit.run(SignIn {
            email: values.text("email").unwrap_or_default().to_owned(),
            password: values.text("password").unwrap_or_default().to_owned(),
            stay: values.flag("stay"),
        });
    };
    let more = children.map(|children| {
        view! {
            <div class="tv-or">
                <span>{text(|w: &Words| w.or)}</span>
            </div>
            <div class="tv-entry-more">{children()}</div>
        }
    });
    view! {
        <EntryCard
            id="sign-in"
            form
            title=text(|w: &Words| w.sign_in)
            detail=text(|w: &Words| w.sign_in_detail)
            action=text(|w: &Words| w.sign_in)
            error
            busy
            on_submit=Callback::new(send)
            after=sign_up
                .map(|href| (text(|w: &Words| w.no_account), text(|w: &Words| w.sign_up), href))
            more=more.into_any()
        >
            <FormField name="email" label=text(|w: &Words| w.email) wide=true autocomplete="username" />
            <FormField
                name="password"
                label=text(|w: &Words| w.password)
                wide=true
                autocomplete="current-password"
            />
            <div class="tv-entry-row">
                <FormField name="stay" label=text(|w: &Words| w.stay_signed_in) marked=false />
                {reset
                    .map(|href| {
                        view! { <a href=href>{text(|w: &Words| w.forgot_password)}</a> }
                    })}
            </div>
        </EntryCard>
    }
    .into_any()
}

/// Parolada istenen en az karakter sayısı.\
/// The least number of characters asked for in a password.
pub(crate) const LEAST: usize = 12;

/// Parolanın en az uzunluğunu söyleyen yazı.\
/// The text that tells the least length of the password.
pub(crate) fn least() -> Signal<String> {
    let locale = use_locale();
    Signal::derive(move || {
        let locale = locale.get();
        let count = i64::try_from(LEAST).unwrap_or(i64::MAX);
        let text = Words::of(&locale).password_length;
        turevia_locale::fill(text, &locale, &[("count", count.into())])
    })
}

/// Kayıt formu.\
/// The sign up form.
#[component]
pub fn SignUpForm(
    /// Yazılanlar uygun olunca yapılacak iş.\
    /// What to do when what was written is fine.
    #[prop(into)]
    on_submit: Callback<SignUp>,
    /// Kayıt sürüyor mu?\
    /// Is signing up going on?
    #[prop(optional, into)]
    busy: Signal<bool>,
    /// Kaydın neden olmadığı.\
    /// Why signing up failed.
    #[prop(optional, into)]
    error: MaybeProp<String>,
    /// Başlığın altındaki cümle.\
    /// The sentence below the heading.
    #[prop(optional, into)]
    detail: MaybeProp<String>,
    /// Giriş sayfasının adresi.\
    /// The address of the sign in page.
    #[prop(into)]
    sign_in: String,
    /// Kullanım koşullarının adresi.\
    /// The address of the terms of use.
    #[prop(into)]
    terms: String,
    /// Aydınlatma metninin adresi.\
    /// The address of the privacy notice.
    #[prop(into)]
    privacy: String,
) -> impl IntoView {
    let locale = use_locale();
    let form = RwSignal::new(Form::new(
        locale.get_untracked(),
        [
            Field::text_with("name", TextRule::new().max(100)).required(),
            Field::email("email").required(),
            Field::password("password", TextRule::new().min(LEAST).max(128)).required(),
            Field::checkbox("terms").required(),
        ],
    ));
    let send = move |values: Values| {
        on_submit.run(SignUp {
            name: values.text("name").unwrap_or_default().to_owned(),
            email: values.text("email").unwrap_or_default().to_owned(),
            password: values.text("password").unwrap_or_default().to_owned(),
        });
    };
    let least = least();
    view! {
        <EntryCard
            id="sign-up"
            form
            title=text(|w: &Words| w.sign_up)
            detail=Signal::derive(move || detail.get().unwrap_or_default())
            action=text(|w: &Words| w.sign_up)
            error
            busy
            on_submit=Callback::new(send)
            after=Some((text(|w: &Words| w.have_account), text(|w: &Words| w.sign_in), sign_in))
            more=().into_any()
        >
            <FormField name="name" label=text(|w: &Words| w.full_name) wide=true autocomplete="name" />
            <FormField name="email" label=text(|w: &Words| w.email) wide=true autocomplete="username" />
            <FormField
                name="password"
                label=text(|w: &Words| w.password)
                help=least
                wide=true
                autocomplete="new-password"
            />
            <FormField name="terms" label=text(|w: &Words| w.accept_terms) marked=false wide=true />
            <div class="tv-entry-links">
                <a href=terms>{text(|w: &Words| w.terms)}</a>
                <a href=privacy>{text(|w: &Words| w.privacy)}</a>
            </div>
        </EntryCard>
    }
    .into_any()
}

/// Parola yenileme bağlantısı isteyen form. Gönderince adresin kayıtlı olup olmadığını söylemez.\
/// The form that asks for a password reset link. After sending it does not tell whether the address
/// is known.
#[component]
pub fn ResetForm(
    /// Adres uygun olunca yapılacak iş.\
    /// What to do when the address is fine.
    #[prop(into)]
    on_submit: Callback<String>,
    /// Gönderiliyor mu?\
    /// Is it being sent?
    #[prop(optional, into)]
    busy: Signal<bool>,
    /// Gönderildi mi?\
    /// Has it been sent?
    #[prop(into)]
    sent: Signal<bool>,
    /// Neden gönderilemediği.\
    /// Why it could not be sent.
    #[prop(optional, into)]
    error: MaybeProp<String>,
    /// Giriş sayfasının adresi.\
    /// The address of the sign in page.
    #[prop(into)]
    sign_in: String,
) -> impl IntoView {
    let locale = use_locale();
    let form = RwSignal::new(Form::new(
        locale.get_untracked(),
        [Field::email("email").required()],
    ));
    let send =
        move |values: Values| on_submit.run(values.text("email").unwrap_or_default().to_owned());
    let done = move || {
        sent.get().then(|| {
            view! {
                <Alert
                    tone=Tone::Success
                    text=text(|w: &Words| w.reset_sent)
                />
            }
        })
    };
    view! {
        <EntryCard
            id="reset"
            form
            title=text(|w: &Words| w.reset_password)
            detail=text(|w: &Words| w.reset_detail)
            action=text(|w: &Words| w.send_link)
            error
            busy
            on_submit=Callback::new(send)
            after=Some((
                text(|w: &Words| w.remembered_password),
                text(|w: &Words| w.sign_in),
                sign_in,
            ))
            more=done.into_any()
        >
            <FormField name="email" label=text(|w: &Words| w.email) wide=true autocomplete="username" />
        </EntryCard>
    }
    .into_any()
}

/// Uygulama hazırlanırken görünen ekran. Hazırlık olmazsa nedenini ve yeniden deneme düğmesini
/// gösterir.\
/// The screen seen while the app gets ready. If getting ready fails it shows the reason and a
/// button to try again.
#[component]
pub fn SplashScreen(
    /// Uygulamanın adı.\
    /// The name of the app.
    #[prop(into)]
    name: Signal<String>,
    /// Logo.\
    /// The logo.
    #[prop(optional, into)]
    logo: Option<ViewFn>,
    /// 0 ile 100 arasında yüzde; bilinmiyorsa `None`.\
    /// The percentage from 0 to 100; `None` if it is not known.
    #[prop(optional, into)]
    progress: Signal<Option<u8>>,
    /// Neden hazırlanamadığı.\
    /// Why it could not get ready.
    #[prop(optional, into)]
    error: MaybeProp<String>,
    /// Yeniden deneme.\
    /// Trying again.
    #[prop(optional, into)]
    on_retry: Option<Callback<()>>,
    /// En altta duran satır, örneğin sürüm.\
    /// The line at the very bottom, for example the version.
    #[prop(optional, into)]
    note: MaybeProp<String>,
) -> impl IntoView {
    let state = move || {
        if let Some(error) = error.get() {
            return view! {
                <p class="tv-splash-error" role="alert">
                    <IconView icon=Icon::Error />
                    <span dir="auto">{error}</span>
                </p>
                {on_retry
                    .map(|on_retry| {
                        view! { <Button label=text(|w: &Words| w.retry) on_press=on_retry /> }
                    })}
            }
            .into_any();
        }
        view! { <Progress label=text(|w: &Words| w.loading) value=progress /> }.into_any()
    };
    view! {
        <div class="tv-splash">
            <div class="tv-splash-middle">
                <span class="tv-splash-logo">{logo.map(|logo| logo.run())}</span>
                <h1 dir="auto">{move || name.get()}</h1>
                {state}
            </div>
            {move || note.get().map(|note| view! { <p class="tv-splash-note" dir="auto">{note}</p> })}
        </div>
    }
    .into_any()
}

/// Alt alta ayarların kartı. Seçim hemen uygulanır, “Kaydet” düğmesi yoktur.\
/// The card of settings one below the other. A choice is applied at once and there is no save
/// button.
#[component]
pub fn SettingsCard(
    /// `SettingRow` satırları.\
    /// `SettingRow` rows.
    children: Children,
) -> impl IntoView {
    view! { <div class="tv-card tv-settings">{children()}</div> }
}

/// Bir ayar: başta adı ve açıklaması, sonda seçimi.\
/// One setting: its name and explanation at the start and its choice at the end.
#[component]
pub fn SettingRow(
    /// Adı.\
    /// Its name.
    #[prop(into)]
    label: Signal<String>,
    /// Kısa açıklaması.\
    /// Its short explanation.
    #[prop(optional, into)]
    help: MaybeProp<String>,
    /// Seçimi.\
    /// Its choice.
    children: Children,
) -> impl IntoView {
    view! {
        <div class="tv-setting">
            <div class="tv-setting-text">
                <span dir="auto">{move || label.get()}</span>
                {move || help.get().map(|help| view! { <small dir="auto">{help}</small> })}
            </div>
            {children()}
        </div>
    }
}

/// Uygulamanın logosu, adı, sürümü ve kullandıklarının lisansları.\
/// The logo, name and version of the app and the licenses of what it uses.
#[component]
pub fn AboutCard(
    /// Uygulamanın adı.\
    /// The name of the app.
    #[prop(into)]
    name: Signal<String>,
    /// Sürümü.\
    /// Its version.
    #[prop(into)]
    version: String,
    /// Logo.\
    /// The logo.
    #[prop(optional, into)]
    logo: Option<ViewFn>,
    /// Telif satırı.\
    /// The copyright line.
    #[prop(optional, into)]
    copyright: MaybeProp<String>,
    /// Lisansların adı ve metni.\
    /// The names and texts of the licenses.
    #[prop(optional)]
    licenses: Vec<(String, String)>,
) -> impl IntoView {
    let locale = use_locale();
    let version = move || {
        let locale = locale.get();
        let text = Words::of(&locale).version;
        turevia_locale::fill(text, &locale, &[("version", version.as_str().into())])
    };
    let license = |(name, body): (String, String)| {
        view! {
            <crate::Collapse label=Signal::stored(name)>
                <pre class="tv-license" dir="auto">{body}</pre>
            </crate::Collapse>
        }
    };
    let titled = !licenses.is_empty();
    view! {
        <div class="tv-card tv-about">
            <div class="tv-about-head">
                <span class="tv-splash-logo">{logo.map(|logo| logo.run())}</span>
                <div>
                    <h2 dir="auto">{move || name.get()}</h2>
                    <p dir="auto">{version}</p>
                    {move || copyright.get().map(|line| view! { <p dir="auto">{line}</p> })}
                </div>
            </div>
            {titled.then(|| view! { <h3>{text(|w: &Words| w.licenses)}</h3> })}
            {licenses.into_iter().map(license).collect_view()}
        </div>
    }
    .into_any()
}

/// Tanıtım sayfasının zeminindeki çizgi sayısı.\
/// The number of lines on the ground of the welcome page.
const WAVES: u8 = 26;

/// Zemindeki çizginin bir noktası; zemin 1440 birim genişliktedir.\
/// A point of a line on the ground; the ground is 1440 units wide.
fn wave(line: u8, step: u8) -> (f32, f32) {
    let (line, x) = (f32::from(line), f32::from(step) * 60.0);
    let swell = (x / 210.0 + line * 0.09).sin() * (80.0 - line * 2.0);
    let ripple = (x / 95.0 - line * 0.17).sin() * 14.0;
    (x, 330.0 + line * 17.0 + swell + ripple)
}

/// Zemindeki dalgalı çizgiler.\
/// The wavy lines of the ground.
fn waves() -> String {
    let mut path = String::new();
    for line in 0..WAVES {
        let (x, y) = wave(line, 0);
        path.push_str(&format!("M{x:.0} {y:.0}"));
        for step in 1..=25 {
            // Eğri noktaların ortasından geçer, köşe kalmaz.
            // The curve passes midway between the points, so no corner is left.
            let ((x, y), (next, below)) = (wave(line, step), wave(line, step + 1));
            let (x2, y2) = (f32::midpoint(x, next), f32::midpoint(y, below));
            path.push_str(&format!("Q{x:.0} {y:.0} {x2:.0} {y2:.0}"));
        }
    }
    path
}

/// Çizgilerin üstüne serpilen ışık noktaları.\
/// The points of light scattered on the lines.
fn lights() -> String {
    // Çarpanlar noktaları düzensiz görünecek kadar dağıtır.
    // The factors scatter the points enough to look irregular.
    let place = |at: u8| {
        let (x, y) = wave(at * 7 % WAVES, at * 3 % 25);
        format!("M{x:.0} {y:.0}h0")
    };
    (0..32).map(place).collect()
}

/// Tanıtımın arkasında dönen sessiz video. Dosyaları uygulama kendi adresinden sunar.\
/// The silent video that repeats behind the introduction. The app serves the files itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Film {
    /// MP4 dosyasının adresi. Sunucu dosyanın parçasını isteyen `Range` başlığını yanıtlar;
    /// yanıtlamazsa Safari videoyu oynatmaz.\
    /// The address of the MP4 file. The server answers the `Range` header that asks for a part of
    /// the file; Safari does not play the video otherwise.
    pub video: String,
    /// Videonun ilk karesi. Video inene kadar, kapatılınca ve az hareket isteyen kullanıcıda
    /// görünür.\
    /// The first frame of the video. It is seen until the video arrives, when it is turned off and
    /// for a user who asked for less motion.
    pub picture: String,
}

/// Video ve altındaki ilk karesi. Az hareket isteyen kullanıcıda video hiç indirilmez.\
/// The video and its first frame below it. The video is not downloaded for a user who asked for
/// less motion.
#[component]
fn FilmView(film: Film, running: Signal<bool>) -> impl IntoView {
    let video = StoredValue::new(film.video);
    // Ses kapalı değilse tarayıcı videoyu kendiliğinden başlatmaz.
    // Unless the sound is off the browser does not start the video on its own.
    let running = move || {
        running.get().then(|| {
            view! {
                <video
                    autoplay
                    muted
                    prop:muted=true
                    loop
                    playsinline
                    tabindex="-1"
                    src=video.get_value()
                ></video>
            }
        })
    };
    view! {
        <div class="tv-film" aria-hidden="true">
            <img src=film.picture alt="" />
            {running}
        </div>
    }
}

/// Ürünün tanıtım sayfası: üstte bağlantılar, başta büyük başlık ve düğmeler, yanda örnek. İlk
/// ekranın zemini her görünümde koyudur.\
/// The welcome page of the product: links on top, a large heading and buttons at the start and a
/// sample beside them. The ground of the first screen is dark in every look.
#[component]
pub fn WelcomeScreen(
    /// Uygulamanın adı.\
    /// The name of the app.
    #[prop(into)]
    name: Signal<String>,
    /// Adın önünde duran logo.\
    /// The logo in front of the name.
    #[prop(optional, into)]
    logo: Option<ViewFn>,
    /// Sayfadaki bölümlerin adresi ve adı.\
    /// The addresses and names of the parts of the page.
    #[prop(optional, into)]
    links: Signal<Vec<(String, String)>>,
    /// Üst çubuğun sonundaki düğmeler.\
    /// The buttons at the end of the top bar.
    #[prop(optional, into)]
    tools: Option<ViewFn>,
    /// Büyük başlık.\
    /// The large heading.
    #[prop(into)]
    title: Signal<String>,
    /// Başlığın altındaki bir iki cümle.\
    /// One or two sentences below the heading.
    #[prop(into)]
    detail: Signal<String>,
    /// Cümlelerin altındaki düğmeler.\
    /// The buttons below the sentences.
    #[prop(into)]
    actions: ViewFn,
    /// Yandaki kartta duran örnek.\
    /// The sample in the card beside them.
    #[prop(optional, into)]
    sample: Option<ViewFn>,
    /// İlk ekranın arkasında dönen sessiz video. Verilmezse dalga çizgileri durur.\
    /// The silent video that repeats behind the first screen. Without it there are wave lines.
    #[prop(optional, into)]
    film: Option<Film>,
    /// İlk ekranın altındaki bölümler.\
    /// The parts below the first screen.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let menu = text(|w: &Words| w.menu);
    let link = |(href, label): (String, String)| view! { <a href=href dir="auto">{label}</a> };
    let playing = RwSignal::new(true);
    // Kullanıcının hareket isteği ancak tarayıcıda bilinir; video sayfa açıldıktan sonra konur.
    // Whether the user wants motion is known only in the browser; the video is put after the page
    // has opened.
    let moving = RwSignal::new(false);
    let has_film = film.is_some();
    Effect::new(move |_| {
        let less = window().match_media("(prefers-reduced-motion: reduce)");
        let less = less.ok().flatten().is_some_and(|less| less.matches());
        moving.set(has_film && !less);
    });
    let switch = move || {
        moving.get().then(|| {
            view! {
                <div class="tv-film-switch">
                    <Checkbox
                        label=text(|w: &Words| w.background_video)
                        checked=playing
                        on_change=move |on| playing.set(on)
                        switch=true
                    />
                </div>
            }
        })
    };
    let behind = match film {
        Some(film) => view! { <FilmView film running=Signal::derive(move || moving.get() && playing.get()) /> }.into_any(),
        None => view! {
            <svg
                class="tv-waves"
                viewBox="0 0 1440 700"
                preserveAspectRatio="xMidYMax slice"
                aria-hidden="true"
            >
                <path d=waves() />
                <path class="tv-lights" d=lights() />
            </svg>
        }
        .into_any(),
    };
    view! {
        <div class="tv-welcome">
            <div class="tv-welcome-first" data-look="dark">
                {behind}
                <header class="tv-welcome-bar">
                    <span class="tv-brand">
                        {logo.map(|logo| logo.run())} <span dir="auto">{move || name.get()}</span>
                    </span>
                    <nav aria-label=move || menu.get()>
                        {move || links.get().into_iter().map(link).collect_view()}
                    </nav>
                    <div class="tv-tools">{tools.map(|tools| tools.run())}</div>
                </header>
                <main class="tv-welcome-middle">
                    <div>
                        <h1 dir="auto">{move || title.get()}</h1>
                        <p dir="auto">{move || detail.get()}</p>
                        <div class="tv-welcome-actions">{actions.run()}</div>
                    </div>
                    {sample.map(|sample| view! { <div class="tv-welcome-sample">{sample.run()}</div> })}
                </main>
                {switch}
            </div>
            {children.map(|children| view! { <div class="tv-welcome-rest">{children()}</div> })}
        </div>
    }
    .into_any()
}

/// Düğme görünümlü bağlantı.\
/// A link that looks like a button.
#[component]
pub fn ButtonLink(
    /// Yazısı.\
    /// Its text.
    #[prop(into)]
    label: Signal<String>,
    /// Gidilecek adres.\
    /// The address to go to.
    #[prop(into)]
    href: Signal<String>,
    /// Türü.\
    /// Its kind.
    #[prop(optional)]
    kind: ButtonKind,
) -> impl IntoView {
    view! {
        <a class=format!("tv-button tv-{}", kind.id()) href=move || href.get()>
            <span dir="auto">{move || label.get()}</span>
        </a>
    }
}
