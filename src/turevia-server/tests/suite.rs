//! Listenin ve istek anahtarlarının sınaması; aynı takım üç veritabanında koşulur.\
//! Tests of the listing and the request keys; the same tests run on three databases.

use std::time::Duration;

use turevia_data::{Cell, Column as Shown, Filter as Chosen, Row, Table as Screen, Total};
use turevia_db::{Column, Filter, Id, Schema, Table};
use turevia_locale::{Currency, Date, DateTime, Locale, Time};
use turevia_server::{Keys, Listing, Reply, Turn, schema};
use turevia_testing::{Samples, TestDatabase, clock};
use turevia_validation::Kind;

const ID: Column<Id> = Column::new("id");
const NAME: Column<String> = Column::text("name", 120).searched().sorted(Locale::TURKISH);
const CITY: Column<Option<String>> = Column::text("city", 40);
const LIMIT: Column<Option<i64>> = Column::decimal("credit_limit", 2);
const JOINED: Column<Date> = Column::new("joined");
const SEEN: Column<DateTime> = Column::new("seen");
const CUSTOMERS: Table = Table::new("customers", &[&ID, &NAME, &CITY, &LIMIT, &JOINED, &SEEN]);

fn screen() -> Screen {
    Screen::new([
        Shown::text("name"),
        Shown::choice("city").filtered(),
        Shown::money("limit", Currency::LIRA).filtered(),
        Shown::date("joined").filtered(),
        Shown::date_time("seen"),
    ])
    .with_sizes([7, 50])
}

fn listing() -> Listing {
    Listing::new(
        screen(),
        CUSTOMERS.select(),
        &[
            ("name", &NAME),
            ("city", &CITY),
            ("limit", &LIMIT),
            ("joined", &JOINED),
            ("seen", &SEEN),
        ],
    )
}

fn row(found: &turevia_db::Row) -> Row {
    let city = found
        .get(&CITY)
        .map(|city| Cell::choice(city.clone(), city));
    let cells = [
        Cell::from(found.get(&NAME)),
        city.unwrap_or_default(),
        Cell::from(found.get(&LIMIT)),
        Cell::from(found.get(&JOINED)),
        Cell::from(found.get(&SEEN)),
    ];
    Row::new(found.get(&ID).to_string(), cells)
}

fn day(year: i32, month: u8, day: u8) -> Date {
    Date::new(year, month, day).expect("gün geçerli")
}

async fn filled(db: &TestDatabase) -> Vec<Row> {
    let mut samples = Samples::new(3, Locale::TURKISH);
    let cities = [Some("konya"), Some("izmir"), Some("rize"), None];
    let mut rows = Vec::new();
    let mut shown = Vec::new();
    for _ in 0..60 {
        let (id, name) = (Id::new(), samples.name());
        let city = samples.one(&cities).map(str::to_owned);
        let limit = samples.chance(80).then(|| samples.number(-500, 90_000));
        let joined = samples.date(day(2025, 1, 1), day(2025, 1, 20));
        let seen = samples.date_time(day(2025, 2, 1), day(2025, 2, 9));
        let choice = city.clone().map(|city| Cell::choice(city.clone(), city));
        shown.push(Row::new(
            id.to_string(),
            [
                Cell::from(name.as_str()),
                choice.unwrap_or_default(),
                Cell::from(limit),
                Cell::from(joined),
                Cell::from(seen),
            ],
        ));
        let write = CUSTOMERS
            .insert()
            .set(&ID, id)
            .set(&NAME, name)
            .set(&CITY, city);
        rows.push(
            write
                .set(&LIMIT, limit)
                .set(&JOINED, joined)
                .set(&SEEN, seen),
        );
    }
    db.insert_all(&rows).await.expect("yazılır");
    shown
}

/// Neden: aynı arama bir veritabanında başka, ötekinde başka kayıt getirirse ürün müşteriden müşteriye
/// değişir. Nasıl: aynı sorular hem ekranın kendi süzmesiyle bellekte hem veritabanında yanıtlanır;
/// her sayfanın kayıtları, sayısı ve sonraki sayfa bilgisi karşılaştırılır.\
/// Why: if the same search brings different records on different databases, the product changes from
/// customer to customer. How: the same queries are answered both in memory with the screen's own
/// filtering and in the database; the records, the number and the next page of each page are compared.
async fn pages_match_the_screen(db: &TestDatabase) {
    let rows = filled(db).await;
    let listing = listing();
    let mut tables = vec![screen()];
    let mut add = |change: &dyn Fn(&mut Screen)| {
        let mut table = screen();
        change(&mut table);
        table.press_heading("name", true);
        // Eşit adlar iki yerde de aynı sırada gelsin diye ikinci sıra verilir.
        // A second order is given so that equal names come in the same order in both places.
        table.press_heading("seen", true);
        table.press_heading("joined", true);
        table.press_heading("limit", true);
        tables.push(table);
    };
    add(&|_| {});
    add(&|table| table.search("IŞ"));
    add(&|table| table.search("%"));
    add(&|table| table.toggle_choice("city", "konya"));
    add(&|table| {
        table.toggle_choice("city", "rize");
        table.toggle_choice("city", "yok");
        table.set_filter("limit", Chosen::Between(Some(0), Some(45_000)));
    });
    add(&|table| {
        let days = Chosen::Days(Some(day(2025, 1, 5)), Some(day(2025, 1, 9)));
        table.set_filter("joined", days);
    });
    add(&|table| {
        table.press_heading("limit", true);
        table.press_heading("limit", true);
    });
    tables.remove(0);
    for mut table in tables {
        let found = table.found(&rows, &Locale::TURKISH);
        for page in 0..table.pages(found.len()) {
            table.open_page(page);
            let answer = listing
                .answer(db, &table.query(), row)
                .await
                .expect("okunur");
            let range = table.range(found.len());
            let wanted: Vec<_> = found[range.clone()].iter().map(|at| &rows[*at]).collect();
            assert_eq!(answer.rows.iter().collect::<Vec<_>>(), wanted);
            assert_eq!(answer.total, Total::Exact(found.len()));
            assert_eq!(answer.more, range.end < found.len());
        }
    }
}

