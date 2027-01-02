//! Kayıtları sunucuda duran tablo: ne zaman sorulacağı, gelen yanıtın geçerli olup olmadığı ve
//! bekleme.\
//! A table whose records are on a server: when to ask, whether an answer still counts, and waiting.

use std::collections::BTreeSet;
use std::ops::Range;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use turevia_locale::Locale;
use turevia_validation::Fault;

use crate::{Query, Row, Table};

/// Yazma durunca sorulmadan önce beklenen süre.\
/// The time waited after typing stops, before asking.
const TYPING: Duration = Duration::from_millis(300);

/// Soruya uyan kayıtların sayısı.\
/// The number of records that match a query.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Total {
    /// Tam sayısı.\
    /// The exact number.
    Exact(usize),
    /// Bu kadardan çok. Çok büyük listede sunucu hepsini saymaz.\
    /// More than this many. In a very large list the server does not count them all.
    Over(usize),
}

impl Total {
    /// Sayının yazısı; tam değilse sonunda `+` durur.\
    /// The number as text; it ends with `+` if it is not exact.
    ///
    /// ```
    /// use turevia_data::Total;
    /// use turevia_locale::Locale;
    ///
    /// assert_eq!(Total::Exact(1_250).format(&Locale::TURKISH), "1.250");
    /// assert_eq!(Total::Over(10_000).format(&Locale::TURKISH), "10.000+");
    /// ```
    #[must_use]
    pub fn format(self, locale: &Locale) -> String {
        let (count, end) = match self {
            Self::Exact(count) => (count, ""),
            Self::Over(count) => (count, "+"),
        };
        write(count, locale) + end
    }

    /// Ekrandaki kayıtların yeri: “26-50 / 1.250”.\
    /// The place of the records on the screen: “26-50 / 1,250”.
    #[must_use]
    pub fn place(self, range: &Range<usize>, locale: &Locale) -> String {
        let first = if range.is_empty() { 0 } else { range.start + 1 };
        let (first, last) = (write(first, locale), write(range.end, locale));
        format!("{first}-{last} / {}", self.format(locale))
    }
}

fn write(count: usize, locale: &Locale) -> String {
    let count = i64::try_from(count).unwrap_or(i64::MAX);
    locale.numbers.format(count, 0)
}

/// Sunucunun bir soruya yanıtı.\
/// The answer of the server to a query.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Answer {
    /// İstenen kayıtlar, istenen sırayla.\
    /// The wanted records, in the wanted order.
    pub rows: Vec<Row>,
    /// Soruya uyanların sayısı.\
    /// The number of records that match.
    pub total: Total,
    /// Bunlardan sonra başka kayıt var mı?\
    /// Are there more records after these?
    pub more: bool,
}

/// Sunucuya gönderilecek soru. [`after`](Self::after) kadar beklenir; bu sürede yenisi çıkmadıysa
/// gönderilir.\
/// A query to send to the server. It is held for [`after`](Self::after) and sent if no newer one has
/// come meanwhile.
#[derive(Debug, Clone)]
pub struct Ask {
    /// Sorulacak bilgi.\
    /// What to ask.
    pub query: Query,
    /// Göndermeden önce beklenecek süre; yazarken her harfte soru gitmez.\
    /// How long to wait before sending; while typing, a query does not go out at every letter.
    pub after: Duration,
    number: u64,
    latest: Arc<AtomicU64>,
}

impl Ask {
    /// Soru hâlâ geçerli mi? Sonra başka bir şey istendiyse değildir.\
    /// Does the query still count? It does not if something else was wanted since.
    #[must_use]
    pub fn is_current(&self) -> bool {
        self.latest.load(Ordering::SeqCst) == self.number
    }
}

