//! Kayıt tutan örneğin web ekranı: sunucudan sayfa sayfa gelen müşteriler, ekleme, düzenleme ve
//! silme; kimin neyi değiştirdiği ve ayarlar. Önce `records-server`, sonra bu klasörde `trunk serve` çalıştırılır.
//! The web screen of the example that keeps records: customers that come from the server page by page,
//! adding, editing and deleting; who changed what, and the settings. First `records-server` is run and then `trunk serve` in this folder.

mod changes;
mod server;
mod settings;

use gallery_common::{
    GalleryTexts, customer_form, customer_heading, customer_options, customer_table, explain,
};
use leptos::prelude::*;
use leptos::task::spawn_local;
use turevia::data::{Cell, Remote, Row};
use turevia::form::{Values, Widget};
use turevia::messages::Words;
use turevia::theme::{ButtonKind, Icon, Look, Theme};
use turevia::validation::{Error, Fault};
use turevia::web::{
    Actions, Badge, Button, ConfirmDelete, Dialog, ExportRecords, FilterBar, FormField, FormView,
    Notice, Records, RowAction, TableView, Tabs, ThemeRoot, style, text, use_locale, use_notices,
};
use turevia::{data::Table, fonts};

use crate::changes::Changes;
use crate::server::Save;
use crate::settings::Settings;

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(App);
}

#[component]
fn App() -> impl IntoView {
    let look = RwSignal::new(Look::System);
    view! {
        <style inner_html=fonts::css(&fonts::ALL, "/fonts") + &style(&[Theme::TUREVIA])></style>
        <ThemeRoot theme=Theme::TUREVIA look>
            <main style="padding: 1rem; display: grid; gap: 1rem">
                <Pages />
            </main>
        </ThemeRoot>
    }
}

/// Üç sayfa; açılan sayfa verisini sunucudan yeniden ister.
/// The three pages; the page that is opened asks the server for its data again.
#[component]
fn Pages() -> impl IntoView {
    let (locale, page) = (use_locale(), RwSignal::new("customers"));
    let options = Signal::derive(move || {
        let texts = GalleryTexts::of(&locale.get());
        let names = [
            ("customers", texts.customers),
            ("changes", texts.stream_changes),
            ("settings", texts.org_settings),
        ];
        names.map(|(id, name)| (id, name.to_owned())).to_vec()
    });
    view! {
        <Tabs
            id="pages"
            label=text(|t: &GalleryTexts| t.title)
            options
            selected=page
            on_select=move |id| page.set(id)
        >
            {move || match page.get() {
                "changes" => view! { <Changes /> }.into_any(),
                "settings" => view! { <Settings /> }.into_any(),
                _ => view! { <Customers /> }.into_any(),
            }}
        </Tabs>
    }
}

