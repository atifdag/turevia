//! Kayıtları sunucuda duran büyük liste. Sunucunun yerine, kısa süre bekleyip yanıt veren bir işlev
//! geçer.
//! The large list whose records are on a server. A function that waits a little and answers stands in
//! for the server.

use std::thread;
use std::time::Duration;

use gallery_common::{
    GalleryTexts, customer_heading, customer_options, customer_server, customer_table,
};
use iced::{Element, Task};
use turevia::data::{Answer, Ask, Query, Remote, Table};
use turevia::desktop::{Export, FilterBar, MenuButton, TableView, Ui, all_records, ask_records};
use turevia::export::Report;
use turevia::locale::Locale;
use turevia::validation::Fault;

use crate::export::give;

pub struct LargeList {
    table: Table,
    remote: Remote,
    /// Dışa aktarmanın sonucu.
    /// The result of exporting.
    given: String,
}

#[derive(Debug, Clone)]
pub enum Event {
    Table(Box<Table>),
    Answer(Box<(Ask, Result<Answer, Fault>)>),
    Retry,
    More,
    Export(Export),
    All(Export, Box<Result<Answer, Fault>>),
}

impl LargeList {
    pub fn new() -> Self {
        Self {
            table: customer_table(),
            remote: Remote::new(),
            given: String::new(),
        }
    }

    /// İlk sayfası gelmiş veya gelememiş liste; gözle bakmak içindir.
    /// The list whose first page has come or could not come; for looking at by eye.
    #[cfg(test)]
    pub fn shown(locale: &Locale, fault: Option<Fault>) -> Self {
        let mut own = Self::new();
        if let Some(ask) = own.remote.ask(&own.table) {
            let answer = customer_server(&ask.query, locale);
            let answer = fault.map_or(Ok(answer), Err);
            own.remote.receive(&mut own.table, &ask, answer);
        }
        own
    }

    /// Kayıtları ilk kez veya dil değişince yeniden ister.
    /// Asks for the records for the first time, or again when the language changes.
    pub fn load(&mut self, locale: &Locale) -> Task<Event> {
        let ask = self.remote.reload(&self.table);
        send(ask, *locale)
    }

    pub fn update(&mut self, event: Event, locale: &Locale) -> Task<Event> {
        let ask = match event {
            Event::Table(table) => {
                self.table = *table;
                self.remote.ask(&self.table)
            }
            Event::Answer(answer) => {
                let (ask, answer) = *answer;
                self.remote.receive(&mut self.table, &ask, answer)
            }
            Event::Retry => self.remote.retry(),
            Event::More => self.remote.load_more(),
            Event::Export(export) => {
                let all = all_records(&self.table, 50_000, fetch(*locale));
                return all.map(move |answer| Event::All(export, Box::new(answer)));
            }
            Event::All(export, answer) => {
                if let Ok(answer) = *answer {
                    let heading = |id: &str| customer_heading(id, locale).to_owned();
                    let title = GalleryTexts::of(locale).large_list;
                    let report = Report::of_answer(title, &self.table, &answer.rows, heading);
                    self.given = give(export, &report, locale);
                }
                None
            }
        };
        send(ask, *locale)
    }

    pub fn view(&self, ui: &Ui) -> Element<'_, Event> {
        let (ui, texts) = (*ui, GalleryTexts::of(&ui.locale));
        let heading = move |id: &str| customer_heading(id, &ui.locale).to_owned();
        let change = |table| Event::Table(Box::new(table));
        let filters = FilterBar::new(&ui, &self.table, heading, change)
            .options(move |id| customer_options(id, &ui.locale));
        let rows = self.remote.rows();
        let table = TableView::new(&ui, texts.large_list, &self.table, rows, heading, change)
            .remote(&self.remote, Event::Retry, Event::More)
            .pickable()
            .tool(MenuButton::export(&ui, Event::Export));
        let mut parts = vec![filters.into(), table.into()];
        if !self.given.is_empty() {
            parts.push(ui.muted(self.given.as_str()).into());
        }
        ui.column(parts).into()
    }
}

fn send(ask: Option<Ask>, locale: Locale) -> Task<Event> {
    ask_records(ask, fetch(locale)).map(|answer| Event::Answer(Box::new(answer)))
}

/// Uygulamanın isteği; gerçek uygulamada burada sunucuya gidilir.
/// The request of the app; in a real app the server is reached here.
fn fetch(locale: Locale) -> impl Fn(Query) -> Reply + Send + 'static {
    move |query| {
        Box::pin(async move {
            thread::sleep(Duration::from_millis(300));
            Ok(customer_server(&query, &locale))
        })
    }
}

type Reply = std::pin::Pin<Box<dyn Future<Output = Result<Answer, Fault>> + Send>>;