/// Sunucudan gelen kayıtları ve bekleyen soruyu tutar. Ağ isteğini uygulama yapar.\
/// Keeps the records that came from a server and the query that is waiting. The app makes the network
/// request.
///
/// ```
/// use turevia_data::{Answer, Cell, Column, Remote, Row, Table, Total};
///
/// let mut table = Table::new([Column::text("name")]);
/// let mut remote = Remote::new();
/// let first = remote.ask(&table).expect("ilk sayfa sorulur");
///
/// // Yanıt gelmeden arama yazılır; ilk sorunun yanıtı artık geçersizdir.
/// // A search is typed before the answer comes; the answer to the first query no longer counts.
/// table.search("ada");
/// let second = remote.ask(&table).expect("arama sorulur");
/// assert!(!first.is_current() && second.is_current());
/// assert!(remote.is_busy());
///
/// let rows = vec![Row::new("7", [Cell::from("Ada")])];
/// let answer = Answer { rows, total: Total::Exact(1), more: false };
/// remote.receive(&mut table, &second, Ok(answer));
/// assert_eq!(remote.rows().len(), 1);
/// assert!(!remote.is_busy());
/// ```
#[derive(Debug)]
pub struct Remote {
    rows: Vec<Row>,
    total: Total,
    more: bool,
    grows: bool,
    /// Tablonun son sorulan hâli.\
    /// The state of the table that was asked for last.
    asked: Option<Query>,
    /// Son gönderilen soru; “daha fazla yükle” ile gelen bölümün sorusu da olabilir.\
    /// The last query sent; it can also be the one for a part brought by “load more”.
    sent: Option<Query>,
    /// Sıradaki bölümün yeri. Yinelenen kayıt atılsa da sunucudaki yere göre ilerler.\
    /// The place of the next part. It follows the place on the server even if a repeated record is
    /// left out.
    next: usize,
    busy: bool,
    fault: Option<Fault>,
    latest: Arc<AtomicU64>,
}

impl Default for Remote {
    fn default() -> Self {
        Self::new()
    }
}

impl Remote {
    /// Sayfa numarasıyla gezilen kayıtlar.\
    /// Records gone through by page number.
    #[must_use]
    pub fn new() -> Self {
        Self {
            rows: Vec::new(),
            total: Total::Exact(0),
            more: false,
            grows: false,
            asked: None,
            sent: None,
            next: 0,
            busy: false,
            fault: None,
            latest: Arc::default(),
        }
    }

    /// Sayfa düğmelerinin yerine “daha fazla” düğmesi durur; gelen kayıtlar listenin sonuna eklenir.\
    /// A “more” button stands in place of the page buttons; the records that come are added to the end
    /// of the list.
    #[must_use]
    pub fn growing() -> Self {
        Self {
            grows: true,
            ..Self::new()
        }
    }

    /// Kayıtlar listenin sonuna mı ekleniyor?\
    /// Are records added to the end of the list?
    #[must_use]
    pub const fn grows(&self) -> bool {
        self.grows
    }

    /// Ekranda duran kayıtlar.\
    /// The records on the screen.
    #[must_use]
    pub fn rows(&self) -> &[Row] {
        &self.rows
    }

    /// Soruya uyanların sayısı.\
    /// The number of records that match.
    #[must_use]
    pub const fn total(&self) -> Total {
        self.total
    }

    /// Ekrandakilerden sonra başka kayıt var mı?\
    /// Are there more records after the ones on the screen?
    #[must_use]
    pub const fn has_more(&self) -> bool {
        self.more
    }

    /// Yanıt bekleniyor mu?\
    /// Is an answer awaited?
    #[must_use]
    pub const fn is_busy(&self) -> bool {
        self.busy
    }

    /// Son sorunun neden yanıtlanamadığı.\
    /// Why the last query could not be answered.
    #[must_use]
    pub const fn fault(&self) -> Option<&Fault> {
        self.fault.as_ref()
    }

    /// Sayfa düğmelerinin kullanacağı kayıt sayısı. Toplam tam bilinmiyorsa görülen son kayda göre
    /// büyür.\
    /// The number of records the page buttons use. If the total is not known exactly, it grows with
    /// the last record seen.
    #[must_use]
    pub fn count(&self) -> usize {
        match self.total {
            Total::Exact(count) => count,
            Total::Over(_) if !self.more => self.next,
            Total::Over(count) => (count + 1).max(self.next + 1),
        }
    }