#[component]
fn Customers() -> impl IntoView {
    let (locale, notices) = (use_locale(), use_notices());
    let table: RwSignal<Table> = RwSignal::new(customer_table());
    let records = Records::new(table, Remote::new(), move |query| {
        server::list(query, locale.get_untracked())
    });
    // Penceredeki kayıt: kısa adı ve formu; kısa adı olmayan yenidir.
    // The record in the window: its short name and its form; the one without a short name is new.
    let editing = RwSignal::new(None::<Option<String>>);
    let form = RwSignal::new(customer_form(locale.get_untracked(), None));
    let sent = StoredValue::new(Save::default());
    let deleting = RwSignal::new(None::<(String, String)>);

    let tell = move |fault: &Fault| notices.show(Notice::fault(fault, &locale.get_untracked()));
    let open = move |id: Option<String>, row: Option<&Row>| {
        form.set(customer_form(locale.get_untracked(), row));
        sent.set_value(Save::default());
        editing.set(Some(id));
    };
    let edit = move |id: String| {
        spawn_local(async move {
            match server::one(&id, locale.get_untracked()).await {
                Ok(row) => open(Some(id), Some(&row)),
                Err(fault) => {
                    tell(&fault);
                }
            }
        });
    };
    let save = move |_: Values| {
        let Some(id) = editing.get_untracked() else {
            return;
        };
        let request = form.with_untracked(|form| sent.try_update_value(|sent| sent.of(form)));
        let Some(request) = request else {
            return;
        };
        spawn_local(async move {
            match request.send(id, locale.get_untracked()).await {
                Ok(()) => {
                    form.update(|form| form.finish(true));
                    editing.set(None);
                    records.reload();
                    let texts = GalleryTexts::of(&locale.get_untracked());
                    notices.show(Notice::success(texts.notice_saved));
                }
                // Alan hataları kutuların altına yazılır; yazılacak başka şey varsa bildirim çıkar.
                // Field errors are written below the boxes; a notice is shown if there is anything else.
                Err(fault) => {
                    if form.try_update(|form| form.receive(&fault)) == Some(false) {
                        tell(&fault);
                    }
                }
            }
        });
    };
    let delete = move |id: String| {
        spawn_local(async move {
            match server::delete(&id, locale.get_untracked()).await {
                Ok(()) => records.reload(),
                Err(fault) => {
                    tell(&fault);
                }
            }
        });
    };

    let heading = move |column| customer_heading(column, &locale.get()).to_owned();
    let options = move |column| customer_options(column, &locale.get());
    let actions = Signal::derive(move || {
        let words = Words::of(&locale.get());
        let action = |id, label: &str, icon| RowAction {
            id,
            label: label.to_owned(),
            icon,
        };
        vec![
            action("edit", words.edit, Icon::Edit),
            action("delete", words.delete, Icon::Delete),
        ]
    });
    let act = move |(action, id): (&'static str, String)| {
        if action == "edit" {
            return edit(id);
        }
        let name = records.with(|remote| {
            let row = remote.rows().iter().find(|row| row.id == id)?;
            match row.cells.first() {
                Some(Cell::Text(name)) => Some(name.clone()),
                _ => None,
            }
        });
        deleting.set(name.map(|name| (id, name)));
    };
    let draw = move |(column, row): (&'static str, Row)| match row.cells.last() {
        Some(Cell::Choice(id, label)) if column == "state" => {
            let (label, active) = (label.clone(), id == "active");
            Some(view! { <Badge label active /> }.into_any())
        }
        _ => None,
    };
    let title = text(|t: &GalleryTexts| t.customers);
    let explain = move |error: Error| explain(error, &locale.get());
    let field = move |name: &'static str| {
        let label = Signal::derive(move || match name {
            "active" => GalleryTexts::of(&locale.get()).active.to_owned(),
            _ => heading(name),
        });
        let widget = if name == "active" {
            Widget::Switch
        } else {
            Widget::Auto
        };
        let options = Signal::derive(move || options(name));
        view! { <FormField name label options widget /> }
    };
    view! {
        <FilterBar table heading options />
        <TableView label=title table records heading draw actions on_action=act on_open=edit>
            <ExportRecords title records heading />
            <Button
                label=text(|t: &GalleryTexts| t.add_customer)
                icon=Icon::Add
                kind=ButtonKind::Primary
                on_press=move || open(None, None)
            />
        </TableView>
        <Dialog
            open=Signal::derive(move || editing.with(Option::is_some))
            title=Signal::derive(move || {
                let texts = GalleryTexts::of(&locale.get());
                let is_new = !matches!(editing.get(), Some(Some(_)));
                if is_new { texts.add_customer } else { texts.edit_customer }.to_owned()
            })
            wide=true
            on_close=move || editing.set(None)
        >
            <FormView id="customer" form on_submit=save explain>
                {["name", "city", "orders", "total", "joined", "active"]
                    .map(field)
                    .collect_view()}
                <Actions>
                    <Button
                        label=text(|w: &Words| w.cancel)
                        kind=ButtonKind::Quiet
                        on_press=move || editing.set(None)
                    />
                    <Button
                        label=text(|w: &Words| w.save)
                        kind=ButtonKind::Primary
                        icon=Icon::Save
                        submit=true
                    />
                </Actions>
            </FormView>
            // Kayıtlı müşterinin altında onun geçmişi durur.
            // The history of a saved customer stands below it.
            {move || {
                let customer = editing.get().flatten()?;
                let title = text(|w: &Words| w.history);
                Some(
                    view! {
                        <h3>{title}</h3>
                        <Changes customer />
                    },
                )
            }}
        </Dialog>
        <ConfirmDelete asked=deleting on_delete=delete />
    }
}
