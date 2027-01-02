use std::time::Duration;

use leptos::html::Span;
use leptos::leptos_dom::helpers::{TimeoutHandle, WindowListenerHandle, set_timeout_with_handle};
use leptos::prelude::*;
use web_sys::{Element, PointerEvent};

const WAIT: Duration = Duration::from_millis(500);

/// İpucunun açılıp kapanması. İpucu, anlattığı öğenin içinde durur ve yerini ondan bulur.\
/// Opening and closing the tooltip. The tooltip sits inside the item it explains and finds its
/// place from it.
#[derive(Clone, Copy)]
pub(crate) struct Tip {
    node: NodeRef<Span>,
    timer: StoredValue<Option<TimeoutHandle>>,
    escape: StoredValue<Option<WindowListenerHandle>>,
}

impl Tip {
    pub(crate) fn new() -> Self {
        let tip = Self {
            node: NodeRef::new(),
            timer: StoredValue::new(None),
            escape: StoredValue::new(None),
        };
        on_cleanup(move || tip.stop());
        tip
    }

    /// Fare öğenin üstüne geldi. Dokunmada ipucu açılmaz; parmak onu zaten örterdi.\
    /// The mouse came over the item. The tooltip does not open on touch; the finger would cover it
    /// anyway.
    pub(crate) fn enter(self, event: &PointerEvent) {
        if event.pointer_type() == "mouse" {
            self.stop();
            let timer = set_timeout_with_handle(move || self.show(), WAIT).ok();
            self.timer.set_value(timer);
        }
    }

    /// Odak geldi. Fareyle basınca gelen odak ipucunu açmaz.\
    /// The focus arrived. Focus that comes from pressing with the mouse does not open the tooltip.
    pub(crate) fn focus(self, target: &Element) {
        if target.matches(":focus-visible").unwrap_or(false) {
            self.show();
        }
    }

    pub(crate) fn hide(self) {
        self.stop();
        if let Some(Some(node)) = self.node.try_get_untracked() {
            let _ = node.hide_popover();
        }
    }

    /// Bekleyen zamanlayıcıyı ve Esc dinleyicisini bırakır.\
    /// Drops the waiting timer and the Esc listener.
    fn stop(self) {
        if let Some(Some(timer)) = self.timer.try_update_value(Option::take) {
            timer.clear();
        }
        if let Some(Some(escape)) = self.escape.try_update_value(Option::take) {
            escape.remove();
        }
    }

    fn show(self) {
        self.stop();
        let Some(Some(node)) = self.node.try_get_untracked() else {
            return;
        };
        let Some(host) = node.parent_element() else {
            return;
        };
        let _ = node.show_popover();

        let window = window();
        let length = |value: Result<leptos::wasm_bindgen::JsValue, _>| {
            value.ok().and_then(|value| value.as_f64()).unwrap_or(0.0)
        };
        let (width, height) = (length(window.inner_width()), length(window.inner_height()));
        let (host, tip) = (
            host.get_bounding_client_rect(),
            node.get_bounding_client_rect(),
        );
        let (left, top) = place(
            (host.left(), host.top(), host.width(), host.height()),
            (tip.width(), tip.height()),
            (width, height),
        );
        web_sys::HtmlElement::style(&node).set_css_text(&format!("left:{left}px;top:{top}px"));

        self.escape.set_value(Some(window_event_listener(
            leptos::ev::keydown,
            move |event| {
                if event.key() == "Escape" {
                    self.hide();
                }
            },
        )));
    }
}

/// İpucunun yeri: öğenin altı, sığmıyorsa üstü. Pencerenin yanlarından taşmaz.\
/// The place of the tooltip: below the item, or above it if it does not fit. It does not overflow
/// the sides of the window.
fn place(
    (left, top, width, height): (f64, f64, f64, f64),
    (tip_width, tip_height): (f64, f64),
    (window_width, window_height): (f64, f64),
) -> (f64, f64) {
    let x = left + (width - tip_width) / 2.0;
    let below = top + height;
    let y = if below + tip_height > window_height {
        top - tip_height
    } else {
        below
    };
    (x.min(window_width - tip_width).max(0.0), y.max(0.0))
}

/// İpucunun kendisi.\
/// The tooltip itself.
pub(crate) fn tip_view(tip: Tip, text: Signal<String>, id: Option<String>) -> impl IntoView {
    // Kimliği olmayan ipucunun metnini, içinde durduğu öğe kendisi söyler.
    // The text of a tooltip without an identity is told by the item it sits in.
    let hidden = id.is_none().then_some("true");
    view! {
        <span
            node_ref=tip.node
            class="tv-tooltip"
            popover="manual"
            role="tooltip"
            id=id
            aria-hidden=hidden
            dir="auto"
        >
            {move || text.get()}
        </span>
    }
}

/// Kendi öğenize ipucu ekler. Ekran okuyucuda da okunması için öğenin `aria-describedby`
/// değerine ipucunun kimliğini yazın.\
/// Adds a tooltip to your own item. For it to be read by the screen reader too, write the tooltip's
/// identity in the item's `aria-describedby` value.
#[component]
pub fn Tooltip(
    /// İpucunun sayfada tek olan kimliği.\
    /// The identity of the tooltip, unique on the page.
    #[prop(into)]
    id: String,
    /// İpucunun metni.\
    /// The text of the tooltip.
    #[prop(into)]
    text: Signal<String>,
    /// Anlatılan öğe; klavyeyle odaklanabilmelidir.\
    /// The item being explained; it must be focusable by keyboard.
    children: Children,
) -> impl IntoView {
    let tip = Tip::new();
    view! {
        <span
            class="tv-tooltip-host"
            on:pointerenter=move |event| tip.enter(&event)
            on:pointerleave=move |_| tip.hide()
            on:pointerdown=move |_| tip.hide()
            on:focusin=move |event| tip.focus(&event_target::<Element>(&event))
            on:focusout=move |_| tip.hide()
        >
            {children()}
            {tip_view(tip, text, Some(id))}
        </span>
    }
}

#[cfg(test)]
mod tests {
    use super::place;

    /// Neyi: ipucunun pencerenin içinde kalması. Niçin: kenardan taşan ipucu okunmaz, sayfaya da
    /// kaydırma çubuğu ekler. Nasıl: düğme ortada, solda ve sağ altta iken ipucunun yeri
    /// hesaplanır.
    /// What: a tooltip stays inside the window. Why: one that goes over the edge cannot be read and
    /// adds a scroll bar to the page. How: the place is worked out for a button in the middle, on
    /// the left and at the bottom right.
    #[test]
    fn a_tooltip_stays_inside_the_window() {
        let (tip, window) = ((100.0, 30.0), (400.0, 300.0));
        assert_eq!(place((150.0, 10.0, 40.0, 36.0), tip, window), (120.0, 46.0));
        assert_eq!(place((0.0, 10.0, 40.0, 36.0), tip, window), (0.0, 46.0));
        assert_eq!(
            place((360.0, 260.0, 40.0, 36.0), tip, window),
            (300.0, 230.0)
        );
    }
}
