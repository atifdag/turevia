//! Veri parçaları: müşterilerin tablosu.
//! The data parts: the table of customers.

use std::cell::Cell;
use std::future::poll_fn;
use std::rc::Rc;
use std::task::Poll;
use std::time::Duration;

use gallery_common::{
    GalleryTexts, customer_form, customer_heading, customer_in, customer_options, customer_row,
    customer_server, customer_table, customers,
};
use leptos::prelude::*;
use turevia::data::{Cell as Value, Column, Remote, Row, Table};
use turevia::export::Report;
use turevia::form::{Form, Values, Widget};
use turevia::locale::{Locale, fill};
use turevia::messages::Words;
use turevia::shell::Panel;
use turevia::theme::{ButtonKind, Icon};
use turevia::web::{
    Actions, Badge, Button, Confirm, ConfirmDelete, Details, Dialog, ExportMenu, ExportRecords,
    FilterBar, FormField, FormView, FramePane, Notice, Records, RowAction, TableView, text,
    use_locale, use_notices,
};

/// Veri sayfasındaki müşteriler. Tablo sayfadadır; seçilen kaydın bilgileri ve listenin sonucu
/// çerçevenin panellerinde durur.
/// The customers on the data page. The table is on the page; the information of the chosen record
/// and the result of the list are in the panes of the frame.
#[derive(Clone, Copy)]
pub struct Shown {
    pub all: RwSignal<Vec<Row>>,
    pub table: RwSignal<Table>,
    /// Veri sayfasının açık sekmesi.
    /// The open tab of the data page.
    pub tab: RwSignal<usize>,
    details: RwSignal<Panel>,
    result: RwSignal<Panel>,
    locale: Signal<Locale>,
}

impl Shown {
    pub fn new() -> Self {
        let locale = use_locale();
        Self {
            all: RwSignal::new(customers(&locale.get_untracked())),
            table: RwSignal::new(customer_table()),
            tab: RwSignal::new(0),
            details: RwSignal::new(Panel::DETAILS.closed()),
            result: RwSignal::new(Panel::BOTTOM.closed()),
            locale,
        }
    }

    pub fn details(self) -> FramePane {
        // Panelin içi bir kez kurulur; seçim değişince yalnız bu işlev yeniden çalışır.
        // The inside of the pane is built once; only this function runs again when the choice changes.
        let inside = move || {
            let locale = self.locale.get();
            let (words, texts) = (Words::of(&locale), GalleryTexts::of(&locale));
            let (all, table) = (self.all.get(), self.table.get());
            let picked: Vec<_> = all.iter().filter(|row| table.is_picked(&row.id)).collect();
            match picked[..] {
                [] => view! { <p dir="auto">{texts.pick_customer_details}</p> }.into_any(),
                [row] => {
                    let row = customer_in(row.clone(), &locale);
                    let fields = table.columns().zip(&row.cells).map(|(column, cell)| {
                        let label = customer_heading(column.id(), &locale);
                        (label.to_owned(), cell.format(column.kind(), &locale))
                    });
                    let fields: Vec<_> = fields.collect();
                    view! { <Details rows=fields /> }.into_any()
                }
                _ => counted(words.picked, picked.len(), &locale),
            }
        };
        FramePane::new(self.details, move || inside).remember("turevia-gallery-details")
    }

    pub fn result(self) -> FramePane {
        let inside = move || {
            let locale = self.locale.get();
            let found = self
                .all
                .with(|all| self.table.with(|table| table.found(all, &locale).len()));
            counted(Words::of(&locale).results, found, &locale)
        };
        FramePane::new(self.result, move || inside).remember("turevia-gallery-result")
    }
}

fn counted(words: &str, count: usize, locale: &Locale) -> AnyView {
    let count = i64::try_from(count).unwrap_or(i64::MAX);
    let told = fill(words, locale, &[("count", count.into())]);
    view! { <p dir="auto">{told}</p> }.into_any()
}

