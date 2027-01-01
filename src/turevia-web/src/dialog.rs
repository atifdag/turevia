use leptos::html::Dialog as DialogTag;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use turevia_locale::fill;
use turevia_messages::Words;
use turevia_theme::{ButtonKind, Icon};
use web_sys::{Event, HtmlElement};

use crate::{Actions, Button, IconButton, text};

/// Öne açılan pencere. Açıkken arkası kullanılamaz; Esc ve çarpı kapatır. İçeriği yalnız açıkken
/// kurulur.\
/// A window that opens in front. What is behind cannot be used while it is open; Esc and the cross
/// close it. Its content is built only while it is open.
///
/// ```
/// use leptos::prelude::*;
/// use turevia_messages::Words;
/// use turevia_web::{Button, Dialog, text};
///
/// #[component]
/// fn About() -> impl IntoView {
///     let open = RwSignal::new(false);
///     view! {
///         <Button label=text(|w: &Words| w.about) on_press=move || open.set(true) />
///         <Dialog open title=text(|w: &Words| w.about) on_close=move || open.set(false)>
///             <p>{text(|w: &Words| w.licenses)}</p>
///         </Dialog>
///     }
/// }
/// ```
#[component]
pub fn Dialog(
    /// Açık mı?\
    /// Is it open?
    #[prop(into)]
    open: Signal<bool>,
    /// Başlığı.\
    /// Its title.
    #[prop(into)]
    title: Signal<String>,
    /// Kullanıcı kapatmak isteyince yapılacak iş; `open` değerini uygulama değiştirir.\
    /// What to do when the user wants to close it; the app changes `open`.
    #[prop(into)]
    on_close: Callback<()>,
    /// İş sürüyor mu? Sürerken pencere kapanmaz.\
    /// Is work in progress? The window does not close while it is.
    #[prop(optional, into)]
    busy: Signal<bool>,
    /// Sütunlu form gibi geniş içerik için.\
    /// For wide content such as a form with columns.
    #[prop(optional)]
    wide: bool,
    /// İçeriği.\
    /// Its content.
    children: ChildrenFn,
) -> impl IntoView {
    let node = NodeRef::<DialogTag>::new();
    let show = move || {
        let Some(node) = node.get_untracked() else {
            return;
        };
        if open.get_untracked() {
            if !node.open() {
                let _ = node.show_modal();
            }
            // Odak, kapatma düğmesinde değil ilk alanda veya istenen düğmede başlar.
            // The focus starts at the first field or the wanted button, not at the close button.
            let first = "[autofocus], .tv-dialog-body :is(input, select, textarea)";
            let first = node.query_selector(first).ok().flatten();
            if let Some(first) = first.and_then(|one| one.dyn_into::<HtmlElement>().ok()) {
                let _ = first.focus();
            }
        } else if node.open() {
            node.close();
        }
    };
    Effect::new(move |_| {
        open.track();
        // İçerik kurulduktan sonra.
        // After the content is built.
        request_animation_frame(show);
    });
    let ask = move || {
        if !busy.get_untracked() {
            on_close.run(());
        }
    };
    // Dosya kutusunun aynı adlı olayı pencereyi kapatmaz.
    // The event of the same name from a file box does not close the window.
    let own = move |event: &Event| event.target() == event.current_target();
    view! {
        <dialog
            node_ref=node
            class="tv-dialog"
            class:tv-wide-dialog=wide
            aria-label=move || title.get()
            on:cancel=move |event| {
                if own(&event) {
                    event.prevent_default();
                    ask();
                }
            }
            on:close=move |event| {
                // Tarayıcı, art arda basılan Esc ile pencereyi sormadan kapatabilir.
                // The browser may close the window without asking when Esc is pressed repeatedly.
                if own(&event) && open.get_untracked() {
                    ask();
                    show();
                }
            }
        >
            {move || {
                open.get()
                    .then(|| {
                        view! {
                            <div class="tv-dialog-head">
                                <h2 dir="auto">{move || title.get()}</h2>
                                <IconButton
                                    icon=Icon::Close
                                    label=text(|w: &Words| w.close)
                                    disabled=busy
                                    on_press=ask
                                />
                            </div>
                            <div class="tv-dialog-body">{children()}</div>
                        }
                    })
            }}
        </dialog>
    }
}

