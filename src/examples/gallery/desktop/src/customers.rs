//! Müşteriler: süzülen, sıralanan ve taşınan tablo ile kaydın düzenlendiği pencere.
//! Customers: the table that is filtered, sorted and moved, and the window where a record is
//! edited.

use gallery_common::{
    GalleryTexts, customer_form, customer_heading, customer_in, customer_options, customer_row,
    customer_table, customers,
};
use iced::{Element, Task};
use turevia::data::{Cell, Row, Table};
use turevia::desktop::{
    AppFrame, Button, Dialog, Export, FilterBar, FormAnswer, FormEvent, FormView, MenuButton,
    TableView, Ui,
};
use turevia::export::Report;
use turevia::form::{Form, Values, Widget};
use turevia::locale::{Locale, fill};
use turevia::messages::Words;
use turevia::shell::{Panel, Store};
use turevia::theme::{ButtonKind, Icon, Tone};

use crate::export::give;

pub struct Customers {
    table: Table,
    rows: Vec<Row>,
    /// Penceredeki kayıt ve formu; kısa adı olmayan yeni müşteridir.
    /// The record in the window and its form; the one without a short name is a new customer.
    editing: Option<(Option<String>, Form)>,
    leaving: bool,
    deleting: Option<(String, String)>,
    count: usize,
    /// Dışa aktarmanın sonucu.
    /// The result of exporting.
    given: String,
    details: Panel,
    result: Panel,
}

#[derive(Debug, Clone)]
pub enum Event {
    Table(Box<Table>),
    Move(String, String),
    Edit(Option<String>),
    Form(FormEvent),
    Leave,
    Stay,
    Drop,
    Ask(String),
    Keep,
    Delete,
    Export(Export),
    Details(Panel),
    Result(Panel),
}

impl Customers {
    pub fn new(locale: &Locale) -> Self {
        Self {
            table: customer_table(),
            rows: customers(locale),
            editing: None,
            leaving: false,
            deleting: None,
            count: 0,
            given: String::new(),
            details: Panel::DETAILS,
            result: Panel::BOTTOM,
        }
    }

    pub fn change_locale(&mut self, locale: &Locale) {
        let rows = std::mem::take(&mut self.rows).into_iter();
        self.rows = rows.map(|row| customer_in(row, locale)).collect();
        if let Some((_, form)) = &mut self.editing {
            form.change_locale(*locale);
        }
    }

    /// Tablonun ve panellerin saklanan düzenini geri yükler.
    /// Loads back the kept layout of the table and the panels.
    pub fn open(&mut self, store: &dyn Store) {
        if let Some(kept) = store.read("customers") {
            self.table.set_layout(&kept);
        }
        for (name, panel) in [("details", &mut self.details), ("result", &mut self.result)] {
            if let Some(kept) = store.read(name) {
                panel.set_layout(&kept);
            }
        }
    }

    /// Düzeni saklar; değişmeyen kayıt yeniden yazılmaz.
    /// Keeps the layout; a record that has not changed is not written again.
    pub fn keep(&self, store: &dyn Store) {
        store.write("customers", Some(&self.table.layout()));
        store.write("details", Some(&self.details.layout()));
        store.write("result", Some(&self.result.layout()));
    }

