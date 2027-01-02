//! Tabloyu telefonun ekranına açar. Ekran kayıtları liste olarak çizer ve olayları iletir; süzme,
//! sıralama, seçim ve sayfalar Rust'tadır.
//! Opens the table to the phone's screen. The screen draws the records as a list and passes the
//! events on; filtering, sorting, selection and pages are in Rust.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread;

use turevia_data::{
    Answer, Ask, Cell, Column, ColumnKind, Filter, Gather, Order, Query, Remote, Row, Table, Total,
};
use turevia_export::Report;
use turevia_form::Form;
use turevia_locale::{Locale, fill};
use turevia_messages::Words;
use turevia_validation::{Fault, Kind};

use crate::chart::number;
use turevia_screens::Moment;

use crate::{Day, Language, PhoneFault, PhoneForm, PhoneReport, StreamDay, stream_days};

/// Kısa adı ve ekrandaki yazısı olan bir seçenek.
/// An option with a short name and a text on the screen.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct TableOption {
    /// Kısa adı.
    /// The short name.
    pub id: String,
    /// Ekrandaki yazısı.
    /// The text on the screen.
    pub label: String,
}

/// Kaydın ilk sütunu dışındaki bir değeri.
/// A value of the record other than its first column.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct TableValue {
    /// Sütunun kısa adı.
    /// The short name of the column.
    pub column: String,
    /// Sütunun başlığı.
    /// The heading of the column.
    pub heading: String,
    /// Yazılmış değer; bilinmiyorsa “-”.
    /// The written value; “-” if it is not known.
    pub text: String,
    /// Seçenek sütununda seçeneğin kısa adı.
    /// In a choice column, the short name of the option.
    pub choice: Option<String>,
}

/// Listedeki bir kayıt.
/// A record in the list.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct TableRecord {
    /// Kaydın kısa adı.
    /// The short name of the record.
    pub id: String,
    /// İlk sütunun değeri.
    /// The value of the first column.
    pub title: String,
    /// Görünen öteki sütunların değerleri, sırasıyla.
    /// The values of the other visible columns, in order.
    pub values: Vec<TableValue>,
    /// Seçili mi?
    /// Is it chosen?
    pub picked: bool,
}

/// Sütunun görünürlüğü ve sıralaması.
/// Whether a column is seen and how it is sorted.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ColumnState {
    /// Kısa adı.
    /// The short name.
    pub id: String,
    /// Başlığı.
    /// The heading.
    pub heading: String,
    /// Görünüyor mu?
    /// Is it seen?
    pub visible: bool,
    /// Kayıtlar ona göre sıralanabilir mi?
    /// Can the records be sorted by it?
    pub sortable: bool,
    /// Küçükten büyüğe sıralanıyorsa `true`, büyükten küçüğe ise `false`.
    /// `true` if sorted from small to large, `false` if from large to small.
    pub up: Option<bool>,
    /// Birden çok sütuna göre sıralanıyorsa kaçıncı olduğu.
    /// Its place if sorting by more than one column.
    pub rank: Option<i32>,
}

/// Seçilmiş bir filtre.
/// A chosen filter.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct TableFilter {
    /// Sütunun kısa adı.
    /// The short name of the column.
    pub id: String,
    /// Sütunun başlığı.
    /// The heading of the column.
    pub heading: String,
    /// Etiketin yazısı: “Şehir: Konya”.
    /// The text of the tag: “City: Konya”.
    pub label: String,
    /// Seçenekleri; sınır yazılan filtrede boştur.
    /// Its options; empty in a filter where limits are typed.
    pub options: Vec<TableOption>,
    /// Seçilenlerin kısa adları.
    /// The short names of the chosen ones.
    pub chosen: Vec<String>,
    /// Alt sınır kutusunun etiketi; seçenek filtresinde boştur.
    /// The label of the box for the lower limit; empty in a filter of options.
    pub first: String,
    /// Üst sınır kutusunun etiketi; seçenek filtresinde boştur.
    /// The label of the box for the upper limit; empty in a filter of options.
    pub last: String,
}

