//! Değişiklik izi ve kurumun ayarları.
//! The record of changes and the settings of the organization.

use std::time::Duration;

use gallery_common::{
    Changes, Current, GalleryTexts, TODAY, history, history_heading, history_options,
    history_server, history_table, limit_fields, limit_label, limit_options, rule_groups,
    rule_title, rules,
};
use leptos::prelude::*;
use turevia::data::{Remote, Row};
use turevia::form::{Form, Values};
use turevia::messages::Words;
use turevia::theme::{ButtonKind, Icon};
use turevia::web::{
    Actions, Button, Dialog, FormField, FormView, HistoryView, Notice, Records, SettingsView, text,
    use_locale, use_notices,
};

use crate::data::pause;

/// Kimin neyi ne zaman değiştirdiği. Sunucunun yerine, kısa süre bekleyip yanıt veren bir işlev geçer.
/// Who changed what and when. A function that waits a little and answers stands in for the server.
#[component]
pub fn ChangeHistory() -> impl IntoView {
    let locale = use_locale();
    let table = RwSignal::new(history_table());
    let records = Records::new(table, Remote::growing(), move |query| async move {
        pause(Duration::from_millis(300)).await;
        Ok(history_server(&query, &locale.get_untracked()))
    });
    let moments = move |rows: Vec<Row>| history().moments(&rows, &locale.get());
    view! {
        <HistoryView
            records
            moments
            heading=move |column: &'static str| history_heading(column, &locale.get())
            options=move |column: &'static str| history_options(column, &locale.get())
            today=TODAY
        />
    }
}

/// Kurumun ayarları ve bir ayara kurumlar için sınır çizilen pencere. Gerçek uygulamada değerler sunucuda
/// durur.
/// The settings of the organization and the window where a limit is set for the tenants on a setting. In a
/// real app the values are on the server.
#[component]
pub fn OrgRules() -> impl IntoView {
    let (locale, notices) = (use_locale(), use_notices());
    let now = RwSignal::new(rules().defaults());
    let form = RwSignal::new(now.with_untracked(|now| now.form(locale.get_untracked())));
    let limited = RwSignal::new(None::<&'static str>);
    // Formdaki kurallar geçersiz değeri buraya ulaştırmaz.
    // The rules in the form do not let a wrong value come here.
    let change = move |changes: &Changes| {
        if let Ok(next) = now.with_untracked(|now| now.change(changes)) {
            now.set(next);
        }
    };
    let saved = move || {
        let texts = GalleryTexts::of(&locale.get_untracked());
        notices.show(Notice::success(texts.notice_saved));
    };
    let save = move |values: Values| {
        change(&now.with_untracked(|now| now.changes(&values)));
        form.update(|form| {
            form.finish(true);
            now.with_untracked(|now| now.clear_secrets(form));
        });
        saved();
    };
    let back = move |name: &'static str| {
        if let Some(changes) = rules().reset(name) {
            change(&changes);
            form.update(|form| now.with_untracked(|now| now.refresh(form, name)));
        }
    };
    let limit = Callback::new(move |(name, values): (&'static str, Values)| {
        if let Some(changes) = now.with_untracked(|now| now.limits(name, &values)) {
            change(&changes);
        }
        limited.set(None);
        saved();
    });
    view! {
        <SettingsView
            id="rules"
            form
            groups=Signal::derive(move || now.with(|now| rule_groups(now, &locale.get())))
            on_submit=save
            on_back=back
            on_limit=move |name: &'static str| limited.set(Some(name))
        />
        <LimitWindow now limited on_save=limit />
    }
}

#[component]
fn LimitWindow(
    now: RwSignal<Current>,
    limited: RwSignal<Option<&'static str>>,
    on_save: Callback<(&'static str, Values)>,
) -> impl IntoView {
    let locale = use_locale();
    let title = move || {
        let locale = locale.get();
        let name = limited.get().unwrap_or_default();
        format!(
            "{}: {}",
            Words::of(&locale).tenant_limit,
            rule_title(name, &locale)
        )
    };
    let inside = move |name: &'static str, form: Form| {
        let fields = limit_fields(&form);
        let form = RwSignal::new(form);
        let field = move |name: &'static str| {
            let label = Signal::derive(move || limit_label(name, &locale.get()));
            view! { <FormField name label options=limit_options() marked=false /> }
        };
        view! {
            <FormView id="limit" form on_submit=move |values| on_save.run((name, values))>
                {fields.into_iter().map(field).collect_view()}
                <Actions>
                    <Button
                        label=text(|w: &Words| w.cancel)
                        kind=ButtonKind::Quiet
                        on_press=move || limited.set(None)
                    />
                    <Button
                        label=text(|w: &Words| w.save)
                        kind=ButtonKind::Primary
                        icon=Icon::Save
                        submit=true
                    />
                </Actions>
            </FormView>
        }
    };
    view! {
        <Dialog
            open=Signal::derive(move || limited.with(Option::is_some))
            title=Signal::derive(title)
            on_close=move || limited.set(None)
        >
            {move || {
                let name = limited.get()?;
                let form = now.with_untracked(|now| now.limit_form(name, locale.get_untracked()))?;
                Some(inside(name, form))
            }}
        </Dialog>
    }
}