    pub fn update(&mut self, event: Event, locale: &Locale) -> Task<Event> {
        match event {
            Event::Table(table) => self.table = *table,
            Event::Move(id, to) => {
                let place = |id: &str| self.rows.iter().position(|row| row.id == id);
                if let (Some(from), Some(to)) = (place(&id), place(&to)) {
                    let row = self.rows.remove(from);
                    self.rows.insert(to, row);
                }
            }
            Event::Edit(id) => {
                let row = self.rows.iter().find(|row| Some(&row.id) == id.as_ref());
                self.editing = Some((id, customer_form(*locale, row)));
            }
            Event::Form(event) => {
                if let Some((_, form)) = &mut self.editing {
                    let (answer, task) = event.apply(form);
                    if let Some(FormAnswer::Save(values)) = answer {
                        self.save(&values, locale);
                    }
                    return task;
                }
            }
            Event::Leave => {
                let changed = self
                    .editing
                    .as_ref()
                    .is_some_and(|(_, form)| form.is_changed());
                self.leaving = changed;
                if !changed {
                    self.editing = None;
                }
            }
            Event::Stay => self.leaving = false,
            Event::Drop => (self.leaving, self.editing) = (false, None),
            Event::Ask(id) => {
                let row = self.rows.iter().find(|row| row.id == id);
                if let Some(Cell::Text(name)) = row.and_then(|row| row.cells.first()) {
                    self.deleting = Some((id, name.clone()));
                }
            }
            Event::Keep => self.deleting = None,
            Event::Export(export) => {
                let heading = |id: &str| customer_heading(id, locale).to_owned();
                let title = GalleryTexts::of(locale).customers;
                let report = Report::of_table(title, &self.table, &self.rows, heading, locale);
                self.given = give(export, &report, locale);
                if !self.given.is_empty() && !self.result.is_open() {
                    self.result.toggle();
                }
            }
            Event::Delete => {
                if let Some((id, _)) = self.deleting.take() {
                    self.rows.retain(|row| row.id != id);
                }
            }
            Event::Details(panel) => self.details = panel,
            Event::Result(panel) => self.result = panel,
        }
        Task::none()
    }

    fn save(&mut self, values: &Values, locale: &Locale) {
        let Some((id, _)) = self.editing.take() else {
            return;
        };
        let place = self
            .rows
            .iter()
            .position(|row| Some(&row.id) == id.as_ref());
        if let Some(place) = place {
            let id = self.rows[place].id.clone();
            self.rows[place] = customer_row(id, values, locale);
        } else {
            self.count += 1;
            let id = format!("new-{}", self.count);
            self.rows.insert(0, customer_row(id, values, locale));
        }
    }