/// Müşteriler ekranındaki dört görünüm aynı müşteri kayıtlarını kullanır.
/// The four views on the customer page share the same customer records.
#[component]
pub fn CustomerTabs() -> impl IntoView {
    let locale = use_locale();
    let all = RwSignal::new(customers(&locale.get_untracked()));
    let list = view! {
        <Customers all add_label=text(|w: &Words| w.add) sort_menu_first=true icon_tools=true />
    };
    let sections = crate::app::tabbed(
        "customer-sections",
        |t| t.customer_list,
        vec![
            (|t| t.customer_list, list.into_any()),
            (|t| t.customer_groups, directory(Directory::Groups, all)),
            (
                |t| t.customer_addresses,
                directory(Directory::Addresses, all),
            ),
            (|t| t.customer_contacts, directory(Directory::Contacts, all)),
        ],
    );
    view! { <div class="customer-sections">{sections}</div> }
}

#[derive(Clone, Copy)]
enum Directory {
    Groups,
    Addresses,
    Contacts,
}

fn directory(kind: Directory, all: RwSignal<Vec<Row>>) -> AnyView {
    let locale = use_locale();
    let name = move |t: &GalleryTexts| match kind {
        Directory::Groups => t.customer_groups,
        Directory::Addresses => t.customer_addresses,
        Directory::Contacts => t.customer_contacts,
    };
    let city = Column::choice("city").filtered();
    let table = RwSignal::new(match kind {
        Directory::Groups => Table::new([
            city,
            Column::number("count", 0),
            Column::number("active", 0),
            Column::number("passive", 0),
        ]),
        Directory::Addresses => Table::new([Column::text("name"), city, Column::text("address")]),
        Directory::Contacts => Table::new([Column::text("name"), Column::text("email"), city]),
    });
    let heading = move |column: &'static str| {
        let locale = locale.get();
        let t = GalleryTexts::of(&locale);
        match column {
            "count" => t.customers,
            "active" => t.active,
            "passive" => t.passive,
            "address" => t.customer_address,
            "email" => Words::of(&locale).email,
            _ => customer_heading(column, &locale),
        }
        .to_owned()
    };
    let rows = Signal::derive(move || {
        let locale = locale.get();
        all.with(|customers| directory_rows(kind, customers, &locale))
    });
    let report = move |()| {
        let locale = locale.get_untracked();
        let title = name(GalleryTexts::of(&locale));
        table.with_untracked(|table| {
            rows.with_untracked(|rows| Report::of_table(title, table, rows, heading, &locale))
        })
    };
    view! {
        <div class="stack customer-table">
            <FilterBar table heading only_icon=true options=move |id| customer_options(id, &locale.get()) />
            <TableView
                label=Signal::derive(move || name(GalleryTexts::of(&locale.get())).to_owned())
                table rows heading sort_menu_first=true
            >
                <ExportMenu report=report only_icon=true />
            </TableView>
        </div>
    }.into_any()
}

fn directory_rows(kind: Directory, customers: &[Row], locale: &Locale) -> Vec<Row> {
    let cities = customer_options("city", locale);
    if matches!(kind, Directory::Groups) {
        return cities.into_iter().filter_map(|(id, label)| {
            let mut count = 0_i64;
            let mut active = 0_i64;
            for row in customers {
                if matches!(&row.cells[1], Value::Choice(city, _) if city == &id) {
                    count += 1;
                    if matches!(row.cells.last(), Some(Value::Choice(state, _)) if state == "active") {
                        active += 1;
                    }
                }
            }
            (count > 0).then(|| Row::new(id.clone(), [
                Value::choice(id, label), count.into(), active.into(), (count - active).into(),
            ]))
        }).collect();
    }
    // Yalnız örnek kayıtların temsili adresleri vardır.
    // Only the sample records have fictional addresses.
    customers
        .iter()
        .filter_map(|row| {
            let number = row.id.strip_prefix('c')?.parse::<usize>().ok()?;
            let name = row.cells[0].clone();
            let Value::Choice(id, _) = &row.cells[1] else {
                return None;
            };
            let (_, label) = cities.iter().find(|(city, _)| city == id)?;
            let city = Value::choice(id, label);
            let cells = match kind {
                Directory::Addresses => {
                    let streets = ["Çınar", "Lale", "Pınar", "Güneş", "Bahar"];
                    let street = streets[(number - 1) % streets.len()];
                    [
                        name,
                        city,
                        Value::Text(format!("{street} Sokak No: {number}")),
                    ]
                }
                Directory::Contacts => [
                    name,
                    Value::Text(format!("{}.{}@example.com", id, number)),
                    city,
                ],
                Directory::Groups => unreachable!(),
            };
            Some(Row::new(row.id.clone(), cells))
        })
        .collect()
}

