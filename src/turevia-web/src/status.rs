use leptos::prelude::*;
use turevia_locale::{Locale, Value, fill};
use turevia_messages::Words;
use turevia_theme::{Icon, Tone};

use crate::css::css;
use crate::notice::ToneMark;
use crate::{IconView, text, use_locale};

/// Yazının içine konacak sayı.\
/// The number to put into a text.
pub(crate) fn number(count: usize) -> Value {
    i64::try_from(count).unwrap_or(i64::MAX).into()
}

/// Yüzdenin dildeki yazılışı.\
/// How the percentage is written in the language.
pub(crate) fn percent(value: impl Into<i64>, locale: &Locale) -> String {
    let words = Words::of(locale);
    fill(words.percent, locale, &[("value", value.into().into())])
}

/// Sorun bitene kadar kalan uyarı şeridi. Çözüm düğmesi çocuk olarak verilir.\
/// An alert strip that stays until the problem is over. The button that solves it is given as a
/// child.
#[component]
pub fn Alert(
    /// Türü.\
    /// Its kind.
    #[prop(default = Tone::Warning)]
    tone: Tone,
    /// Yazısı.\
    /// Its text.
    #[prop(into)]
    text: Signal<String>,
    /// Sonundaki düğme.\
    /// The button at its end.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    view! {
        <div
            class=format!("tv-alert tv-tone-{}", tone.id())
            role=if tone == Tone::Danger { "alert" } else { "status" }
        >
            <ToneMark tone />
            <p dir="auto">{move || text.get()}</p>
            {children.map(|children| children())}
        </div>
    }
}

/// İlerleme çizgisi: işin adı ve yüzdesi.\
/// Progress line: the name of the work and its percentage.
#[component]
pub fn Progress(
    /// İşin adı.\
    /// The name of the work.
    #[prop(into)]
    label: Signal<String>,
    /// 0 ile 100 arasında yüzde; süresi bilinmeyen işte `None`.\
    /// The percentage from 0 to 100; `None` for work whose length is not known.
    #[prop(optional, into)]
    value: Signal<Option<u8>>,
) -> impl IntoView {
    let locale = use_locale();
    let written = move || {
        value
            .get()
            .map(|value| percent(value.min(100), &locale.get()))
    };
    view! {
        <div class="tv-progress">
            <span dir="auto">{move || label.get()}</span>
            <span class="tv-value" aria-hidden="true">
                {written}
            </span>
            <Line label value />
        </div>
    }
}

/// İlerlemenin çizgisi. Yüzde bilinmiyorsa hareket eder.\
/// The line of the progress. It moves if the percentage is not known.
#[component]
pub(crate) fn Line(
    #[prop(into)] label: Signal<String>,
    #[prop(into)] value: Signal<Option<u8>>,
) -> impl IntoView {
    let locale = use_locale();
    let value = move || value.get().map(|value| value.min(100));
    view! {
        <div
            class="tv-line"
            class:tv-moving=move || value().is_none()
            role="progressbar"
            aria-label=move || label.get()
            aria-valuemin="0"
            aria-valuemax="100"
            aria-valuenow=move || value().map(|value| value.to_string())
            aria-valuetext=move || value().map(|value| percent(value, &locale.get()))
        >
            <div style=move || value().map(|value| css(format!("inline-size:{value}%")))></div>
        </div>
    }
}

/// Dönen simge ve yapılan işin adı. Çok kısa süren işte görünmez.\
/// A turning icon and the name of the work being done. It is not seen for very short work.
#[component]
pub fn Loading(
    /// İşin adı; verilmezse “Yükleniyor”.\
    /// The name of the work; “Loading” if it is not given.
    #[prop(optional, into)]
    label: MaybeProp<String>,
) -> impl IntoView {
    let loading = text(|w: &Words| w.loading);
    view! {
        <div class="tv-loading" role="status">
            <span class="tv-spinner"></span>
            <span dir="auto">{move || label.get().unwrap_or_else(|| loading.get())}</span>
        </div>
    }
}

