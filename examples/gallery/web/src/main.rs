//! Örnek uygulamanın web sürümü. `ssr` özelliğiyle derlenince, verilen seçimlerin ve
//! tarayıcının dil listesinin sayfasını yazar.
//! The web version of the example app. Built with the `ssr` feature, it writes the page for the
//! given choices and the browser's language list.

mod app;
mod board;
mod charts;
mod crm;
mod data;
mod documents;
mod frame;
mod loads;
mod office;
mod outside;
mod parts;
mod prices;
mod profile;
mod sample;
mod tasks;
mod work;

use gallery_common::Choices;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsValue;
use turevia::fonts;
use turevia::theme::Theme;
use turevia::web::{ThemeRoot, style};

use crate::app::{App, Page};

const STYLE: &str = "
:where(.stack) :where(h2, h3) { margin: 0; font-weight: 600; font-size: 1rem; }
.plain { margin: 0; }
.target { display: grid; place-items: center; min-block-size: 10rem; border: 1px dashed var(--tv-control); border-radius: var(--tv-panel-radius); }
.link { padding: .25rem; border: 0; background: none; color: inherit; font: inherit; text-decoration: underline; text-underline-offset: .2em; cursor: pointer; }
@media (pointer: coarse) { .link { min-block-size: var(--tv-touch); } }
.sides { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 18rem), 1fr)); gap: calc(var(--tv-gap) * 3); align-items: start; }
.tiles { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 19rem), 1fr)); gap: calc(var(--tv-gap) * 2); }
.wide { grid-template-columns: repeat(auto-fit, minmax(min(100%, 26rem), 1fr)); }
.stack { display: grid; gap: calc(var(--tv-gap) * 2); }
.stack { grid-template-columns: minmax(0, 1fr); }
.row { display: flex; flex-wrap: wrap; align-items: center; gap: var(--tv-gap); }
.muted { margin: 0; color: var(--tv-muted); }
.work-bar { display: flex; flex-wrap: wrap; align-items: center; justify-content: flex-end; gap: calc(var(--tv-gap) * 1.5); }
.work-bar > .tv-muted { margin-inline-end: auto; }
.work-bar > .tv-box { flex: 0 1 16rem; min-inline-size: 0; }
.work-bar > .tv-segments + .tv-faces { margin-inline-start: auto; }
.work-more { margin-block-start: calc(var(--tv-gap) * 3); padding-block-start: calc(var(--tv-gap) * 2); border-block-start: 1px solid var(--tv-line); }
.work-write { display: flex; flex-wrap: wrap; align-items: center; gap: var(--tv-gap); }
.work-write > :first-child { flex: 1 1 14rem; min-inline-size: 0; }
.profile { display: flex; flex-wrap: wrap; align-items: flex-start; gap: calc(var(--tv-gap) * 2); }
.profile > :first-child { flex: 1 1 17rem; min-inline-size: 0; }
.profile > :last-child { flex: 2.5 1 26rem; min-inline-size: 0; }
.profile-head { overflow: hidden; padding: 0; }
.profile-cover { display: block; inline-size: 100%; block-size: clamp(8rem, 24vw, 15rem); object-fit: cover; }
.profile-who { display: flex; flex-wrap: wrap; align-items: center; gap: calc(var(--tv-gap) * 2) calc(var(--tv-gap) * 3); padding: calc(var(--tv-gap) * 2) calc(var(--tv-gap) * 3); }
.profile-who > .tv-avatar { align-self: flex-start; inline-size: 7rem; block-size: 7rem; margin-block-start: -4.5rem; box-shadow: 0 0 0 4px var(--tv-surface); }
.profile-name { flex: 1 1 14rem; min-inline-size: 0; }
.profile-name h2 { margin: 0; font-size: 1.375rem; font-weight: 600; }
.profile-counts { display: flex; flex-wrap: wrap; gap: calc(var(--tv-gap) * 3); margin: 0; text-align: center; }
.profile-counts > div { display: flex; flex-direction: column-reverse; }
.profile-counts dt, .facts dt { color: var(--tv-muted); font-size: var(--tv-small-text); }
.profile-counts dd { margin: 0; font-size: 1.25rem; font-weight: 600; font-variant-numeric: tabular-nums; }
.facts { display: grid; gap: calc(var(--tv-gap) * 1.5); margin: 0; }
.facts dd { margin: 0; overflow-wrap: anywhere; }
.facts a { color: var(--tv-accent); }
.post-picture { display: block; inline-size: 100%; aspect-ratio: 30 / 13; border-radius: var(--tv-control-radius); object-fit: cover; }
.post-comments { display: grid; gap: calc(var(--tv-gap) * 2); margin: 0; padding: calc(var(--tv-gap) * 2) 0 0; border-block-start: 1px solid var(--tv-line); list-style: none; }
.post-comments li { display: flex; gap: calc(var(--tv-gap) * 1.5); }
.post-comments li > div { min-inline-size: 0; }
.post-answer { margin-inline-start: calc(2rem + var(--tv-gap) * 1.5); }
.people { inline-size: 100%; border-collapse: collapse; white-space: nowrap; }
.people td { padding: var(--tv-gap); }
.people td:last-child { text-align: end; }
";

