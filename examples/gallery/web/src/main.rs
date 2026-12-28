//! Örnek uygulamanın web sürümü. `ssr` özelliğiyle derlenince, verilen seçimlerin ve
//! tarayıcının dil listesinin sayfasını yazar.

use gallery_common::{Choices, LANGUAGES, PEOPLE, Texts};
use leptos::prelude::*;
use turevia::fonts;
use turevia::theme::{ButtonKind, Icon, Look, Theme};
use turevia::web::{
    Button, Card, Glass, IconButton, IconView, ScrollArea, Segments, Separator, ThemeRoot, style,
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
    let text = move |pick: fn(&Texts) -> &'static str| {
        Signal::derive(move || pick(choices.get().texts()).to_owned())
    };
    let languages = LANGUAGES
        .map(|(locale, name)| (locale, name.to_owned()))
        .to_vec();
    let themes = Signal::derive(move || {
        let names = choices.get().texts().themes;
        Theme::ALL
            .into_iter()
            .zip(names.map(str::to_owned))
            .collect::<Vec<_>>()
    });
    let looks = Signal::derive(move || {
        let names = choices.get().texts().looks;
        Look::ALL
            .into_iter()
            .zip(names.map(str::to_owned))
            .collect::<Vec<_>>()
    });

    view! {
        <style inner_html=fonts::css(&fonts::ALL, "fonts") + &style(&Theme::ALL) + STYLE></style>
        <ThemeRoot
            theme=Signal::derive(move || choices.get().theme)
            look=Signal::derive(move || choices.get().look)
            locale=Signal::derive(move || choices.get().locale)
        >
            <div class="bar">
                <Glass>
                    <h1>{text(|t| t.title)}</h1>
                </Glass>
            </div>
            <main>
                <Card>
                    <div class="stack">
                        <Segments
                            name="language"
                            label=text(|t| t.language)
                            options=languages
                            selected=Signal::derive(move || choices.get().locale)
                            on_select=move |locale| change(&|c| c.locale = locale)
                        />
                        <Segments
                            name="theme"
                            label=text(|t| t.theme)
                            options=themes
                            selected=Signal::derive(move || choices.get().theme)
                            on_select=move |theme| change(&|c| c.theme = theme)
                        />
                        <Segments
                            name="look"
                            label=text(|t| t.look)
                            options=looks
                            selected=Signal::derive(move || choices.get().look)
                            on_select=move |look| change(&|c| c.look = look)
                        />
                    </div>
                </Card>
                <Buttons choices />
                <Card>
                    <div class="stack">
                        <h2>{text(|t| t.icons)}</h2>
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
                        <h2>{text(|t| t.people)}</h2>
                        <ScrollArea label=text(|t| t.people)>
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
                        <p class="muted">{text(|t| t.about)}</p>
                    </div>
                </Card>
            </main>
        </ThemeRoot>
    }
}

#[component]
fn Buttons(choices: RwSignal<Choices>) -> impl IntoView {
    let count = RwSignal::new(0);
    let busy = RwSignal::new(false);
    let press = move || count.update(|count| *count += 1);
    let text = move |pick: fn(&Texts) -> &'static str| {
        Signal::derive(move || pick(choices.get().texts()).to_owned())
    };
    view! {
        <Card>
            <div class="stack">
                <h2>{text(|t| t.buttons)}</h2>
                <div class="row">
                    <Button
                        label=text(|t| t.save)
                        kind=ButtonKind::Primary
                        icon=Icon::Save
                        busy
                        on_press=press
                    />
                    <Button label=text(|t| t.cancel) on_press=press />
                    <Button
                        label=text(|t| t.details)
                        kind=ButtonKind::Quiet
                        tip=text(|t| t.details_tip)
                        on_press=press
                    />
                    <Button
                        label=text(|t| t.delete)
                        kind=ButtonKind::Danger
                        icon=Icon::Delete
                        on_press=press
                    />
                    <Button label=text(|t| t.disabled) disabled=true on_press=press />
                    <IconButton
                        icon=Icon::Refresh
                        label=text(|t| t.wait)
                        on_press=move || busy.update(|busy| *busy = !*busy)
                    />
                </div>
                <p class="muted" id="count">
                    {text(|t| t.pressed)} ": " {count}
                </p>
            </div>
        </Card>
    }
}