/// Neden: çok büyük listede her sayfada bütün kayıtları saymak sunucuyu yorar; kullanıcının göremediği
/// kaydın sayıya girmesi de onun varlığını ele verir. Nasıl: sınır 20 iken ortadaki, sondaki ve sondan
/// sonraki sayfa ile koşulu daraltılmış liste okunur.\
/// Why: counting all records on every page of a very large list tires the server, and a record the user
/// may not see gives away that it exists if it is in the number. How: with a limit of 20 a page in the
/// middle, the last one and one after it are read, and a list whose condition is narrowed.
async fn the_count_has_a_limit(db: &TestDatabase) {
    let listing = listing().count_to(20);
    let mut table = screen();
    for (page, total, rows, more) in [
        (0, Total::Over(20), 7, true),
        (8, Total::Over(20), 4, false),
        (9, Total::Over(20), 0, false),
    ] {
        table.open_page(page);
        let answer = listing
            .answer(db, &table.query(), row)
            .await
            .expect("okunur");
        assert_eq!(
            (answer.total, answer.rows.len(), answer.more),
            (total, rows, more)
        );
    }
    table.open_page(0);
    let konya = listing.only(CITY.is("konya")).count_to(1_000);
    let answer = konya.answer(db, &table.query(), row).await.expect("okunur");
    let all = db.count(&CUSTOMERS.select().filter(CITY.is("konya"))).await;
    let all = usize::try_from(all.expect("sayılır")).expect("sayı");
    assert_eq!(answer.total, Total::Exact(all));

    // Saat de taşıyan sütunda son günün tamamı girer.
    // In a column that carries a time too, the whole last day is in.
    let last = day(2025, 2, 3);
    let filter = Filter::days(&SEEN, Some(last), Some(last));
    let found = db
        .read(&CUSTOMERS.select().filter(filter))
        .await
        .expect("okunur");
    let all = db.read(&CUSTOMERS.select()).await.expect("okunur");
    let wanted = all.iter().filter(|row| row.get(&SEEN).date == last).count();
    assert!(wanted > 0);
    assert_eq!(found.len(), wanted);
}