fn main() {
    console_error_panic_hook::set_once();
    #[cfg(feature = "ssr")]
    {
        let query = std::env::args().nth(1).unwrap_or_default();
        let choices = Choices::read(
            &query,
            turevia::locale::Locale::choose(&std::env::args().nth(2).unwrap_or_default()),
        );
        println!(
            "{}",
            Owner::new()
                .with(|| view! { <Gallery first=(Page::read(&query), choices) /> }.to_html())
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
fn from_address() -> (Page, Choices) {
    let query = window().location().search().unwrap_or_default();
    let query = query.trim_start_matches('?');
    let choices = Choices::read(query, turevia::web::browser_locale());
    (Page::read(query), choices)
}

fn to_address(page: Page, choices: &Choices, is_new: bool) {
    if let Ok(history) = window().history() {
        let (state, address) = (JsValue::NULL, page.address(choices));
        // Yeni sayfa geçmişe eklenir, değişen seçim eklenmez.
        // A new page is added to the history, a changed choice is not.
        let _ = if is_new {
            history.push_state_with_url(&state, "", Some(&address))
        } else {
            history.replace_state_with_url(&state, "", Some(&address))
        };
    }
}

#[component]
fn Gallery(first: (Page, Choices)) -> impl IntoView {
    let (page, choices) = (RwSignal::new(first.0), RwSignal::new(first.1));
    let change = Callback::new(move |now: Choices| {
        choices.set(now);
        to_address(page.get_untracked(), &now, false);
    });
    let go = Callback::new(move |next: Page| {
        page.set(next);
        to_address(next, &choices.get_untracked(), true);
        window().scroll_to_with_x_and_y(0.0, 0.0);
    });
    // Tarayıcının geri düğmesi önceki sayfayı açar.
    // The back button of the browser opens the previous page.
    Effect::new(move |_| {
        #[cfg(any(feature = "csr", feature = "hydrate"))]
        let _ = window_event_listener(leptos::ev::popstate, move |_| page.set(from_address().0));
        // Testler sayfanın tuşlara hazır olduğunu buradan anlar.
        // The tests learn from here that the page is ready for keys.
        if let Some(html) = document().document_element() {
            let _ = html.set_attribute("data-ready", "");
        }
    });

    view! {
        <style inner_html=fonts::css(&fonts::ALL, "fonts") + &style(&Theme::ALL) + STYLE></style>
        <ThemeRoot
            theme=Signal::derive(move || choices.get().theme)
            look=Signal::derive(move || choices.get().look)
            locale=Signal::derive(move || choices.get().locale)
        >
            <App page choices change go />
        </ThemeRoot>
    }
}
