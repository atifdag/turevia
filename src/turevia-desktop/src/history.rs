//! Kayıtları sunucudan gelen akış, süzgeçleriyle.\
//! A timeline whose records come from a server, with its filters.

use std::rc::Rc;

use iced::Element;
use turevia_data::{Remote, Table};
use turevia_locale::Date;
use turevia_messages::Words;
use turevia_screens::Moment;
use turevia_theme::{Icon, size};

use crate::choice::Options;
use crate::ui::Ui;
use crate::{Button, FilterBar, Timeline};

type Heading<'a> = Box<dyn Fn(&'static str) -> String + 'a>;
type OptionsOf<'a> = Box<dyn Fn(&'static str) -> Options + 'a>;
type OnOpen<'a, Message> = Rc<dyn Fn(&str) -> Message + 'a>;

/// Kimin neyi ne zaman yaptığını sunucudan bölüm bölüm gösterir. Süzgeçsiz kullanılırsa bir kaydın
/// sayfasında yalnız o kaydın geçmişini gösterir; tablo o kayda önceden daraltılmış olarak verilir.\
/// Shows who did what and when, part by part from a server. Used without filters it shows only the history
/// of one record on the page of that record; the table is given already narrowed to it.
///
/// ```
/// use turevia_data::{Column, Remote, Table};
/// use turevia_desktop::{HistoryView, Ui};
/// use turevia_screens::Moment;
///
/// #[derive(Clone)]
/// enum Message {
///     Table(Box<Table>),
///     Retry,
///     More,
/// }
///
/// fn view<'a>(ui: &Ui, table: &Table, remote: &Remote, moments: &[Moment]) -> iced::Element<'a, Message> {
///     let change = |table| Message::Table(Box::new(table));
///     HistoryView::new(ui, table, remote, moments, change, Message::Retry, Message::More)
///         .filters(|column| column.to_owned(), |_| Vec::new())
///         .into()
/// }
/// # let table = Table::new([Column::date_time("at").filtered()]);
/// # let _ = (view, table);
/// ```
pub struct HistoryView<'a, Message> {
    ui: Ui,
    table: Table,
    timeline: Timeline<'a, Message>,
    empty: bool,
    busy: bool,
    fault: Option<turevia_validation::Fault>,
    on_retry: Message,
    on_change: Rc<dyn Fn(Table) -> Message + 'a>,
    filters: Option<(Heading<'a>, OptionsOf<'a>)>,
}

impl<'a, Message: Clone + 'a> HistoryView<'a, Message> {
    /// `table` süzgeçlerin durumu, `remote` sunucudan gelen kayıtlar, `moments` onların akıştaki
    /// karşılığıdır. `remote`, [`Remote::growing`] ile kurulur.\
    /// `table` is the state of the filters, `remote` the records that came from the server and `moments`
    /// what they are in the timeline. `remote` is built with [`Remote::growing`].
    pub fn new(
        ui: &Ui,
        table: &Table,
        remote: &Remote,
        moments: &[Moment],
        on_change: impl Fn(Table) -> Message + 'a,
        on_retry: Message,
        on_more: Message,
    ) -> Self {
        let mut timeline = Timeline::new(ui, moments);
        if remote.has_more() && remote.fault().is_none() {
            timeline = timeline.more(on_more, remote.is_busy());
        }
        Self {
            ui: *ui,
            table: table.clone(),
            timeline,
            empty: moments.is_empty(),
            busy: remote.is_busy(),
            fault: remote.fault().cloned(),
            on_retry,
            on_change: Rc::new(on_change),
            filters: None,
        }
    }

    /// Süzgeçleri gösterir: sütunun başlığı ve seçenekleri.\
    /// Shows the filters: the title of a column and its options.
    #[must_use]
    pub fn filters(
        mut self,
        heading: impl Fn(&'static str) -> String + 'a,
        options: impl Fn(&'static str) -> Options + 'a,
    ) -> Self {
        self.filters = Some((Box::new(heading), Box::new(options)));
        self
    }

    /// Bugün; verilmezse cihazın günüdür.\
    /// Today; it is the day of the device if it is not given.
    #[must_use]
    pub fn today(mut self, today: Date) -> Self {
        self.timeline = self.timeline.today(today);
        self
    }

    /// İlgili kayda basılınca gönderilecek ileti; kaydın kısa adını alır.\
    /// The message to send when the related record is pressed; takes its short name.
    #[must_use]
    pub fn on_open(mut self, on_open: impl Fn(&str) -> Message + 'a) -> Self {
        let on_open: OnOpen<'a, Message> = Rc::new(on_open);
        self.timeline = self.timeline.on_open(move |id| on_open(id));
        self
    }
}

impl<'a, Message: Clone + 'a> From<HistoryView<'a, Message>> for Element<'a, Message> {
    fn from(own: HistoryView<'a, Message>) -> Self {
        let ui = own.ui;
        let words = Words::of(&ui.locale);
        let narrowed = own.filters.is_some() && own.table.is_filtered();
        let clear = narrowed.then(|| {
            let mut table = own.table.clone();
            table.clear_filters();
            let clear = Button::new(&ui, words.clear).on_press((own.on_change)(table));
            Element::from(clear)
        });
        let mut parts = Vec::new();
        if let Some((heading, options)) = own.filters {
            let change = Rc::clone(&own.on_change);
            let bar = FilterBar::new(&ui, &own.table, heading, move |table| change(table));
            parts.push(bar.options(options).without_search().into());
        }
        if !own.empty {
            parts.push(own.timeline.into());
        } else if own.fault.is_none() && own.busy {
            parts.push(ui.skeleton(5));
        } else if own.fault.is_none() {
            let title = if narrowed {
                words.no_results
            } else {
                words.no_records
            };
            parts.push(ui.empty(Some(Icon::Clock), title, "", clear));
        }
        if let Some(fault) = &own.fault {
            parts.push(ui.fault(fault, None, Some(own.on_retry)));
        }
        ui.column(parts).spacing(size::GAP * 2.0).into()
    }
}
