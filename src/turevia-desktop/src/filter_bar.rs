//! Tablonun üstündeki arama kutusu ve filtreler.
//! The search box and the filters above a table.

use std::rc::Rc;
use std::sync::Arc;

use iced::Element;
use iced::advanced::widget::Id;
use iced::widget::container;
use turevia_data::{Column, ColumnKind, Filter, Table};
use turevia_form::{Field, Form};
use turevia_locale::Locale;
use turevia_messages::Words;
use turevia_theme::{ButtonKind, Icon, size};
use turevia_validation::{DateRule, Input, MoneyRule, NumberRule};

use crate::choice::{Checks, Options};
use crate::form::{FormEvent, Shape};
use crate::grid::Grid;
use crate::local::{Local, Wish};
use crate::opener::Opener;
use crate::table::Change;
use crate::text_box::TextBox;
use crate::ui::{Ui, paint};
use crate::{Button, MenuButton, MenuItem, Naming};

/// Arama kutusunun en geniş hâli.
/// The widest the search box gets.
const SEARCH: f32 = 600.0;

type Heading<'a> = Box<dyn Fn(&'static str) -> String + 'a>;
type OptionsOf<'a> = Box<dyn Fn(&'static str) -> Options + 'a>;

/// Arama kutusu ve filtreler. Yazılan ve işaretlenen listeyi hemen süzer.
/// The search box and the filters. What is typed and ticked narrows the list at once.
pub struct FilterBar<'a, Message> {
    ui: Ui,
    heading: Heading<'a>,
    options: Option<OptionsOf<'a>>,
    change: Change<'a, Message>,
}

