//! Kayıtları sunucuda duran tablonun sorularını göndermek.\
//! Sending the queries of a table whose records are on a server.

use std::future::Future;
use std::thread;

use iced::Task;
use iced::futures::channel::oneshot;
use turevia_data::{Answer, Ask, Gather, Query, Table};
use turevia_validation::Fault;

/// Soruyu sunucuya gönderen iş. Kullanıcı yazarken bekler; o sırada yenisi çıktıysa hiç göndermez.
/// Yanıt, sorusuyla birlikte iletiye çevrilip `Remote::receive` işlevine verilir.\
/// The work that sends a query to the server. It waits while the user types and does not send at all
/// if a newer one has come meanwhile. The answer is turned into a message together with its query and
/// given to `Remote::receive`.
///
/// `fetch` uygulamanın isteğidir ve `Application` için seçilen yürütücüde koşar; soru yoksa iş de
/// yoktur.\
/// `fetch` is the request of the app and runs on the executor chosen for the application; without a
/// query there is no work.
///
/// ```
/// use iced::{Element, Task};
/// use turevia_data::{Answer, Ask, Query, Remote, Table};
/// use turevia_desktop::{TableView, Ui, ask_records};
/// use turevia_validation::{Fault, Kind};
///
/// struct Customers {
///     table: Table,
///     remote: Remote,
/// }
///
/// #[derive(Debug, Clone)]
/// enum Message {
///     Table(Table),
///     Answer((Ask, Result<Answer, Fault>)),
///     Retry,
///     More,
/// }
///
/// // İstek burada gönderilir.
/// // The request is sent here.
/// async fn fetch(query: Query) -> Result<Answer, Fault> {
///     let _ = query;
///     Err(Fault::new(Kind::Temporary))
/// }
///
/// impl Customers {
///     fn update(&mut self, message: Message) -> Task<Message> {
///         let ask = match message {
///             Message::Table(table) => {
///                 self.table = table;
///                 self.remote.ask(&self.table)
///             }
///             Message::Answer((ask, answer)) => {
///                 self.remote.receive(&mut self.table, &ask, answer)
///             }
///             Message::Retry => self.remote.retry(),
///             Message::More => self.remote.load_more(),
///         };
///         ask_records(ask, fetch).map(Message::Answer)
///     }
///
///     fn view(&self, ui: &Ui) -> Element<'_, Message> {
///         let heading = |id: &'static str| id.to_owned();
///         TableView::new(ui, "Customers", &self.table, self.remote.rows(), heading, Message::Table)
///             .remote(&self.remote, Message::Retry, Message::More)
///             .into()
///     }
/// }
/// ```
pub fn ask_records<F, Fut>(ask: Option<Ask>, fetch: F) -> Task<(Ask, Result<Answer, Fault>)>
where
    F: FnOnce(Query) -> Fut + Send + 'static,
    Fut: Future<Output = Result<Answer, Fault>> + Send + 'static,
{
    let Some(ask) = ask else {
        return Task::none();
    };
    let work = async move {
        if !ask.after.is_zero() {
            // Bekleme, yürütücünün saatine bağlanmasın diye kendi iş parçacığında yapılır.
            // The wait is done in its own thread so that it does not depend on the clock of the executor.
            let (done, wait) = oneshot::channel::<()>();
            let after = ask.after;
            thread::spawn(move || {
                thread::sleep(after);
                drop(done);
            });
            let _ = wait.await;
        }
        if !ask.is_current() {
            return None;
        }
        let answer = fetch(ask.query.clone()).await;
        Some((ask, answer))
    };
    Task::future(work).and_then(Task::done)
}

/// Filtreden geçen bütün kayıtları sunucudan bölüm bölüm ister; dışa aktarma bununla yapılır. En çok
/// `most` kayıt gelir; daha çoğu varsa yanıtın `more` değeri doğrudur.\
/// Asks the server for all records that pass the filters, part by part; exporting is done with it. At
/// most `most` records come; if there are more, `more` in the answer is true.
pub fn all_records<F, Fut>(table: &Table, most: usize, fetch: F) -> Task<Result<Answer, Fault>>
where
    F: Fn(Query) -> Fut + Send + 'static,
    Fut: Future<Output = Result<Answer, Fault>> + Send + 'static,
{
    let mut gather = Gather::new(table, most);
    Task::future(async move {
        while let Some(query) = gather.next() {
            gather.add(fetch(query).await?);
        }
        Ok(gather.finish())
    })
}