    /// Ekrandaki kayıtların yeri: “26-50 / 10.000+”.\
    /// The place of the records on the screen: “26-50 / 10,000+”.
    #[must_use]
    pub fn place(&self, table: &Table, locale: &Locale) -> String {
        let range = if self.grows {
            0..self.rows.len()
        } else {
            table.range(self.count())
        };
        self.total.place(&range, locale)
    }

    fn send(&mut self, query: Query, after: Duration) -> Ask {
        let number = self.latest.fetch_add(1, Ordering::SeqCst) + 1;
        self.sent = Some(query.clone());
        (self.busy, self.fault) = (true, None);
        Ask {
            query,
            after,
            number,
            latest: Arc::clone(&self.latest),
        }
    }

    /// Tablo her değiştiğinde çağrılır. Sunucudan istenen bir şey değiştiyse soruyu verir; satır
    /// seçmek veya sütun gizlemek soru doğurmaz.\
    /// Called each time the table changes. It gives a query if something wanted from the server has
    /// changed; choosing a row or hiding a column causes none.
    pub fn ask(&mut self, table: &Table) -> Option<Ask> {
        let mut query = table.query();
        if self.grows {
            query.skip = 0;
        }
        let old = self.asked.as_ref();
        if old == Some(&query) {
            return None;
        }
        let typed = old.is_some_and(|old| old.search != query.search);
        let after = if typed && !query.search.is_empty() {
            TYPING
        } else {
            Duration::ZERO
        };
        self.asked = Some(query.clone());
        Some(self.send(query, after))
    }

    /// Aynı kayıtları yeniden sorar; bir kayıt eklenince veya değişince çağrılır.\
    /// Asks for the same records again; called when a record is added or changed.
    pub fn reload(&mut self, table: &Table) -> Option<Ask> {
        self.asked = None;
        self.ask(table)
    }

    /// Yanıtlanamayan soruyu yeniden sorar.\
    /// Asks the query that could not be answered again.
    pub fn retry(&mut self) -> Option<Ask> {
        self.fault.as_ref()?;
        let query = self.sent.clone()?;
        Some(self.send(query, Duration::ZERO))
    }

    /// Listenin sonundan sonraki kayıtları sorar.\
    /// Asks for the records after the end of the list.
    pub fn load_more(&mut self) -> Option<Ask> {
        if !self.grows || !self.more || self.busy {
            return None;
        }
        let mut query = self.asked.clone()?;
        query.skip = self.next;
        Some(self.send(query, Duration::ZERO))
    }

    /// Yanıtı işler; geçerliliği kalmamış sorunun yanıtını yok sayar. Açık sayfa artık yoksa kalan
    /// son sayfayı açar ve onun sorusunu verir.\
    /// Handles the answer; the answer to a query that no longer counts is ignored. If the open page is
    /// no longer there, it opens the last one left and gives the query for it.
    pub fn receive(
        &mut self,
        table: &mut Table,
        ask: &Ask,
        answer: Result<Answer, Fault>,
    ) -> Option<Ask> {
        if !self.busy || !ask.is_current() || !Arc::ptr_eq(&self.latest, &ask.latest) {
            return None;
        }
        self.busy = false;
        let adds = self.grows && ask.query.skip > 0;
        let answer = match answer {
            Ok(answer) => answer,
            Err(fault) => {
                // Eski kayıtlar yeni soruya uymaz; yalnız listenin devamı istendiyse kalırlar.
                // The old records do not match the new query; they stay only if the rest of the list
                // was wanted.
                if !adds {
                    self.clear();
                }
                self.fault = Some(fault);
                return None;
            }
        };
        self.next = ask.query.skip + answer.rows.len();
        (self.total, self.more) = (answer.total, answer.more);
        if adds {
            // Arada eklenen kayıt ötekileri kaydırır ve sınırdaki kayıt ikinci kez gelebilir.
            // A record added meanwhile shifts the others, and the one at the edge can come twice.
            let known: BTreeSet<String> = self.rows.iter().map(|row| row.id.clone()).collect();
            let new = answer
                .rows
                .into_iter()
                .filter(|row| !known.contains(&row.id));
            self.rows.extend(new);
            return None;
        }
        self.rows = answer.rows;
        if self.rows.is_empty() && ask.query.skip > 0 {
            let (Total::Exact(left) | Total::Over(left)) = self.total;
            let last = table.pages(left) - 1;
            if last < ask.query.skip / ask.query.size.max(1) {
                table.open_page(last);
                return self.ask(table);
            }
        }
        None
    }