/// Süzülen, sıralanan ve taşınan müşteri tablosu. Kayıtlar pencerede eklenir ve düzenlenir.
/// The customer table that is filtered, sorted and moved. Records are added and edited in a window.
#[component]
pub fn Customers(
    #[prop(default = RwSignal::new(customers(&use_locale().get_untracked())))] all: RwSignal<
        Vec<Row>,
    >,
    #[prop(default = RwSignal::new(customer_table()))] table: RwSignal<Table>,
    #[prop(default = text(|t: &GalleryTexts| t.add_customer))] add_label: Signal<String>,
    #[prop(optional)] sort_menu_first: bool,
    #[prop(optional)] icon_tools: bool,
) -> impl IntoView {
    let locale = use_locale();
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
                    Value::Text(name) => Some(name.clone()),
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
        let Some(Value::Choice(id, label)) = row.cells.last().cloned() else {
            return None;
        };
        let active = id == "active";
        (column == "state").then(|| view! { <Badge label active /> }.into_any())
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
                only_icon=icon_tools
                options=move |column| customer_options(column, &locale.get())
            />
            <TableView
                label=text(|t: &GalleryTexts| t.customers)
                table
                rows
                heading
                draw
                pickable=true
                sort_menu_first
                actions
                on_action=act
                on_open=open
                on_move=shift
                remember="gallery-customers"
            >
                <ExportMenu report=report only_icon=icon_tools />
                <Button
                    label=add_label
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

/// Kayıtları sunucuda duran liste. Sunucunun yerine, kısa süre bekleyip yanıt veren bir işlev geçer.
/// A list whose records are on a server. A function that waits a little and answers stands in for the
/// server.
#[component]
pub fn LargeList() -> impl IntoView {
    let locale = use_locale();
    let table = RwSignal::new(customer_table());
    let records = Records::new(table, Remote::new(), move |query| async move {
        pause(Duration::from_millis(300)).await;
        Ok(customer_server(&query, &locale.get_untracked()))
    });
    // Seçeneklerin yazısı sunucudan gelir; dil değişince kayıtlar yeniden istenir.
    // The texts of the options come from the server; the records are asked for again when the language
    // changes.
    Effect::new(move |before: Option<&'static str>| {
        let now = locale.get().id;
        if before.is_some_and(|before| before != now) {
            records.reload();
        }
        now
    });
    let heading = move |column| customer_heading(column, &locale.get()).to_owned();
    let label = text(|t: &GalleryTexts| t.large_list);
    view! {
        <section class="stack">
            <FilterBar
                table
                heading
                options=move |column| customer_options(column, &locale.get())
            />
            <TableView label table records heading pickable=true>
                <ExportRecords title=label records heading />
            </TableView>
        </section>
    }
}

pub async fn pause(time: Duration) {
    let over = Rc::new(Cell::new(false));
    let mut started = false;
    poll_fn(|context| {
        if over.get() {
            return Poll::Ready(());
        }
        if !started {
            started = true;
            let (over, waker) = (Rc::clone(&over), context.waker().clone());
            set_timeout(
                move || {
                    over.set(true);
                    waker.wake();
                },
                time,
            );
        }
        Poll::Pending
    })
    .await;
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
