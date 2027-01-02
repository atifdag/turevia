use std::fmt;
use std::sync::Arc;

use turevia_locale::{Locale, fill};
use turevia_messages::SetupWords;
use turevia_validation::Kind;

use crate::column::{About, Around, Fixed, check_name};
use crate::person::fits_number;
use crate::pool::{Command, Reply};
use crate::table::{Plan, TENANT};
use crate::{
    AnyColumn, AnyTable, Column, Db, Dialect, Error, Result, Select, Stamp, Table, Type, Value,
    Wait, Work,
};

type Act = Arc<dyn for<'a> Fn(&'a mut Work) -> Wait<'a, ()> + Send + Sync>;

/// Veritabanındaki tabloların sürümü. Sürümler arasındaki değişiklik tanımlardaki `since` ve `until`
/// değerlerinden çıkar; kayıtları değiştirmek gerekiyorsa adım eklenir.\
/// The version of the tables in a database. The changes between versions come from the `since` and
/// `until` values of the definitions; a step is added if records have to be changed.
///
/// ```
/// use turevia_db::{Column, Id, Schema, Sql, Table};
///
/// const ID: Column<Id> = Column::new("id");
/// const NAME: Column<String> = Column::text("name", 120);
/// // İkinci sürümde eklendi.
/// // Added in the second version.
/// const CITY: Column<Option<String>> = Column::text("city", 60).since(2);
/// const CUSTOMERS: Table = Table::new("customers", &[&ID, &NAME, &CITY]);
///
/// let schema = Schema::new("shop", &[&CUSTOMERS]).step(2, |work| {
///     Box::pin(async move {
///         let fill = Sql::new("UPDATE customers SET city = ").value(&CITY, "Ankara");
///         work.run_sql(&fill).await.map(|_| ())
///     })
/// });
/// assert_eq!(schema.version(), 2);
/// ```
#[derive(Clone)]
pub struct Schema {
    name: &'static str,
    pub(crate) tables: Vec<Plan>,
    steps: Vec<(u32, Act)>,
}

impl fmt::Debug for Schema {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Schema({} {})", self.name, self.version())
    }
}

/// Yapılan güncelleme.\
/// An update that was done.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Moved {
    /// Önceki sürüm; boş veritabanında 0.\
    /// The version before; 0 in an empty database.
    pub from: u32,
    /// Şimdiki sürüm.\
    /// The version now.
    pub to: u32,
}

/// Uygulamanın açılmasını veya tabloların güncellenmesini durduran neden.\
/// The reason that stops the app from starting or the tables from being updated.
#[derive(Debug)]
#[non_exhaustive]
pub enum Stop {
    /// Veritabanı uygulamadan eski; güncelleme komutu çalıştırılmalı.\
    /// The database is older than the app; the update command must be run.
    Old {
        /// Veritabanındaki sürüm.\
        /// The version in the database.
        found: u32,
        /// Uygulamanın beklediği sürüm.\
        /// The version the app expects.
        wanted: u32,
    },
    /// Veritabanı uygulamadan yeni; uygulama güncellenmeli.\
    /// The database is newer than the app; the app must be updated.
    New {
        /// Veritabanındaki sürüm.\
        /// The version in the database.
        found: u32,
        /// Uygulamanın tanıdığı sürüm.\
        /// The version the app knows.
        wanted: u32,
    },
    /// Başka bir güncelleme sürüyor; hiçbir şey değiştirilmedi.\
    /// Another update is running; nothing was changed.
    Busy,
    /// Bu sürüme geçilemedi ve yapılanlar geri alındı; önceki sürümler yerinde durur.\
    /// The database could not move to this version and what was done was undone; the versions before
    /// stay in place.
    Failed {
        /// Geçilemeyen sürüm.\
        /// The version that could not be moved to.
        version: u32,
        /// Nedeni.\
        /// The reason.
        error: Error,
    },
    /// Veritabanına ulaşılamadı.\
    /// The database could not be reached.
    Database(Error),
}

impl From<Error> for Stop {
    fn from(error: Error) -> Self {
        Self::Database(error)
    }
}

