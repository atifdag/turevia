//! Veri parçaları: müşterilerin tablosu.
//! The data parts: the table of customers.

use gallery_common::{GalleryTexts, customer_heading, customer_options, customer_table, customers};
use leptos::prelude::*;
use turevia::data::{Cell, Row};
use turevia::export::Report;
use turevia::locale::fill;
use turevia::messages::Words;
use turevia::theme::{ButtonKind, Icon, Tone};
use turevia::web::{
    Badge, Button, ExportMenu, FilterBar, Notice, RowAction, TableView, text, use_locale,
    use_notices,
};

/// Süzülen, sıralanan ve taşınan müşteri tablosu. Ekleme taklittir.
/// The customer table that is filtered, sorted and moved. Adding is imitated.
#[component]
pub fn Customers() -> impl IntoView {
    let locale = use_locale();
    let notices = use_notices();
    let table = RwSignal::new(customer_table());
    // Kullanıcının sırası ve silinenler; yazılar dile göre her seferinde yeniden alınır.
    // The user's order and the deleted ones; the texts are taken again for every language.
    let order = RwSignal::new(
        customers(&locale.get_untracked())
            .into_iter()
            .map(|row| row.id)
            .collect::<Vec<_>>(),
    );
    let rows = Signal::derive(move || {
        let all = customers(&locale.get());
        order.with(|order| {
            let find = |id: &String| all.iter().find(|row| row.id == *id).cloned();
            order.iter().filter_map(find).collect::<Vec<_>>()
        })
    });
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
        let locale = locale.get_untracked();
        let rows = rows.get_untracked();
        let name = rows
            .iter()
            .find(|row| row.id == id)
            .map(|row| row.cells[0].clone());
        if let Some(Cell::Text(name)) = name {
            let values = [("name", name.as_str().into())];
            let text = fill(GalleryTexts::of(&locale).opened, &locale, &values);
            notices.show(Notice::new(Tone::Info, text));
        }
    };
    let act = move |(action, id): (&'static str, String)| {
        if action == "delete" {
            order.update(|order| order.retain(|one| *one != id));
        } else {
            open(id);
        }
    };
    let shift = move |(moved, target): (String, String)| {
        order.update(|order| {
            let at = |id: &String| order.iter().position(|one| one == id);
            if let (Some(from), Some(to)) = (at(&moved), at(&target)) {
                let one = order.remove(from);
                order.insert(to, one);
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
            <h2 id="customers-title">{text(|t: &GalleryTexts| t.customers)}</h2>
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
                    on_press=move || {
                        let locale = locale.get_untracked();
                        notices.show(Notice::success(GalleryTexts::of(&locale).notice_saved));
                    }
                />
            </TableView>
        </section>
    }
}
