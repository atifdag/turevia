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
mod flows;
mod frame;
mod help;
mod loads;
mod office;
mod outside;
mod parts;
mod prices;
mod profile;
mod quote;
mod rules;
mod sample;
mod steps;
mod tasks;
mod work;

use gallery_common::Choices;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsValue;
use turevia::fonts;
use turevia::theme::{Theme, output::picture};
use turevia::web::{ThemeRoot, style, use_store};

use crate::app::{App, Page};

const STYLE: &str = "
:where(.stack) :where(h2, h3) { margin: 0; font-weight: 600; font-size: 1rem; }
:where(.tv-card) :where(h2, h3) { color: var(--tv-accent); }
.plain { margin: 0; }
.help-step { justify-items: start; }
.help-step > .tv-icon { color: var(--tv-accent); }
.help-more { justify-content: space-between; }
.help-more :where(h2, p) { margin: 0; font-size: 1rem; }
.quote-line { display: grid; grid-template-columns: minmax(0, 1fr) minmax(7rem, auto) auto; align-items: start; gap: var(--tv-gap) calc(var(--tv-gap) * 2); padding-block-end: calc(var(--tv-gap) * 2); border-block-end: 1px solid var(--tv-line); }
.quote-line > .tv-form { grid-template-columns: repeat(auto-fit, minmax(min(100%, 9rem), 1fr)); gap: calc(var(--tv-gap) * 2); }
.quote-line > output { min-block-size: var(--tv-field-size); display: grid; align-items: center; text-align: end; font-weight: 600; }
.quote-line > .tv-button { margin-block-start: calc((var(--tv-field-size) - var(--tv-button)) / 2); }
.quote-totals { justify-self: end; inline-size: min(100%, 22rem); }
@media (max-width: 40rem) { .quote-line { grid-template-columns: minmax(0, 1fr) auto; } .quote-line > .tv-form { grid-column: 1 / -1; } }
.target { display: grid; place-items: center; min-block-size: 10rem; border: 1px dashed var(--tv-control); border-radius: var(--tv-panel-radius); }
.link { padding: .25rem; border: 0; background: none; color: inherit; font: inherit; text-decoration: underline; text-underline-offset: .2em; cursor: pointer; }
@media (pointer: coarse) { .link { min-block-size: var(--tv-touch); } }
.sides { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 18rem), 1fr)); gap: calc(var(--tv-gap) * 3); align-items: start; }
.tiles { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 19rem), 1fr)); gap: calc(var(--tv-gap) * 2); }
.wide { grid-template-columns: repeat(auto-fit, minmax(min(100%, 26rem), 1fr)); }
.stack { display: grid; gap: calc(var(--tv-gap) * 2); }
.stack { grid-template-columns: minmax(0, 1fr); }
.row { display: flex; flex-wrap: wrap; align-items: center; gap: var(--tv-gap); }
.client-workspace > .tv-tab-set > .tv-tab-panel > .stack:not(:has(> .tiles)) {
    overflow: clip;
    border: 1px solid var(--tv-line);
    border-radius: var(--tv-panel-radius);
    background: var(--tv-surface);
}
.customer-sections .tv-tabs { padding: var(--tv-gap) calc(var(--tv-gap) * 2); border-block-end: 1px solid var(--tv-line); }
.customer-sections .tv-tab-panel {
    padding: 0;
    container-type: inline-size;
}
.customer-sections .tv-table-bar > .tv-primary {
    min-block-size: max(var(--tv-button), var(--tv-field-size));
    padding-inline: calc(var(--tv-gap) * 2.5);
}
.customer-sections :is(.tv-filters, .tv-table-bar) > .tv-anchor {
    padding: 3px;
    border-radius: var(--tv-control-radius);
}
.customer-sections :is(.tv-filters, .tv-table-bar) > .tv-anchor > .tv-button {
    min-block-size: calc(var(--tv-field-size) - 6px);
    min-inline-size: calc(var(--tv-field-size) - 6px);
    border-radius: calc(var(--tv-control-radius) - 3px);
}
@media (pointer: coarse) {
    .customer-sections :is(.tv-filters, .tv-table-bar) > .tv-anchor > .tv-button {
        min-block-size: var(--tv-touch);
        min-inline-size: var(--tv-touch);
    }
}
@media screen and (not (forced-colors: active)) {
    .customer-sections :is(.tv-filters, .tv-table-bar) > .tv-anchor {
        background: color-mix(in srgb, var(--tv-accent) 8%, var(--tv-surface));
    }
    .customer-sections :is(.tv-filters, .tv-table-bar) > .tv-anchor > .tv-button {
        --ground: transparent;
        color: color-mix(in srgb, var(--tv-accent) 72%, var(--tv-text));
        border-color: transparent;
    }
    .customer-sections :is(.tv-filters, .tv-table-bar) > .tv-anchor > .tv-button:is(:hover, :focus-visible, [aria-expanded=true]) {
        color: var(--tv-accent);
        background: var(--tv-surface);
        box-shadow: 0 1px 4px light-dark(rgb(0 0 0 / .13), rgb(0 0 0 / .32));
    }
    .customer-sections .tv-table-bar > .tv-primary:enabled {
        box-shadow: 0 1px 2px rgb(0 0 0 / .12),
                    0 4px 8px -2px color-mix(in srgb, var(--tv-accent) 32%, transparent);
    }
    .customer-sections .tv-table-bar > .tv-primary:active { box-shadow: none; }
}
.client-workspace :where(#customers, .customer-table, .client-orders) {
    gap: 0;
    min-inline-size: 0;
}
.client-workspace :where(#customers, .customer-table, .client-orders) > :is(.tv-filters, .tv-data) {
    border: 0;
    background: transparent;
    box-shadow: none;
}
.client-workspace :where(#customers, .customer-table, .client-orders) > .tv-filters {
    border-block-end: 1px solid var(--tv-line);
    gap: var(--tv-gap);
}
.client-workspace .tv-filters > .tv-box {
    flex: 1 1 14rem;
    max-inline-size: 37.5rem;
}
@container (min-width: 52rem) {
    .customer-sections :is(#customers, .customer-table) {
        grid-template-columns: minmax(0, 1fr) auto auto;
        align-items: center;
    }
    .customer-sections :is(#customers, .customer-table) > :is(.tv-filters, .tv-data) { display: contents; }
    .customer-sections .tv-filters > .tv-box {
        min-inline-size: 0;
        max-inline-size: none;
        margin-inline-start: calc(var(--tv-gap) * 2);
        margin-inline-end: calc(var(--tv-gap) * 1.5);
        margin-block: calc(var(--tv-gap) * 1.5);
    }
    .customer-sections .tv-table-bar {
        grid-area: 1 / 3;
        padding-inline-start: 0;
        gap: 0;
    }
    .customer-sections .tv-filters > .tv-anchor {
        border-start-end-radius: 0;
        border-end-end-radius: 0;
    }
    .customer-sections .tv-table-bar > .tv-anchor { border-radius: 0; }
    .customer-sections .tv-table-bar > .tv-anchor:not(:has(+ .tv-anchor)) {
        border-start-end-radius: var(--tv-control-radius);
        border-end-end-radius: var(--tv-control-radius);
    }
    .customer-sections .tv-table-bar > .tv-anchor::before {
        content: '';
        align-self: center;
        block-size: 1.25rem;
        inline-size: 1px;
        margin-inline: -3px 2px;
        background: color-mix(in srgb, var(--tv-accent) 22%, transparent);
    }
    .customer-sections .tv-table-picked { order: 1; }
    .customer-sections .tv-table-picked:has(span) { margin-inline-start: var(--tv-gap); }
    .customer-sections .tv-table-bar > .tv-primary { order: 2; margin-inline-start: calc(var(--tv-gap) * 1.5); }
    .customer-sections .tv-filter-tags {
        grid-column: 1 / -1;
        padding: 0 calc(var(--tv-gap) * 2) var(--tv-gap);
    }
    .customer-sections .tv-data > :not(.tv-table-bar) { grid-column: 1 / -1; }
}
.client-workspace .tv-table thead tr > * {
    background: var(--tv-field);
    color: var(--tv-text);
}
.muted { margin: 0; color: var(--tv-muted); }
.work-bar { display: flex; flex-wrap: wrap; align-items: center; justify-content: flex-end; gap: calc(var(--tv-gap) * 1.5); }
.work-bar > .tv-muted { margin-inline-end: auto; }
.work-bar > .tv-box { flex: 0 1 16rem; min-inline-size: 0; }
.work-bar > .tv-segments + .tv-faces { margin-inline-start: auto; }
.work-more { margin-block-start: calc(var(--tv-gap) * 3); padding-block-start: calc(var(--tv-gap) * 2); border-block-start: 1px solid var(--tv-line); }
.work-write { display: flex; flex-wrap: wrap; align-items: center; gap: var(--tv-gap); }
.work-write > :first-child { flex: 1 1 14rem; min-inline-size: 0; }
.flow-name { display: flex; flex: 1 1 14rem; flex-wrap: wrap; align-items: center; gap: var(--tv-gap) calc(var(--tv-gap) * 2); min-inline-size: 0; }
.flow-name h2 { margin: 0; font-size: 1.25rem; font-weight: 600; overflow-wrap: anywhere; }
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
    // Hata saklanır ve kodu ekranda görünür. Gerçek uygulama bekleyenleri sunucuya gönderir.
    // The error is kept and its code is seen on the screen. A real app sends the waiting ones to the
    // server.
    turevia::web::catch_crashes(|crash| {
        turevia_api::keep_report(&turevia::web::BrowserStore, "gallery web", crash)
    });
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
    // Adreste seçim yoksa son açılıştaki seçim gelir; adres her zaman önce gelir.
    // If there is no choice in the address, the one from the last time comes; the address always
    // comes first.
    let store = use_store();
    let kept = store.clone();
    Effect::new(move |_| {
        let query = window().location().search().unwrap_or_default();
        if !["lang=", "theme=", "look="]
            .iter()
            .any(|key| query.contains(key))
        {
            choices.update(|now| *now = now.kept(&*kept));
        }
    });
    let change = Callback::new(move |now: Choices| {
        now.keep(&choices.get_untracked(), &*store);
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
        <style inner_html=fonts::css(&fonts::ALL, "fonts") + &style(&Theme::ALL)
            + &picture(&Theme::SPRING, "pictures/spring.webp") + STYLE></style>
        <ThemeRoot
            theme=Signal::derive(move || choices.get().theme)
            look=Signal::derive(move || choices.get().look)
            locale=Signal::derive(move || choices.get().locale)
        >
            <App page choices change go />
        </ThemeRoot>
    }
}
