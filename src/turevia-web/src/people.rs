//! Etiketler, kişiler ve iletilerin zamanı.
//! Labels, people and the time of messages.

use leptos::prelude::*;
use turevia_locale::{Date, DateTime, Locale};
use turevia_messages::{CalendarWords, Words};
use turevia_screens::DayName;

use crate::{Avatar, text};

/// Renkli kısa etiket. Rengi süstür, anlamı yazısındadır.
/// A short colored label. Its color is decoration and its meaning is in its text.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Tag {
    /// Değişmeyen kısa adı.
    /// Its short name that never changes.
    pub id: String,
    /// Yazısı.
    /// Its text.
    pub label: String,
    /// Rengi, 0 ile 5 arasında bir sıra.
    /// Its color, a place from 0 to 5.
    pub color: u8,
}

impl Tag {
    /// Etiketi kurar.
    /// Builds the label.
    pub fn new(id: impl Into<String>, label: impl Into<String>, color: u8) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            color,
        }
    }
}

/// Zemin renginin stili.
/// The style of the ground color.
pub(crate) fn tint(color: u8) -> String {
    format!("--tint:var(--tv-series-{})", color % 6 + 1)
}

/// Etiketlerin satırı.
/// The row of labels.
#[component]
pub fn Tags(
    /// Etiketler.
    /// The labels.
    tags: Vec<Tag>,
) -> impl IntoView {
    let tag = |tag: Tag| {
        view! {
            <span class="tv-tag" style=tint(tag.color) dir="auto">
                {tag.label}
            </span>
        }
    };
    view! { <span class="tv-tags">{tags.into_iter().map(tag).collect_view()}</span> }
}

/// Üst üste binen kişi resimleri; sığmayanların sayısı sonda yazar.
/// Overlapping pictures of people; the number of the ones that do not fit is at the end.
#[component]
pub fn People(
    /// Kişilerin adları.
    /// The names of the people.
    names: Vec<String>,
    /// En çok kaç resim görünür?
    /// How many pictures are seen at most?
    #[prop(default = 3)]
    most: usize,
) -> impl IntoView {
    let rest = names.len().saturating_sub(most);
    let hidden = names
        .iter()
        .skip(most)
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    let shown = names
        .into_iter()
        .take(most)
        .map(|name| view! { <Avatar name /> })
        .collect_view();
    view! {
        <span class="tv-people">
            {shown}
            {(rest > 0)
                .then(|| {
                    view! {
                        <span class="tv-avatar" role="img" aria-label=hidden.clone() title=hidden>
                            {format!("+{rest}")}
                        </span>
                    }
                })}
        </span>
    }
}

/// Kişinin resmi, adı, kısa bilgisi ve sonunda düğmeleri.
/// The picture, the name and a short detail of a person with buttons at the end.
#[component]
pub fn PersonCard(
    /// Adı.
    /// The name.
    #[prop(into)]
    name: String,
    /// Kısa bilgisi, örneğin görevi.
    /// A short detail, for example the job.
    #[prop(optional, into)]
    detail: MaybeProp<String>,
    /// Resmin adresi.
    /// The address of the picture.
    #[prop(optional, into)]
    picture: Option<String>,
    /// Düğmeleri.
    /// The buttons.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let face = match picture {
        Some(picture) => view! { <Avatar name=name.clone() picture /> }.into_any(),
        None => view! { <Avatar name=name.clone() /> }.into_any(),
    };
    view! {
        <div class="tv-person">
            {face} <div class="tv-person-text">
                <strong dir="auto">{name}</strong>
                {move || detail.get().map(|detail| view! { <small dir="auto">{detail}</small> })}
            </div> {children.map(|children| children())}
        </div>
    }
}

/// Günün başlıkta yazan adı.
/// The name of the day written in a heading.
pub(crate) fn day_text(day: DayName, locale: &Locale) -> String {
    let words = Words::of(locale);
    match day {
        DayName::Today => words.today.to_owned(),
        DayName::Yesterday => words.yesterday.to_owned(),
        DayName::On(day) => {
            format!("{} {}", day.day(), CalendarWords::of(locale).month(day))
        }
    }
}

/// Listede yazan zaman: bugünse saat, dünse “Dün”, daha eskiyse tarih.
/// The time written in a list: the hour if today, “Yesterday” if so, otherwise the date.
pub(crate) fn short_moment(at: DateTime, today: Option<Date>, locale: &Locale) -> String {
    match today.map(|today| DayName::of(at.date, today)) {
        Some(DayName::Today) => locale.times.format(at.time),
        Some(DayName::Yesterday) => Words::of(locale).yesterday.to_owned(),
        _ => locale.dates.format(at.date),
    }
}

/// Arama kutusu.
/// The search box.
#[component]
pub(crate) fn SearchBox(
    /// Aranan.
    /// What is searched for.
    #[prop(into)]
    value: Signal<String>,
    /// Yazılanı alır.
    /// Takes what was typed.
    #[prop(into)]
    on_search: Callback<String>,
) -> impl IntoView {
    let label = text(|w: &Words| w.search);
    view! {
        <div class="tv-box">
            <crate::IconView icon=turevia_theme::Icon::Search />
            <input
                type="search"
                dir="auto"
                placeholder=move || label.get()
                aria-label=move || label.get()
                prop:value=move || value.get()
                on:input=move |event| on_search.run(event_target_value(&event))
            />
        </div>
    }
}
