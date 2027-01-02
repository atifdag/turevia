//! Kimin neyi ne zaman değiştirdiği. Sunucunun yerine, kısa süre bekleyip yanıt veren bir işlev geçer.
//! Who changed what and when. A function that waits a little and answers stands in for the server.

use std::thread;
use std::time::Duration;

use gallery_common::{
    TODAY, history, history_heading, history_options, history_server, history_table,
};
use iced::{Element, Task};
use turevia::data::{Answer, Ask, Remote, Table};
use turevia::desktop::{HistoryView, Ui, ask_records};
use turevia::locale::Locale;
use turevia::validation::Fault;

pub struct Changes {
    table: Table,
    remote: Remote,
}

#[derive(Debug, Clone)]
pub enum Event {
    Table(Box<Table>),
    Answer(Box<(Ask, Result<Answer, Fault>)>),
    Retry,
    More,
}

impl Changes {
    pub fn new() -> Self {
        Self {
            table: history_table(),
            remote: Remote::growing(),
        }
    }

    /// İlk bölümü gelmiş liste; gözle bakmak içindir.
    /// The list whose first part has come; for looking at by eye.
    #[cfg(test)]
    pub fn shown(locale: &Locale) -> Self {
        let mut own = Self::new();
        if let Some(ask) = own.remote.ask(&own.table) {
            let answer = history_server(&ask.query, locale);
            own.remote.receive(&mut own.table, &ask, Ok(answer));
        }
        own
    }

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
        };
        send(ask, *locale)
    }

    pub fn view(&self, ui: &Ui) -> Element<'_, Event> {
        let locale = ui.locale;
        let moments = history().moments(self.remote.rows(), &locale);
        let change = |table| Event::Table(Box::new(table));
        let (table, remote) = (&self.table, &self.remote);
        let view = HistoryView::new(
            ui,
            table,
            remote,
            &moments,
            change,
            Event::Retry,
            Event::More,
        );
        view.today(TODAY)
            .filters(
                move |column| history_heading(column, &locale),
                move |column| history_options(column, &locale),
            )
            .into()
    }
}

fn send(ask: Option<Ask>, locale: Locale) -> Task<Event> {
    let fetch = move |query| async move {
        thread::sleep(Duration::from_millis(300));
        Ok(history_server(&query, &locale))
    };
    ask_records(ask, fetch).map(|answer| Event::Answer(Box::new(answer)))
}
