use leptos::prelude::*;
use turevia_data::{Column, ColumnKind, Filter, Table};
use turevia_form::{Field, Form};
use turevia_locale::Locale;
use turevia_messages::Words;
use turevia_theme::{ButtonKind, Icon};
use turevia_validation::{DateRule, MoneyRule, NumberRule};

use crate::choice::Options;
use crate::{
    Button, Checks, FormField, FormView, IconButton, IconView, PopupButton, text, use_locale,
};

/// Tablonun üstündeki arama kutusu ve filtreler. Yazılan ve işaretlenen listeyi hemen süzer.
/// The search box and the filters above a table. What is typed and ticked narrows the list at
/// once.
#[component]
pub fn FilterBar(
    /// Tablonun durumu.
    /// The state of the table.
    table: RwSignal<Table>,
    /// Sütunun başlığı.
    /// The heading of the column.
    #[prop(into)]
    heading: Callback<&'static str, String>,
    /// Seçenek sütununun seçenekleri.
    /// The options of a choice column.
    #[prop(optional, into)]
    options: Option<Callback<&'static str, Options>>,
    /// Filtre ekleme düğmesinde yalnız simgeyi gösterir.
    /// Shows only the icon on the add-filter button.
    #[prop(optional)]
    only_icon: bool,
) -> impl IntoView {
    let search = text(|w: &Words| w.search);
    let filterable: Vec<Column> = table.with_untracked(|table| {
        let columns = table.columns().filter(|column| column.is_filtered());
        columns.copied().collect()
    });
    let columns = StoredValue::new(filterable);
    // Menüden yeni seçilen filtrenin penceresi açık gelir.
    // The window of a filter just chosen from the menu comes open.
    let fresh = RwSignal::new(None::<&'static str>);
    let choosing = RwSignal::new(false);
    let chosen = Memo::new(move |_| {
        let ids = |table: &Table| {
            table
                .filters()
                .iter()
                .map(|(id, _)| *id)
                .collect::<Vec<_>>()
        };
        table.with(ids)
    });
    let left = move || {
        let chosen = chosen.get();
        let mut all = columns.get_value();
        all.retain(|column| !chosen.contains(&column.id()));
        all
    };
    let add = move |id: &'static str| {
        fresh.set(Some(id));
        choosing.set(false);
        table.update(|table| table.add_filter(id));
    };
    let menu = move || {
        let row = move |column: Column| {
            view! {
                <button type="button" class="tv-row" on:click=move |_| add(column.id())>
                    <span dir="auto">{move || heading.run(column.id())}</span>
                </button>
            }
        };
        left().into_iter().map(row).collect_view()
    };
    let tag = move |id: &'static str| {
        let column = columns.with_value(|all| all.iter().copied().find(|one| one.id() == id));
        column.map(|column| view! { <FilterTag table column heading options fresh /> })
    };
    view! {
        <div class="tv-card tv-filters">
            <div class="tv-box">
                <IconView icon=Icon::Search />
                <input
                    type="search"
                    dir="auto"
                    placeholder=move || search.get()
                    aria-label=move || search.get()
                    prop:value=move || table.with(|table| table.searched().to_owned())
                    on:input=move |event| {
                        let typed = event_target_value(&event);
                        table.update(|table| table.search(typed));
                    }
                />
            </div>
            {columns
                .with_value(|all| !all.is_empty())
                .then(|| {
                    view! {
                        <PopupButton
                            label=text(|w: &Words| w.add_filter)
                            icon=Icon::Filter
                            only_icon
                            kind=ButtonKind::Secondary
                            open=choosing
                            disabled=Signal::derive(move || left().is_empty())
                        >
                            {menu}
                        </PopupButton>
                    }
                })}
            <Show when=move || {
                !chosen.with(Vec::is_empty) || table.with(Table::is_filtered)
            }>
                <div class="tv-filter-tags">
                    <For each=move || chosen.get() key=|id| *id children=tag />
                    <Button
                        label=text(|w: &Words| w.clear)
                        kind=ButtonKind::Quiet
                        on_press=move || table.update(Table::clear_filters)
                    />
                </div>
            </Show>
        </div>
    }
    .into_any()
}

/// “Şehir: Konya” gibi bir etiket; basınca değerleri açılır, çarpısı filtreyi kaldırır.
/// A tag such as “City: Konya”; pressing it opens the values and its cross removes the filter.
#[component]
fn FilterTag(
    table: RwSignal<Table>,
    column: Column,
    heading: Callback<&'static str, String>,
    options: Option<Callback<&'static str, Options>>,
    fresh: RwSignal<Option<&'static str>>,
) -> impl IntoView {
    let id = column.id();
    let locale = use_locale();
    let open = RwSignal::new(fresh.get_untracked() == Some(id));
    let options = Signal::derive(move || options.map(|get| get.run(id)).unwrap_or_default());
    let filter = Memo::new(move |_| table.with(|table| table.filter(id).cloned()));
    let label = Signal::derive(move || {
        let name = heading.run(id);
        let value = filter.with(|filter| {
            let filter = filter.as_ref()?;
            describe(filter, column.kind(), &options.get(), &locale.get())
        });
        value.map_or_else(|| name.clone(), |value| format!("{name}: {value}"))
    });
    let remove = text(|w: &Words| w.remove);
    let inside = move || {
        if column.kind() == ColumnKind::Choice {
            let selected = Signal::derive(move || match filter.get() {
                Some(Filter::OneOf(chosen)) => chosen,
                _ => Vec::new(),
            });
            let toggle = move |one: String| table.update(|table| table.toggle_choice(id, &one));
            return view! {
                <Checks
                    label=Signal::derive(move || heading.run(id))
                    options
                    selected
                    on_toggle=toggle
                />
            }
            .into_any();
        }
        view! { <Limits table column filter=filter.get_untracked() /> }.into_any()
    };
    view! {
        <span class="tv-tag">
            <PopupButton label open>
                <strong class="tv-window-title" aria-hidden="true">
                    {move || heading.run(id)}
                </strong>
                {inside}
            </PopupButton>
            <IconButton
                icon=Icon::Close
                label=Signal::derive(move || format!("{}: {}", remove.get(), heading.run(id)))
                on_press=move || table.update(|table| table.remove_filter(id))
            />
        </span>
    }
    .into_any()
}