impl Stop {
    /// Kuran kişinin göreceği cümle.\
    /// The sentence the person who installs sees.
    #[must_use]
    pub fn text(&self, locale: &Locale) -> String {
        let words = SetupWords::of(locale);
        let number = |version: u32| i64::from(version).into();
        let put = |text: &str, values: &[(&str, turevia_locale::Value)]| fill(text, locale, values);
        match self {
            Self::Old { found, wanted } => put(
                words.schema_old,
                &[("found", number(*found)), ("wanted", number(*wanted))],
            ),
            Self::New { found, wanted } => put(
                words.schema_new,
                &[("found", number(*found)), ("wanted", number(*wanted))],
            ),
            Self::Busy => words.schema_busy.to_owned(),
            Self::Failed { version, error } => put(
                words.schema_failed,
                &[
                    ("version", number(*version)),
                    ("reason", error.to_string().into()),
                ],
            ),
            Self::Database(error) => error.to_string(),
        }
    }
}

impl fmt::Display for Stop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text(&Locale::ENGLISH))
    }
}

impl std::error::Error for Stop {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Failed { error, .. } | Self::Database(error) => Some(error),
            _ => None,
        }
    }
}

const NAME: Column<String> = Column::text("name", 50);
const VERSION: Column<i64> = Column::new("version");
const CHANGED: Column<Stamp> = Column::new("changed");
/// Hangi takımın hangi sürümde olduğu. Aynı veritabanında birden çok takım durabilir.\
/// Which set of tables is at which version. Several sets can stand in the same database.
const STATE: Table = Table::new("turevia_schema", &[&NAME, &VERSION, &CHANGED]);

/// Bir sütunun gerektirdiği veya tanımda verilen dizin.\
/// An index a column needs or one given in the definition.
struct Indexed {
    name: String,
    /// Değerler kurumun içinde mi aranır?\
    /// Are the values looked for within the tenant?
    owned: bool,
    columns: Vec<&'static str>,
    unique: bool,
    since: u32,
    until: Option<u32>,
}

impl Plan {
    fn start(&self) -> u32 {
        self.since.max(1)
    }

    fn start_of(&self, column: &About) -> u32 {
        column.since.max(self.start())
    }

    fn lives(&self, version: u32) -> bool {
        self.start() <= version && self.until.is_none_or(|until| version < until)
    }

    fn indexed(&self) -> Vec<Indexed> {
        let own = self
            .abouts()
            .filter(|column| column.unique || column.link.is_some());
        let own = own.map(|column| {
            let start = if column.unique { "uq" } else { "ix" };
            Indexed {
                name: format!("{start}_{}_{}", self.name, column.name),
                // Bağ kuralı gösterilen kaydı kurumuna bakmadan arar; o dizin yalnız sütundan oluşur.
                // The link rule looks for the record pointed to without its tenant; that index is made
                // of the column alone.
                owned: self.owned && column.unique,
                columns: vec![column.name],
                unique: column.unique,
                since: self.start_of(&column),
                until: column.until,
            }
        });
        let given = self.indexes.iter().map(|index| Indexed {
            name: index.name(self.name),
            owned: self.owned,
            columns: index.columns.to_vec(),
            unique: index.unique,
            since: index.since.max(self.start()),
            until: index.until,
        });
        // Anahtar kurumla başlamıyorsa kurumun listesi için ayrı dizin gerekir.
        // If the key does not start with the tenant, a list of the tenant needs its own index.
        let list = (self.owned && self.has_id()).then(|| Indexed {
            name: format!("ix_{}_{}", self.name, TENANT.name()),
            owned: true,
            columns: self.keys(),
            unique: false,
            since: self.start(),
            until: None,
        });
        own.chain(given).chain(list).collect()
    }
}

/// Dizinde ve anahtarda bulunabilen en uzun metin; SQL Server daha uzununu kabul etmez.\
/// The longest text that can be in an index and in a key; SQL Server does not accept a longer one.
const INDEXED_TEXT: u16 = 400;
const KEY_TEXT: u16 = 200;

