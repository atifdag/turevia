//! Uygulamanın ayarları ve bir ayara kurumlar için sınır çizilen pencere. Her istek sunucudaki yeni
//! değerleri getirir.
//! The settings of the app and the window where a limit is set for the tenants on a setting. Every request
//! brings the new values on the server.

use gallery_common::{
    Current, GalleryTexts, limit_fields, limit_label, limit_options, rule_groups, rule_title,
};
use leptos::prelude::*;
use leptos::task::spawn_local;
use turevia::form::{Form, Values};
use turevia::messages::Words;
use turevia::theme::{ButtonKind, Icon};
use turevia::validation::Fault;
use turevia::web::{
    Actions, Button, Dialog, FaultView, FormField, FormView, Notice, SettingsView, Skeleton, text,
    use_locale, use_notices,
};
use turevia_api::write_form;

use crate::server;

#[component]
pub fn Settings() -> impl IntoView {
    let locale = use_locale();
    let now = RwSignal::new(None::<Result<Current, Fault>>);
    let load = move || {
        now.set(None);
        spawn_local(async move { now.set(Some(server::settings(locale.get_untracked()).await)) });
    };
    load();
    move || match now.get() {
        None => view! { <Skeleton rows=4 /> }.into_any(),
        Some(Err(fault)) => view! { <FaultView fault on_retry=load /> }.into_any(),
        Some(Ok(current)) => view! { <Screen current /> }.into_any(),
    }
}

#[component]
fn Screen(current: Current) -> impl IntoView {
    let (locale, notices) = (use_locale(), use_notices());
    let form = RwSignal::new(current.form(locale.get_untracked()));
    let now = RwSignal::new(current);
    // Sınır penceresindeki ayar ve formu.
    // The setting in the limit window and its form.
    let limited = RwSignal::new(None::<&'static str>);
    let limit = RwSignal::new(Form::new(locale.get_untracked(), []));

    let tell = move |fault: &Fault| {
        notices.show(Notice::fault(fault, &locale.get_untracked()));
    };
    let saved = move |next: Current| {
        now.set(next);
        let texts = GalleryTexts::of(&locale.get_untracked());
        notices.show(Notice::success(texts.notice_saved));
    };
    // Alan hataları kutuların altına yazılır; yazılacak başka şey varsa bildirim çıkar.
    // Field errors are written below the boxes; a notice is shown if there is anything else.
    let refused = move |form: RwSignal<Form>, fault: &Fault| {
        if form.try_update(|form| form.receive(fault)) == Some(false) {
            tell(fault);
        }
    };
    let save = move |_: Values| {
        let body = form.with_untracked(write_form);
        spawn_local(async move {
            match server::save_settings(body, locale.get_untracked()).await {
                Ok(next) => {
                    form.update(|form| {
                        form.finish(true);
                        next.clear_secrets(form);
                    });
                    saved(next);
                }
                Err(fault) => refused(form, &fault),
            }
        });
    };
    let back = move |name: &'static str| {
        spawn_local(async move {
            match server::leave_setting(name, locale.get_untracked()).await {
                Ok(next) => {
                    form.update(|form| next.refresh(form, name));
                    saved(next);
                }
                Err(fault) => tell(&fault),
            }
        });
    };
    let open = move |name: &'static str| {
        let own = now.with_untracked(|now| now.limit_form(name, locale.get_untracked()));
        if let Some(own) = own {
            limit.set(own);
            limited.set(Some(name));
        }
    };
    let save_limit = move |_: Values| {
        let Some(name) = limited.get_untracked() else {
            return;
        };
        let body = limit.with_untracked(write_form);
        spawn_local(async move {
            match server::save_limit(name, body, locale.get_untracked()).await {
                Ok(next) => {
                    limited.set(None);
                    saved(next);
                }
                Err(fault) => refused(limit, &fault),
            }
        });
    };
    let title = move || {
        let locale = locale.get();
        let name = rule_title(limited.get().unwrap_or_default(), &locale);
        format!("{}: {name}", Words::of(&locale).tenant_limit)
    };
    let field = move |name: &'static str| {
        let label = Signal::derive(move || limit_label(name, &locale.get()));
        view! { <FormField name label options=limit_options() marked=false /> }
    };
    view! {
        <SettingsView
            id="settings"
            form
            groups=Signal::derive(move || now.with(|now| rule_groups(now, &locale.get())))
            on_submit=save
            on_back=back
            on_limit=open
        />
        <Dialog
            open=Signal::derive(move || limited.with(Option::is_some))
            title=Signal::derive(title)
            on_close=move || limited.set(None)
        >
            <FormView id="limit" form=limit on_submit=save_limit>
                // Ayar değişince alanlar da değişir: sayıda iki sınır, seçenekte açık bırakılanlar.
                // The fields change with the setting: two limits for a number, the open ones for options.
                {move || {
                    limited.track();
                    let fields = limit.with_untracked(limit_fields);
                    fields.into_iter().map(field).collect_view()
                }}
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
        </Dialog>
    }
}