/// Tablonun ekranda görünen hâli.
/// The table as it is seen on the screen.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct TableState {
    /// Aranan yazı.
    /// The text being searched for.
    pub search: String,
    /// Arama veya filtre kayıtları azaltıyor mu?
    /// Does the search or a filter narrow the records?
    pub narrowed: bool,
    /// Açık sayfadaki kayıtlar.
    /// The records on the open page.
    pub records: Vec<TableRecord>,
    /// Bütün sütunlar, ekrandaki sırayla. İlki gizlenmez ve yeri değişmez.
    /// All columns, in the order on the screen. The first one is never hidden or moved.
    pub columns: Vec<ColumnState>,
    /// Seçilmiş filtreler.
    /// The chosen filters.
    pub filters: Vec<TableFilter>,
    /// Eklenebilecek filtrelerin sütunları.
    /// The columns of the filters that can be added.
    pub more_filters: Vec<TableOption>,
    /// Bütün sayfalarda seçilen kayıtların sayısı.
    /// The number of chosen records on all pages.
    pub picked: i32,
    /// Açık sayfanın hepsi seçiliyse `true`, bir bölümü seçiliyse yok.
    /// `true` if the whole open page is chosen, nothing if a part of it is.
    pub page_picked: Option<bool>,
    /// Açık sayfa; ilki sıfırdır.
    /// The open page; the first one is zero.
    pub page: i32,
    /// Sayfaların sayısı.
    /// The number of pages.
    pub pages: i32,
    /// Açık sayfanın yeri: “1-10 / 60”.
    /// The place of the open page: “1-10 / 60”.
    pub place: String,
    /// Sayfadaki kayıt sayısı.
    /// The number of records on a page.
    pub size: i32,
    /// Sayfadaki kayıt sayısının seçenekleri.
    /// The options for the number of records on a page.
    pub sizes: Vec<i32>,
    /// Sorgu her değiştiğinde artar; kayıtlar sunucudan geliyorsa yeniden istenir.
    /// Grows each time the query changes; if the records come from a server they are asked for
    /// again.
    pub asked: i32,
    /// Sunucudan kayıt bekleniyor mu?
    /// Are records awaited from the server?
    pub waiting: bool,
    /// Kayıtlar sunucudan alınamadı mı? Nedeni `fault` ile okunur.
    /// Could the records not be taken from the server? The reason is read with `fault`.
    pub failed: bool,
    /// Liste sayfa numarası yerine “Daha fazla göster” düğmesiyle mi uzuyor?
    /// Does the list grow with a “Show more” button instead of page numbers?
    pub grows: bool,
    /// Listenin devamı var mı?
    /// Is there more of the list?
    pub more: bool,
    /// Son sayfanın yeri biliniyor mu? Sunucu hepsini saymadıysa bilinmez.
    /// Is the place of the last page known? It is not if the server did not count them all.
    pub last_known: bool,
}

/// Bütün kayıtların raporu veya neden alınamadığı.
/// The report of all records, or why it could not be made.
#[derive(Debug, Clone, uniffi::Record)]
pub struct WholeReport {
    /// Rapor; yapılamadıysa yoktur.
    /// The report; it is missing if it could not be made.
    pub report: Option<PhoneReport>,
    /// Yapılamadıysa nedeni.
    /// The reason, if it could not be made.
    pub fault: Option<Arc<PhoneFault>>,
    /// Kayıtların yalnız bir bölümü girdiyse gösterilecek cümle.
    /// The sentence to show if only some of the records are in it.
    pub note: Option<String>,
}