/// Neden: bağlantısı kopan kullanıcı yeniden bastığında ikinci sipariş oluşmamalı, başkasının yanıtını
/// da görmemelidir. Nasıl: aynı anahtar sürerken, bittikten sonra, başka içerikle, başka kullanıcıyla,
/// iş yarıda bırakılınca ve süresi dolunca yeniden alınır.\
/// Why: when a user whose connection dropped presses again, a second order must not be made, and they
/// must not see someone else's response either. How: the same key is taken again while the work runs,
/// after it ends, with other content, by another user, when the work is left and when its time is over.
async fn a_request_is_done_once(keys: impl Fn() -> Keys, db: &TestDatabase) {
    const KEY: &str = "01J8ZK3V9QWX7M2N4P5R6T8Y";
    let clock = clock();
    let keys = keys().with_clock(clock.clone());
    let take = async |owner: &str, content: &str| {
        keys.take(owner, KEY, content)
            .await
            .expect("anahtar alınır")
    };
    let Turn::New(slot) = take("ada", "a").await else {
        panic!("ilk istek işlenmeli");
    };
    let busy = take("ada", "a").await;
    assert!(matches!(busy, Turn::Refused(fault) if fault.kind == Kind::Temporary));
    let Turn::New(other) = take("bob", "a").await else {
        panic!("başka kullanıcının anahtarı ayrıdır");
    };

    // Kayıt ve yanıtı birlikte kalıcı olur.
    // The record and its response last together.
    let reply = Reply {
        status: 201,
        body: "{\"ad\":\"Çağrı\"}".to_owned(),
    };
    let count = db.count(&CUSTOMERS.select()).await.expect("sayılır");
    let mut work = db.begin().await.expect("işlem açılır");
    let day = day(2026, 1, 1);
    let add = CUSTOMERS
        .insert()
        .set(&ID, Id::new())
        .set(&NAME, "Yeni")
        .set(&JOINED, day);
    let seen = DateTime::new(day, Time::new(1, 2).expect("saat"));
    work.run(&add.set(&SEEN, seen)).await.expect("eklenir");
    slot.commit(work, &reply).await.expect("saklanır");
    assert_eq!(
        db.count(&CUSTOMERS.select()).await.expect("sayılır"),
        count + 1
    );
    assert!(matches!(take("ada", "a").await, Turn::Done(kept) if kept == reply));
    let changed = take("ada", "b").await;
    assert!(matches!(changed, Turn::Refused(fault) if fault.kind == Kind::InvalidInput));

    // Yarıda kalan iş: bırakılan anahtar boşalır, sunucu kapandıysa süre dolunca boşalır.
    // Work left unfinished: a key that is let go becomes free; if the server closed, it does when the
    // time is over.
    drop(other);
    let mut again = take("bob", "a").await;
    for _ in 0..50 {
        if matches!(again, Turn::New(_)) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
        again = take("bob", "a").await;
    }
    let Turn::New(late) = again else {
        panic!("bırakılan anahtar yeniden alınmalı");
    };
    clock.advance(Duration::from_secs(3 * 60));
    let Turn::New(next) = take("bob", "a").await else {
        panic!("yarıda kalan iş yeniden yapılmalı");
    };
    // Geç biten ilk iş, yerine geçenin kaydını değiştirmez.
    // The first work that ends late does not change the record of the one that took its place.
    late.finish(&reply).await.expect("sessizce geçilir");
    let busy = take("bob", "a").await;
    assert!(matches!(busy, Turn::Refused(fault) if fault.kind == Kind::Temporary));
    next.finish(&reply).await.expect("saklanır");

    clock.advance(Duration::from_secs(60 * 60));
    assert!(matches!(take("ada", "b").await, Turn::New(_)));
    for bad in ["", "kısa", "01J8ZK3V9QWX7M2N4P5R6T8Y'--"] {
        let refused = keys.take("ada", bad, "").await.expect("okunur");
        assert!(matches!(refused, Turn::Refused(_)));
    }

    // Aynı anda gelen isteklerden yalnız biri işlenir.
    // Only one of the requests that come at once is done.
    let all = (0..8).map(|_| {
        let keys = keys.clone();
        tokio::spawn(async move { keys.take("cem", KEY, "a").await.expect("anahtar alınır") })
    });
    let all: Vec<_> = all.collect();
    let mut new = Vec::new();
    for one in all {
        if let Turn::New(slot) = one.await.expect("biter") {
            new.push(slot);
        }
    }
    assert_eq!(new.len(), 1);
}

async fn all(db: TestDatabase) {
    schema()
        .upgrade(&db)
        .await
        .expect("anahtar tablosu kurulur");
    pages_match_the_screen(&db).await;
    the_count_has_a_limit(&db).await;
    let keep = Duration::from_secs(30 * 60);
    a_request_is_done_once(|| Keys::database(&db, keep), &db).await;
    a_request_is_done_once(|| Keys::memory(keep), &db).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn sqlite() {
    all(TestDatabase::memory(&Schema::new("shop", &[&CUSTOMERS])).await).await;
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "TUREVIA_TEST_POSTGRES ister"]
async fn postgres() {
    server("TUREVIA_TEST_POSTGRES").await;
}

#[tokio::test(flavor = "multi_thread")]
#[ignore = "TUREVIA_TEST_SQLSERVER ister"]
async fn sqlserver() {
    server("TUREVIA_TEST_SQLSERVER").await;
}

async fn server(name: &str) {
    let address = std::env::var(name).expect("sunucunun adresi verilmeli");
    all(TestDatabase::server(&address, &Schema::new("shop", &[&CUSTOMERS])).await).await;
}

/// Neden: ekranda sıralanan ama veritabanında karşılığı olmayan sütun, ancak kullanıcı başlığa basınca
/// fark edilirdi. Nasıl: eksik ve ondalığı tutmayan sütunla liste kurulur.\
/// Why: a column that is sorted on the screen but has nothing in the database would be noticed only when
/// the user presses its heading. How: a listing is built with a missing column and with one whose
/// decimal places do not match.
#[test]
fn a_column_without_a_match_stops_at_the_start() {
    let build = |columns: &[(&'static str, &'static dyn turevia_db::AnyColumn)]| {
        let screen = Screen::new([Shown::text("name"), Shown::number("limit", 0)]);
        let columns = columns.to_vec();
        let build = move || Listing::new(screen, CUSTOMERS.select(), &columns);
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(build))
    };
    assert!(build(&[("name", &NAME)]).is_err());
    assert!(build(&[("name", &NAME), ("limit", &LIMIT)]).is_err());
}