impl Schema {
    /// Takımın adı ve tabloları. Bağlanan tablo, bağlanandan önce yazılır.\
    /// The name of the set and its tables. A table that is linked to is written before the one that
    /// links to it.
    ///
    /// # Panics
    ///
    /// Tanımda çelişki varsa durur: aynı ad iki kez, olmayan sütunun dizini, sonradan eklenen
    /// zorunlu sütunun varsayılanının verilmemesi, çok uzun dizin gibi. Bunlar kodun hatasıdır ve
    /// uygulamanın ilk çalıştırılışında görülür.\
    /// Stops if the definition contradicts itself: the same name twice, an index of a column that does
    /// not exist, a required column added later without a default, an index that is too long. These are
    /// errors of the code and are seen the first time the app runs.
    #[must_use]
    pub fn new(name: &'static str, tables: &[&dyn AnyTable]) -> Self {
        Self::after(name, &[], tables)
    }

    /// [`new`](Self::new) gibi; tabloları başka takımların tablolarına da bağlanabilir. O takımlar önce
    /// kurulur.\
    /// Like [`new`](Self::new); its tables can also link to the tables of other sets. Those sets are made
    /// first.
    ///
    /// ```
    /// use turevia_db::{Column, Id, Schema, Table};
    ///
    /// const ID: Column<Id> = Column::new("id");
    /// const UNITS: Table = Table::new("units", &[&ID]);
    /// const UNIT: Column<Option<Id>> = Column::new("unit").links(&UNITS);
    /// const CUSTOMERS: Table = Table::new("customers", &[&ID, &UNIT]);
    ///
    /// let units = Schema::new("units", &[&UNITS]);
    /// let shop = Schema::after("shop", &[&units], &[&CUSTOMERS]);
    /// # let _ = shop;
    /// ```
    ///
    /// # Panics
    ///
    /// [`new`](Self::new) gibi.\
    /// Like [`new`](Self::new).
    #[must_use]
    pub fn after(name: &'static str, others: &[&Self], tables: &[&dyn AnyTable]) -> Self {
        check_name(name);
        let tables: Vec<Plan> = tables.iter().map(|table| table.plan()).collect();
        let others = others.iter().flat_map(|one| one.tables.iter().copied());
        let mut before: Vec<Plan> = others.collect();
        for table in &tables {
            let same = |one: &Plan| one.name == table.name;
            assert!(!before.iter().any(same), "{} iki kez var", table.name);
            check_table(table, &before);
            before.push(*table);
        }
        Self {
            name,
            tables,
            steps: Vec::new(),
        }
    }

