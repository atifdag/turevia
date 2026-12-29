use leptos::html::{Div, Span};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use turevia_theme::{ButtonKind, Icon};
use web_sys::HtmlElement;

use crate::search_list::left;
use crate::{Button, IconButton};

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

/// `host` içinde `place` ile bulunan ilk öğeye odaklanır.
/// Focuses the first item found with `place` in `host`.
pub(crate) fn focus_first(host: Option<impl AsRef<web_sys::Element>>, place: &str) {
    let found = host.and_then(|host| host.as_ref().query_selector(place).ok().flatten());
    if let Some(item) = found.and_then(|item| item.dyn_into::<HtmlElement>().ok()) {
        let _ = item.focus();
    }
}

/// Çizim bitince odaklanır; parça bu arada kalktıysa bir şey yapmaz.
/// Focuses when the drawing is done; does nothing if the part is gone by then.
pub(crate) fn focus_soon<T>(host: NodeRef<T>, place: impl Into<String>)
where
    T: leptos::html::ElementType + 'static,
    T::Output: AsRef<web_sys::Element> + JsCast + Clone + 'static,
{
    let place = place.into();
    request_animation_frame(move || focus_first(host.try_get_untracked().flatten(), &place));
}

/// Basınca altında küçük bir pencere açan düğme. Açılınca odak pencerenin ilk öğesine geçer; Esc
/// pencereyi kapatıp odağı düğmeye döndürür, odak dışarı çıkınca pencere kapanır.
/// A button that opens a small window below it. On opening, the focus goes to the first item of
/// the window; Esc closes it and returns the focus to the button, and it closes when the focus
/// leaves.
#[component]
pub fn PopupButton(
    /// Yazısı; yalnız simge görünüyorsa adı. Pencerenin adı da budur.
    /// Its text, or its name if only the icon is seen. It is also the name of the window.
    #[prop(into)]
    label: Signal<String>,
    /// Simgesi.
    /// Its icon.
    #[prop(optional, into)]
    icon: Option<Icon>,
    /// Yalnız simge mi görünsün?
    /// Should only the icon be seen?
    #[prop(optional)]
    only_icon: bool,
    /// Türü.
    /// Its kind.
    #[prop(default = ButtonKind::Quiet)]
    kind: ButtonKind,
    /// Pencere açık mı? Uygulama pencereyi kendisi de açıp kapatabilir.
    /// Is the window open? The app can open and close it too.
    #[prop(optional, into)]
    open: Option<RwSignal<bool>>,
    /// Basılamaz mı?
    /// Can it not be pressed?
    #[prop(optional, into)]
    disabled: Signal<bool>,
    /// Pencerenin içi; her açılışta yeniden çizilir.
    /// The inside of the window; it is drawn again on every opening.
    children: ChildrenFn,
) -> impl IntoView {
    let open = open.unwrap_or_else(|| RwSignal::new(false));
    let (node, window) = (NodeRef::<Span>::new(), NodeRef::<Div>::new());
    Effect::new(move |_| {
        if open.get() {
            request_animation_frame(move || {
                focus_first(
                    window.get_untracked().as_deref(),
                    "input, select, button:enabled",
                );
            });
        }
    });
    let press = move || open.update(|open| *open = !*open);
    let expanded = move || if open.get() { "true" } else { "false" };
    view! {
        <span
            class="tv-anchor"
            node_ref=node
            on:focusout=move |event| {
                if left(&event) {
                    open.set(false);
                }
            }
            on:keydown=move |event| {
                if event.key() == "Escape" && open.get_untracked() {
                    event.stop_propagation();
                    event.prevent_default();
                    open.set(false);
                    focus_first(node.get_untracked().as_deref(), "button");
                }
            }
        >
            {if only_icon {
                view! {
                    <IconButton
                        icon=icon.unwrap_or(Icon::More)
                        label
                        kind
                        disabled
                        on_press=press
                        attr:aria-haspopup="dialog"
                        attr:aria-expanded=expanded
                    />
                }
                    .into_any()
            } else {
                view! {
                    <Button
                        icon=MaybeProp::from(icon)
                        label
                        kind
                        disabled
                        on_press=press
                        attr:aria-haspopup="dialog"
                        attr:aria-expanded=expanded
                    />
                }
                    .into_any()
            }} <Popup open>
                // Boş yere basmak pencereyi kapatmaz.
                // Pressing an empty place does not close the window.
                <div
                    node_ref=window
                    class="tv-window"
                    role="dialog"
                    aria-label=move || label.get()
                    tabindex="-1"
                >
                    {move || open.get().then(|| children())}
                </div>
            </Popup>
        </span>
    }
    .into_any()
}
