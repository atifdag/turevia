use leptos::prelude::*;
use turevia_messages::Words;
use turevia_shell::{PaneLook, Panel, Region};
use turevia_theme::Icon;

use crate::{IconButton, use_locale};

/// Uygulama çerçevesinin ayrıntı paneli veya alt paneli. Adını, düğmelerini ve kısayolunu çerçeve
/// koyar.\
/// The details pane or the bottom pane of the app frame. The frame adds its name, its buttons and
/// its shortcut.
///
/// ```
/// use leptos::prelude::*;
/// use turevia_messages::Words;
/// use turevia_shell::Panel;
/// use turevia_web::{FramePane, text};
///
/// let panel = RwSignal::new(Panel::DETAILS);
/// let content = || view! { <p>{text(|w: &Words| w.choose_mail)}</p> };
/// let details = FramePane::new(panel, content).remember("mail-details");
/// ```
#[derive(Clone)]
pub struct FramePane {
    pub(crate) panel: RwSignal<Panel>,
    pub(crate) content: ViewFn,
    pub(crate) remember: Option<String>,
}

impl FramePane {
    /// Boyutu, hâli ve içi. İlk değer olarak [`Panel::DETAILS`] veya [`Panel::BOTTOM`] verilir;
    /// uygulama paneli bu değerden de açıp kapatabilir.\
    /// Its size, its state and its inside. [`Panel::DETAILS`] or [`Panel::BOTTOM`] is given as the
    /// first value; the app can also open and close the pane through this value.
    pub fn new(panel: RwSignal<Panel>, content: impl Into<ViewFn>) -> Self {
        Self {
            panel,
            content: content.into(),
            remember: None,
        }
    }

    /// Boyutunun ve hâlinin tarayıcıda saklanacağı ad.\
    /// The name under which its size and state are kept in the browser.
    #[must_use]
    pub fn remember(mut self, name: impl Into<String>) -> Self {
        self.remember = Some(name.into());
        self
    }
}

/// Hazır sözlerden, o andaki duruma göre seçilen yazı.\
/// A text picked from the ready words by the state at the moment.
pub(crate) fn words(
    pick: impl Fn(&Words) -> &'static str + Send + Sync + 'static,
) -> Signal<String> {
    let locale = use_locale();
    Signal::derive(move || pick(Words::of(&locale.get())).to_owned())
}

/// Paneli inceltip genişleten düğme. Panel çalışma alanının üstündeyse onu gizler.\
/// The button that shrinks and widens the pane. It hides the pane if it is over the workspace.
#[component]
pub(crate) fn ShrinkButton(
    region: Region,
    #[prop(into)] look: Signal<PaneLook>,
    #[prop(into)] on_press: Callback<()>,
) -> impl IntoView {
    let icon = move || match (region, look.get() == PaneLook::Strip) {
        (Region::Bottom, false) => Icon::ChevronDown,
        (Region::Bottom, true) => Icon::ChevronUp,
        (Region::Details, false) | (Region::Navigation, true) => Icon::ChevronEnd,
        _ => Icon::ChevronStart,
    };
    let label = words(move |words| match look.get() {
        PaneLook::Over => region.toggle_name(words, true),
        now => region.shrink_name(words, now == PaneLook::Strip),
    });
    view! {
        <IconButton
            icon=Signal::derive(icon)
            label
            on_press
            attr:data-shrink=region.id()
        />
    }
}