    /// Bu sürüme geçerken kayıtlarda yapılacak iş. Yeni sütunlar eklendikten sonra, eskiler
    /// çıkarılmadan önce çalışır; sürümün bütün değişiklikleriyle birlikte yazılır veya geri alınır.\
    /// Work to do on the records while moving to this version. It runs after the new columns are added
    /// and before the old ones are taken out; it is written or undone together with all changes of the
    /// version.
    ///
    /// Adım, tabloların o sürümdeki hâlinde çalışır; bu yüzden komutları [`Sql`](crate::Sql) ile
    /// yazılır. Aranan veya sıralanan bir sütunu değiştiren adımda, yanındaki yazılar yalnız o sürümde
    /// eklendiyse yeniden hazırlanır.\
    /// A step runs on the tables as they are in that version; so its commands are written with
    /// [`Sql`](crate::Sql). If a step changes a searched or sorted column, the texts next to it are
    /// prepared again only if they were added in that version.
    #[must_use]
    pub fn step<F>(mut self, version: u32, act: F) -> Self
    where
        F: for<'a> Fn(&'a mut Work) -> Wait<'a, ()> + Send + Sync + 'static,
    {
        self.steps.push((version.max(1), Arc::new(act)));
        self
    }

    /// Kodun beklediği sürüm.\
    /// The version the code expects.
    #[must_use]
    pub fn version(&self) -> u32 {
        let tables = self.tables.iter().flat_map(|table| {
            let columns = table.abouts().flat_map(|column| {
                let sorted = column.sorted.map(|(_, since)| since);
                let matched = column.matched;
                [
                    Some(column.since),
                    column.until,
                    column.searched,
                    sorted,
                    matched,
                ]
            });
            let indexes = table.indexes.iter();
            let indexes = indexes.flat_map(|index| [Some(index.since), index.until]);
            let own = [Some(table.start()), table.until];
            own.into_iter().chain(columns).chain(indexes).flatten()
        });
        let steps = self.steps.iter().map(|(version, _)| *version);
        tables.chain(steps).max().unwrap_or(1)
    }

    /// Veritabanındaki sürüm; tablolar hiç kurulmadıysa 0.\
    /// The version in the database; 0 if the tables were never made.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn found(&self, db: &Db) -> Result<u32> {
        let mut work = db.begin().await?;
        let found = self.now(&mut work).await?;
        work.undo().await?;
        Ok(found)
    }

    async fn now(&self, work: &mut Work) -> Result<u32> {
        if !work.has_table(STATE.name()).await? {
            return Ok(0);
        }
        let own = STATE.select().filter(NAME.is(self.name));
        let row = work.first(&own).await?;
        Ok(row.map_or(0, |row| u32::try_from(row.get(&VERSION)).unwrap_or(0)))
    }

    /// Uygulama açılırken çağrılır: veritabanı beklenen sürümde değilse uygulama açılmaz. Tabloları
    /// değiştirmez.\
    /// It is called while the app starts: the app does not start if the database is not at the expected
    /// version. It does not change the tables.
    ///
    /// # Errors
    ///
    /// Sürüm farklıysa veya veritabanına ulaşılamazsa.\
    /// If the version is different or the database cannot be reached.
    pub async fn check(&self, db: &Db) -> Result<(), Stop> {
        let (found, wanted) = (self.found(db).await?, self.version());
        match found.cmp(&wanted) {
            std::cmp::Ordering::Less => Err(Stop::Old { found, wanted }),
            std::cmp::Ordering::Equal => Ok(()),
            std::cmp::Ordering::Greater => Err(Stop::New { found, wanted }),
        }
    }

    /// Tabloları beklenen sürüme getirir; yalnız yöneticinin çalıştırdığı komuttan çağrılır. Her sürüm
    /// ya bütünüyle yazılır ya geri alınır; yeniden çalıştırılınca kaldığı sürümden sürer.\
    /// Brings the tables to the expected version; it is called only from a command the administrator
    /// runs. Each version is either written as a whole or undone; when it is run again it goes on from
    /// the version it stopped at.
    ///
    /// # Errors
    ///
    /// Başka bir güncelleme sürüyorsa, veritabanı uygulamadan yeniyse, bir sürüme geçilemezse veya
    /// veritabanına ulaşılamazsa.\
    /// If another update is running, the database is newer than the app, a version cannot be moved to
    /// or the database cannot be reached.
    pub async fn upgrade(&self, db: &Db) -> Result<Moved, Stop> {
        const LOCK: &str = "turevia_schema";
        let mut guard = db.apart().await?;
        let Reply::Free(true) = guard.call(Command::Lock(LOCK)).await? else {
            return Err(Stop::Busy);
        };
        let done = self.climb(db).await;
        // Bağlantı kapanırsa hak zaten düşer.
        // If the connection closes the right is given up anyway.
        if guard.call(Command::Unlock(LOCK)).await.is_err() {
            guard.close();
        }
        done
    }

    async fn climb(&self, db: &Db) -> Result<Moved, Stop> {
        let wanted = self.version();
        let from = self.found(db).await?;
        if from > wanted {
            return Err(Stop::New {
                found: from,
                wanted,
            });
        }
        for version in from + 1..=wanted {
            let mut work = db.begin().await?;
            let done = self.move_to(version, &mut work, db.dialect()).await;
            let done = match done {
                Ok(()) => work.commit().await,
                Err(error) => {
                    let _ = work.undo().await;
                    Err(error)
                }
            };
            if let Err(error) = done {
                return Err(Stop::Failed { version, error });
            }
            tracing::info!(schema = self.name, version, "the tables were updated");
        }
        Ok(Moved { from, to: wanted })
    }

    async fn move_to(&self, version: u32, work: &mut Work, dialect: &dyn Dialect) -> Result<()> {
        if !work.has_table(STATE.name()).await? {
            for text in create(&STATE.plan, 1, dialect) {
                run(work, &text).await?;
            }
        }
        if self.now(work).await? + 1 != version {
            return Err(Error::new(
                Kind::ChangedByOther,
                "the version of the database changed in the meantime",
            ));
        }
        let (add, drop) = self.texts(version, dialect);
        for text in add {
            run(work, &text).await?;
        }
        for (_, act) in self.steps.iter().filter(|(at, _)| *at == version) {
            act(work).await?;
        }
        for table in self.tables.iter().filter(|table| table.lives(version)) {
            let filled = table.abouts().filter(|column| {
                let sorted = column.sorted.map(|(_, since)| since);
                let since = [column.searched, sorted, column.matched];
                column.lives(version)
                    && table.start_of(column) < version
                    && since.contains(&Some(version))
            });
            for column in filled {
                refill(work, table, &column, version).await?;
            }
        }
        for text in drop {
            run(work, &text).await?;
        }
        let (number, now) = (i64::from(version), Stamp::now());
        let state = if version == 1 {
            STATE.insert().set(&NAME, self.name)
        } else {
            STATE.update(NAME.is(self.name))
        };
        work.run(&state.set(&VERSION, number).set(&CHANGED, now))
            .await?;
        Ok(())
    }

    /// Bu sürümün ekleyen ve çıkaran komutları.\
    /// The commands of this version that add and that take out.
    fn texts(&self, version: u32, dialect: &dyn Dialect) -> (Vec<String>, Vec<String>) {
        let (mut add, mut drop) = (Vec::new(), Vec::new());
        for table in &self.tables {
            let name = dialect.quote(table.name);
            if table.start() == version {
                add.extend(create(table, version, dialect));
            } else if table.lives(version) {
                for column in table.abouts() {
                    for (one, since) in parts(table, &column) {
                        if since == version && column.until != Some(version) {
                            let text = define(table, &one, dialect, true);
                            add.push(format!(
                                "ALTER TABLE {name} {} {text}",
                                dialect.add_column()
                            ));
                        }
                    }
                }
                for index in table.indexed() {
                    if index.since == version {
                        add.push(create_index(table, &index, dialect));
                    }
                }
            }
            if table.until == Some(version) {
                drop.insert(0, format!("DROP TABLE {name}"));
                continue;
            }
            if !table.lives(version) {
                continue;
            }
            for index in table.indexed() {
                if index.until == Some(version) {
                    drop.push(dialect.drop_index(&name, &dialect.quote(&index.name)));
                }
            }
            for column in table.abouts().filter(|one| one.until == Some(version)) {
                for (one, _) in parts(table, &column) {
                    let rules: Vec<_> = rules(table, &one)
                        .iter()
                        .map(|one| dialect.quote(one))
                        .collect();
                    drop.extend(dialect.drop_column(&name, &dialect.quote(&one.name), &rules));
                }
            }
        }
        (add, drop)
    }
}

