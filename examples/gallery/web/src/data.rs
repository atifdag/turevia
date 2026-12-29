//! Veri parçaları: müşterilerin tablosu.
//! The data parts: the table of customers.

use gallery_common::{
    GalleryTexts, customer_form, customer_heading, customer_in, customer_options, customer_row,
    customer_table, customers,
};
use leptos::prelude::*;
use turevia::data::{Cell, Row};
use turevia::export::Report;
use turevia::form::{Form, Values, Widget};
use turevia::messages::Words;
use turevia::theme::{ButtonKind, Icon, Tone};
use turevia::web::{
    Actions, Badge, Button, Confirm, ConfirmDelete, Dialog, ExportMenu, FilterBar, FormField,
    FormView, Notice, RowAction, TableView, text, use_locale, use_notices,
};

/// Süzülen, sıralanan ve taşınan müşteri tablosu. Kayıtlar pencerede eklenir ve düzenlenir.
/// The customer table that is filtered, sorted and moved. Records are added and edited in a window.
#[component]
pub fn Customers() -> impl IntoView {
    let locale = use_locale();
    let table = RwSignal::new(customer_table());
    let all = RwSignal::new(customers(&locale.get_untracked()));
    let rows = Signal::derive(move || {
        let locale = locale.get();
        let all = all.get().into_iter();
        all.map(|row| customer_in(row, &locale)).collect::<Vec<_>>()
    });
    // Penceredeki kayıt: `Some(None)` yeni müşteridir.
    // The record in the window: `Some(None)` is a new customer.
    let editing = RwSignal::new(None::<Option<Row>>);
    let deleting = RwSignal::new(None::<(String, String)>);
    let heading = move |column| customer_heading(column, &locale.get()).to_owned();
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
    let open = move |id: String| {
        let row = all.with_untracked(|all| all.iter().find(|row| row.id == id).cloned());
        if row.is_some() {
            editing.set(Some(row));
        }
    };
    let act = move |(action, id): (&'static str, String)| {
        if action == "delete" {
            let name = all.with_untracked(|all| {
                let row = all.iter().find(|row| row.id == id)?;
                match &row.cells[0] {
                    Cell::Text(name) => Some(name.clone()),
                    _ => None,
                }
            });
            deleting.set(name.map(|name| (id, name)));
        } else {
            open(id);
        }
    };
    let shift = move |(moved, target): (String, String)| {
        all.update(|all| {
            let at = |id: &String| all.iter().position(|one| one.id == *id);
            if let (Some(from), Some(to)) = (at(&moved), at(&target)) {
                let one = all.remove(from);
                all.insert(to, one);
            }
        });
    };
    let draw = move |(column, row): (&'static str, Row)| {
        let Some(Cell::Choice(id, label)) = row.cells.last().cloned() else {
            return None;
        };
        let tone = if id == "active" {
            Tone::Success
        } else {
            Tone::Plain
        };
        (column == "state").then(|| view! { <Badge label tone /> }.into_any())
    };
    let report = move |()| {
        let locale = locale.get_untracked();
        let heading = |id| customer_heading(id, &locale).to_owned();
        let title = GalleryTexts::of(&locale).customers;
        let of = |table: &_| {
            rows.with_untracked(|rows| Report::of_table(title, table, rows, heading, &locale))
        };
        table.with_untracked(of)
    };
    view! {
        <section class="stack" id="customers" aria-labelledby="customers-title">
            <h2 id="customers-title" class="tv-hidden">{text(|t: &GalleryTexts| t.customers)}</h2>
            <FilterBar
                table
                heading
                options=move |column| customer_options(column, &locale.get())
            />
            <TableView
                label=text(|t: &GalleryTexts| t.customers)
                table
                rows
                heading
                draw
                pickable=true
                actions
                on_action=act
                on_open=open
                on_move=shift
                remember="gallery-customers"
            >
                <ExportMenu report=report />
                <Button
                    label=text(|t: &GalleryTexts| t.add_customer)
                    icon=Icon::Add
                    kind=ButtonKind::Primary
                    on_press=move || editing.set(Some(None))
                />
            </TableView>
            <CustomerWindow all editing />
            <ConfirmDelete
                asked=deleting
                on_delete=move |id| all.update(|all| all.retain(|one| one.id != id))
            />
        </section>
    }
}

/// Müşterinin eklendiği ve düzenlendiği pencere. Kaydedilmemiş değişiklik varken kapatılırsa
/// sorulur.
/// The window where a customer is added and edited. If it is closed while there are unsaved
/// changes, the user is asked.
#[component]
fn CustomerWindow(
    all: RwSignal<Vec<Row>>,
    editing: RwSignal<Option<Option<Row>>>,
) -> impl IntoView {
    let (locale, notices) = (use_locale(), use_notices());
    let form = RwSignal::new(customer_form(locale.get_untracked(), None));
    let asking = RwSignal::new(false);
    let count = StoredValue::new(0_usize);
    let close = move || {
        asking.set(false);
        editing.set(None);
    };
    let leave = move || {
        if form.with_untracked(Form::is_changed) {
            asking.set(true);
        } else {
            close();
        }
    };
    let save = move |values: Values| {
        let own = editing.get_untracked().flatten().map(|row| row.id);
        let locale = locale.get_untracked();
        all.update(|all| {
            let place = all
                .iter()
                .position(|row| own.as_ref().is_some_and(|id| *id == row.id));
            if let Some(place) = place {
                let id = all[place].id.clone();
                all[place] = customer_row(id, &values, &locale);
            } else {
                count.update_value(|count| *count += 1);
                let id = format!("new-{}", count.get_value());
                all.insert(0, customer_row(id, &values, &locale));
            }
        });
        form.update(|form| form.finish(true));
        close();
        notices.show(Notice::success(GalleryTexts::of(&locale).notice_saved));
    };
    let field = move |name: &'static str| {
        let label = Signal::derive(move || {
            let locale = locale.get();
            if name == "active" {
                GalleryTexts::of(&locale).active
            } else {
                customer_heading(name, &locale)
            }
            .to_owned()
        });
        let options = Signal::derive(move || customer_options(name, &locale.get()));
        let widget = if name == "active" {
            Widget::Switch
        } else {
            Widget::Auto
        };
        view! { <FormField name label options widget /> }
    };
    view! {
        <Dialog
            open=Signal::derive(move || editing.with(Option::is_some))
            title=Signal::derive(move || {
                let texts = GalleryTexts::of(&locale.get());
                let is_new = !matches!(editing.get(), Some(Some(_)));
                if is_new { texts.add_customer } else { texts.edit_customer }.to_owned()
            })
            wide=true
            on_close=leave
        >
            {move || {
                editing
                    .get()
                    .map(|row| {
                        form.set(customer_form(locale.get_untracked(), row.as_ref()));
                        view! {
                            <FormView id="customer" form on_submit=save>
                                {["name", "city", "orders", "total", "joined", "active"]
                                    .map(field)
                                    .collect_view()}
                                <Actions>
                                    <Button
                                        label=text(|w: &Words| w.cancel)
                                        kind=ButtonKind::Quiet
                                        on_press=leave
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
                    })
            }}
        </Dialog>
        <Confirm
            open=asking
            title=text(|t: &GalleryTexts| t.discard_title)
            text=text(|t: &GalleryTexts| t.discard_text)
            action=text(|w: &Words| w.drop_changes)
            on_confirm=close
            on_close=move || asking.set(false)
        />
    }
}