type Heading = Box<dyn Fn(&'static str, &Locale) -> String + Send + Sync>;
type Fetch = Box<dyn Fn(Query) -> Result<Answer, Fault> + Send + Sync>;
type Moments = Box<dyn Fn(&[Row], &Locale) -> Vec<Moment> + Send + Sync>;
type Options = Box<dyn Fn(&'static str, &Locale) -> Vec<(String, String)> + Send + Sync>;

struct Inner {
    table: Table,
    locale: Locale,
    rows: Vec<Row>,
    /// Kayıtlar sunucudan sayfa sayfa geliyorsa sorguya uyanların sayısı.
    /// If the records come from a server page by page, the number of those that match the query.
    total: Option<usize>,
    asked: usize,
    /// Kayıtları tablo sunucudan kendisi istiyorsa onların durumu.
    /// If the table asks the server for the records itself, their state.
    remote: Option<Remote>,
    /// Gönderilmeyi bekleyen soru.
    /// The query waiting to be sent.
    ask: Option<Ask>,
}

/// Telefondaki tablo. Uygulamanın Rust bölümü kurar, ekran çizer.
/// The table on the phone. The Rust part of the app builds it and the screen draws it.
#[derive(uniffi::Object)]
pub struct PhoneTable {
    inner: Mutex<Inner>,
    heading: Heading,
    options: Options,
    moments: Option<Moments>,
    fetch: Option<Fetch>,
    /// Sunucudan yanıt gelince haber verir.
    /// Tells when an answer comes from the server.
    answered: Condvar,
}

impl std::fmt::Debug for PhoneTable {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let inner = self.lock();
        out.debug_struct("PhoneTable")
            .field("table", &inner.table)
            .field("rows", &inner.rows.len())
            .finish_non_exhaustive()
    }
}

impl PhoneTable {
    /// Boş tablo. `heading` sütunun başlığını verilen dilde söyler.
    /// An empty table. `heading` tells the heading of a column in the given language.
    #[must_use]
    pub fn new<Text: Into<String>>(
        table: Table,
        locale: Locale,
        heading: impl Fn(&'static str, &Locale) -> Text + Send + Sync + 'static,
    ) -> Self {
        Self {
            inner: Mutex::new(Inner {
                table,
                locale,
                rows: Vec::new(),
                total: None,
                asked: 0,
                remote: None,
                ask: None,
            }),
            heading: Box::new(move |id, locale| heading(id, locale).into()),
            options: Box::new(|_, _| Vec::new()),
            moments: None,
            fetch: None,
            answered: Condvar::new(),
        }
    }

    /// Kayıtları sunucudan kendisi isteyen tablo. `remote` sayfa numarasını veya “Daha fazla göster”
    /// düğmesini seçer, `fetch` soruyu sunucuya gönderir ve yanıtı bekler. Ekran onu arka planda
    /// çağırır; kullanıcı yazarken bekler ve geç kalan yanıtı yok sayar.
    /// A table that asks the server for the records itself. `remote` chooses page numbers or the
    /// “Show more” button; `fetch` sends the query to the server and waits for the answer. The screen
    /// calls it in the background, waits while the user types and ignores an answer that comes late.
    #[must_use]
    pub fn from_server(
        mut self,
        mut remote: Remote,
        fetch: impl Fn(Query) -> Result<Answer, Fault> + Send + Sync + 'static,
    ) -> Self {
        let inner = self.inner.get_mut().unwrap_or_else(PoisonError::into_inner);
        inner.ask = remote.ask(&inner.table);
        inner.remote = Some(remote);
        self.fetch = Some(Box::new(fetch));
        self
    }

    /// Seçenek sütunlarının seçeneklerini verir: kısa adı ve verilen dildeki yazısı.
    /// Gives the options of the choice columns: the short name and the text in the given language.
    #[must_use]
    pub fn options(
        self,
        options: impl Fn(&'static str, &Locale) -> Vec<(String, String)> + Send + Sync + 'static,
    ) -> Self {
        Self {
            options: Box::new(options),
            ..self
        }
    }

    /// Kayıtları liste yerine akış olarak gösterir: `moments`, satırları verilen dilde akışın kayıtlarına
    /// çevirir. Ekranda `TureviaHistory` çizer.
    /// Shows the records as a timeline instead of a list: `moments` turns the rows into the records of the
    /// timeline in the given language. `TureviaHistory` draws it on the screen.
    #[must_use]
    pub fn moments(
        self,
        moments: impl Fn(&[Row], &Locale) -> Vec<Moment> + Send + Sync + 'static,
    ) -> Self {
        Self {
            moments: Some(Box::new(moments)),
            ..self
        }
    }

    /// Bütün kayıtları verir; süzme, sıralama ve sayfalar telefonda yapılır.
    /// Gives all the records; filtering, sorting and pages are done on the phone.
    pub fn fill(&self, rows: Vec<Row>) {
        let mut inner = self.lock();
        (inner.rows, inner.total) = (rows, None);
    }

    /// Yalnız açık sayfanın kayıtlarını ve sorguya uyanların sayısını verir. Sunucuya
    /// [`Table::query`] sorulur.
    /// Gives only the records of the open page and the number of those that match the query. The
    /// server is asked with [`Table::query`].
    pub fn fill_page(&self, rows: Vec<Row>, total: usize) {
        let mut inner = self.lock();
        (inner.rows, inner.total) = (rows, Some(total));
    }

    /// Rust'ta tabloya ve kayıtlara doğrudan ulaşır.
    /// Reaches the table and the records directly in Rust.
    pub fn with<T>(&self, act: impl FnOnce(&mut Table, &mut Vec<Row>) -> T) -> T {
        let inner = &mut *self.lock();
        let before = inner.table.query();
        let done = act(&mut inner.table, &mut inner.rows);
        match &mut inner.remote {
            Some(remote) => {
                let ask = remote.ask(&inner.table);
                inner.want(ask);
            }
            None => inner.asked += usize::from(before != inner.table.query()),
        }
        done
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn change(&self, act: impl FnOnce(&mut Table)) {
        self.with(|table, _| act(table));
    }

    /// Seçenekleri sırayla tutar; her satır için uygulamaya yeniden sorulmaz.
    /// Keeps the options in order; the app is not asked again for every row.
    fn choices(&self, table: &Table, locale: &Locale) -> Vec<(&'static str, Choices)> {
        let all = table
            .columns()
            .filter(|one| one.kind() == ColumnKind::Choice);
        all.map(|one| (one.id(), (self.options)(one.id(), locale)))
            .collect()
    }
}

type Choices = Vec<(String, String)>;

fn options_of<'a>(all: &'a [(&'static str, Choices)], id: &str) -> &'a [(String, String)] {
    let found = all.iter().find(|(one, _)| *one == id);
    found.map_or(&[], |(_, options)| options)
}

/// Hücrenin yazısı; seçenek, tablonun dilindeki yazısıyla görünür.
/// The text of a cell; an option is seen with its text in the language of the table.
fn written(cell: &Cell, kind: ColumnKind, options: &[(String, String)], locale: &Locale) -> String {
    let own = match cell {
        Cell::Choice(id, _) => options.iter().find(|(one, _)| one == id),
        _ => None,
    };
    let text = own.map_or_else(|| cell.format(kind, locale), |(_, label)| label.clone());
    if text.is_empty() {
        "-".to_owned()
    } else {
        text
    }
}

impl Inner {
    /// Gönderilecek yeni soru varsa ekranın görmesini sağlar.
    /// Lets the screen see it if there is a new query to send.
    fn want(&mut self, ask: Option<Ask>) {
        if ask.is_some() {
            (self.ask, self.asked) = (ask, self.asked + 1);
        }
    }

    /// Açık sayfanın kayıtları ve sorguya uyanların sayısı.
    /// The records of the open page and the number of those that match the query.
    fn open(&self) -> (Vec<&Row>, usize) {
        if let Some(remote) = &self.remote {
            return (remote.rows().iter().collect(), remote.count());
        }
        if let Some(total) = self.total {
            return (self.rows.iter().collect(), total);
        }
        let found = self.table.found(&self.rows, &self.locale);
        let range = self.table.range(found.len());
        let rows = found[range].iter().map(|at| &self.rows[*at]).collect();
        (rows, found.len())
    }
}

#[uniffi::export]
impl PhoneTable {
    /// Tablonun ekranda görünen hâli.
    /// The table as it is seen on the screen.
    pub fn state(&self) -> TableState {
        let inner = &*self.lock();
        let (table, locale) = (&inner.table, &inner.locale);
        let (open, total) = inner.open();
        let choices = self.choices(table, locale);
        let visible: Vec<(usize, Column, String)> = table
            .visible()
            .map(|(at, one)| (at, *one, (self.heading)(one.id(), locale)))
            .collect();
        let text = |row: &Row, (at, column): (usize, &Column)| {
            let cell = row.cells.get(at).unwrap_or(&Cell::Empty);
            let options = options_of(&choices, column.id());
            written(cell, column.kind(), options, locale)
        };
        let record = |row: &&Row| TableRecord {
            id: row.id.clone(),
            title: visible
                .first()
                .map(|(at, column, _)| text(row, (*at, column)))
                .unwrap_or_default(),
            values: visible
                .iter()
                .skip(1)
                .map(|(at, column, heading)| TableValue {
                    column: column.id().to_owned(),
                    heading: heading.clone(),
                    text: text(row, (*at, column)),
                    choice: match row.cells.get(*at) {
                        Some(Cell::Choice(id, _)) => Some(id.clone()),
                        _ => None,
                    },
                })
                .collect(),
            picked: table.is_picked(&row.id),
        };
        let columns = table.columns().map(|column| ColumnState {
            id: column.id().to_owned(),
            heading: (self.heading)(column.id(), locale),
            visible: table.is_visible(column.id()),
            sortable: column.is_sortable(),
            up: table.order(column.id()).map(|order| order == Order::Up),
            rank: table.rank(column.id()).map(number),
        });
        let words = Words::of(locale);
        let filters = table.filters().iter().filter_map(|(id, filter)| {
            let column = table.columns().find(|one| one.id() == *id)?;
            let heading = (self.heading)(id, locale);
            let options = options_of(&choices, id);
            let label = match filter.describe(column.kind(), options, locale) {
                Some(value) => format!("{heading}: {value}"),
                None => heading.clone(),
            };
            let (first, last) = match filter {
                Filter::OneOf(_) => ("", ""),
                Filter::Between(..) => (words.at_least, words.at_most),
                Filter::Days(..) => (words.first_day, words.last_day),
            };
            Some(TableFilter {
                id: (*id).to_owned(),
                heading,
                label,
                options: options.iter().map(TableOption::from).collect(),
                chosen: match filter {
                    Filter::OneOf(chosen) => chosen.clone(),
                    _ => Vec::new(),
                },
                first: first.to_owned(),
                last: last.to_owned(),
            })
        });
        let left = table
            .columns()
            .filter(|one| one.is_filtered() && table.filter(one.id()).is_none());
        let ids: Vec<&str> = open.iter().map(|row| row.id.as_str()).collect();
        let remote = inner.remote.as_ref();
        let place = match remote {
            Some(remote) => remote.place(table, locale),
            None => Total::Exact(total).place(&table.range(total), locale),
        };
        let more = remote.is_some_and(Remote::has_more);
        TableState {
            search: table.searched().to_owned(),
            narrowed: table.is_filtered(),
            records: open.iter().map(record).collect(),
            columns: columns.collect(),
            filters: filters.collect(),
            more_filters: left
                .map(|one| TableOption {
                    id: one.id().to_owned(),
                    label: (self.heading)(one.id(), locale),
                })
                .collect(),
            picked: number(table.picked().len()),
            page_picked: table.is_page_picked(&ids),
            page: number(table.page(total)),
            pages: number(table.pages(total)),
            place,
            size: number(table.size()),
            sizes: table.sizes().iter().copied().map(number).collect(),
            asked: number(inner.asked),
            waiting: remote.is_some_and(Remote::is_busy),
            failed: remote.is_some_and(|remote| remote.fault().is_some()),
            grows: remote.is_some_and(Remote::grows),
            more,
            last_known: !more
                || remote.is_some_and(|remote| matches!(remote.total(), Total::Exact(_))),
        }
    }

    /// Açık kayıtların akıştaki günleri; yeni gün üsttedir. Akış olarak kurulmayan tabloda boştur.
    /// The days of the open records in the timeline with the new day on top. It is empty in a table that is
    /// not built as a timeline.
    pub fn days(&self, today: Day) -> Vec<StreamDay> {
        let inner = &*self.lock();
        let (Some(moments), Some(today)) = (&self.moments, today.date()) else {
            return Vec::new();
        };
        let rows: Vec<Row> = inner.open().0.into_iter().cloned().collect();
        stream_days(&moments(&rows, &inner.locale), today, &inner.locale)
    }

    /// Bekleyen soruyu sunucuya gönderir ve yanıt işlenince döner. Çağıran iş parçacığını bekletir;
    /// ekran bunu `asked` her değiştiğinde arka planda çağırır ve ardından kendini yeniler.
    /// Sends the waiting query to the server and returns when the answer is handled. It keeps the
    /// calling thread waiting; the screen calls it in the background each time `asked` changes and
    /// then refreshes itself.
    pub fn load(&self) {
        let Some(fetch) = &self.fetch else {
            return;
        };
        loop {
            let ask = {
                let mut inner = self.lock();
                loop {
                    if let Some(ask) = inner.ask.take() {
                        break ask;
                    }
                    if !inner.remote.as_ref().is_some_and(Remote::is_busy) {
                        return;
                    }
                    // Soruyu başka iş parçacığı gönderdi; ekran onun yanıtını bekler.
                    // Another thread sent the query; the screen waits for its answer.
                    inner = self
                        .answered
                        .wait(inner)
                        .unwrap_or_else(PoisonError::into_inner);
                }
            };
            thread::sleep(ask.after);
            if !ask.is_current() {
                continue;
            }
            // Uygulamanın kodu durursa tablo sonsuza dek beklemesin.
            // The table must not wait forever if the code of the app stops.
            let answer = catch_unwind(AssertUnwindSafe(|| fetch(ask.query.clone())));
            let answer = answer.unwrap_or_else(|_| Err(Fault::new(Kind::Unexpected)));
            let inner = &mut *self.lock();
            if let Some(remote) = &mut inner.remote {
                let next = remote.receive(&mut inner.table, &ask, answer);
                inner.want(next);
            }
            self.answered.notify_all();
        }
    }

    /// Aynı kayıtları yeniden ister; kayıt eklenince, değişince veya silinince çağrılır.
    /// Asks for the same records again; called when a record is added, changed or deleted.
    pub fn reload(&self) {
        let inner = &mut *self.lock();
        let table = &inner.table;
        let ask = inner.remote.as_mut().and_then(|one| one.reload(table));
        inner.want(ask);
    }

    /// Yanıtlanamayan soruyu yeniden sorar.
    /// Asks the query that could not be answered again.
    pub fn retry(&self) {
        let inner = &mut *self.lock();
        let ask = inner.remote.as_mut().and_then(Remote::retry);
        inner.want(ask);
    }

    /// Listenin devamını ister.
    /// Asks for the rest of the list.
    pub fn load_more(&self) {
        let inner = &mut *self.lock();
        let ask = inner.remote.as_mut().and_then(Remote::load_more);
        inner.want(ask);
    }

    /// Kayıtların neden alınamadığı.
    /// Why the records could not be taken.
    pub fn fault(&self) -> Option<Arc<PhoneFault>> {
        let inner = self.lock();
        let fault = inner.remote.as_ref().and_then(Remote::fault);
        fault.cloned().map(PhoneFault::new).map(Arc::new)
    }

    /// Kayıtları arar.
    /// Searches the records.
    pub fn search(&self, text: String) {
        self.change(|table| table.search(text));
    }

    /// Sütunu sıralamaya ekler, yönünü çevirir veya sıralamadan çıkarır.
    /// Adds the column to the sorting, turns its direction or takes it out of the sorting.
    pub fn sort(&self, column: &str) {
        self.change(|table| table.press_heading(column, true));
    }

    /// Sütunu gösterir veya gizler.
    /// Shows or hides the column.
    pub fn show_column(&self, column: &str, visible: bool) {
        self.change(|table| table.show_column(column, visible));
    }

    /// Sütunu verilen kadar aşağı, eksiyse yukarı taşır.
    /// Moves the column down by the given number of places, or up if it is negative.
    pub fn move_column(&self, column: &str, by: i32) {
        let by = isize::try_from(by).unwrap_or(0);
        self.change(|table| table.move_column(column, by));
    }

    /// Kaydı seçer veya bırakır.
    /// Chooses the record or lets it go.
    pub fn pick(&self, record: &str) {
        self.change(|table| table.pick(record, false, &[]));
    }

    /// Açık sayfanın hepsini seçer; hepsi seçiliyse bırakır.
    /// Chooses the whole open page; lets it go if all of it is chosen.
    pub fn pick_page(&self) {
        let inner = &mut *self.lock();
        let ids: Vec<String> = inner.open().0.iter().map(|row| row.id.clone()).collect();
        let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
        inner.table.pick_page(&ids);
    }

    /// Seçilen kayıtların kısa adları.
    /// The short names of the chosen records.
    pub fn picked(&self) -> Vec<String> {
        self.lock().table.picked().map(str::to_owned).collect()
    }

    /// Bütün seçimi bırakır.
    /// Lets the whole selection go.
    pub fn clear_picked(&self) {
        self.change(Table::clear_picked);
    }

    /// Sayfa açar; ilki sıfırdır.
    /// Opens a page; the first one is zero.
    pub fn open_page(&self, page: i32) {
        self.change(|table| table.open_page(page.try_into().unwrap_or(0)));
    }

    /// Sayfadaki kayıt sayısını değiştirir.
    /// Changes the number of records on a page.
    pub fn set_size(&self, size: i32) {
        if let Ok(size) = size.try_into() {
            self.change(|table| table.set_size(size));
        }
    }

    /// Sütunun değeri seçilmemiş filtresini ekler.
    /// Adds the filter of the column without a chosen value.
    pub fn add_filter(&self, column: &str) {
        self.change(|table| table.add_filter(column));
    }

    /// Seçeneği filtreye ekler veya çıkarır.
    /// Adds the option to the filter or takes it out.
    pub fn toggle_choice(&self, column: &str, choice: &str) {
        self.change(|table| table.toggle_choice(column, choice));
    }

    /// Alt ve üst sınırın yazıldığı form; alanları `first` ve `last` adını taşır.
    /// The form the lower and the upper limit are typed into; its fields are named `first` and
    /// `last`.
    pub fn limits(&self, column: &str) -> Arc<PhoneForm> {
        let inner = self.lock();
        let kind = inner.table.columns().find(|one| one.id() == column);
        let filter = inner.table.filter(column);
        let form = kind
            .zip(filter)
            .and_then(|(column, filter)| filter.form(column.kind(), inner.locale));
        let form = form.unwrap_or_else(|| Form::new(inner.locale, []));
        Arc::new(PhoneForm::new(form))
    }

    /// Forma yazılan sınırlarla süzer.
    /// Filters by the limits typed into the form.
    pub fn set_limits(&self, column: &str, form: &PhoneForm) {
        self.change(|table| {
            let kind = table.columns().find(|one| one.id() == column);
            if let Some(kind) = kind.map(Column::kind) {
                let filter = form.with(|form| Filter::written(kind, form));
                if table.filter(column) != Some(&filter) {
                    table.set_filter(column, filter);
                }
            }
        });
    }

    /// Filtreyi kaldırır.
    /// Removes the filter.
    pub fn remove_filter(&self, column: &str) {
        self.change(|table| table.remove_filter(column));
    }

    /// Aramayı ve bütün filtreleri temizler.
    /// Clears the search and all the filters.
    pub fn clear_filters(&self) {
        self.change(Table::clear_filters);
    }

    /// Sütunların saklanacak düzeni.
    /// The layout of the columns, to be stored.
    pub fn layout(&self) -> String {
        self.lock().table.layout()
    }

    /// Saklanan düzeni geri yükler; tanınmayan sütun atlanır.
    /// Loads the stored layout back; a column that is not known is skipped.
    pub fn set_layout(&self, text: &str) {
        self.change(|table| table.set_layout(text));
    }

    /// Görünen sütunlarla Excel dosyası ve yazdırılacak sayfa. Seçili kayıt varsa yalnız onlar,
    /// yoksa bütün sayfalardaki süzülen kayıtlar girer.
    /// The Excel file and the page to print, with the visible columns. If there are chosen records
    /// only they are in it, otherwise the filtered records of all pages.
    pub fn report(&self, title: String) -> PhoneReport {
        let inner = &*self.lock();
        let (table, locale) = (&inner.table, &inner.locale);
        let heading = |id| (self.heading)(id, locale);
        let report = match &inner.remote {
            Some(remote) => Report::of_answer(title, table, remote.rows(), heading),
            None if inner.total.is_some() => Report::of_answer(title, table, &inner.rows, heading),
            None => Report::of_table(title, table, &inner.rows, heading, locale),
        };
        PhoneReport::new(&report, locale)
    }

    /// Filtreden geçen bütün kayıtların raporu. Kayıtlar sunucudaysa bölüm bölüm istenir ve en çok
    /// `most` kayıt girer; çağıran iş parçacığını bekletir, ekran bunu arka planda çağırır.
    /// The report of all records that pass the filters. If the records are on a server they are asked
    /// for part by part and at most `most` of them go in; it keeps the calling thread waiting and the
    /// screen calls it in the background.
    pub fn whole_report(&self, title: String, most: u32) -> WholeReport {
        let Some(fetch) = &self.fetch else {
            return WholeReport {
                report: Some(self.report(title)),
                fault: None,
                note: None,
            };
        };
        let (table, locale) = {
            let inner = self.lock();
            (inner.table.clone(), inner.locale)
        };
        let most = usize::try_from(most).unwrap_or(usize::MAX);
        let mut gather = Gather::new(&table, most);
        while let Some(query) = gather.next() {
            let answer = catch_unwind(AssertUnwindSafe(|| fetch(query)));
            match answer.unwrap_or_else(|_| Err(Fault::new(Kind::Unexpected))) {
                Ok(answer) => gather.add(answer),
                Err(fault) => {
                    return WholeReport {
                        report: None,
                        fault: Some(Arc::new(PhoneFault::new(fault))),
                        note: None,
                    };
                }
            }
        }
        let answer = gather.finish();
        let heading = |id| (self.heading)(id, &locale);
        let report = Report::of_answer(title, &table, &answer.rows, heading);
        let count = [("count", i64::from(number(answer.rows.len())).into())];
        let note = || fill(Words::of(&locale).export_cut, &locale, &count);
        WholeReport {
            report: Some(PhoneReport::new(&report, &locale)),
            fault: None,
            note: answer.more.then(note),
        }
    }

    /// Yazıları ve değerlerin yazımını verilen dile çevirir.
    /// Turns the texts and the way values are written into the given language.
    pub fn change_language(&self, language: &Language) {
        self.lock().locale = language.locale();
    }
}

impl From<&(String, String)> for TableOption {
    fn from((id, label): &(String, String)) -> Self {
        Self {
            id: id.clone(),
            label: label.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::choose_language;

    fn cities(_: &'static str, locale: &Locale) -> Vec<(String, String)> {
        let capital = if locale.id == "tr" {
            "Ankara"
        } else {
            "Angora"
        };
        let option = |id: &str, label: &str| (id.to_owned(), label.to_owned());
        vec![option("ankara", capital), option("konya", "Konya")]
    }

    fn people() -> PhoneTable {
        let table = Table::new([
            Column::text("name"),
            Column::choice("city").filtered(),
            Column::number("orders", 0).filtered(),
        ]);
        let people = PhoneTable::new(table.with_sizes([2]), Locale::TURKISH, |id, _| id);
        let row = |id: &str, name: &str, city: &str, orders: Option<i64>| {
            Row::new(id, [name.into(), Cell::choice(city, city), orders.into()])
        };
        people.fill(vec![
            row("1", "Şirin", "konya", Some(1_200)),
            row("2", "Ada", "ankara", None),
            row("3", "Çağrı", "konya", Some(7)),
        ]);
        people.options(cities)
    }

    fn titles(table: &PhoneTable) -> Vec<String> {
        let records = table.state().records.into_iter();
        records.map(|record| record.title).collect()
    }

    /// Neyi: kaydın başlığı, değerlerinin yazımı ve seçeneğin dili. Niçin: listede sütun başlığı
    /// yoktur, her değer kendi adıyla okunur; dil değişince eski dildeki seçenek kalmamalıdır.
    /// Nasıl: bir sayfa okunur, sonra dil İngilizceye çevrilir.
    /// What: the title of a record, how its values are written and the language of an option. Why: a
    /// list has no column headings, each value is read with its own name; when the language changes,
    /// an option in the old one must not stay. How: a page is read, then the language is turned into
    /// English.
    #[test]
    fn a_record_tells_its_values_with_their_names() {
        let table = people();
        let state = table.state();
        assert_eq!(titles(&table), ["Şirin", "Ada"]);
        assert_eq!((state.place.as_str(), state.pages), ("1-2 / 3", 2));
        let told = |record: &TableRecord| {
            let values = record.values.iter();
            let told = values.map(|one| format!("{}: {}", one.heading, one.text));
            told.collect::<Vec<_>>()
        };
        assert_eq!(told(&state.records[0]), ["city: Konya", "orders: 1.200"]);
        assert_eq!(told(&state.records[1]), ["city: Ankara", "orders: -"]);
        assert_eq!(state.records[1].values[0].choice.as_deref(), Some("ankara"));
        table.change_language(&choose_language("en"));
        assert_eq!(table.state().records[1].values[0].text, "Angora");
    }

    /// Neyi: arama, filtre ve sıralamanın listeyi ve sorgu sayacını değiştirmesi. Niçin: kayıtlar
    /// sunucudan geliyorsa ekran yeniden istemesi gerektiğini yalnız bu sayaçtan anlar; seçim
    /// yapmak yeni istek doğurmamalıdır. Nasıl: sınır ve seçenek filtresi eklenir, sıralanır,
    /// sonra bir kayıt seçilir.
    /// What: search, filters and sorting change the list and the query counter. Why: if the records
    /// come from a server, the screen knows only from this counter that it must ask again; choosing
    /// a record must not cause a new request. How: a limit and an option filter are added, the list
    /// is sorted and then a record is chosen.
    #[test]
    fn a_change_of_the_query_is_told_to_the_screen() {
        let table = people();
        table.sort("name");
        assert_eq!(titles(&table), ["Ada", "Çağrı"]);
        table.add_filter("orders");
        let form = table.limits("orders");
        form.with(|form| form.write("first", "5"));
        table.set_limits("orders", &form);
        table.add_filter("city");
        table.toggle_choice("city", "konya");
        assert_eq!(titles(&table), ["Çağrı", "Şirin"]);
        let state = table.state();
        let labels: Vec<_> = state.filters.iter().map(|one| one.label.as_str()).collect();
        assert_eq!(labels, ["orders: ≥ 5", "city: Konya"]);
        assert_eq!(state.filters[0].first, "En az");
        assert!(state.more_filters.is_empty() && state.narrowed);
        table.pick("3");
        table.set_limits("orders", &form);
        assert_eq!(table.state().asked, state.asked);
        table.search("şirin".to_owned());
        assert!(table.state().asked > state.asked);
        assert_eq!(titles(&table), ["Şirin"]);
        table.clear_filters();
        assert_eq!(table.state().place, "1-2 / 3");
        assert_eq!(table.picked(), ["3"]);
    }

    /// Neyi: sunucudan gelen sayfanın olduğu gibi gösterilmesi. Niçin: sunucunun sıraladığı ve
    /// kestiği sayfa telefonda bir daha kesilirse ikinci sayfa boş görünür. Nasıl: ikinci sayfa
    /// açılır, tek kayıt ve toplam verilir, sayfa seçilir.
    /// What: a page that comes from a server is shown as it is. Why: if a page sorted and cut by the
    /// server were cut again on the phone, the second page would look empty. How: the second page is
    /// opened, one record and the total are given, and the page is chosen.
    #[test]
    fn a_page_from_the_server_is_shown_as_it_is() {
        let table = people();
        table.open_page(1);
        table.fill_page(vec![Row::new("41", [Cell::from("Umut")])], 41);
        let state = table.state();
        assert_eq!(titles(&table), ["Umut"]);
        assert_eq!((state.place.as_str(), state.page), ("3-4 / 41", 1));
        table.pick_page();
        assert_eq!(table.state().page_picked, Some(true));
        assert_eq!(table.picked(), ["41"]);
        let report = table.report("Kişiler: Aralık".to_owned());
        assert_eq!(report.file_name, "Kişiler- Aralık.xlsx");
        assert!(report.excel.starts_with(b"PK") && report.page.contains("Umut"));
    }

    /// Neyi: kayıtlarını sunucudan isteyen tablonun beklemesi, hatası, devamı ve raporu. Niçin: ekran
    /// yalnız bu durumu çizer; kaybolan bir haber, listeyi sonsuza dek beklerken bırakır. Nasıl: önce
    /// hata veren, sonra beş kaydı ikişer ikişer veren bir sunucuyla liste sonuna kadar uzatılır.
    /// What: the waiting, the fault, the rest and the report of a table that asks a server for its
    /// records. Why: the screen draws only this state; a lost signal would leave the list waiting
    /// forever. How: with a server that first fails and then gives five records two by two, the list
    /// is grown to its end.
    #[test]
    fn a_table_asks_the_server_for_its_records() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        let calls = Arc::new(AtomicUsize::new(0));
        let seen = Arc::clone(&calls);
        let server = move |query: Query| {
            match seen.fetch_add(1, Ordering::SeqCst) {
                0 => panic!("uygulamanın kodu durdu"),
                1 => return Err(Fault::new(Kind::Temporary)),
                _ => {}
            }
            let rows = (query.skip..(query.skip + query.size).min(5))
                .map(|at| Row::new(at.to_string(), [Cell::from(format!("Kayıt {at}"))]));
            Ok(Answer {
                rows: rows.collect(),
                total: Total::Over(4),
                more: query.skip + query.size < 5,
            })
        };
        let table = Table::new([Column::text("name")]).with_sizes([2]);
        let table = PhoneTable::new(table, Locale::TURKISH, |id, _| id);
        let table = Arc::new(table.from_server(Remote::growing(), server));
        assert!(table.state().waiting);
        table.load();
        let fault = table.fault().expect("hata gösterilir");
        assert_eq!(fault.fault().kind, Kind::Unexpected);
        table.retry();
        table.load();
        assert!(table.state().failed && !table.state().waiting);

        // Ekran kapanıp açılırsa aynı yanıtı iki iş parçacığı bekler; ikisi de döner.
        // If the screen closes and opens, two threads wait for the same answer; both return.
        table.retry();
        let other = Arc::clone(&table);
        let other = thread::spawn(move || other.load());
        table.load();
        other.join().expect("bekleyen de döner");
        assert_eq!(titles(&table), ["Kayıt 0", "Kayıt 1"]);
        let state = table.state();
        assert!(state.grows && state.more && !state.last_known);

        let asked = state.asked;
        for _ in 0..3 {
            table.load_more();
            table.load();
        }
        let state = table.state();
        assert_eq!((state.records.len(), state.more), (5, false));
        assert!(state.asked > asked);
        table.pick("1");
        assert_eq!(table.state().asked, state.asked);
        table.clear_picked();

        let whole = table.whole_report("Kişiler".to_owned(), 100);
        assert!(
            whole.note.is_none() && whole.report.is_some_and(|one| one.page.contains("Kayıt 4"))
        );
        let whole = table.whole_report("Kişiler".to_owned(), 3);
        let note = whole.note.expect("eksik olduğu söylenir");
        assert!(note.contains('3'), "{note}");
    }
}
