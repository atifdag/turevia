use leptos::prelude::*;

/// Yan yana duran, biri hep seçili olan seçenekler.
#[component]
pub fn Segments<T>(
    /// Seçeneklerin sayfada tek olan ortak adı.
    #[prop(into)]
    name: String,
    /// Ekran okuyucuda okunan adı.
    #[prop(into)]
    label: Signal<String>,
    /// Değerler ve yazıları.
    #[prop(into)]
    options: Signal<Vec<(T, String)>>,
    /// Seçili değer.
    #[prop(into)]
    selected: Signal<T>,
    /// Başka bir değer seçilince yapılacak iş.
    #[prop(into)]
    on_select: Callback<T>,
) -> impl IntoView
where
    T: Clone + PartialEq + Send + Sync + 'static,
{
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
        view! {
            <label class="tv-segment">
                <input
                    type="radio"
                    name=name.clone()
                    checked=checked
                    prop:checked=checked
                    on:change=select
                />
                <span dir="auto">{text}</span>
            </label>
        }
    };
    // Yazılar değişince öğeler yeniden kurulmaz; kurulsaydı klavye odağı kaybolurdu.
    view! {
        <div class="tv-segments" role="radiogroup" aria-label=move || label.get()>
            <For
                each=move || 0..options.with(Vec::len)
                key=|index| *index
                children=option
            />
        </div>
    }
}