/// Sonucu ağır bir işten önce sorulan soru. Açılınca odak “Vazgeç” düğmesindedir.\
/// The question asked before an action with heavy results. When it opens the focus is on “Cancel”.
///
/// Başlık işi ve kaydı söyler, `action` işin adını taşır: “Ada Brook silinsin mi?” ve “Sil”.\
/// The title tells the action and the record, `action` carries the name of the action: “Delete Ada
/// Brook?” and “Delete”.
#[component]
pub fn Confirm(
    /// Açık mı?\
    /// Is it open?
    #[prop(into)]
    open: Signal<bool>,
    /// Başlığı.\
    /// Its title.
    #[prop(into)]
    title: Signal<String>,
    /// Sonucu ve geri dönüş yolunu anlatan metin.\
    /// The text that explains the result and the way back.
    #[prop(into)]
    text: Signal<String>,
    /// İşin düğmesindeki ad.\
    /// The name on the button of the action.
    #[prop(into)]
    action: Signal<String>,
    /// İşin düğmesinin türü.\
    /// The kind of the button of the action.
    #[prop(default = ButtonKind::Danger)]
    kind: ButtonKind,
    /// İş sürüyor mu?\
    /// Is work in progress?
    #[prop(optional, into)]
    busy: Signal<bool>,
    /// İş onaylanınca.\
    /// When the action is confirmed.
    #[prop(into)]
    on_confirm: Callback<()>,
    /// Vazgeçilince.\
    /// When it is cancelled.
    #[prop(into)]
    on_close: Callback<()>,
) -> impl IntoView {
    let cancel = crate::text(|w: &Words| w.cancel);
    view! {
        <Dialog open title on_close busy>
            <p dir="auto">{move || text.get()}</p>
            <Actions>
                <Button
                    label=cancel
                    kind=ButtonKind::Quiet
                    disabled=busy
                    on_press=move || on_close.run(())
                    attr:autofocus=true
                />
                <Button label=action kind busy on_press=move || on_confirm.run(()) />
            </Actions>
        </Dialog>
    }
}

/// Geri gelmeyecek kayıt silinmeden önce soran pencere.\
/// The window that asks before deleting a record that will not come back.
#[component]
pub fn ConfirmDelete(
    /// Silinecek kaydın kısa adı ve ekranda görünen adı; pencere bununla açılır, kapanınca
    /// boşalır.\
    /// The short name of the record to delete and its name on the screen; the window opens with
    /// this and it is emptied when the window closes.
    asked: RwSignal<Option<(String, String)>>,
    /// Onaylanınca kaydın kısa adını alır.\
    /// Takes the short name of the record when it is confirmed.
    #[prop(into)]
    on_delete: Callback<String>,
) -> impl IntoView {
    let locale = crate::use_locale();
    let title = Signal::derive(move || {
        let locale = locale.get();
        let name = asked.with(|asked| asked.as_ref().map(|asked| asked.1.clone()));
        let name = name.unwrap_or_default();
        let values = [("name", name.as_str().into())];
        fill(Words::of(&locale).delete_question, &locale, &values)
    });
    let confirm = move || {
        if let Some((id, _)) = asked.get_untracked() {
            asked.set(None);
            on_delete.run(id);
        }
    };
    view! {
        <Confirm
            open=Signal::derive(move || asked.with(Option::is_some))
            title
            text=crate::text(|w: &Words| w.delete_forever)
            action=crate::text(|w: &Words| w.delete)
            on_confirm=confirm
            on_close=move || asked.set(None)
        />
    }
}
