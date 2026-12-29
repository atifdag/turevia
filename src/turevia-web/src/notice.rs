use std::fmt;
use std::sync::Arc;

use leptos::leptos_dom::helpers::{TimeoutHandle, set_timeout_with_handle};
use leptos::prelude::*;
use leptos::reactive::send_wrapper_ext::SendOption;
use leptos::wasm_bindgen::JsCast;
use turevia_messages::Words;
use turevia_shell::NoticeQueue;
use turevia_theme::{ButtonKind, Icon, Tone};
use web_sys::{HtmlElement, Node};

use crate::search_list::left;
use crate::{Button, IconButton, IconView, text};

/// Kısa süre görünen bildirim.
/// A notice that is seen for a short time.
///
/// ```
/// use turevia_web::Notice;
///
/// let deleted = Notice::success("Kayıt silindi").action("Geri al", || ());
/// ```
#[derive(Clone, Debug)]
pub struct Notice {
    tone: Tone,
    text: String,
    action: Option<(String, Run)>,
}

/// Düğmenin işi. Bildirimi açan bölüm ekrandan kalksa da çalışır.
/// The work of the button. It runs even if the part that opened the notice has left the screen.
#[derive(Clone)]
struct Run(Arc<dyn Fn() + Send + Sync>);

impl fmt::Debug for Run {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Run")
    }
}

impl Notice {
    /// Verilen türde bildirim.
    /// A notice of the given kind.
    #[must_use]
    pub fn new(tone: Tone, text: impl Into<String>) -> Self {
        Self {
            tone,
            text: text.into(),
            action: None,
        }
    }

    /// Biten iş.
    /// Work that is done.
    #[must_use]
    pub fn success(text: impl Into<String>) -> Self {
        Self::new(Tone::Success, text)
    }

    /// Olmayan iş; kullanıcı kapatana kadar kalır.
    /// Work that failed; it stays until the user closes it.
    #[must_use]
    pub fn error(text: impl Into<String>) -> Self {
        Self::new(Tone::Danger, text)
    }

    /// Bildirimin tek düğmesi; basınca bildirim kapanır.
    /// The single button of the notice; pressing it closes the notice.
    #[must_use]
    pub fn action(
        mut self,
        label: impl Into<String>,
        run: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        self.action = Some((label.into(), Run(Arc::new(run))));
        self
    }
}

/// `ThemeRoot` içindeki bildirimler.
/// The notices inside `ThemeRoot`.
#[derive(Clone, Copy, Debug)]
pub struct Notices(RwSignal<NoticeQueue<Notice>>);

impl Notices {
    pub(crate) fn new() -> Self {
        Self(RwSignal::new(NoticeQueue::default()))
    }

    /// Bildirimi gösterir; onu kapatmaya yarayan numarasını verir.
    /// Shows the notice; gives its number, which can be used to close it.
    pub fn show(self, notice: Notice) -> u64 {
        let stays = notice.tone == Tone::Danger;
        let id = self.0.try_update(|queue| queue.push(notice, stays));
        id.unwrap_or_default()
    }

    /// Bildirimi kapatır.
    /// Closes the notice.
    pub fn close(self, id: u64) {
        self.0.update(|queue| queue.close(id));
    }
}

/// Bildirim göstermek için. `ThemeRoot` içinde çağrılır.
/// For showing notices. It is called inside `ThemeRoot`.
///
/// # Panics
///
/// `ThemeRoot` dışında çağrılırsa.
/// If it is called outside `ThemeRoot`.
#[must_use]
pub fn use_notices() -> Notices {
    use_context().expect("use_notices yalnız ThemeRoot içinde çağrılır")
}

/// Türün ekran okuyucuda okunan adı.
/// The name of the kind read by the screen reader.
pub(crate) fn tone_name(tone: Tone) -> Option<Signal<String>> {
    match tone {
        Tone::Plain => None,
        Tone::Info => Some(text(|w: &Words| w.info)),
        Tone::Success => Some(text(|w: &Words| w.success)),
        Tone::Warning => Some(text(|w: &Words| w.warning)),
        Tone::Danger => Some(text(|w: &Words| w.error)),
    }
}

