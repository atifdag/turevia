//! Yana kayan kartlar.\
//! Cards that slide sideways.

use std::time::Duration;

use leptos::html::Div;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use turevia_locale::{Direction, fill};
use turevia_messages::Words;
use turevia_screens::Slides;
use turevia_theme::{Icon, size};
use web_sys::{Element, HtmlElement};

use crate::css::css;
use crate::measure::watch_width;
use crate::search_list::left;
use crate::status::number;
use crate::{IconButton, text, use_locale};

/// Yan yana duran kartların arası, piksel.\
/// The space between cards that stand side by side, in pixels.
const GAP: f32 = size::GAP * 2.0;

/// Yana kayan kartlar. Parmakla, düğmelerle ve noktalarla gezilir; istenirse kendiliğinden geçer.\
/// Cards that slide sideways. They are walked with a finger, with the buttons and with the dots,
/// and move by themselves if asked.
#[component]
pub fn Carousel(
    /// Ekran okuyucuda okunan adı.\
    /// The name read by the screen reader.
    #[prop(into)]
    label: Signal<String>,
    /// Kart sayısı.\
    /// The number of cards.
    count: usize,
    /// Sırası verilen kart.\
    /// The card at the given place.
    #[prop(into)]
    slide: Callback<usize, AnyView>,
    /// Sığdığı kadar kart yan yana dursun mu?\
    /// Do as many cards as fit stand side by side?
    #[prop(optional)]
    beside: bool,
    /// Kartların kendiliğinden geçme aralığı. Verilmezse kartlar yalnız kullanıcıyla geçer.\
    /// The time after which the cards move by themselves. Without it only the user moves them.
    #[prop(optional, into)]
    every: Option<Duration>,
) -> impl IntoView {
    let locale = use_locale();
    let node = NodeRef::<Div>::new();
    let room = RwSignal::new(0.0);
    if beside {
        watch_width(node, room);
    }
    #[allow(clippy::cast_possible_truncation)]
    let fits = Memo::new(move |_| {
        if beside {
            Slides::beside(count, room.get() as f32, GAP)
        } else {
            1
        }
    });
    let card = RwSignal::new(0);
    let parts = Memo::new(move |_| Slides::parts(count, fits.get(), card.get()));
    let go = move |part: usize| {
        let at = part * fits.get_untracked();
        card.set(at);
        let at = u32::try_from(at).unwrap_or(0);
        let shown = node
            .get_untracked()
            .and_then(|node| node.children().item(at));
        if let (Some(node), Some(shown)) = (node.get_untracked(), shown) {
            let shown = shown.unchecked_into::<HtmlElement>();
            let (own, there) = (
                node.get_bounding_client_rect(),
                shown.get_bounding_client_rect(),
            );
            let rtl = locale.get_untracked().direction == Direction::RightToLeft;
            let way = if rtl {
                there.right() - own.right()
            } else {
                there.left() - own.left()
            };
            #[allow(clippy::cast_possible_truncation)]
            node.set_scroll_left(node.scroll_left() + way.round() as i32);
        }
    };
    let step = move |step: isize| {
        let mut there = parts.get_untracked();
        there.step(step);
        go(there.at());
    };
    // Parmakla kaydırılınca görünen ilk kart, başa en yakın olandır. Sona varılınca son bölüm
    // görünür; eksik kalan bölümün ilk kartı başa kadar gelemez.
    // After sliding with a finger the first seen card is the one nearest to the start. At the end
    // the last part is seen; the first card of a part that is not full cannot come to the start.
    let scrolled = move |_| {
        let Some(node) = node.get_untracked() else {
            return;
        };
        let end = node.scroll_left().abs() + node.client_width() + 1 >= node.scroll_width();
        let own = node.get_bounding_client_rect();
        let rtl = locale.get_untracked().direction == Direction::RightToLeft;
        let cards = node.children();
        let far = |at: &usize| {
            let card = u32::try_from(*at).ok().and_then(|at| cards.item(at));
            card.map_or(f64::MAX, |card| {
                let card = card.get_bounding_client_rect();
                if rtl {
                    (card.right() - own.right()).abs()
                } else {
                    (card.left() - own.left()).abs()
                }
            })
        };
        let near = if end {
            count.checked_sub(1)
        } else {
            (0..count).min_by(|one, other| far(one).total_cmp(&far(other)))
        };
        let part = near.map(|near| near / fits.get_untracked());
        if let Some(part) = part.filter(|part| *part != parts.get_untracked().at()) {
            card.set(part * fits.get_untracked());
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
    // Kullanıcının hareket isteği ancak tarayıcıda bilinir; kartlar sayfa açıldıktan sonra geçer.
    // Whether the user wants motion is known only in the browser; the cards move after the page has
    // opened.
    let playing = RwSignal::new(false);
    let (over, inside) = (RwSignal::new(false), RwSignal::new(false));
    if let Some(every) = every {
        Effect::new(move |_| {
            let less = window().match_media("(prefers-reduced-motion: reduce)");
            playing.set(!less.ok().flatten().is_some_and(|less| less.matches()));
        });
        // Kart her değişince süre baştan başlar.
        // The time starts again whenever the card changes.
        Effect::new(move |_| {
            if parts.get().count() < 2 || !playing.get() || over.get() || inside.get() {
                return;
            }
            let turn = move || {
                if !document().hidden() {
                    let mut there = parts.get_untracked();
                    there.turn();
                    go(there.at());
                }
            };
            if let Ok(timer) = set_interval_with_handle(turn, every) {
                on_cleanup(move || timer.clear());
            }
        });
    }
    let play = every.map(|_| {
        view! {
            <IconButton
                icon=Signal::derive(move || if playing.get() { Icon::Pause } else { Icon::Play })
                label=Signal::derive(move || {
                    let words = Words::of(&locale.get());
                    let name = if playing.get() { words.stop_cards } else { words.play_cards };
                    name.to_owned()
                })
                on_press=move || playing.update(|playing| *playing = !*playing)
            />
        }
    });
    let cards = (0..count).map(|at| {
        view! {
            <div class="tv-slide" role="group" aria-label=move || name(at)>
                {slide.run(at)}
            </div>
        }
    });
    let cards = cards.collect_view();
    let pages = Memo::new(move |_| parts.get().count());
    let dots = move || {
        let dot = |part: usize| {
            view! {
                <button
                    type="button"
                    class="tv-dot"
                    aria-label=move || name(part * fits.get())
                    aria-current=move || (parts.get().at() == part).then_some("true")
                    on:click=move |_| go(part)
                ></button>
            }
        };
        (0..pages.get()).map(dot).collect_view()
    };
    // Fareyle basılan düğmede kalan odak kartları bekletmez; klavyeyle gelen bekletir.
    // The focus that stays on a button pressed with the mouse does not hold the cards; the one that
    // comes by keyboard does.
    let entered = move |event: &leptos::ev::FocusEvent| {
        let target = event_target::<Element>(event);
        inside.set(target.matches(":focus-visible").unwrap_or(true));
    };
    view! {
        <section
            class="tv-carousel"
            aria-label=move || label.get()
            style=move || css(format!("--beside:{}", fits.get()))
            on:pointerenter=move |_| over.set(true)
            on:pointerleave=move |_| over.set(false)
            on:focusin=move |event| entered(&event)
            on:focusout=move |event| {
                if left(&event) {
                    inside.set(false);
                }
            }
        >
            <div class="tv-slides" node_ref=node tabindex="0" on:scroll=scrolled>
                {cards}
            </div>
            <div class="tv-slides-foot" hidden=move || pages.get() < 2>
                {play}
                <IconButton
                    icon=Icon::ChevronStart
                    label=text(|w: &Words| w.previous)
                    disabled=Signal::derive(move || !parts.get().can_step(-1))
                    on_press=move || step(-1)
                />
                {dots}
                <IconButton
                    icon=Icon::ChevronEnd
                    label=text(|w: &Words| w.next)
                    disabled=Signal::derive(move || !parts.get().can_step(1))
                    on_press=move || step(1)
                />
            </div>
        </section>
    }
    .into_any()
}