fn check_table(table: &Plan, before: &[Plan]) {
    let name = table.name;
    let columns: Vec<About> = table.abouts().collect();
    let own = columns.iter().any(|one| one.name == TENANT.name());
    assert!(!(table.owned && own), "{name}: kurum sütununu paket ekler");
    for (at, column) in columns.iter().enumerate() {
        let own = column.name;
        let same = |one: &About| one.name == own;
        assert!(!columns[..at].iter().any(same), "{name}.{own} iki kez var");
        let later = table.start_of(column) > table.start();
        let ready = column.optional || column.default.is_some();
        assert!(
            !later || ready,
            "sonradan eklenen {name}.{own} varsayılan değer ister"
        );
        if let Some(link) = column.link {
            let known = before.iter().any(|one| one.name == link.name) || link.name == name;
            assert!(known, "{name}.{own}: {} tablosu önce yazılır", link.name);
            assert!(
                link.keys().len() == 1,
                "{name}.{own}: {} tek anahtarlı değil",
                link.name
            );
            assert!(
                !link.owned || (table.owned && link.has_id()),
                "{name}.{own}: {} tablosunu kuruma ait tablo ve `Id` anahtarıyla gösterir",
                link.name
            );
            assert!(
                !later || column.optional,
                "sonradan eklenen bağ {name}.{own} boş kalabilmeli"
            );
        }
        if column.sealed {
            let plain = column.searched.is_none() && column.sorted.is_none();
            assert!(plain, "şifreli {name}.{own} aranamaz ve sıralanamaz");
            let bare = column.link.is_none() && column.default.is_none() && !column.version;
            assert!(
                bare,
                "şifreli {name}.{own} bağ, sürüm ve varsayılan değer taşımaz"
            );
        }
        assert!(
            column.sealed || column.matched.is_none(),
            "{name}.{own} şifreli değil; `matched` gerekmez"
        );
        let long = matches!(column.kind, Type::LongText | Type::Bytes);
        assert!(
            !(long && column.sorted.is_some()),
            "{name}.{own} sıralanamaz"
        );
    }
    let find = |one: &str| {
        let found = table.find(one);
        found.unwrap_or_else(|| panic!("{name} tablosunda {one} sütunu yok"))
    };
    let personal = columns.iter().any(|column| column.personal);
    let persons = columns.iter().filter(|column| column.person).count();
    assert!(
        persons == 1 || (persons == 0 && !personal),
        "kişisel sütunu olan {name} tablosu kişiyi tek bir `person` sütunuyla gösterir"
    );
    for column in columns.iter().filter(|one| one.personal && !one.optional) {
        let all = table.indexes.iter().filter(|index| index.unique);
        let single = column.unique
            || all
                .into_iter()
                .any(|one| one.columns.contains(&column.name));
        assert!(
            !single || fits_number(column),
            "tek ve kişisel {name}.{} boş kalabilmeli veya en az 36 harf almalı",
            column.name
        );
    }
    let keys = table.keys();
    for key in &keys {
        let column = find(key);
        assert!(!column.sealed, "anahtar {name}.{key} şifreli olamaz");
        assert!(!column.personal, "anahtar {name}.{key} kişisel olamaz");
        assert!(!column.optional, "anahtar {name}.{key} boş kalamaz");
        assert!(column.until.is_none(), "anahtar {name}.{key} çıkarılamaz");
    }
    let indexed = table.indexed();
    let names = indexed
        .iter()
        .flat_map(|index| index.columns.iter().map(move |one| (one, index)));
    for (one, index) in names {
        let column = find(one);
        assert!(
            index.since >= table.start_of(&column),
            "{} sütundan önce",
            index.name
        );
        let gone = column
            .until
            .is_some_and(|until| index.until.is_none_or(|one| one > until));
        assert!(
            !gone,
            "{}: {name}.{one} sütunuyla birlikte çıkarılır",
            index.name
        );
        assert!(index.name.len() <= 60, "{} adı çok uzun", index.name);
    }
    let in_index = indexed.iter().flat_map(|index| &index.columns);
    let in_index = in_index.map(|one| (one, INDEXED_TEXT));
    for (one, longest) in keys.iter().map(|one| (one, KEY_TEXT)).chain(in_index) {
        let column = find(one);
        assert!(
            !column.sealed || column.matched.is_some(),
            "şifreli {name}.{one} dizine girmek için `matched` ister"
        );
        let most = match column.kind {
            // Dizine değerin kendisi değil, özeti girer.
            // The digest goes into the index, not the value itself.
            _ if column.sealed => 0,
            Type::Text(most) => most,
            Type::LongText | Type::Bytes => u16::MAX,
            _ => 0,
        };
        assert!(
            most <= longest,
            "{name}.{one} dizin için çok uzun; en çok {longest}"
        );
    }
}

