use leptos::html::{Div, Span};
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::prelude::Closure;
use web_sys::{Element, ResizeObserver};

/// Öğelerden birinin boyu değiştikçe, sayfadan çıkana kadar ölçer.\
/// Measures whenever the size of one of the items changes, until it leaves the page.
fn observe(items: impl Iterator<Item = Element>, measure: impl FnMut() + 'static) {
    let measure = Closure::<dyn FnMut()>::new(measure);
    if let Ok(observer) = ResizeObserver::new(measure.as_ref().unchecked_ref()) {
        for item in items {
            observer.observe(&item);
        }
        let kept = StoredValue::new_local((observer, measure));
        on_cleanup(move || {
            let _ = kept.try_with_value(|(observer, _)| observer.disconnect());
        });
    }
}

/// Alanın genişliğini, piksel olarak izler.\
/// Follows the width of the area, in pixels.
pub(crate) fn watch_width(node: NodeRef<Div>, room: RwSignal<f64>) {
    Effect::new(move |_| {
        let Some(node) = node.get() else { return };
        let measured = node.clone();
        observe(std::iter::once(node.into()), move || {
            let width = measured.get_bounding_client_rect().width();
            // Ölçüyle yerleşim değişir; aynı karede değişirse tarayıcı ölçüm döngüsü hatası verir.
            // The layout changes with the measure; if it changed in the same frame the browser
            // would report a measuring loop.
            request_animation_frame(move || {
                if room
                    .try_get_untracked()
                    .is_some_and(|before| before != width)
                {
                    room.set(width);
                }
            });
        });
    });
}

/// Bulunduğu yere yan yana kaç harf sığdığını, genişlik değiştikçe ölçer. Kendisi görünmez.\
/// Measures how many letters fit side by side in its place whenever the width changes. It is not
/// seen itself.
#[component]
pub(crate) fn Probe(room: RwSignal<f64>) -> impl IntoView {
    let node = NodeRef::<Span>::new();
    Effect::new(move |_| {
        let Some(node) = node.get() else { return };
        let measured = node.clone();
        // Yazı büyüyünce yer aynı kalır, harf değişir.
        // When the text gets larger, the place stays the same and the letter changes.
        let watched = [Some(node.into()), measured.first_element_child()];
        observe(watched.into_iter().flatten(), move || {
            let letters = measured.first_element_child();
            let ten = letters.map_or(0.0, |one| one.get_bounding_client_rect().width());
            if ten > 0.0 {
                room.set(measured.get_bounding_client_rect().width() / ten * 10.0);
            }
        });
    });
    view! {
        <span class="tv-probe" node_ref=node>
            <i></i>
        </span>
    }
}