    fn clear(&mut self) {
        self.rows.clear();
        (self.total, self.more, self.next) = (Total::Exact(0), false, 0);
    }
}

/// Filtreden geçen bütün kayıtları bölüm bölüm ister; dışa aktarma bununla yapılır.\
/// Asks for all records that pass the filters, part by part; exporting is done with it.
///
/// ```
/// use turevia_data::{Answer, Cell, Column, Gather, Row, Table, Total};
///
/// let table = Table::new([Column::text("name")]).with_sizes([2]);
/// let server = |skip: usize, size: usize| {
///     let rows = (skip..(skip + size).min(5)).map(|at| Row::new(at.to_string(), [Cell::from("x")]));
///     Answer { rows: rows.collect(), total: Total::Exact(5), more: skip + size < 5 }
/// };
///
/// let mut gather = Gather::new(&table, 1_000);
/// while let Some(query) = gather.next() {
///     gather.add(server(query.skip, query.size));
/// }
/// assert_eq!(gather.finish().rows.len(), 5);
/// ```
#[derive(Debug, Clone)]
pub struct Gather {
    query: Query,
    most: usize,
    known: BTreeSet<String>,
    rows: Vec<Row>,
    over: bool,
    more: bool,
}

impl Gather {
    /// En çok `most` kayıt toplar.\
    /// Collects at most `most` records.
    #[must_use]
    pub fn new(table: &Table, most: usize) -> Self {
        let mut query = table.query();
        query.skip = 0;
        query.size = table.sizes().iter().copied().max().unwrap_or(query.size);
        Self {
            query,
            most,
            known: BTreeSet::new(),
            rows: Vec::new(),
            over: false,
            more: true,
        }
    }

    /// Sıradaki bölümün sorusu; hepsi geldiyse `None`.\
    /// The query for the next part; `None` if all have come.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<Query> {
        self.more.then(|| self.query.clone())
    }

    /// Gelen bölümü ekler.\
    /// Adds the part that came.
    pub fn add(&mut self, answer: Answer) {
        self.query.skip += answer.rows.len();
        self.more = answer.more && !answer.rows.is_empty();
        for row in answer.rows {
            if self.rows.len() == self.most {
                (self.over, self.more) = (true, false);
                return;
            }
            if self.known.insert(row.id.clone()) {
                self.rows.push(row);
            }
        }
        if self.more && self.rows.len() == self.most {
            (self.over, self.more) = (true, false);
        }
    }

    /// Toplanan kayıtlar. Sınır aşıldıysa `more` doğrudur ve toplam [`Total::Over`] olur.\
    /// The collected records. If the limit was passed, `more` is true and the total is
    /// [`Total::Over`].
    #[must_use]
    pub fn finish(self) -> Answer {
        let count = self.rows.len();
        Answer {
            rows: self.rows,
            total: if self.over {
                Total::Over(count)
            } else {
                Total::Exact(count)
            },
            more: self.over,
        }
    }
}

#[cfg(test)]
mod tests {
    use turevia_validation::Kind;

    use super::*;
    use crate::{Cell, Column};

    const TR: Locale = Locale::TURKISH;

    fn table() -> Table {
        let columns = [Column::text("name"), Column::text("city").hidden()];
        Table::new(columns).with_sizes([2, 4])
    }

    fn part(ids: Range<usize>, total: Total, more: bool) -> Result<Answer, Fault> {
        let rows = ids.map(|id| Row::new(id.to_string(), [Cell::from("x")]));
        Ok(Answer {
            rows: rows.collect(),
            total,
            more,
        })
    }