/// Tabloda duran bir sütun: tanımdaki sütun veya yanında tutulan.\
/// A column standing in the table: one of the definition or one kept next to it.
struct Part {
    name: String,
    kind: Type,
    optional: bool,
    default: Option<Fixed>,
    link: Option<&'static Plan>,
}

fn parts(table: &Plan, column: &About) -> Vec<(Part, u32)> {
    let start = table.start_of(column);
    let mut all = vec![(
        Part {
            name: column.name.to_owned(),
            kind: column.stored(),
            optional: column.optional,
            default: column.default,
            link: column.link,
        },
        start,
    )];
    let mut beside = |name, kind, since: u32| {
        all.push((
            Part {
                name,
                kind,
                optional: true,
                default: None,
                link: None,
            },
            since.max(start),
        ));
    };
    if let Some(since) = column.searched {
        beside(column.search_name(), Type::LongText, since);
    }
    if let Some((_, since)) = column.sorted {
        beside(column.sort_name(), About::SORT_TYPE, since);
    }
    if let Some(since) = column.matched {
        beside(column.match_name(), About::MATCH_TYPE, since);
    }
    all
}

fn rules(table: &Plan, part: &Part) -> Vec<String> {
    let name = |start: &str| format!("{start}_{}_{}", table.name, part.name);
    let default = part.default.map(|_| name("df"));
    default
        .into_iter()
        .chain(part.link.map(|_| name("fk")))
        .collect()
}

