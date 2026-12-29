use leptos::html::Div;
use leptos::prelude::*;

/// İçinde durduğu kutunun altında, yer yoksa üstünde açılan pencere. Tarayıcının en üst katmanında
/// durduğu için bulunduğu kart veya pencere onu kesmez.
/// A window that opens below the box it sits in, or above it when there is no room. It is in the
/// top layer of the browser, so the card or window around it does not cut it.
#[component]
pub(crate) fn Popup(
    /// Açık mı?
    /// Is it open?
    #[prop(into)]
    open: Signal<bool>,
    /// Ek stil sınıfı.
    /// An additional style class.
    #[prop(optional)]
    class: &'static str,
    /// İçeriği.
    /// Its content.
    children: Children,
) -> impl IntoView {
    let node = NodeRef::<Div>::new();
    Effect::new(move |_| {
        let open = open.get();
        if let Some(node) = node.get() {
            // Zaten istenen durumdaysa tarayıcı hata verir; yapılacak iş kalmamıştır.
            // The browser gives an error if it is already in the wanted state; nothing is left to
            // do.
            let _ = if open {
                node.show_popover()
            } else {
                node.hide_popover()
            };
        }
    });
    view! {
        <div node_ref=node class=format!("tv-popup {class}").trim_end().to_owned() popover="manual">
            {children()}
        </div>
    }
}
