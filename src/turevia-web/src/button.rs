use leptos::ev::MouseEvent;
use leptos::prelude::*;
use turevia_theme::{ButtonKind, Icon};
use web_sys::Element;

use crate::tooltip::{Tip, tip_view};
use crate::{IconView, IconViewProps};

/// Yazılı düğme.\
/// Button with a text.
///
/// ```
/// use leptos::prelude::*;
/// use turevia_messages::Words;
/// use turevia_theme::{ButtonKind, Icon};
/// use turevia_web::{Button, text};
///
/// #[component]
/// fn Save() -> impl IntoView {
///     let busy = RwSignal::new(false);
///     view! {
///         <Button
///             label=text(|w: &Words| w.save)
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
    /// Yazısı.\
    /// Its text.
    #[prop(into)]
    label: Signal<String>,
    /// Türü.\
    /// Its kind.
    #[prop(optional)]
    kind: ButtonKind,
    /// Yazının başındaki simge.\
    /// The icon at the start of the text.
    #[prop(optional, into)]
    icon: MaybeProp<Icon>,
    /// Yazının sonundaki simge, örneğin menü açan düğmenin oku.\
    /// The icon at the end of the text, for example the arrow of a button that opens a menu.
    #[prop(optional, into)]
    end_icon: MaybeProp<Icon>,
    /// İş sürüyor mu? Sürerken basış yok sayılır, odak düğmede kalır.\
    /// Is work in progress? While it is, a press is ignored and the focus stays on the button.
    #[prop(optional, into)]
    busy: Signal<bool>,
    /// Basılamaz mı?\
    /// Can it not be pressed?
    #[prop(optional, into)]
    disabled: Signal<bool>,
    /// Basınca içinde bulunduğu formu gönderir.\
    /// Pressing it submits the form it is in.
    #[prop(optional)]
    submit: bool,
    /// Ek açıklama; ipucunda görünür, ekran okuyucuda okunur.\
    /// Extra explanation; shown in the tooltip and read by the screen reader.
    #[prop(optional, into)]
    tip: MaybeProp<String>,
    /// Basılınca yapılacak iş.\
    /// What to do when pressed.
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
            <Front icon=Signal::derive(move || icon.get()) busy />
            <span dir="auto">{move || label.get()}</span>
            {move || end_icon.get().map(|icon| view! { <IconView icon /> })}
            {move || {
                tip.get().map(|text| tip_view(state, Signal::stored(text), None))
            }}
        </button>
    }
}

/// Yalnız simge gösteren düğme. Adı ekran okuyucuda okunur ve ipucunda görünür.\
/// Button that shows only an icon. Its name is read by the screen reader and shown in the tooltip.
#[component]
pub fn IconButton(
    /// Simgesi.\
    /// Its icon.
    #[prop(into)]
    icon: Signal<Icon>,
    /// Adı.\
    /// Name.
    #[prop(into)]
    label: Signal<String>,
    /// Türü.\
    /// Its kind.
    #[prop(default = ButtonKind::Quiet)]
    kind: ButtonKind,
    /// İş sürüyor mu? Sürerken basış yok sayılır, odak düğmede kalır.\
    /// Is work in progress? While it is, a press is ignored and the focus stays on the button.
    #[prop(optional, into)]
    busy: Signal<bool>,
    /// Basılamaz mı?\
    /// Can it not be pressed?
    #[prop(optional, into)]
    disabled: Signal<bool>,
    /// İpucunda adın yanında görünen kısayol, örneğin `Ctrl+B`.\
    /// The shortcut seen beside the name in the tooltip, for example `Ctrl+B`.
    #[prop(optional, into)]
    shortcut: MaybeProp<String>,
    /// Basılınca yapılacak iş.\
    /// What to do when pressed.
    #[prop(into)]
    on_press: Callback<()>,
) -> impl IntoView {
    let state = Tip::new();
    let tip = Signal::derive(move || {
        let label = label.get();
        shortcut
            .get()
            .map_or(label.clone(), |keys| format!("{label} ({keys})"))
    });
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
            <Front icon=Signal::derive(move || Some(icon.get())) busy />
            {tip_view(state, tip, None)}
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

/// Simgenin yeri; iş sürerken dönen simge olur.\
/// The place of the icon; while work is in progress it becomes a spinning icon.
#[component]
fn Front(icon: Signal<Option<Icon>>, busy: Signal<bool>) -> impl IntoView {
    move || {
        if busy.get() {
            view! { <span class="tv-spinner" aria-hidden="true"></span> }.into_any()
        } else {
            icon.get()
                .map(|icon| IconView(IconViewProps { icon }))
                .into_any()
        }
    }
}
