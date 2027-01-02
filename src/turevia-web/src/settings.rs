use leptos::prelude::*;
use turevia_form::{Form, Kind, Values, Widget};
use turevia_messages::Words;
use turevia_screens::{SettingGroup, SettingLine};
use turevia_theme::{ButtonKind, Icon};
use turevia_validation::Error;

use crate::form::focus_later;
use crate::{Actions, Button, FormField, FormView, text};

/// Uygulamanın ayar ekranı: bölümlere ayrılmış ayarlar, her değerin nereden geldiği, kendi değerini bırakma
/// düğmesi ve sistem yöneticisi için sınır düğmesi. Değerler “Kaydet” ile birlikte gönderilir.\
/// The settings screen of an app: settings in parts, where each value comes from, a button that lets go of
/// the own value and a limit button for the system administrator. The values are sent together with
/// “Save”.
///
/// ```
/// use leptos::prelude::*;
/// use turevia_form::{Field, Form, Values};
/// use turevia_locale::Locale;
/// use turevia_screens::{SettingGroup, SettingLine};
/// use turevia_web::SettingsView;
///
/// #[component]
/// fn MailSettings() -> impl IntoView {
///     let form = RwSignal::new(Form::new(Locale::ENGLISH, [Field::checkbox("mail.remind")]));
///     let groups = RwSignal::new(vec![SettingGroup {
///         title: "Email".to_owned(),
///         settings: vec![SettingLine::new("mail.remind", "Send reminders").source("Default value")],
///     }]);
///     view! {
///         <SettingsView id="settings" form groups on_submit=move |values: Values| {
///             let _remind = values.flag("mail.remind");
///             form.update(|form| form.finish(true));
///         } />
///     }
/// }
/// ```
#[component]
pub fn SettingsView(
    /// Formun sayfada tek olan kimliği.\
    /// The identity of the form, unique on the page.
    #[prop(into)]
    id: String,
    /// Ayarların değerleri.\
    /// The values of the settings.
    form: RwSignal<Form>,
    /// Bölümler ve satırları.\
    /// The parts and their rows.
    #[prop(into)]
    groups: Signal<Vec<SettingGroup>>,
    /// Bütün alanlar doğru olunca değerleri alır. Kayıt bitince `Form::finish` çağrılır.\
    /// Takes the values once all fields are right. `Form::finish` is called when saving ends.
    #[prop(into)]
    on_submit: Callback<Values>,
    /// Kendi değerini bırakma düğmesine basılınca ayarın adını alır.\
    /// Takes the name of the setting when the button that lets go of the own value is pressed.
    #[prop(optional, into)]
    on_back: Option<Callback<&'static str>>,
    /// Sınır düğmesine basılınca ayarın adını alır.\
    /// Takes the name of the setting when the limit button is pressed.
    #[prop(optional, into)]
    on_limit: Option<Callback<&'static str>>,
    /// Uygulamanın kendi hata kodlarının cümlesi; `None` verirse hazır cümle kullanılır.\
    /// The sentence for the app's own error codes; the ready one is used if it gives `None`.
    #[prop(optional, into)]
    explain: Option<Callback<Error, Option<String>>>,
) -> impl IntoView {
    let own = StoredValue::new(id.clone());
    // Satırlar yalnız ayarların kendisi değişince yeniden kurulur; yazılar yerinde değişir ve odak
    // kaybolmaz.
    // The rows are made again only when the settings themselves change; the texts change in place and the
    // focus is not lost.
    let names = Memo::new(move |_| {
        let names = |group: &SettingGroup| {
            group
                .settings
                .iter()
                .map(|one| one.name)
                .collect::<Vec<_>>()
        };
        groups.with(|all| all.iter().map(names).collect::<Vec<_>>())
    });
    let row = move |name: &'static str| {
        let line = Memo::new(move |_| {
            groups.with(|all| {
                let found = all
                    .iter()
                    .flat_map(|group| &group.settings)
                    .find(|one| one.name == name);
                found.cloned().unwrap_or_else(|| SettingLine::new(name, ""))
            })
        });
        let switch = form.with_untracked(|form| matches!(form.field(name).kind(), Kind::Checkbox));
        let widget = if switch { Widget::Switch } else { Widget::Auto };
        let note = move || {
            let line = line.get();
            let notes = [Some(line.source), line.limit].into_iter().flatten();
            let notes: Vec<_> = notes.filter(|one| !one.is_empty()).collect();
            notes.join(" · ")
        };
        let label = Signal::derive(move || line.with(|line| line.label.clone()));
        let back = Signal::derive(move || line.with(|line| line.back.clone().unwrap_or_default()));
        let can_back = Memo::new(move |_| line.with(|line| line.back.is_some()));
        let can_limit = Memo::new(move |_| line.with(|line| line.limit.is_some()));
        let back = move || {
            on_back.filter(|_| can_back.get()).map(|on_back| {
                let press = move || {
                    // Düğme kendi değeriyle birlikte kalkar; odak ayarın kutusunda kalır.
                    // The button goes away with the own value; the focus stays on the box of the setting.
                    focus_later(own, name);
                    on_back.run(name);
                };
                view! {
                    <Button label=back kind=ButtonKind::Quiet icon=Icon::Undo tip=label on_press=press />
                }
            })
        };
        let limit = move || {
            on_limit.filter(|_| can_limit.get()).map(|on_limit| {
                view! {
                    <Button
                        label=text(|w: &Words| w.tenant_limit)
                        kind=ButtonKind::Quiet
                        icon=Icon::Lock
                        tip=label
                        on_press=move || on_limit.run(name)
                    />
                }
            })
        };
        view! {
            <div class="tv-setting-line">
                <FormField
                    name
                    label
                    marked=false
                    empty_row=false
                    widget
                    help=MaybeProp::derive(move || line.with(|line| line.help.clone()))
                    options=Signal::derive(move || line.with(|line| line.options.clone()))
                />
                <div class="tv-setting-foot">
                    <small dir="auto">{note}</small>
                    {back}
                    {limit}
                </div>
            </div>
        }
    };
    let parts = move || {
        let part = |(at, names): (usize, Vec<&'static str>)| {
            let title = move || groups.with(|all| all.get(at).map(|one| one.title.clone()));
            view! {
                <section class="tv-setting-part">
                    <h2 dir="auto">{title}</h2>
                    <div class="tv-card tv-settings">{names.into_iter().map(row).collect_view()}</div>
                </section>
            }
        };
        names.get().into_iter().enumerate().map(part).collect_view()
    };
    let inside = move || {
        view! {
            {parts}
            <Actions>
                <Button
                    label=text(|w: &Words| w.save)
                    kind=ButtonKind::Primary
                    icon=Icon::Save
                    busy=Signal::derive(move || form.with(Form::is_sending))
                    submit=true
                />
            </Actions>
        }
    };
    match explain {
        Some(explain) => {
            view! { <FormView id form on_submit explain>{inside()}</FormView> }.into_any()
        }
        None => view! { <FormView id form on_submit>{inside()}</FormView> }.into_any(),
    }
}
