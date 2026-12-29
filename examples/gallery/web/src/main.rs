//! Örnek uygulamanın web sürümü. `ssr` özelliğiyle derlenince, verilen seçimlerin ve
//! tarayıcının dil listesinin sayfasını yazar.
//! The web version of the example app. Built with the `ssr` feature, it writes the page for the
//! given choices and the browser's language list.

use std::time::Duration;

use gallery_common::{
    Choices, GalleryTexts, LANGUAGES, PEOPLE, STEPS, explain, field_help, field_label,
    field_options, looks, sample_form, summary, themes,
};
use leptos::prelude::*;
use turevia::fonts;
use turevia::form::{FileState, Form, Values, Widget};
use turevia::locale::fill;
use turevia::messages::Words;
use turevia::theme::{ButtonKind, Icon, Theme};
use turevia::web::{
    Button, Card, Details, FormField, FormStep, FormSteps, FormView, Glass, IconButton, IconView,
    ScrollArea, Segments, Separator, ThemeRoot, style, text, use_locale,
};

const STYLE: &str = "
.bar { position: sticky; top: 0; z-index: 1; }
.bar, main { padding: var(--tv-gap) calc(var(--tv-gap) * 2); }
h1, h2 { margin: 0; font-weight: 600; font-size: var(--tv-title); }
h2 { font-size: 1rem; }
main, .stack { display: grid; gap: calc(var(--tv-gap) * 2); }
.stack { grid-template-columns: minmax(0, 1fr); }
.row { display: flex; flex-wrap: wrap; align-items: center; gap: var(--tv-gap); }
.muted { margin: 0; color: var(--tv-muted); }
.people { inline-size: 100%; border-collapse: collapse; white-space: nowrap; }
.people td { padding: var(--tv-gap); }
.people td:last-child { text-align: end; }
";

fn main() {
    console_error_panic_hook::set_once();
    #[cfg(feature = "ssr")]
    {
        let choices = Choices::read(
            &std::env::args().nth(1).unwrap_or_default(),
            turevia::locale::Locale::choose(&std::env::args().nth(2).unwrap_or_default()),
        );
        println!(
            "{}",
            Owner::new().with(|| view! { <Gallery first=choices /> }.to_html())
        );
    }
    #[cfg(feature = "hydrate")]
    leptos::mount::hydrate_body(|| view! { <Gallery first=from_address() /> });
    #[cfg(feature = "csr")]
    leptos::mount::mount_to_body(|| view! { <Gallery first=from_address() /> });
}

/// Seçimler adreste durur; sunucu da tarayıcı da aynı yerden okur.
/// The choices live in the address; the server and the browser read them from the same place.
#[cfg(any(feature = "csr", feature = "hydrate"))]
fn from_address() -> Choices {
    let query = window().location().search().unwrap_or_default();
    Choices::read(
        query.trim_start_matches('?'),
        turevia::web::browser_locale(),
    )
}

fn to_address(choices: &Choices) {
    if let Ok(history) = window().history() {
        let address = format!("?{}", choices.write());
        let _ = history.replace_state_with_url(
            &leptos::wasm_bindgen::JsValue::NULL,
            "",
            Some(&address),
        );
    }
}