/// Liste ilk kez yüklenirken satırların yerini tutan taslak.\
/// A placeholder that keeps the place of the rows while a list loads for the first time.
#[component]
pub fn Skeleton(
    /// Satır sayısı.\
    /// The number of rows.
    #[prop(default = 3)]
    rows: usize,
) -> impl IntoView {
    view! {
        <div class="tv-skeleton" role="status">
            <span class="tv-hidden">{text(|w: &Words| w.loading)}</span>
            {(0..rows).map(|_| view! { <div></div> }).collect_view()}
        </div>
    }
}

/// Durumu bir iki sözcükle yazan rozet.\
/// A badge that tells a state in a word or two.
#[component]
pub fn Badge(
    /// Yazısı.\
    /// Its text.
    #[prop(into)]
    label: Signal<String>,
    /// Türü.\
    /// Its kind.
    #[prop(optional, into)]
    tone: Signal<Tone>,
    /// Etkin durumu mu gösteriyor? Öyleyse temanın ana rengiyle doludur.\
    /// Does it show an active state? If so, it is filled with the accent color of the theme.
    #[prop(optional, into)]
    active: Signal<bool>,
) -> impl IntoView {
    let class = move || {
        let kind = if active.get() {
            "active"
        } else {
            tone.get().id()
        };
        format!("tv-badge tv-tone-{kind}")
    };
    view! {
        <span class=class dir="auto">
            {move || label.get()}
        </span>
    }
}

/// Öğenin köşesindeki sayı veya nokta. Sayı sıfırken görünmez.\
/// The number or dot at the corner of an item. It is not seen while the number is zero.
#[component]
pub fn CountBadge(
    /// Sayı.\
    /// The number.
    #[prop(into)]
    count: Signal<u32>,
    /// Ekran okuyucuda okunan tam adı: “3 okunmamış ileti”.\
    /// Its full name read by the screen reader: “3 unread messages”.
    #[prop(into)]
    label: Signal<String>,
    /// Sayı yerine nokta mı görünsün?\
    /// Should a dot be seen instead of the number?
    #[prop(optional)]
    dot: bool,
    /// Köşesinde durduğu öğe.\
    /// The item whose corner it is at.
    children: Children,
) -> impl IntoView {
    let locale = use_locale();
    let written = move || match count.get() {
        _ if dot => String::new(),
        count => turevia_shell::badge_text(count, &locale.get()),
    };
    view! {
        <span class="tv-corner">
            {children()}
            {move || {
                (count.get() > 0)
                    .then(|| {
                        view! {
                            <span class="tv-count-badge" class:tv-dot=dot aria-hidden="true" dir="ltr">
                                {written}
                            </span>
                            <span class="tv-hidden">{move || label.get()}</span>
                        }
                    })
            }}
        </span>
    }
}

/// Gösterilecek kayıt olmayınca görünen açıklama ve yapılabilecek iş.\
/// The explanation shown when there is nothing to show, and what can be done.
#[component]
pub fn EmptyState(
    /// Ne olmadığı.\
    /// What is missing.
    #[prop(into)]
    title: Signal<String>,
    /// Ne yapılabileceği.\
    /// What can be done.
    #[prop(optional, into)]
    text: MaybeProp<String>,
    /// Üstündeki simge.\
    /// The icon above it.
    #[prop(optional, into)]
    icon: Option<Icon>,
    /// Yapılabilecek işin düğmesi.\
    /// The button of what can be done.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    view! {
        <div class="tv-empty">
            {icon.map(|icon| view! { <IconView icon /> })}
            <strong dir="auto">{move || title.get()}</strong>
            {move || text.get().map(|text| view! { <p dir="auto">{text}</p> })}
            {children.map(|children| children())}
        </div>
    }
}
