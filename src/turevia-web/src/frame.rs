use leptos::context::Provider;
use leptos::prelude::*;
use turevia_messages::Words;
use turevia_theme::Icon;

use crate::{IconView, text};

/// Alan çerçevesinin, içindeki kutuya verdiği bilgi.
/// What the field frame gives to the box inside it.
#[derive(Clone, Copy)]
struct Frame {
    id: StoredValue<String>,
    noted: Signal<bool>,
    wrong: Signal<bool>,
    required: Signal<bool>,
}

/// Kutunun ekran okuyucuda okunan adı, açıklaması ve durumu. Çerçeve içindeyse oradan gelir.
/// The name, explanation and state of the box as read by the screen reader. Inside a frame they
/// come from there.
#[derive(Clone, Copy)]
pub(crate) struct Naming {
    frame: Option<Frame>,
    label: MaybeProp<String>,
}

impl Naming {
    pub(crate) fn new(label: MaybeProp<String>) -> Self {
        Self {
            frame: use_context(),
            label,
        }
    }

    fn part(self, part: &str) -> Option<String> {
        let frame = self.frame?;
        Some(frame.id.with_value(|id| format!("{id}{part}")))
    }

    pub(crate) fn id(self) -> Option<String> {
        self.part("")
    }

    pub(crate) fn label(self) -> Option<String> {
        self.label.get()
    }

    /// Yazı kutusu olmayan parçaların adı; `label for` onlara bağlanmaz.
    /// The name of parts that are not a text box; `label for` does not attach to them.
    pub(crate) fn labelled_by(self) -> Option<String> {
        self.label.get().is_none().then(|| self.part("-label"))?
    }

    pub(crate) fn described_by(self) -> Option<String> {
        self.frame?.noted.get().then(|| self.part("-note"))?
    }

    pub(crate) fn invalid(self) -> Option<&'static str> {
        self.frame?.wrong.get().then_some("true")
    }

    pub(crate) fn required(self) -> Option<&'static str> {
        self.frame?.required.get().then_some("true")
    }
}

/// Etiketi, açıklamayı ve hatayı içindeki kutuya bağlayan çerçeve.
/// The frame that ties the label, the explanation and the error to the box inside it.
#[component]
pub fn FieldFrame(
    /// Kutunun sayfada tek olan kimliği.
    /// The identity of the box, unique on the page.
    #[prop(into)]
    id: String,
    /// Etiketi. Onay kutusu kendi etiketini taşıdığı için onda verilmez.
    /// Its label. It is not given for a checkbox, which carries its own.
    #[prop(optional, into)]
    label: MaybeProp<String>,
    /// Kutunun altındaki açıklama.
    /// The explanation below the box.
    #[prop(optional, into)]
    help: MaybeProp<String>,
    /// Hata cümlesi; varsa açıklamanın yerini alır.
    /// The error sentence; if there is one it takes the place of the explanation.
    #[prop(optional, into)]
    error: MaybeProp<String>,
    /// Alan zorunlu mu?
    /// Is the field required?
    #[prop(optional, into)]
    required: Signal<bool>,
    /// Kutu.
    /// The box.
    children: Children,
) -> impl IntoView {
    let frame = Frame {
        id: StoredValue::new(id.clone()),
        noted: Signal::derive(move || error.get().or_else(|| help.get()).is_some()),
        wrong: Signal::derive(move || error.get().is_some()),
        required,
    };
    let (box_id, label_id, note_id) = (id.clone(), format!("{id}-label"), format!("{id}-note"));
    let word = text(|w: &Words| w.required);
    view! {
        <div class="tv-field">
            {move || {
                label
                    .get()
                    .map(|label| {
                        view! {
                            <label class="tv-label" id=label_id.clone() for=box_id.clone()>
                                <span dir="auto">{label}</span>
                                {move || {
                                    required
                                        .get()
                                        .then(|| {
                                            view! {
                                                <span class="tv-required" aria-hidden="true">
                                                    {move || word.get()}
                                                </span>
                                            }
                                        })
                                }}
                            </label>
                        }
                    })
            }}
            <Provider value=frame>{children()}</Provider>
            <p class="tv-note" id=note_id class:tv-wrong=move || error.get().is_some() aria-live="polite">
                {move || error.get().map(|_| view! { <IconView icon=Icon::Error /> })}
                <span dir="auto">{move || error.get().or_else(|| help.get())}</span>
            </p>
        </div>
    }
}