#[component]
fn Gallery(first: Choices) -> impl IntoView {
    let choices = RwSignal::new(first);
    let change = move |edit: &dyn Fn(&mut Choices)| {
        choices.update(|choices| edit(choices));
        to_address(&choices.get_untracked());
    };
    let languages = LANGUAGES
        .map(|(locale, name)| (locale, name.to_owned()))
        .to_vec();
    let themes = Signal::derive(move || themes(&choices.get().locale));
    let looks = Signal::derive(move || looks(&choices.get().locale));

    view! {
        <style inner_html=fonts::css(&fonts::ALL, "fonts") + &style(&Theme::ALL) + STYLE></style>
        <ThemeRoot
            theme=Signal::derive(move || choices.get().theme)
            look=Signal::derive(move || choices.get().look)
            locale=Signal::derive(move || choices.get().locale)
        >
            <div class="bar">
                <Glass>
                    <h1>{text(|t: &GalleryTexts| t.title)}</h1>
                </Glass>
            </div>
            <main>
                <Card>
                    <div class="stack">
                        <Segments
                            name="language"
                            label=text(|t: &Words| t.language)
                            options=languages
                            selected=Signal::derive(move || choices.get().locale)
                            on_select=move |locale| change(&|c| c.locale = locale)
                        />
                        <Segments
                            name="theme"
                            label=text(|t: &Words| t.theme)
                            options=themes
                            selected=Signal::derive(move || choices.get().theme)
                            on_select=move |theme| change(&|c| c.theme = theme)
                        />
                        <Segments
                            name="look"
                            label=text(|t: &Words| t.look)
                            options=looks
                            selected=Signal::derive(move || choices.get().look)
                            on_select=move |look| change(&|c| c.look = look)
                        />
                    </div>
                </Card>
                <Buttons />
                <SampleForm />
                <Card>
                    <div class="stack">
                        <h2>{text(|t: &GalleryTexts| t.icons)}</h2>
                        <div class="row">
                            {Icon::ALL
                                .iter()
                                .map(|icon| view! { <IconView icon=*icon /> })
                                .collect_view()}
                        </div>
                    </div>
                </Card>
                <Card>
                    <div class="stack">
                        <h2>{text(|t: &GalleryTexts| t.people)}</h2>
                        <ScrollArea label=text(|t: &GalleryTexts| t.people)>
                            <table class="people">
                                <tbody>
                                    {PEOPLE
                                        .map(|(name, amount)| {
                                            view! {
                                                <tr>
                                                    <td>
                                                        <bdi>{name}</bdi>
                                                    </td>
                                                    <td>
                                                        {move || choices.get().locale.numbers.format(amount, 2)}
                                                    </td>
                                                </tr>
                                            }
                                        })
                                        .collect_view()}
                                </tbody>
                            </table>
                        </ScrollArea>
                        <Separator />
                        <p class="muted">{text(|t: &GalleryTexts| t.about)}</p>
                    </div>
                </Card>
            </main>
        </ThemeRoot>
    }
}

#[component]
fn Buttons() -> impl IntoView {
    let count = RwSignal::new(0_i64);
    let busy = RwSignal::new(false);
    let press = move || count.update(|count| *count += 1);
    let locale = use_locale();
    view! {
        <Card>
            <div class="stack">
                <h2>{text(|t: &GalleryTexts| t.buttons)}</h2>
                <div class="row">
                    <Button
                        label=text(|t: &Words| t.save)
                        kind=ButtonKind::Primary
                        icon=Icon::Save
                        busy
                        on_press=press
                    />
                    <Button label=text(|t: &Words| t.cancel) on_press=press />
                    <Button
                        label=text(|t: &Words| t.details)
                        kind=ButtonKind::Quiet
                        tip=text(|t: &GalleryTexts| t.details_tip)
                        on_press=press
                    />
                    <Button
                        label=text(|t: &Words| t.delete)
                        kind=ButtonKind::Danger
                        icon=Icon::Delete
                        on_press=press
                    />
                    <Button label=text(|t: &GalleryTexts| t.disabled) disabled=true on_press=press />
                    <IconButton
                        icon=Icon::Refresh
                        label=text(|t: &GalleryTexts| t.wait)
                        on_press=move || busy.update(|busy| *busy = !*busy)
                    />
                </div>
                <p class="muted" id="count">
                    {move || {
                        let locale = locale.get();
                        let text = GalleryTexts::of(&locale).pressed;
                        fill(text, &locale, &[("count", count.get().into())])
                    }}
                </p>
            </div>
        </Card>
    }
}

