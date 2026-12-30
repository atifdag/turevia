//! Uygulamanın dışındaki sayfalar: tanıtım, giriş, kayıt, parola yenileme ve açılış ekranı.
//! The pages outside the app: welcome, signing in, signing up, resetting the password and the
//! splash screen.

use std::time::Duration;

use gallery_common::{Choices, GalleryTexts, charts};
use leptos::prelude::*;
use turevia::messages::Words;
use turevia::theme::{ButtonKind, Icon};
use turevia::web::{
    Button, ButtonLink, ChartView, EntryScreen, Film, ResetForm, SignInForm, SignUpForm,
    SplashScreen, WelcomeScreen, text, use_locale,
};

use crate::app::{Change, ChoiceButtons, Page, logo};

/// Adrese göre dışarıdaki sayfa. Gönderilen hiçbir bilgi bir yere gitmez.
/// The outside page of the address. Nothing that is sent goes anywhere.
#[component]
pub fn Outside(
    page: RwSignal<Page>,
    choices: RwSignal<Choices>,
    change: Change,
    go: Callback<Page>,
) -> impl IntoView {
    let locale = use_locale();
    let name = text(|t: &GalleryTexts| t.title);
    let to = move |page: Page| page.address(&choices.get_untracked());
    // Sunucuya sorma süresi taklit edilir.
    // The time of asking the server is imitated.
    let busy = RwSignal::new(false);
    let later = move |work: Box<dyn FnOnce()>| {
        busy.set(true);
        set_timeout(
            move || {
                busy.set(false);
                work();
            },
            Duration::from_millis(600),
        );
    };
    let enter = move || later(Box::new(move || go.run(Page::Overview)));
    let sent = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);
    let forms = move |inside: AnyView| {
        view! {
            <EntryScreen
                name
                logo
                tools=move || view! { <ChoiceButtons choices change /> }
                title=text(|t: &GalleryTexts| t.slogan)
                detail=text(|t: &GalleryTexts| t.slogan_detail)
            >
                {inside}
            </EntryScreen>
        }
        .into_any()
    };
    let sample = move || {
        let own = Memo::new(move |_| charts(&locale.get())[0].clone());
        view! {
            <h2>{move || own.get().0}</h2>
            <ChartView
                label=Signal::derive(move || own.get().0.to_owned())
                chart=Signal::derive(move || own.get().1)
            />
        }
    };
    move || {
        match page.get() {
        Page::SignIn => forms(
            view! {
                <SignInForm
                    busy
                    error
                    reset=to(Page::Reset)
                    sign_up=to(Page::SignUp)
                    on_submit=move |typed: turevia::web::SignIn| {
                        error.set(None);
                        if typed.password == "yanlış" {
                            later(
                                Box::new(move || {
                                    let locale = locale.get_untracked();
                                    let text = GalleryTexts::of(&locale).sign_in_failed;
                                    error.set(Some(text.to_owned()));
                                }),
                            );
                        } else {
                            enter();
                        }
                    }
                >
                    <Button
                        label=text(|t: &GalleryTexts| t.company_account)
                        icon=Icon::User
                        on_press=enter
                    />
                </SignInForm>
            }
            .into_any(),
        ),
        Page::SignUp => forms(
            view! {
                <SignUpForm
                    busy
                    detail=text(|t: &GalleryTexts| t.free_days)
                    sign_in=to(Page::SignIn)
                    terms=to(Page::Welcome)
                    privacy=to(Page::Welcome)
                    on_submit=move |_| enter()
                />
            }
            .into_any(),
        ),
        Page::Reset => forms(
            view! {
                <ResetForm
                    busy
                    sent
                    sign_in=to(Page::SignIn)
                    on_submit=move |_: String| later(Box::new(move || sent.set(true)))
                />
            }
            .into_any(),
        ),
        Page::Splash => view! { <Splash go /> }.into_any(),
        _ => view! {
            <WelcomeScreen
                name
                logo
                links=Signal::derive(move || {
                    let texts = GalleryTexts::of(&locale.get());
                    let open = Page::Overview.address(&choices.get());
                    vec![("#features".to_owned(), texts.features.to_owned()), (open, texts.demo.to_owned())]
                })
                tools=move || {
                    view! {
                        <ChoiceButtons choices change />
                        <ButtonLink
                            label=text(|w: &Words| w.sign_in)
                            href=to(Page::SignIn)
                            kind=ButtonKind::Quiet
                        />
                    }
                }
                title=text(|t: &GalleryTexts| t.slogan)
                detail=text(|t: &GalleryTexts| t.slogan_detail)
                actions=move || {
                    view! {
                        <ButtonLink
                            label=text(|t: &GalleryTexts| t.try_free)
                            href=to(Page::SignUp)
                            kind=ButtonKind::Primary
                        />
                        <ButtonLink label=text(|w: &Words| w.sign_in) href=to(Page::SignIn) />
                    }
                }
                sample
                film=Film { video: "film/waves.mp4".to_owned(), picture: "film/waves.jpg".to_owned() }
            >
                <section id="features" class="tiles">
                    {[
                        (Icon::Edit, (|t| t.feature_form) as fn(&GalleryTexts) -> &'static str),
                        (Icon::Table, |t| t.feature_data),
                        (Icon::Palette, |t| t.feature_look),
                    ]
                        .map(|(icon, pick)| {
                            view! {
                                <turevia::web::Card>
                                    <div class="stack">
                                        <turevia::web::IconView icon />
                                        <p class="plain">{text(pick)}</p>
                                    </div>
                                </turevia::web::Card>
                            }
                        })
                        .collect_view()}
                </section>
            </WelcomeScreen>
        }
        .into_any(),
    }
    }
}

/// Dolup uygulamayı açan, ilk seferinde bağlantısı kopan açılış ekranı.
/// A splash screen that fills up and opens the app and loses its connection the first time.
#[component]
fn Splash(go: Callback<Page>) -> impl IntoView {
    let locale = use_locale();
    let progress = RwSignal::new(0_u8);
    let failed = RwSignal::new(false);
    let tried = StoredValue::new(false);
    let timer = StoredValue::new_local(None::<IntervalHandle>);
    Effect::new(move |_| {
        let step = move || {
            if failed.get_untracked() {
                return;
            }
            progress.update(|progress| *progress = (*progress + 5).min(100));
            if progress.get_untracked() == 60 && !tried.get_value() {
                failed.set(true);
            }
            if progress.get_untracked() == 100 {
                go.run(Page::Overview);
            }
        };
        timer.set_value(set_interval_with_handle(step, Duration::from_millis(100)).ok());
        on_cleanup(move || {
            if let Some(timer) = timer.try_get_value().flatten() {
                timer.clear();
            }
        });
    });
    view! {
        <SplashScreen
            name=text(|t: &GalleryTexts| t.title)
            logo
            progress=Signal::derive(move || Some(progress.get()))
            error=Signal::derive(move || {
                let text = GalleryTexts::of(&locale.get()).splash_failed;
                failed.get().then(|| text.to_owned())
            })
            on_retry=move || {
                tried.set_value(true);
                failed.set(false);
            }
            note=concat!("v", env!("CARGO_PKG_VERSION"))
        />
    }
}
