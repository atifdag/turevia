use leptos::html::Span;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::prelude::Closure;
use web_sys::ResizeObserver;

/// Bulunduğu yere yan yana kaç harf sığdığını, genişlik değiştikçe ölçer. Kendisi görünmez.
/// Measures how many letters fit side by side in its place whenever the width changes. It is not
/// seen itself.
#[component]
pub(crate) fn Probe(room: RwSignal<f64>) -> impl IntoView {
    let node = NodeRef::<Span>::new();
    Effect::new(move |_| {
        let Some(node) = node.get() else { return };
        let measured = node.clone();
        let measure = Closure::<dyn FnMut()>::new(move || {
            let letters = measured.first_element_child();
            let ten = letters.map_or(0.0, |one| one.get_bounding_client_rect().width());
            if ten > 0.0 {
                room.set(measured.get_bounding_client_rect().width() / ten * 10.0);
            }
        });
        if let Ok(observer) = ResizeObserver::new(measure.as_ref().unchecked_ref()) {
            observer.observe(&node);
            // Yazı büyüyünce yer aynı kalır, harf değişir.
            // When the text gets larger, the place stays the same and the letter changes.
            if let Some(letters) = node.first_element_child() {
                observer.observe(&letters);
            }
            let kept = StoredValue::new_local((observer, measure));
            on_cleanup(move || {
                let _ = kept.try_with_value(|(observer, _)| observer.disconnect());
            });
        }
    });
    view! {
        <span class="tv-probe" node_ref=node>
            <i></i>
        </span>
    }
}