/// Bütün alan türlerini gösteren üç adımlı form. Kaydetme ve dosya gönderme taklittir.
/// A form of three steps that shows every kind of field. Saving and sending files are imitated.
#[component]
fn SampleForm() -> impl IntoView {
    let locale = use_locale();
    let form = RwSignal::new(sample_form(locale.get_untracked()));
    let sent = RwSignal::new(None::<Values>);
    let steps = Signal::derive(move || {
        let texts = GalleryTexts::of(&locale.get());
        vec![
            texts.step_person.to_owned(),
            texts.step_work.to_owned(),
            texts.step_send.to_owned(),
        ]
    });
    let send = move |values| {
        set_timeout(
            move || {
                form.update(|form| form.finish(true));
                sent.set(Some(values));
            },
            Duration::from_millis(600),
        );
    };
    let last = move || form.with(Form::is_last_step);
    let rows = Signal::derive(move || {
        let locale = locale.get();
        sent.with(|sent| sent.as_ref().map(|values| summary(values, &locale)))
    });
    view! {
        <Card>
            <div class="stack" id="form">
                <h2>{text(|t: &GalleryTexts| t.form)}</h2>
                <FormView
                    id="job"
                    form
                    on_submit=send
                    explain=move |error| explain(error, &locale.get())
                >
                    <FormSteps names=steps />
                    {STEPS
                        .into_iter()
                        .enumerate()
                        .map(|(index, names)| {
                            view! {
                                <FormStep index>
                                    {names
                                        .iter()
                                        .map(|name| view! { <SampleField name form /> })
                                        .collect_view()}
                                </FormStep>
                            }
                        })
                        .collect_view()}
                    <div class="row">
                        <Button
                            label=text(|t: &Words| t.back)
                            disabled=Signal::derive(move || form.with(Form::step) == 0)
                            on_press=move || form.update(Form::back)
                        />
                        <Button
                            label=Signal::derive(move || {
                                let words = Words::of(&locale.get());
                                if last() { words.save } else { words.next }.to_owned()
                            })
                            kind=ButtonKind::Primary
                            busy=Signal::derive(move || form.with(Form::is_sending))
                            submit=true
                        />
                    </div>
                </FormView>
                <p class="muted" id="sent" role="status">
                    {move || rows.get().map(|_| GalleryTexts::of(&locale.get()).saved)}
                </p>
                {move || {
                    rows.get()
                        .map(|rows| {
                            view! {
                                <Separator />
                                <h2>{text(|t: &GalleryTexts| t.summary)}</h2>
                                <Details rows />
                            }
                        })
                }}
            </div>
        </Card>
    }
}

#[component]
fn SampleField(name: &'static str, form: RwSignal<Form>) -> impl IntoView {
    let locale = use_locale();
    let widget = match name {
        "contact" => Widget::Radios,
        "city" | "languages" => Widget::Search,
        "teams" => Widget::Transfer,
        "news" => Widget::Switch,
        _ => Widget::Auto,
    };
    let filled = match name {
        "name" => Some("name".to_owned()),
        "password" | "again" => Some("new-password".to_owned()),
        "birthday" => Some("bday".to_owned()),
        _ => None,
    };
    // İlk deneme yarıda kesilir; yeniden deneme düğmesi böyle görünür.
    // The first try stops halfway; this is how the retry button can be seen.
    let imitate = move |id: u64, end: FileState| {
        form.update(|form| form.set_file(name, id, FileState::Sending(40)));
        set_timeout(
            move || form.update(|form| form.set_file(name, id, end)),
            Duration::from_millis(800),
        );
    };
    view! {
        <FormField
            name
            label=Signal::derive(move || field_label(name, &locale.get()).to_owned())
            help=MaybeProp::derive(move || field_help(name, &locale.get()).map(str::to_owned))
            options=Signal::derive(move || field_options(name, &locale.get()))
            widget
            unit=(name == "level").then(|| "%".to_owned())
            autocomplete=filled
            on_file=move |(id, _)| imitate(id, FileState::Failed)
            on_retry=move |id| imitate(id, FileState::Done)
        />
    }
}