/// Türün simgesi ve ekran okuyucuda okunan adı.
/// The icon of the kind and its name read by the screen reader.
#[component]
pub(crate) fn ToneMark(tone: Tone) -> impl IntoView {
    view! {
        {tone.icon().map(|icon| view! { <IconView icon /> })}
        {tone_name(tone)
            .map(|name| view! { <span class="tv-hidden">{move || name.get()} ": "</span> })}
    }
}

/// Bildirimlerin durduğu köşe.
/// The corner where the notices are.
#[component]
pub(crate) fn NoticeCorner(notices: Notices) -> impl IntoView {
    // Bildirim kapanınca odak, bildirimlere gelmeden önceki yerine döner.
    // When a notice closes the focus returns to where it was before it came to the notices.
    let before = StoredValue::new(SendOption::<HtmlElement>::new(None));
    let close = move |id: u64| {
        notices.close(id);
        before.with_value(|before| {
            if let Some(before) = before.as_ref() {
                let _ = before.focus();
            }
        });
    };
    let row = move |id: u64| {
        let notice = notices.0.with_untracked(|queue| {
            let one = queue.shown().iter().find(|one| one.id == id);
            one.map(|one| one.notice.clone())
        });
        notice.map(|notice| one_notice(notice, notices, id, Callback::new(close)))
    };
    view! {
        <section
            class="tv-notices"
            aria-label=text(|w: &Words| w.notices)
            on:focusin=move |event| {
                let from = event.related_target().and_then(|one| one.dyn_into::<HtmlElement>().ok());
                let inside = event.current_target().and_then(|one| one.dyn_into::<Node>().ok());
                if from.is_some() && !inside.is_some_and(|inside| inside.contains(from.as_ref().map(AsRef::as_ref))) {
                    before.set_value(SendOption::new(from));
                }
            }
        >
            <div aria-live="polite">
                <For
                    each=move || {
                        notices.0.with(|queue| {
                            queue.shown().iter().map(|one| one.id).collect::<Vec<_>>()
                        })
                    }
                    key=|id| *id
                    children=row
                />
            </div>
        </section>
    }
}

fn one_notice(notice: Notice, notices: Notices, id: u64, close: Callback<u64>) -> impl IntoView {
    let Notice { tone, text, action } = notice;
    let stays = tone == Tone::Danger;
    let time = NoticeQueue::<Notice>::time(action.is_some());
    let timer = StoredValue::new(None::<TimeoutHandle>);
    let stop = move || {
        if let Some(Some(timer)) = timer.try_update_value(Option::take) {
            timer.clear();
        }
    };
    let start = move || {
        stop();
        if !stays {
            timer.set_value(set_timeout_with_handle(move || notices.close(id), time).ok());
        }
    };
    on_cleanup(stop);
    Effect::new(move |_| start());
    let inside = StoredValue::new((false, false));
    // Fare üstündeyken veya odak içindeyken süre durur, ikisi de çıkınca baştan başlar.
    // The time stops while the mouse is over it or the focus is in it, and starts again when both
    // have left.
    let watch = move |change: fn(&mut (bool, bool), bool), on: bool| {
        inside.update_value(|inside| change(inside, on));
        if inside.get_value() == (false, false) {
            start();
        } else {
            stop();
        }
    };
    view! {
        <div
            class=format!("tv-notice tv-tone-{}", tone.id())
            role=stays.then_some("alert")
            on:pointerenter=move |_| watch(|inside, on| inside.0 = on, true)
            on:pointerleave=move |_| watch(|inside, on| inside.0 = on, false)
            on:focusin=move |_| watch(|inside, on| inside.1 = on, true)
            on:focusout=move |event| {
                if left(&event) {
                    watch(|inside, on| inside.1 = on, false);
                }
            }
        >
            <ToneMark tone />
            <p dir="auto">{text}</p>
            {action
                .map(|(label, run)| {
                    view! {
                        <Button
                            label
                            kind=ButtonKind::Quiet
                            on_press=move || {
                                close.run(id);
                                (run.0)();
                            }
                        />
                    }
                })}
            <IconButton
                icon=Icon::Close
                label=crate::text(|w: &Words| w.close)
                on_press=move || close.run(id)
            />
        </div>
    }
}