fn define(table: &Plan, part: &Part, dialect: &dyn Dialect, added: bool) -> String {
    let kind = dialect.column(part.kind);
    let mut text = format!("{} {kind}", dialect.quote(&part.name));
    let name = |start: &str| dialect.quote(&format!("{start}_{}_{}", table.name, part.name));
    if let Some(value) = part.default {
        let value = match value {
            Fixed::Flag(yes) => dialect.flag(yes).to_owned(),
            Fixed::Number(number) => dialect.number(number, part.kind),
            Fixed::Text(text) => dialect.text(text),
        };
        text += &format!(" CONSTRAINT {} DEFAULT {value}", name("df"));
        if added && part.optional {
            text += dialect.fill_old();
        }
    }
    if !part.optional {
        text += " NOT NULL";
    }
    if let Some(link) = part.link {
        let (other, key) = (dialect.quote(link.name), dialect.quote(link.keys()[0]));
        text += &format!(" CONSTRAINT {} REFERENCES {other} ({key})", name("fk"));
    }
    text
}

fn create(table: &Plan, version: u32, dialect: &dyn Dialect) -> Vec<String> {
    let keys = table.full_keys();
    let indexed = table.indexed();
    let mut lines = Vec::new();
    if table.owned {
        for (part, _) in parts(table, &TENANT.about()) {
            lines.push(define(table, &part, dialect, false));
        }
    }
    for column in table.abouts().filter(|column| column.lives(version)) {
        for (part, since) in parts(table, &column) {
            if since <= version {
                lines.push(define(table, &part, dialect, false));
            }
        }
    }
    let quoted: Vec<_> = keys.iter().map(|key| dialect.quote(key.name)).collect();
    let rule = dialect.quote(&format!("pk_{}", table.name));
    lines.push(format!(
        "CONSTRAINT {rule} PRIMARY KEY ({})",
        quoted.join(", ")
    ));
    let mut all = vec![format!(
        "CREATE TABLE {} ({}){}",
        dialect.quote(table.name),
        lines.join(", "),
        dialect.after_table()
    )];
    let now = indexed.iter().filter(|index| index.since <= version);
    let now = now.filter(|index| index.until.is_none_or(|until| version < until));
    all.extend(now.map(|index| create_index(table, index, dialect)));
    all
}

