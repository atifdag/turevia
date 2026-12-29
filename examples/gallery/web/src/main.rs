//! Örnek uygulamanın web sürümü. `ssr` özelliğiyle derlenince, verilen seçimlerin ve
//! tarayıcının dil listesinin sayfasını yazar.
//! The web version of the example app. Built with the `ssr` feature, it writes the page for the
//! given choices and the browser's language list.

use gallery_common::{Choices, GalleryTexts, LANGUAGES, PEOPLE, looks, themes};
use leptos::prelude::*;
use turevia::fonts;
use turevia::locale::fill;
use turevia::messages::Words;
use turevia::theme::{ButtonKind, Icon, Theme};
use turevia::web::{
    Button, Card, Glass, IconButton, IconView, ScrollArea, Segments, Separator, ThemeRoot, style,
    text, use_locale,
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
