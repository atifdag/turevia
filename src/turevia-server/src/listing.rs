use std::fmt;

use turevia_data::{Answer, Column, ColumnKind, Filter as Chosen, Order, Query, Row, Table, Total};
use turevia_db::{
    Access, AnyColumn, Common, Filter, Result, Row as Found, Scope, Select, Type, Zone,
};

/// Ekrandaki tablo ile veritabanındaki tablonun bağı. Program açılırken bir kez kurulur; ekranın
/// tanımı ile sütunlar birbirini tutmuyorsa o anda durur.\
/// The link between the table on the screen and the table in the database. It is built once when the
/// program starts, and stops right then if the definition of the screen and the columns do not match.
///
/// ```
/// use turevia_data::{Cell, Column as Shown, Row, Table as Screen};
/// use turevia_db::{Column, Id, Schema, Table};
/// use turevia_server::Listing;
///
/// const ID: Column<Id> = Column::new("id");
/// const NAME: Column<String> = Column::text("name", 120).searched();
/// const ORDERS: Column<i64> = Column::new("orders");
/// const CUSTOMERS: Table = Table::new("customers", &[&ID, &NAME, &ORDERS]);
///
/// // Ekran da aynı tanımı kullanır.
/// // The screen uses the same definition too.
/// fn screen() -> Screen {
///     Screen::new([Shown::text("name"), Shown::number("orders", 0).filtered()])
/// }
///
/// # #[tokio::main(flavor = "current_thread")]
/// # async fn main() -> turevia_db::Result<()> {
/// # let db = turevia_sqlite::memory();
/// # Schema::new("shop", &[&CUSTOMERS]).upgrade(&db).await.unwrap();
/// # db.run(&CUSTOMERS.insert().set(&ID, Id::new()).set(&NAME, "Ada").set(&ORDERS, 3)).await?;
/// let customers = Listing::new(screen(), CUSTOMERS.select(), &[("name", &NAME), ("orders", &ORDERS)]);
///
/// let mut table = screen();
/// table.search("ad");
/// let answer = customers
///     .answer(&db, &table.query(), |row| {
///         let cells = [Cell::from(row.get(&NAME)), Cell::from(row.get(&ORDERS))];
///         Row::new(row.get(&ID).to_string(), cells)
///     })
///     .await?;
/// assert_eq!(answer.rows.len(), 1);
/// # Ok(())
/// # }
/// ```
///
/// Kuruma ait tablo [`TenantTable`](turevia_db::TenantTable) ise aynı bağ kurulur, yanıt
/// [`TenantDb`](turevia_db::TenantDb) ile alınır.\
/// If the table belongs to tenants ([`TenantTable`](turevia_db::TenantTable)) the same link is built and
/// the answer is taken with a [`TenantDb`](turevia_db::TenantDb).
#[derive(Clone)]
pub struct Listing<S: Scope = Common> {
    table: Table,
    select: Select<S>,
    columns: Vec<(&'static str, &'static dyn AnyColumn)>,
    most: usize,
    zone: Zone,
}

impl<S: Scope> fmt::Debug for Listing<S> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let names = self.columns.iter().map(|(name, _)| name);
        f.debug_tuple("Listing")
            .field(&names.collect::<Vec<_>>())
            .finish()
    }
}

impl<S: Scope> Listing<S> {
    /// `table` ekrandaki tablo, `select` okunacak kayıtlar, `columns` ekrandaki sütun adlarının
    /// karşılığıdır. Arama, bu sütunlardan
    /// [`searched`](turevia_db::Column::searched) olanlarda yapılır.\
    /// `table` is the table on the screen, `select` the records to read and `columns` what the names
    /// of the columns on the screen stand for. The search is done in those of these columns that are
    /// [`searched`](turevia_db::Column::searched).
    ///
    /// # Panics
    ///
    /// Süzülen veya sıralanan bir sütunun karşılığı verilmemişse ya da türü veya ondalık basamağı
    /// uymuyorsa durur.\
    /// Stops if a column that is filtered or sorted by is not given, or if its type or its decimal
    /// places do not match.
    #[must_use]
    pub fn new(
        table: Table,
        select: Select<S>,
        columns: &[(&'static str, &'static dyn AnyColumn)],
    ) -> Self {
        for column in table.defined() {
            let name = column.id();
            let own = columns.iter().find(|(one, _)| *one == name);
            match own {
                Some((_, own)) => assert!(
                    fits(column, own.kind()),
                    "`{name}` sütununun türü veritabanındaki `{}` sütununa uymuyor",
                    own.id()
                ),
                None => assert!(
                    !column.is_sortable() && !column.is_filtered(),
                    "`{name}` sütununun veritabanındaki karşılığı verilmedi"
                ),
            }
        }
        Self {
            table,
            select,
            columns: columns.to_vec(),
            most: 10_000,
            zone: Zone::UTC,
        }
    }

    /// Kayıtlar bu sayıya kadar sayılır; fazlası ekranda “10.000+” diye görünür. Varsayılan
    /// 10.000'dir.\
    /// The records are counted up to this number; beyond it the screen shows “10,000+”. The default is
    /// 10,000.
    #[must_use]
    pub const fn count_to(mut self, most: usize) -> Self {
        self.most = most;
        self
    }

