use std::future::Future;
use std::pin::Pin;

use leptos::prelude::*;
use leptos::task::spawn_local;
use turevia_data::{Answer, Ask, Gather, Query, Remote, Table};
use turevia_validation::Fault;

type Work<T> = Pin<Box<dyn Future<Output = T>>>;

/// Kayıtları sunucuda duran tablonun bağı. Tablo değişince sunucuya sorar, yazarken bekler, geç kalan
/// yanıtı yok sayar. `TableView` bileşenine `records` ile verilir.\
/// The link of a table whose records are on a server. It asks the server when the table changes, waits
/// while the user types and ignores an answer that comes late. It is given to `TableView` as `records`.
///
/// İsteği uygulama gönderir; yanıtı `turevia_api::read_answer`, hatayı `turevia_api::read_fault`
/// okur.\
/// The app sends the request; `turevia_api::read_answer` reads the answer and
/// `turevia_api::read_fault` the fault.
///
/// ```
/// use leptos::prelude::*;
/// use turevia_data::{Answer, Column, Query, Remote, Table};
/// use turevia_validation::{Fault, Kind};
/// use turevia_web::{Records, TableView};
///
/// // İstek burada gönderilir.
/// // The request is sent here.
/// async fn ask_server(query: Query) -> Result<Answer, Fault> {
///     let _ = query;
///     Err(Fault::new(Kind::Temporary))
/// }
///
/// #[component]
/// fn Customers() -> impl IntoView {
///     let table = RwSignal::new(Table::new([Column::text("name")]));
///     let records = Records::new(table, Remote::new(), ask_server);
///     view! { <TableView label="Customers" table records heading=|_| "Name".to_owned() /> }
/// }
/// ```
#[derive(Clone, Copy)]
pub struct Records {
    pub(crate) table: RwSignal<Table>,
    pub(crate) state: RwSignal<Remote>,
    fetch: Callback<Query, Work<Result<Answer, Fault>>>,
}

impl std::fmt::Debug for Records {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Records")
    }
}

impl Records {
    /// `remote` sayfa numarasını veya “daha fazla” düğmesini seçer, `fetch` soruyu sunucuya gönderir.\
    /// `remote` chooses page numbers or the “more” button, and `fetch` sends the query to the server.
    pub fn new<F, Fut>(table: RwSignal<Table>, mut remote: Remote, fetch: F) -> Self
    where
        F: Fn(Query) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<Answer, Fault>> + 'static,
    {
        // İlk çizimde “kayıt yok” görünmesin diye beklemeye hemen geçilir; soru, sayfa tarayıcıda
        // açılınca gider.
        // It starts to wait at once so that “no records” is not seen in the first drawing; the query
        // goes when the page opens in the browser.
        let first = StoredValue::new(table.with_untracked(|table| remote.ask(table)));
        let own = Self {
            table,
            state: RwSignal::new(remote),
            fetch: Callback::new(move |query| Box::pin(fetch(query)) as Work<_>),
        };
        Effect::new(move |_| {
            let next = table.with(|table| own.state.try_update(|state| state.ask(table)));
            let first = first.try_update_value(Option::take).flatten();
            own.send(next.flatten().or(first));
        });
        own
    }

    fn send(self, ask: Option<Ask>) {
        let Some(ask) = ask else {
            return;
        };
        let after = ask.after;
        let work = move || {
            if !ask.is_current() {
                return;
            }
            let Some(answer) = self.fetch.try_run(ask.query.clone()) else {
                return;
            };
            spawn_local(async move {
                let answer = answer.await;
                self.receive(&ask, answer);
            });
        };
        if after.is_zero() {
            work();
        } else {
            set_timeout(work, after);
        }
    }

    fn receive(self, ask: &Ask, answer: Result<Answer, Fault>) {
        // Yanıt geldiğinde tablo sayfadan kalkmış olabilir.
        // The table may have left the page when the answer comes.
        let Some(mut table) = self.table.try_get_untracked() else {
            return;
        };
        let before = table.clone();
        let next = self
            .state
            .try_update(|state| state.receive(&mut table, ask, answer));
        if table != before {
            self.table.set(table);
        }
        self.send(next.flatten());
    }

    /// Aynı kayıtları yeniden sorar; kayıt eklenince, değişince veya silinince çağrılır.\
    /// Asks for the same records again; called when a record is added, changed or deleted.
    pub fn reload(self) {
        let table = self.table;
        let ask = table.with_untracked(|table| self.state.try_update(|state| state.reload(table)));
        self.send(ask.flatten());
    }

    /// Yanıtlanamayan soruyu yeniden sorar.\
    /// Asks the query that could not be answered again.
    pub fn retry(self) {
        self.send(self.state.try_update(Remote::retry).flatten());
    }

    /// Listenin devamını sorar.\
    /// Asks for the rest of the list.
    pub fn load_more(self) {
        self.send(self.state.try_update(Remote::load_more).flatten());
    }

    /// Sunucudan gelen kayıtların durumu.\
    /// The state of the records that come from the server.
    #[must_use]
    pub fn with<T>(self, read: impl FnOnce(&Remote) -> T) -> T {
        self.state.with(read)
    }

    /// Filtreden geçen bütün kayıtları sunucudan ister; dışa aktarma için kullanılır. En çok `most`
    /// kayıt gelir; daha çoğu varsa yanıtın `more` değeri doğrudur.\
    /// Asks the server for all records that pass the filters; used for exporting. At most `most`
    /// records come; if there are more, `more` in the answer is true.
    ///
    /// # Errors
    ///
    /// Bölümlerden biri gelmezse.\
    /// If one of the parts does not come.
    pub async fn all(self, most: usize) -> Result<Answer, Fault> {
        let mut gather = self.table.with_untracked(|table| Gather::new(table, most));
        while let Some(query) = gather.next() {
            gather.add(self.fetch.run(query).await?);
        }
        Ok(gather.finish())
    }
}