    pub fn view(&self, ui: &Ui) -> Element<'_, Event> {
        let (ui, texts) = (*ui, GalleryTexts::of(&ui.locale));
        let words = Words::of(&ui.locale);
        let heading = move |id: &str| customer_heading(id, &ui.locale).to_owned();
        let change = |table| Event::Table(Box::new(table));
        let filters = FilterBar::new(&ui, &self.table, heading, change)
            .options(move |id| customer_options(id, &ui.locale));
        let add = Button::new(&ui, texts.add_customer)
            .kind(ButtonKind::Primary)
            .icon(Icon::Add)
            .on_press(Event::Edit(None));
        let table = TableView::new(
            &ui,
            texts.customers,
            &self.table,
            self.rows.as_slice(),
            heading,
            change,
        )
        .pickable()
        .draw(move |column, row| match row.cells.last() {
            Some(Cell::Choice(id, label)) if column == "state" => Some(if id == "active" {
                ui.active_badge(label.clone())
            } else {
                ui.badge(label.clone(), Tone::Plain)
            }),
            _ => None,
        })
        .action(Icon::Edit, words.edit, |id| {
            Event::Edit(Some(id.to_owned()))
        })
        .action(Icon::Delete, words.delete, |id| Event::Ask(id.to_owned()))
        .on_open(|id| Event::Edit(Some(id.to_owned())))
        .on_move(|id, to| Event::Move(id.to_owned(), to.to_owned()))
        .tool(MenuButton::export(&ui, Event::Export))
        .tool(add);
        ui.column(vec![filters.into(), table.into()]).into()
    }

    /// Seçilen müşterinin bilgilerini ve çalışma sonucunu uygulama çerçevesine koyar.
    /// Puts the selected customer's details and the result in the app frame.
    pub fn panels<'a, Message: Clone + 'a>(
        &'a self,
        ui: &Ui,
        frame: AppFrame<'a, Message>,
        send: fn(Event) -> Message,
    ) -> AppFrame<'a, Message> {
        let words = Words::of(&ui.locale);
        let count = self.table.found(&self.rows, &ui.locale).len();
        let count = i64::try_from(count).unwrap_or(i64::MAX);
        let count = fill(words.results, &ui.locale, &[("count", count.into())]);
        let mut result = vec![ui.text(count).into()];
        if !self.given.is_empty() {
            result.push(ui.muted(self.given.as_str()).into());
        }
        let result = ui.column(result);
        frame
            .details(
                self.details,
                move |panel| send(Event::Details(panel)),
                self.selected(ui).map(send),
            )
            .bottom(self.result, move |panel| send(Event::Result(panel)), result)
    }

    fn selected<'a>(&self, ui: &Ui) -> Element<'a, Event> {
        let words = Words::of(&ui.locale);
        let mut selected = self.rows.iter().filter(|row| self.table.is_picked(&row.id));
        let Some(row) = selected.next() else {
            let texts = GalleryTexts::of(&ui.locale);
            return ui.muted(texts.pick_customer_details).into();
        };
        let count = 1 + selected.count();
        if count > 1 {
            let count = i64::try_from(count).unwrap_or(i64::MAX);
            let count = fill(words.picked, &ui.locale, &[("count", count.into())]);
            return ui.text(count).into();
        }
        let fields = self.table.columns().zip(&row.cells).map(|(column, cell)| {
            let label = customer_heading(column.id(), &ui.locale);
            let value = cell.format(column.kind(), &ui.locale);
            (label.to_owned(), value)
        });
        ui.details(fields)
    }

    /// Açık pencere ve onun üstünde açılan soru.
    /// The open window and the question that opens over it.
    pub fn dialogs<'a, Message: Clone + 'a>(
        &'a self,
        ui: &Ui,
        send: fn(Event) -> Message,
    ) -> [Option<Dialog<'a, Message>>; 2] {
        let texts = GalleryTexts::of(&ui.locale);
        let words = Words::of(&ui.locale);
        let editing = self.editing.as_ref().map(|(id, form)| {
            let view = FormView::new(ui, form, "customer", move |event| send(Event::Form(event)));
            let fields = ["name", "city", "orders", "total", "joined", "active"].map(|name| {
                let label = match name {
                    "active" => texts.active,
                    _ => customer_heading(name, &ui.locale),
                };
                let field = view.field(name, label);
                let field = field.options(customer_options(name, &ui.locale));
                if name == "active" {
                    field.widget(Widget::Switch)
                } else {
                    field
                }
            });
            let cancel = Button::new(ui, words.cancel).kind(ButtonKind::Quiet);
            let cancel = cancel.on_press(send(Event::Leave));
            let actions = ui.actions(vec![cancel.into(), view.submit(words.save)]);
            let title = match id {
                Some(_) => texts.edit_customer,
                None => texts.add_customer,
            };
            let body = ui.column(vec![view.fields(fields).into(), actions]);
            Dialog::new(ui, title, body, send(Event::Leave)).wide()
        });
        let leaving = self.leaving.then(|| {
            let drop = Button::new(ui, words.drop_changes).kind(ButtonKind::Danger);
            let drop = drop.on_press(send(Event::Drop));
            let (title, text) = (texts.discard_title, texts.discard_text);
            Dialog::confirm(ui, title, text, drop, send(Event::Stay))
        });
        let deleting = self
            .deleting
            .as_ref()
            .map(|(_, name)| Dialog::delete(ui, name, send(Event::Delete), send(Event::Keep)));
        [editing.or(deleting), leaving]
    }
}

#[cfg(test)]
impl Customers {
    /// Süzülmüş, sıralanmış ve seçilmiş hâli; `editing` ilk kaydın penceresini açar.
    /// Its filtered, sorted and chosen state; `editing` opens the window of the first record.
    pub fn shown(locale: &Locale, editing: bool) -> Self {
        let mut own = Self::new(locale);
        own.table.set_size(10);
        own.table.toggle_choice("city", "konya");
        own.table.toggle_choice("city", "ankara");
        own.table.press_heading("orders", false);
        own.table.press_heading("name", true);
        for row in own.rows.clone().iter().skip(2).step_by(4).take(6) {
            own.table.pick(&row.id, false, &[]);
        }
        if editing {
            let _ = own.update(Event::Edit(Some("c1".to_owned())), locale);
        }
        own
    }
}
