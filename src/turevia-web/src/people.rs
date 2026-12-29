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

/// Kişinin adı ve varsa resmi.
/// The name of a person and the picture if there is one.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Person {
    /// Adı.
    /// The name.
    pub name: String,
    /// Resmin adresi.
    /// The address of the picture.
    pub picture: Option<String>,
}

impl Person {
    /// Resimli kişi.
    /// A person with a picture.
    pub fn pictured(name: impl Into<String>, picture: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            picture: Some(picture.into()),
        }
    }

    pub(crate) fn face(&self) -> AnyView {
        let name = self.name.clone();
        match self.picture.clone() {
            Some(picture) => view! { <Avatar name picture /> }.into_any(),
            None => view! { <Avatar name /> }.into_any(),
        }
    }
}

impl<T: Into<String>> From<T> for Person {
    fn from(name: T) -> Self {
        Self {
            name: name.into(),
            picture: None,
        }
    }
}

/// Üst üste binen kişi resimleri; sığmayanların sayısı sonda yazar.
/// Overlapping pictures of people; the number of the ones that do not fit is at the end.
#[component]
pub fn People(
    /// Kişiler.
    /// The people.
    people: Vec<Person>,
    /// En çok kaç resim görünür?
    /// How many pictures are seen at most?
    #[prop(default = 3)]
    most: usize,
) -> impl IntoView {
    let rest = people.len().saturating_sub(most);
    let hidden: Vec<_> = people
        .iter()
        .skip(most)
        .map(|one| one.name.as_str())
        .collect();
    let hidden = hidden.join(", ");
    let shown = people.iter().take(most).map(Person::face).collect_view();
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

/// Listeyi kişilere göre süzen resimler. Basılan kişi seçilir, yeniden basılınca bırakılır; birkaç
/// kişi birlikte seçilebilir.
/// The pictures that filter a list by people. A pressed person is chosen and let go when pressed
/// again; several people can be chosen together.
#[component]
pub fn PeopleFilter(
    /// Ekran okuyucuda okunan adı.
    /// The name read by the screen reader.
    #[prop(into)]
    label: Signal<String>,
    /// Seçilebilen kişiler.
    /// The people that can be chosen.
    #[prop(into)]
    people: Signal<Vec<Person>>,
    /// Seçilenlerin adları. Boşsa süzme yoktur.
    /// The names of the chosen ones. If it is empty there is no filter.
    #[prop(into)]
    chosen: Signal<Vec<String>>,
    /// Seçim değişince yapılacak iş; yeni adları alır.
    /// What to do when the choice changes; takes the new names.
    #[prop(into)]
    on_change: Callback<Vec<String>>,
) -> impl IntoView {
    let one = move |person: Person| {
        let name = StoredValue::new(person.name.clone());
        let is_chosen = move || chosen.with(|chosen| name.with_value(|name| chosen.contains(name)));
        let press = move |_| {
            let mut chosen = chosen.get_untracked();
            let name = name.get_value();
            if let Some(at) = chosen.iter().position(|one| *one == name) {
                chosen.remove(at);
            } else {
                chosen.push(name);
            }
            on_change.run(chosen);
        };
        view! {
            <button
                type="button"
                class="tv-face"
                aria-pressed=move || if is_chosen() { "true" } else { "false" }
                title=person.name.clone()
                on:click=press
            >
                {person.face()}
            </button>
        }
    };
    view! {
        <div class="tv-faces" role="group" aria-label=move || label.get()>
            <For each=move || people.get() key=Clone::clone children=one />
        </div>
    }
    .into_any()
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
pub fn SearchBox(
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
