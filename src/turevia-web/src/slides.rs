//! Yana kayan kartlar.
//! Cards that slide sideways.

use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use turevia_locale::fill;
use turevia_messages::Words;
use turevia_screens::Slides;
use turevia_theme::Icon;
use web_sys::HtmlElement;

use crate::status::number;
use crate::{IconButton, text, use_locale};

/// Yana kayan kartlar. Parmakla, düğmelerle ve noktalarla gezilir; kendiliğinden dönmez.
/// Cards that slide sideways. They are walked with a finger, with the buttons and with the dots,
/// and do not turn by themselves.
#[component]
pub fn Carousel(
    /// Ekran okuyucuda okunan adı.
    /// The name read by the screen reader.
    #[prop(into)]
    label: Signal<String>,
    /// Kart sayısı.
    /// The number of cards.
    count: usize,
    /// Sırası verilen kart.
    /// The card at the given place.
    #[prop(into)]
    slide: Callback<usize, AnyView>,
) -> impl IntoView {
    let locale = use_locale();
    let node = NodeRef::<Div>::new();
    let slides = RwSignal::new(Slides::new(count));
    let go = move |at: usize| {
        slides.update(|slides| slides.go(at));
        let at = u32::try_from(slides.get_untracked().at()).unwrap_or(0);
        let card = node
            .get_untracked()
            .and_then(|node| node.children().item(at));
        if let (Some(node), Some(card)) = (node.get_untracked(), card) {
            let card = card.unchecked_into::<HtmlElement>();
            node.set_scroll_left(card.offset_left() - node.offset_left());
        }
    };
    let step = move |step: isize| {
        let mut there = slides.get_untracked();
        there.step(step);
        go(there.at());
    };
    // Parmakla kaydırılınca görünen kart ortaya en yakın olandır.
    // After sliding with a finger the seen card is the one nearest to the middle.
    let scrolled = move |_| {
        let Some(node) = node.get_untracked() else {
            return;
        };
        let own = node.get_bounding_client_rect();
        let middle = own.left() + own.width() / 2.0;
        let cards = node.children();
        let far = |at: &usize| {
            let card = u32::try_from(*at).ok().and_then(|at| cards.item(at));
            card.map_or(f64::MAX, |card| {
                let card = card.get_bounding_client_rect();
                (card.left() + card.width() / 2.0 - middle).abs()
            })
        };
        let near = (0..count).min_by(|one, other| far(one).total_cmp(&far(other)));
        if let Some(near) = near.filter(|near| *near != slides.get_untracked().at()) {
            slides.update(|slides| slides.go(near));
        }
    };
    let name = move |at: usize| {
        let locale = locale.get();
        let (at, count) = (number(at + 1), number(count));
        fill(
            Words::of(&locale).slide,
            &locale,
            &[("at", at), ("count", count)],
        )
    };
    let cards = (0..count).map(|at| {
        view! {
            <div class="tv-slide" role="group" aria-label=move || name(at)>
                {slide.run(at)}
            </div>
        }
    });
    let cards = cards.collect_view();
    let dots = (0..count).map(|at| {
        view! {
            <button
                type="button"
                class="tv-dot"
                aria-label=move || name(at)
                aria-current=move || (slides.get().at() == at).then_some("true")
                on:click=move |_| go(at)
            ></button>
        }
    });
    let dots = dots.collect_view();
    view! {
        <section class="tv-carousel" aria-label=move || label.get()>
            <div class="tv-slides" node_ref=node tabindex="0" on:scroll=scrolled>
                {cards}
            </div>
            <div class="tv-slides-foot">
                <IconButton
                    icon=Icon::ChevronStart
                    label=text(|w: &Words| w.previous)
                    disabled=Signal::derive(move || !slides.get().can_step(-1))
                    on_press=move || step(-1)
                />
                {dots}
                <IconButton
                    icon=Icon::ChevronEnd
                    label=text(|w: &Words| w.next)
                    disabled=Signal::derive(move || !slides.get().can_step(1))
                    on_press=move || step(1)
                />
            </div>
        </section>
    }
    .into_any()
}