    /// Dünya saatiyle saklanan an sütunu güne göre süzülürken günün hangi bölgeye göre başlayıp biteceği.
    /// Varsayılan dünya saatidir. Kurumların bölgesi ayrıysa istek başına verilir.\
    /// The region by which a day starts and ends when a column of moments stored in world time is filtered
    /// by day. The default is world time. If tenants are in different regions it is given for each request.
    #[must_use]
    pub const fn zone(mut self, zone: Zone) -> Self {
        self.zone = zone;
        self
    }

    /// Ekrandaki tablo; soruyu okumak ve yanıtı yazmak için de bu kullanılır.\
    /// The table on the screen; it is also used for reading the query and writing the answer.
    #[must_use]
    pub const fn table(&self) -> &Table {
        &self.table
    }

    /// Kullanıcının göremeyeceği kayıtları dışarıda bırakır: liste de sayı da bu koşulla daralır.\
    /// Leaves out the records the user may not see: both the list and the number are narrowed by this
    /// condition.
    #[must_use]
    pub fn only(&self, filter: Filter) -> Self {
        let mut own = self.clone();
        own.select = own.select.filter(filter);
        own
    }

    fn column(&self, name: &str) -> Option<&'static dyn AnyColumn> {
        let found = self.columns.iter().find(|(one, _)| *one == name);
        found.map(|(_, column)| *column)
    }

    fn select(&self, query: &Query) -> Select<S> {
        let all: Vec<&dyn AnyColumn> = self.columns.iter().map(|(_, one)| *one as _).collect();
        let mut select = self.select.clone();
        select = select.filter(Filter::search(&all, &query.search));
        for (name, filter) in &query.filters {
            let Some(column) = self.column(name) else {
                continue;
            };
            select = select.filter(match filter {
                Chosen::OneOf(all) => Filter::chosen(column, all),
                Chosen::Between(first, last) => Filter::between(column, *first, *last),
                Chosen::Days(first, last) => Filter::days_in(column, *first, *last, self.zone),
            });
        }
        for (name, order) in &query.sort {
            if let Some(column) = self.column(name) {
                select = select.sort(column, *order == Order::Down);
            }
        }
        select
    }

    /// İstenen sayfayı okur. `row` bulunan kaydı ekranın satırına çevirir; değerler sütunların
    /// tanımlandığı sıradadır. Soru, dışarıdan geldiyse önce `turevia_api::read_query` ile okunmuş
    /// olmalıdır.\
    /// Reads the wanted page. `row` turns a record that was found into a row of the screen; the values
    /// are in the order in which the columns were defined. If the query came from outside, it must
    /// have been read with `turevia_api::read_query` first.
    ///
    /// # Errors
    ///
    /// Veritabanı yanıt vermezse.\
    /// If the database does not answer.
    pub async fn answer<A: Access<Scope = S>>(
        &self,
        db: &A,
        query: &Query,
        row: impl Fn(&Found) -> Row,
    ) -> Result<Answer> {
        let select = self.select(query);
        let (skip, size) = (whole(query.skip), whole(query.size));
        // Bir kayıt fazla istenir; gelirse sonraki sayfa vardır.
        // One record more is asked for; if it comes there is a next page.
        let part = select.clone().part(skip, size.saturating_add(1));
        let found = db.read(&part).await?;
        let more = found.len() > query.size;
        let rows: Vec<Row> = found.iter().take(query.size).map(row).collect();
        let seen = query.skip + rows.len();
        let total = if !more && (seen > query.skip || query.skip == 0) {
            // Listenin sonu görüldüyse saymaya gerek yoktur.
            // There is no need to count if the end of the list was seen.
            if seen > self.most {
                Total::Over(self.most)
            } else {
                Total::Exact(seen)
            }
        } else {
            let most = whole(self.most);
            let count = db.count_to(&select, most.saturating_add(1)).await?;
            if count > most {
                Total::Over(self.most)
            } else {
                // Okuma ile sayma arasında kayıt silinmiş olabilir.
                // A record may have been deleted between the reading and the counting.
                let least = if rows.is_empty() {
                    0
                } else {
                    seen + usize::from(more)
                };
                Total::Exact(usize::try_from(count).unwrap_or(self.most).max(least))
            }
        };
        Ok(Answer { rows, total, more })
    }
}

fn whole(count: usize) -> u64 {
    u64::try_from(count).unwrap_or(u64::MAX)
}

/// Ekrandaki sütunla veritabanındaki sütun aynı değeri mi taşıyor?\
/// Do the column on the screen and the one in the database carry the same value?
fn fits(column: &Column, kind: Type) -> bool {
    match (column.kind(), kind) {
        (ColumnKind::Number(decimals), Type::Number(own)) => decimals == own,
        (ColumnKind::Money(currency), Type::Number(own)) => currency.decimals == own,
        (ColumnKind::Number(_) | ColumnKind::Money(_), _) => false,
        (ColumnKind::Date | ColumnKind::DateTime, own) if column.is_filtered() => {
            matches!(own, Type::Date | Type::DateTime | Type::Stamp)
        }
        (ColumnKind::Choice, own) if column.is_filtered() => {
            matches!(own, Type::Text(_) | Type::Id | Type::Number(_) | Type::Flag)
        }
        _ => true,
    }
}