fn create_index(table: &Plan, index: &Indexed, dialect: &dyn Dialect) -> String {
    let unique = if index.unique { "UNIQUE " } else { "" };
    let owner = index.owned.then(|| dialect.quote(TENANT.name()));
    let real = |column: &About| {
        if column.sealed {
            dialect.quote(&column.match_name())
        } else {
            dialect.quote(column.name)
        }
    };
    let columns = index.columns.iter().filter_map(|one| table.find(one));
    let columns: Vec<_> = owner
        .into_iter()
        .chain(columns.map(|one| real(&one)))
        .collect();
    let optional = index.columns.iter().filter_map(|one| table.find(one));
    let optional: Vec<_> = optional
        .filter(|column| column.optional)
        .map(|column| real(&column))
        .collect();
    let except = dialect.unique_except(&optional);
    let except = except.filter(|_| index.unique && !optional.is_empty());
    format!(
        "CREATE {unique}INDEX {} ON {} ({}){}",
        dialect.quote(&index.name),
        dialect.quote(table.name),
        columns.join(", "),
        except.map_or_else(String::new, |except| format!(" WHERE {except}"))
    )
}

async fn run(work: &mut Work, text: &str) -> Result<()> {
    let run = work.change(|script| {
        script.push(text);
        Ok(())
    });
    run.await.map(|_| ())
}

/// Aranan ve sıralanan sütunun yanındaki yazıları eski kayıtlar için yeniden hazırlar.\
/// Prepares the texts next to a searched and a sorted column again for the old records.
async fn refill(work: &mut Work, table: &Plan, column: &About, version: u32) -> Result<u64> {
    const PART: u64 = 500;
    let keys = table.full_keys();
    let mut columns: Vec<Any> = keys.iter().copied().map(Any).collect();
    if table.owned && !keys.iter().any(|key| key.name == TENANT.name()) {
        columns.push(Any(TENANT.about()));
    }
    columns.push(Any(*column));
    let columns: Vec<&dyn AnyColumn> = columns.iter().map(|one| one as &dyn AnyColumn).collect();
    let (mut skip, mut count) = (0, 0);
    loop {
        // Anahtar değişmediği için sayfalar arasında kayıt atlanmaz.
        // No record is skipped between pages because the key does not change.
        let mut page = Select::new(*table).only(&columns).part(skip, PART);
        for key in &keys {
            page = page.sort(&Any(*key), false);
        }
        let rows = work.read(&page).await?;
        for row in &rows {
            let value = row.value(column.name);
            let Some(value) = value.filter(|value| **value != Value::Empty) else {
                continue;
            };
            let owner = match row.value(TENANT.name()) {
                Some(Value::Id(owner)) => Some(*owner),
                _ => None,
            };
            count += work
                .change(|script| {
                    let around = Around {
                        keys: script.around.keys,
                        table: table.name,
                        owner,
                    };
                    script.push("UPDATE ");
                    script.name(table.name);
                    script.push(" SET ");
                    // Daha sonraki sürümde eklenecek sütun henüz yoktur.
                    // A column that a later version adds is not there yet.
                    let now = |(name, _): &(String, _)| {
                        parts(table, column)
                            .iter()
                            .any(|(part, since)| part.name == *name && *since <= version)
                    };
                    let beside: Vec<_> = column
                        .beside(value, &around)?
                        .into_iter()
                        .filter(now)
                        .collect();
                    script.list(&beside, |script, (name, bind)| {
                        script.name(name);
                        script.push(" = ");
                        script.bind(bind.clone());
                    });
                    for (at, (key, value)) in keys.iter().zip(&row.values).enumerate() {
                        script.push(if at == 0 { " WHERE " } else { " AND " });
                        script.name(key.name);
                        script.push(" = ");
                        script.bind(crate::Bind {
                            value: value.clone(),
                            kind: key.kind,
                        });
                    }
                    Ok(())
                })
                .await?;
        }
        skip += PART;
        if (rows.len() as u64) < PART {
            return Ok(count);
        }
    }
}

/// Rust türü bilinmeyen sütun.\
/// A column whose Rust type is not known.
pub(crate) struct Any(pub(crate) About);

impl crate::column::sealed::Sealed for Any {}

impl AnyColumn for Any {
    fn about(&self) -> About {
        self.0
    }
}
