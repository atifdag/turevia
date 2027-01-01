use leptos::ev::{KeyboardEvent, PointerEvent};
use leptos::prelude::*;
use turevia_messages::Words;
use turevia_shell::Panel;

use crate::{text, use_locale};

/// Oklarla bir basışta değişen boyut.\
/// How much the size changes with one press of an arrow.
const STEP: u32 = 16;

/// Panelin, yanında durduğu sayfaya göre yeri.\
/// The place of the panel relative to the page it stands beside.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Side {
    Start,
    End,
    Below,
}

impl Side {
    /// Fare bu kadar gidince panel ne kadar büyür?\
    /// How much does the panel grow when the mouse moves this far?
    fn growth(self, across: i32, down: i32, rtl: bool) -> i32 {
        match (self, rtl) {
            (Self::Below, _) => -down,
            (Self::End, false) | (Self::Start, true) => -across,
            (Self::End, true) | (Self::Start, false) => across,
        }
    }

    /// Paneli büyüten ve küçülten tuşlar.\
    /// The keys that grow the panel and make it smaller.
    const fn keys(self, rtl: bool) -> [&'static str; 2] {
        match (self, rtl) {
            (Self::Below, _) => ["ArrowUp", "ArrowDown"],
            (Self::End, false) | (Self::Start, true) => ["ArrowLeft", "ArrowRight"],
            (Self::End, true) | (Self::Start, false) => ["ArrowRight", "ArrowLeft"],
        }
    }
}

/// Panelin tutulan kenarı: fareyle ve parmakla sürüklenir, oklarla yürür, çift tıklayınca ilk
/// boyutuna döner. Enter şeridi olan paneli inceltir, olmayanı kapatır.\
/// The edge a panel is held by: it is dragged with the mouse and the finger, walks with the arrows
/// and goes back to its first size with a double click. Enter shrinks a panel with a strip and
/// closes one without it.
#[component]
pub(crate) fn Edge(
    side: Side,
    /// Panelin adı.\
    /// The name of the panel.
    #[prop(into)]
    label: Signal<String>,
    panel: RwSignal<Panel>,
    /// Panelin boyutu yazı boyutuyla büyür mü?\
    /// Does the size of the panel grow with the text size?
    #[prop(optional)]
    scales: bool,
    /// Sürüklenirken doğrudur; o sırada ara hareket yapılmaz.\
    /// True while it is dragged; there is no movement in between then.
    #[prop(optional)]
    held: RwSignal<bool>,
) -> impl IntoView {
    let locale = use_locale();
    let rtl = move || locale.get_untracked().direction == turevia_locale::Direction::RightToLeft;
    let listeners = StoredValue::new_local(Vec::<WindowListenerHandle>::new());
    let release = move || {
        let all = listeners.try_update_value(std::mem::take);
        all.into_iter()
            .flatten()
            .for_each(WindowListenerHandle::remove);
        let _ = held.try_set(false);
    };
    on_cleanup(release);
    let press = move |event: PointerEvent| {
        if event.button() != 0 {
            return;
        }
        event.prevent_default();
        release();
        held.set(true);
        let unit = if scales { root_size() / 16.0 } else { 1.0 };
        let (x, y) = (event.client_x(), event.client_y());
        let before = f64::from(panel.with_untracked(Panel::extent));
        // Gizlenen panelin kenarı fareye ulaşmaz; sürükleme pencerede izlenir ki geri çekilince açılsın.
        // The edge of a hidden panel is out of reach of the mouse; dragging is followed on the window
        // so that the panel opens when it is pulled back.
        let drag = window_event_listener(leptos::ev::pointermove, move |event| {
            let grown = side.growth(event.client_x() - x, event.client_y() - y, rtl());
            let size = (before + f64::from(grown) / unit).round().max(0.0);
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "ekran boyutu u32'ye sığar, eksi değer sıfır olur"
            )]
            let size = size as u32;
            let mut now = panel.get_untracked();
            now.resize(size);
            if now != panel.get_untracked() {
                panel.set(now);
            }
        });
        let up = window_event_listener(leptos::ev::pointerup, move |_| release());
        let lost = window_event_listener(leptos::ev::pointercancel, move |_| release());
        listeners.set_value(vec![drag, up, lost]);
    };
    let key = move |event: KeyboardEvent| {
        let [grow, lessen] = side.keys(rtl());
        let change: fn(&mut Panel) = match event.key().as_str() {
            key if key == grow => |panel| panel.grow(STEP),
            key if key == lessen => |panel| panel.lessen(STEP),
            "Enter" => |panel| {
                if panel.strip() > 0 {
                    panel.set_thin(!panel.is_thin());
                } else {
                    panel.toggle();
                }
            },
            _ => return,
        };
        event.prevent_default();
        panel.update(change);
    };
    let least = move || {
        let panel = panel.get();
        let least = if panel.strip() > 0 {
            panel.strip()
        } else {
            panel.limits().0
        };
        least.to_string()
    };
    let place = match side {
        Side::Start => "start",
        Side::End => "end",
        Side::Below => "below",
    };
    view! {
        <div
            class=format!("tv-edge tv-edge-{place}")
            role="separator"
            tabindex="0"
            aria-label=text(|w: &Words| w.panel_size)
            aria-description=move || label.get()
            aria-orientation=if side == Side::Below { "horizontal" } else { "vertical" }
            aria-valuenow=move || panel.get().extent().to_string()
            aria-valuemin=least
            aria-valuemax=move || panel.get().limits().1.to_string()
            on:pointerdown=press
            on:dblclick=move |_| panel.update(Panel::reset)
            on:keydown=key
        ></div>
    }
}

/// Sayfanın yazı boyutu, piksel olarak.\
/// The text size of the page, in pixels.
fn root_size() -> f64 {
    let root = document().document_element();
    let style = root.and_then(|root| window().get_computed_style(&root).ok()?);
    let size = style.and_then(|style| style.get_property_value("font-size").ok());
    let size = size.and_then(|size| size.trim_end_matches("px").parse().ok());
    size.filter(|size| *size > 0.0).unwrap_or(16.0)
}
