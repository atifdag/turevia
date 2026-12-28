use leptos::ev::MouseEvent;
use leptos::prelude::*;
use turevia_theme::{ButtonKind, Icon};
use web_sys::Element;

use crate::tooltip::{Tip, tip_view};
use crate::{IconView, IconViewProps};

/// Yazılı düğme.
///
/// ```
/// use leptos::prelude::*;
/// use turevia_theme::{ButtonKind, Icon};
/// use turevia_web::Button;
///
/// #[component]
/// fn Save() -> impl IntoView {
///     let busy = RwSignal::new(false);
///     view! {
///         <Button
///             label="Kaydet"
///             kind=ButtonKind::Primary
///             icon=Icon::Save
///             busy
///             on_press=move || busy.set(true)
///         />
///     }
/// }
/// ```
#[component]
pub fn Button(
    /// Yazısı.
    #[prop(into)]
    label: Signal<String>,
    /// Türü.
    #[prop(optional)]
    kind: ButtonKind,
    /// Yazının başındaki simge.
    #[prop(optional, into)]
    icon: Option<Icon>,
    /// İş sürüyor mu? Sürerken basış yok sayılır, odak düğmede kalır.
    #[prop(optional, into)]
    busy: Signal<bool>,
    /// Basılamaz mı?
    #[prop(optional, into)]
    disabled: Signal<bool>,
    /// Basınca içinde bulunduğu formu gönderir.
    #[prop(optional)]
    submit: bool,
    /// Ek açıklama; ipucunda görünür, ekran okuyucuda okunur.
    #[prop(optional, into)]
    tip: MaybeProp<String>,
    /// Basılınca yapılacak iş.
    #[prop(optional, into)]
    on_press: Option<Callback<()>>,
) -> impl IntoView {
    let state = Tip::new();
    view! {
        <button
            type=if submit { "submit" } else { "button" }
            class=format!("tv-button tv-{}", kind.id())
            disabled=move || disabled.get() && !busy.get()
            aria-disabled=move || busy.get().then_some("true")
            aria-busy=move || busy.get().then_some("true")
            aria-description=move || tip.get()
            on:click=move |event| press(&event, busy, on_press)
            on:pointerenter=move |event| state.enter(&event)
            on:pointerleave=move |_| state.hide()
            on:pointerdown=move |_| state.hide()
            on:focus=move |event| state.focus(&event_target::<Element>(&event))
            on:blur=move |_| state.hide()
        >
            <Front icon busy />
            <span dir="auto">{move || label.get()}</span>
            {move || {
                tip.get().map(|text| tip_view(state, Signal::stored(text), None))
            }}
        </button>
    }
}

/// Yalnız simge gösteren düğme. Adı ekran okuyucuda okunur ve ipucunda görünür.
#[component]
pub fn IconButton(
    /// Simgesi.
    icon: Icon,
    /// Adı.
    #[prop(into)]
    label: Signal<String>,
    /// Türü.
    #[prop(default = ButtonKind::Quiet)]
    kind: ButtonKind,
    /// İş sürüyor mu? Sürerken basış yok sayılır, odak düğmede kalır.
    #[prop(optional, into)]
    busy: Signal<bool>,
    /// Basılamaz mı?
    #[prop(optional, into)]
    disabled: Signal<bool>,
    /// Basılınca yapılacak iş.
    #[prop(into)]
    on_press: Callback<()>,
) -> impl IntoView {
    let state = Tip::new();
    view! {
        <button
            type="button"
            class=format!("tv-button tv-only-icon tv-{}", kind.id())
            disabled=move || disabled.get() && !busy.get()
            aria-disabled=move || busy.get().then_some("true")
            aria-busy=move || busy.get().then_some("true")
            aria-label=move || label.get()
            on:click=move |event| press(&event, busy, Some(on_press))
            on:pointerenter=move |event| state.enter(&event)
            on:pointerleave=move |_| state.hide()
            on:pointerdown=move |_| state.hide()
            on:focus=move |event| state.focus(&event_target::<Element>(&event))
            on:blur=move |_| state.hide()
        >
            <Front icon=Some(icon) busy />
            {tip_view(state, label, None)}
        </button>
    }
}

fn press(event: &MouseEvent, busy: Signal<bool>, on_press: Option<Callback<()>>) {
    if busy.get_untracked() {
        event.prevent_default();
    } else if let Some(on_press) = on_press {
        on_press.run(());
    }
}

/// Simgenin yeri; iş sürerken dönen simge olur.
#[component]
fn Front(icon: Option<Icon>, busy: Signal<bool>) -> impl IntoView {
    move || {
        if busy.get() {
            view! { <span class="tv-spinner" aria-hidden="true"></span> }.into_any()
        } else {
            icon.map(|icon| IconView(IconViewProps { icon })).into_any()
        }
    }
}