impl<'a, Message: Clone + 'a> FilterBar<'a, Message> {
    /// `table` süzülen tablonun durumudur, `heading` sütunun başlığını verir. `on_change` durumun
    /// yeni hâlini alır.
    /// `table` is the state of the table being filtered; `heading` gives the heading of a column.
    /// `on_change` takes the new state.
    pub fn new(
        ui: &Ui,
        table: &Table,
        heading: impl Fn(&'static str) -> String + 'a,
        on_change: impl Fn(Table) -> Message + 'a,
    ) -> Self {
        Self {
            ui: *ui,
            heading: Box::new(heading),
            options: None,
            change: Change {
                table: Rc::new(table.clone()),
                on_change: Rc::new(on_change),
            },
        }
    }

    /// Seçenek sütununun seçenekleri: kısa adı ve ekrandaki yazısı.
    /// The options of a choice column: the short name and the text on the screen.
    #[must_use]
    pub fn options(mut self, options: impl Fn(&'static str) -> Options + 'a) -> Self {
        self.options = Some(Box::new(options));
        self
    }

    fn view(&self, state: &State) -> Element<'a, Event<Message>> {
        let ui = &self.ui;
        let (words, table) = (Words::of(&ui.locale), &self.change.table);
        let naming = Naming::new(words.search).bare().id(state.search.clone());
        let search = TextBox::new(ui, &naming, state.typed(table), Event::Search)
            .placeholder(words.search)
            .icon(Icon::Search);
        let search = container(search).max_width(SEARCH);
        let mut tops: Vec<Element<'a, Event<Message>>> = vec![search.into()];
        let columns: Vec<&Column> = table.columns().filter(|one| one.is_filtered()).collect();
        if !columns.is_empty() {
            let left = columns
                .iter()
                .filter(|one| table.filter(one.id()).is_none());
            let items: Vec<_> = left
                .map(|one| MenuItem::new((self.heading)(one.id())).on_press(Event::Add(one.id())))
                .collect();
            let add = MenuButton::new(ui, words.add_filter, items);
            tops.push(add.icon(Icon::Filter).kind(ButtonKind::Secondary).into());
        }
        let mut parts = vec![ui.row(tops).apart().into()];
        if table.is_filtered() || !table.filters().is_empty() {
            let mut tags = Vec::new();
            for (id, filter) in table.filters() {
                if let Some(column) = columns.iter().find(|one| one.id() == *id) {
                    tags.push(self.tag(**column, filter, state));
                }
            }
            let clear = Button::new(ui, words.clear).kind(ButtonKind::Quiet);
            tags.push(clear.on_press(Event::Clear).into());
            parts.push(ui.row(tags).wrap().into());
        }
        ui.card(ui.column(parts))
    }

    /// “Şehir: Konya” gibi bir etiket; basınca değerleri açılır, çarpısı filtreyi kaldırır.
    /// A tag such as “City: Konya”; pressing it opens the values and its cross removes the filter.
    fn tag(&self, column: Column, filter: &Filter, state: &State) -> Element<'a, Event<Message>> {
        let (ui, id) = (self.ui, column.id());
        let name = (self.heading)(id);
        let options = self.options.as_ref().map(|get| get(id)).unwrap_or_default();
        let label = match filter.describe(column.kind(), &options, &ui.locale) {
            Some(value) => format!("{name}: {value}"),
            None => name.clone(),
        };
        let (change, filter, title) = (self.change.clone(), filter.clone(), name.clone());
        let panel = move || -> Element<'a, Message> {
            let content: Element<'a, Message> = if let Filter::OneOf(chosen) = &filter {
                let change = change.clone();
                let toggle = move |one: String| change.with(|table| table.toggle_choice(id, &one));
                // Başlık üstte yazar; kutuların adı yalnız ekran okuyucuya söylenir.
                // The title is written above; the name of the boxes is told only to the screen
                // reader.
                let naming = Naming::new(title.clone()).bare();
                Checks::new(&ui, &naming, options.clone(), chosen, toggle).into()
            } else {
                limits(ui, column, filter.clone(), change.clone())
            };
            let title = ui.strong_text(title.clone()).into();
            ui.column(vec![title, content]).into()
        };
        let fresh = state.fresh.as_ref().filter(|(one, _)| *one == id);
        let opener = Opener::new(&ui, None, label, panel)
            .id(Id::from(format!("filter-{id}")))
            .open(fresh.map(|(_, panel)| panel.clone()));
        let remove = Words::of(&ui.locale).remove;
        let cross = Button::only_icon(&ui, Icon::Close, format!("{remove}: {name}"))
            .on_press(Event::Remove(id));
        let ground = paint(ui.colors().selected);
        let opener = Element::from(opener).map(Event::Own);
        container(ui.row(vec![opener, cross.into()]).spacing(0).hug())
            .style(move |_| {
                container::background(ground).border(iced::border::rounded(size::BUTTON / 2.0))
            })
            .into()
    }

    fn update(&self, state: &mut State, event: Event<Message>, out: &mut Vec<Message>) -> Wish {
        match event {
            Event::Own(message) => out.push(message),
            Event::Search(input) => {
                let text = input.text.clone();
                state.input = input;
                if text != self.change.table.searched() {
                    out.push(self.change.with(|table| table.search(text)));
                }
            }
            Event::Add(id) => {
                // Menüden yeni seçilen filtrenin penceresi açık gelir.
                // The window of a filter just chosen from the menu comes open.
                let panel = Id::unique();
                state.fresh = Some((id, panel.clone()));
                out.push(self.change.with(|table| table.add_filter(id)));
                return Wish::focus(panel);
            }
            Event::Remove(id) => {
                state.fresh = None;
                out.push(self.change.with(|table| table.remove_filter(id)));
                return Wish::focus(state.search.clone());
            }
            Event::Clear => {
                state.fresh = None;
                out.push(self.change.with(Table::clear_filters));
                return Wish::focus(state.search.clone());
            }
        }
        Wish::NONE
    }
}