/// Alt ve üst sınırın yazıldığı iki kutu.
/// The two boxes for the lower and the upper limit.
#[component]
fn Limits(table: RwSignal<Table>, column: Column, filter: Option<Filter>) -> impl IntoView {
    let days = column.kind() == ColumnKind::Date;
    let field = |name| match column.kind() {
        ColumnKind::Money(currency) => Field::money(name, MoneyRule::new(currency).min(i64::MIN)),
        ColumnKind::Number(decimals) => {
            Field::number(name, NumberRule::new(decimals).min(i64::MIN))
        }
        _ => Field::date(name, DateRule::new()),
    };
    let mut form = Form::new(
        use_locale().get_untracked(),
        [field("first"), field("last")],
    );
    match filter {
        Some(Filter::Between(first, last)) => {
            for (name, value) in [("first", first), ("last", last)] {
                if let Some(value) = value {
                    form.set(name, value);
                }
            }
        }
        Some(Filter::Days(first, last)) => {
            for (name, value) in [("first", first), ("last", last)] {
                if let Some(value) = value {
                    form.set(name, value);
                }
            }
        }
        _ => {}
    }
    let form = RwSignal::new(form);
    let written = Memo::new(move |_| {
        let values = form.with(Form::values);
        if days {
            Filter::Days(values.date("first"), values.date("last"))
        } else {
            Filter::Between(values.number("first"), values.number("last"))
        }
    });
    Effect::new(move |_| {
        let filter = written.get();
        table.update(|table| table.set_filter(column.id(), filter));
    });
    let (first, last) = if days {
        (text(|w: &Words| w.first_day), text(|w: &Words| w.last_day))
    } else {
        (text(|w: &Words| w.at_least), text(|w: &Words| w.at_most))
    };
    view! {
        <FormView id=format!("filter-{}", column.id()) form on_submit=move |_| {
            form.update(|form| form.finish(true));
        }>
            <FormField name="first" label=first marked=false />
            <FormField name="last" label=last marked=false />
        </FormView>
    }
    .into_any()
}

/// Filtrenin değeri, etikette göründüğü gibi.
/// The value of the filter as seen in the tag.
fn describe(
    filter: &Filter,
    kind: ColumnKind,
    options: &Options,
    locale: &Locale,
) -> Option<String> {
    let limits = |first: Option<String>, last: Option<String>| match (first, last) {
        (Some(first), Some(last)) => Some(format!("{first} – {last}")),
        (Some(first), None) => Some(format!("≥ {first}")),
        (None, Some(last)) => Some(format!("≤ {last}")),
        (None, None) => None,
    };
    match filter {
        Filter::OneOf(chosen) => {
            let mut names = Vec::new();
            for id in chosen {
                let found = options.iter().find(|(one, _)| one == id);
                names.push(found.map_or(id.as_str(), |(_, label)| label));
            }
            let comma = if locale.direction == turevia_locale::Direction::RightToLeft {
                "، "
            } else {
                ", "
            };
            (!names.is_empty()).then(|| names.join(comma))
        }
        Filter::Between(first, last) => {
            let write = |value: i64| turevia_data::Cell::from(value).format(kind, locale);
            limits(first.map(write), last.map(write))
        }
        Filter::Days(first, last) => {
            let write = |day| locale.dates.format(day);
            limits(first.map(write), last.map(write))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use turevia_locale::Date;

    #[test]
    fn a_tag_tells_the_value_of_its_filter() {
        let options = vec![
            ("konya".to_owned(), "Konya".to_owned()),
            ("izmir".to_owned(), "İzmir".to_owned()),
        ];
        let tell = |filter, kind| describe(&filter, kind, &options, &Locale::TURKISH);
        let chosen = |ids: &[&str]| Filter::OneOf(ids.iter().map(|&id| id.to_owned()).collect());
        assert_eq!(tell(chosen(&[]), ColumnKind::Choice), None);
        assert_eq!(
            tell(chosen(&["izmir", "konya"]), ColumnKind::Choice).unwrap(),
            "İzmir, Konya"
        );
        let number = ColumnKind::Number(0);
        assert_eq!(
            tell(Filter::Between(Some(1_000), None), number).unwrap(),
            "≥ 1.000"
        );
        assert_eq!(
            tell(Filter::Between(Some(1), Some(5)), number).unwrap(),
            "1 – 5"
        );
        let day = Date::new(2026, 5, 3);
        assert_eq!(
            tell(Filter::Days(None, day), ColumnKind::Date).unwrap(),
            "≤ 03.05.2026"
        );
    }
}