    fn ids(remote: &Remote) -> Vec<&str> {
        remote.rows().iter().map(|row| row.id.as_str()).collect()
    }

    /// Neden: her harfte giden soru sunucuyu yorar, geç gelen eski yanıt da yeni aramanın sonucunu
    /// ezer. Nasıl: arama yazılırken, satır seçilirken ve eski yanıt gelirken sorulanlara bakılır.\
    /// Why: a query at every letter tires the server, and an old answer that comes late overwrites the
    /// result of the new search. How: what is asked is checked while a search is typed, a row is chosen
    /// and an old answer comes.
    #[test]
    fn only_the_last_question_counts() {
        let (mut table, mut remote) = (table(), Remote::new());
        let first = remote.ask(&table).unwrap();
        assert_eq!((first.after, first.query.size), (Duration::ZERO, 2));
        assert!(remote.ask(&table).is_none());
        table.pick("1", false, &[]);
        table.show_column("city", true);
        assert!(remote.ask(&table).is_none());

        table.search("a");
        let typed = remote.ask(&table).unwrap();
        assert_eq!(typed.after, TYPING);
        remote.receive(&mut table, &first, part(0..2, Total::Exact(9), true));
        assert!(remote.is_busy() && remote.rows().is_empty());
        remote.receive(&mut table, &typed, part(3..4, Total::Exact(1), false));
        assert_eq!(ids(&remote), ["3"]);
        // Aynı yanıt ikinci kez gelirse sayılmaz.
        // The same answer does not count a second time.
        remote.receive(&mut table, &typed, part(0..2, Total::Exact(2), false));
        assert_eq!(ids(&remote), ["3"]);
        table.search("");
        assert_eq!(remote.ask(&table).unwrap().after, Duration::ZERO);
    }

    /// Neden: hata sonrası ekranda kalan eski kayıtlar yeni aramanın sonucu sanılır. Nasıl: ikinci
    /// soru hata verir, sonra yeniden denenir.\
    /// Why: old records left on the screen after a fault are taken for the result of the new search.
    /// How: the second query fails and is then tried again.
    #[test]
    fn a_fault_can_be_tried_again() {
        let (mut table, mut remote) = (table(), Remote::new());
        let ask = remote.ask(&table).unwrap();
        remote.receive(&mut table, &ask, part(0..2, Total::Exact(3), true));
        assert!(remote.retry().is_none());
        table.open_page(1);
        let ask = remote.ask(&table).unwrap();
        assert_eq!(ids(&remote), ["0", "1"]);
        remote.receive(&mut table, &ask, Err(Fault::new(Kind::Temporary)));
        assert!(remote.rows().is_empty() && !remote.is_busy());
        assert_eq!(remote.fault().unwrap().kind, Kind::Temporary);
        let again = remote.retry().unwrap();
        assert!(remote.fault().is_none());
        assert_eq!(again.query, ask.query);
        remote.receive(&mut table, &again, part(2..3, Total::Exact(3), false));
        assert_eq!(remote.place(&table, &TR), "3-3 / 3");
    }

    /// Neden: son sayfadaki tek kayıt silinince boş sayfada kalınır. Nasıl: üçüncü sayfa açılır,
    /// sunucu iki sayfalık kayıt kaldığını söyler.\
    /// Why: when the only record on the last page is deleted, the user is left on an empty page. How:
    /// the third page is opened and the server says that two pages of records are left.
    #[test]
    fn a_page_that_is_gone_turns_into_the_last_one() {
        let (mut table, mut remote) = (table(), Remote::new());
        table.open_page(2);
        let ask = remote.ask(&table).unwrap();
        let next = remote.receive(&mut table, &ask, part(0..0, Total::Exact(4), false));
        let next = next.unwrap();
        assert_eq!((next.query.skip, next.is_current()), (2, true));
        assert!(remote.ask(&table).is_none());
        let done = remote.receive(&mut table, &next, part(2..4, Total::Exact(4), false));
        assert!(done.is_none());
        assert_eq!(remote.place(&table, &TR), "3-4 / 4");

        table.search("yok");
        let ask = remote.ask(&table).unwrap();
        let none = remote.receive(&mut table, &ask, part(0..0, Total::Exact(0), false));
        assert!(none.is_none() && !remote.is_busy());
        assert_eq!(remote.place(&table, &TR), "0-0 / 0");
    }