struct State {
    search: Id,
    input: Input,
    fresh: Option<(&'static str, Id)>,
}

impl State {
    /// Kutudaki yazı. Arama başka yerden temizlendiyse kutu da boşalır.
    /// The text in the box. If the search was cleared elsewhere the box is emptied too.
    fn typed(&self, table: &Table) -> Input {
        if self.input.text == table.searched() {
            self.input.clone()
        } else {
            Input::at_end(table.searched())
        }
    }
}

#[derive(Debug, Clone)]
enum Event<Message> {
    Own(Message),
    Search(Input),
    Add(&'static str),
    Remove(&'static str),
    Clear,
}

impl<'a, Message: Clone + 'a> From<FilterBar<'a, Message>> for Element<'a, Message> {
    fn from(own: FilterBar<'a, Message>) -> Self {
        let own = Rc::new(own);
        let shown = Rc::clone(&own);
        let start = move || State {
            search: Id::unique(),
            input: Input::at_end(String::new()),
            fresh: None,
        };
        let view = move |state: &State| shown.view(state);
        let update =
            move |state: &mut State, event, out: &mut Vec<Message>| own.update(state, event, out);
        Local::new(None, start, view, update).into()
    }
}

/// Alt ve üst sınırın yazıldığı iki kutu.
/// The two boxes for the lower and the upper limit.
fn limits<'a, Message: Clone + 'a>(
    ui: Ui,
    column: Column,
    filter: Filter,
    change: Change<'a, Message>,
) -> Element<'a, Message> {
    let words = Words::of(&ui.locale);
    let labels = if column.kind() == ColumnKind::Date {
        [words.first_day, words.last_day]
    } else {
        [words.at_least, words.at_most]
    };
    let id: Arc<str> = format!("filter-{}", column.id()).into();
    let start = move || form(column.kind(), &filter, ui.locale);
    let view = move |form: &Form| -> Element<'a, FormEvent> {
        let field = |(name, label)| {
            let on_event = Rc::new(|event| event);
            let shape = Shape::new(&ui, form, &id, on_event, None, name, label);
            shape.unmarked().draw(form)
        };
        let fields = ["first", "last"].into_iter().zip(labels).map(field);
        Grid::new(&ui, fields.collect()).most(1).into()
    };
    let update = move |form: &mut Form, event: FormEvent, out: &mut Vec<Message>| {
        // Kaydedilecek bir şey yoktur; yazılan listeyi hemen süzer.
        // There is nothing to save; what is typed narrows the list at once.
        let _ = event.apply::<()>(form);
        form.finish(true);
        let values = form.values();
        let filter = if column.kind() == ColumnKind::Date {
            Filter::Days(values.date("first"), values.date("last"))
        } else {
            Filter::Between(values.number("first"), values.number("last"))
        };
        if change.table.filter(column.id()) != Some(&filter) {
            out.push(change.with(|table| table.set_filter(column.id(), filter)));
        }
        Wish::NONE
    };
    Local::new(None, start, view, update).into()
}

/// Sınırların yazıldığı form, filtrenin değerleriyle dolu.
/// The form the limits are typed into, filled with the values of the filter.
fn form(kind: ColumnKind, filter: &Filter, locale: Locale) -> Form {
    let field = |name| match kind {
        ColumnKind::Money(currency) => Field::money(name, MoneyRule::new(currency).min(i64::MIN)),
        ColumnKind::Number(decimals) => {
            Field::number(name, NumberRule::new(decimals).min(i64::MIN))
        }
        _ => Field::date(name, DateRule::new()),
    };
    let mut form = Form::new(locale, [field("first"), field("last")]);
    match filter {
        Filter::Between(first, last) => {
            first.iter().for_each(|value| form.set("first", *value));
            last.iter().for_each(|value| form.set("last", *value));
        }
        Filter::Days(first, last) => {
            first.iter().for_each(|value| form.set("first", *value));
            last.iter().for_each(|value| form.set("last", *value));
        }
        Filter::OneOf(_) => {}
    }
    form
}
