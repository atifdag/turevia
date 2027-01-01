use leptos::prelude::*;

use turevia_theme::Icon;

use crate::choice::mirror_arrows;
use crate::{IconView, use_locale};

/// Yan yana duran, biri hep seçili olan seçenekler.\
/// Options side by side, one of which is always selected.
#[component]
pub fn Segments<T>(
    /// Seçeneklerin sayfada tek olan ortak adı.\
    /// The name shared by the options, unique on the page.
    #[prop(into)]
    name: String,
    /// Ekran okuyucuda okunan adı.\
    /// The name read by the screen reader.
    #[prop(into)]
    label: Signal<String>,
    /// Değerler ve yazıları.\
    /// The values and their texts.
    #[prop(into)]
    options: Signal<Vec<(T, String)>>,
    /// Seçili değer.\
    /// The selected value.
    #[prop(into)]
    selected: Signal<T>,
    /// Başka bir değer seçilince yapılacak iş.\
    /// What to do when another value is selected.
    #[prop(into)]
    on_select: Callback<T>,
    /// Değerin, yazısının önünde duran simgesi.\
    /// The icon of a value, in front of its text.
    #[prop(optional, into)]
    icon: Option<Callback<T, Icon>>,
) -> impl IntoView
where
    T: Clone + PartialEq + Send + Sync + 'static,
{
    let locale = use_locale();
    let option = move |index: usize| {
        let checked = move || {
            options.with(|options| {
                options
                    .get(index)
                    .is_some_and(|(value, _)| selected.with(|selected| selected == value))
            })
        };
        let select = move |_| {
            let value = options.with_untracked(|options| options.get(index).cloned());
            if let Some((value, _)) = value {
                on_select.run(value);
            }
        };
        let text = move || options.with(|options| options.get(index).map(|(_, text)| text.clone()));
        let icon = move || {
            let value = options.with(|options| options.get(index).map(|(value, _)| value.clone()));
            let icon = icon.zip(value).map(|(icon, value)| icon.run(value));
            icon.map(|icon| view! { <IconView icon /> })
        };
        view! {
            <label class="tv-segment">
                <input
                    type="radio"
                    name=name.clone()
                    checked=checked
                    prop:checked=checked
                    on:change=select
                />
                {icon}
                <span dir="auto">{text}</span>
            </label>
        }
    };
    // Yazılar değişince öğeler yeniden kurulmaz; kurulsaydı klavye odağı kaybolurdu.
    // The items are not rebuilt when the texts change; if they were, the keyboard focus would be
    // lost.
    view! {
        <div
            class="tv-segments"
            role="radiogroup"
            aria-label=move || label.get()
            on:keydown=move |event| mirror_arrows(&event, locale.get_untracked())
        >
            <For
                each=move || 0..options.with(Vec::len)
                key=|index| *index
                children=option
            />
        </div>
    }
}