    /// Neden: toplam sınıra kadar sayıldığında sonraki sayfa düğmesi sınırda takılmamalı, listenin
    /// gerçek sonunda durmalıdır. Nasıl: sınırı 4 olan listede 4. ve sonraki kayıtlara geçilir.\
    /// Why: when the total is counted up to a limit, the next page button must not get stuck at the
    /// limit and must stop at the real end. How: in a list with a limit of 4 the pages after it are
    /// opened.
    #[test]
    fn pages_go_on_beyond_an_inexact_total() {
        let (mut table, mut remote) = (table(), Remote::new());
        let over = Total::Over(4);
        for (page, ids, more) in [(0, 0..2, true), (2, 4..6, true), (3, 6..7, false)] {
            table.open_page(page);
            let ask = remote.ask(&table).unwrap();
            remote.receive(&mut table, &ask, part(ids, over, more));
            let count = remote.count();
            assert_eq!(table.page(count), page);
            assert_eq!(page + 1 < table.pages(count), more);
        }
        assert_eq!(remote.place(&table, &TR), "7-7 / 4+");
    }

    /// Neden: liste büyürken araya giren kayıt sınırdaki kaydı iki kez getirir. Nasıl: ikinci bölüm
    /// ilkinin son kaydıyla başlar; sonra hata veren üçüncü bölümde eldekilerin kaldığına, arama
    /// değişince listenin baştan başladığına bakılır.\
    /// Why: a record that comes in between while the list grows brings the one at the edge twice. How:
    /// the second part starts with the last record of the first; then it is checked that the records
    /// stay when the third part fails, and that the list starts over when the search changes.
    #[test]
    fn a_growing_list_takes_each_record_once() {
        let (mut table, mut remote) = (table(), Remote::growing());
        let ask = remote.ask(&table).unwrap();
        assert!(remote.load_more().is_none());
        remote.receive(&mut table, &ask, part(0..2, Total::Exact(5), true));
        let ask = remote.load_more().unwrap();
        assert_eq!(ask.query.skip, 2);
        remote.receive(&mut table, &ask, part(1..3, Total::Exact(6), true));
        assert_eq!(ids(&remote), ["0", "1", "2"]);
        assert_eq!(remote.place(&table, &TR), "1-3 / 6");

        let ask = remote.load_more().unwrap();
        assert_eq!(ask.query.skip, 4);
        remote.receive(&mut table, &ask, Err(Fault::new(Kind::Temporary)));
        assert_eq!(remote.rows().len(), 3);
        assert_eq!(remote.retry().unwrap().query.skip, 4);

        table.search("a");
        let ask = remote.ask(&table).unwrap();
        remote.receive(&mut table, &ask, part(0..1, Total::Exact(1), false));
        assert_eq!((ids(&remote), remote.has_more()), (vec!["0"], false));
    }

    /// Neden: sınırsız dışa aktarma bellek doldurur; sessizce kesilen dosya da eksik olduğunu
    /// söylemez. Nasıl: beş kayıt, sınır dörtken ve beşken toplanır.\
    /// Why: exporting without a limit fills the memory, and a file cut in silence does not tell that
    /// it is incomplete. How: five records are collected with a limit of four and of five.
    #[test]
    fn collecting_tells_when_it_is_cut() {
        let collect = |most| {
            let mut gather = Gather::new(&table(), most);
            while let Some(query) = gather.next() {
                assert_eq!(query.size, 4);
                let end = (query.skip + query.size).min(5);
                let answer = part(query.skip..end, Total::Exact(5), end < 5);
                gather.add(answer.unwrap());
            }
            let all = gather.finish();
            (all.rows.len(), all.total, all.more)
        };
        assert_eq!(collect(4), (4, Total::Over(4), true));
        assert_eq!(collect(5), (5, Total::Exact(5), false));
    }
}
