//! Bütün veritabanı paketlerinin geçmesi gereken ortak sınama. Aynı sorgunun her veritabanında aynı
//! sonucu verdiği buradan bilinir; yeni yazılan bir veritabanı paketi de bununla sınanır.\
//! The shared test every database package must pass. This is how it is known that the same query gives
//! the same result on every database; a newly written database package is tested with it too.
//!
//! ```ignore
//! #[tokio::test]
//! async fn common_rules_hold() {
//!     turevia_db::suite::all(&turevia_sqlite::memory()).await;
//! }
//! ```

use std::time::Duration;

use turevia_locale::{Date, DateTime, Locale, Time};
use turevia_validation::Kind;

use crate::{Column, Db, Filter, Fixed, Id, Index, Result, Schema, Sql, Stamp, Stop, Table, Write};

/// Bütün sınamaları sırayla çalıştırır. Veritabanı boş olmalıdır; kurulan tablolar içinde kalır.\
/// Runs all tests one after another. The database must be empty; the tables that are made stay in it.
///
/// # Panics
///
/// Bir beklenti tutmazsa durur.\
/// Stops if an expectation does not hold.
pub async fn all(db: &Db) {
    db.check().await.expect("veritabanı yanıt verir");
    values(db).await.expect("değerler");
    queries(db).await.expect("sorgular");
    writes(db).await.expect("yazma");
    work(db).await.expect("birlikte yapılan iş");
    many(db).await.expect("çok kayıt");
    together(db).await.expect("aynı anda yazma");
    versions(db).await;
}

/// Hatanın türü ve sütunu.\
/// The kind and the column of an error.
fn refused<T>(done: Result<T>) -> (Kind, Option<String>) {
    match done {
        Ok(_) => panic!("hata bekleniyordu"),
        Err(error) => (error.kind(), error.column_name().map(str::to_owned)),
    }
}

const V_ID: Column<Id> = Column::new("id");
const V_FLAG: Column<Option<bool>> = Column::new("flag");
const V_WHOLE: Column<Option<i64>> = Column::new("whole");
const V_MONEY: Column<i64> = Column::decimal("money", 2);
const V_RATE: Column<i64> = Column::decimal("rate", 6);
const V_TEXT: Column<Option<String>> = Column::text("text", 40);
const V_NOTE: Column<Option<String>> = Column::long_text("note");
const V_DAY: Column<Option<Date>> = Column::new("day");
const V_TIME: Column<Option<Time>> = Column::new("time");
const V_MOMENT: Column<Option<DateTime>> = Column::new("moment");
const V_STAMP: Column<Option<Stamp>> = Column::new("stamp");
const V_OTHER: Column<Option<Id>> = Column::new("other");
const V_RAW: Column<Option<Vec<u8>>> = Column::new("raw");
const VALUES: Table = Table::new(
    "every_value",
    &[
        &V_ID, &V_FLAG, &V_WHOLE, &V_MONEY, &V_RATE, &V_TEXT, &V_NOTE, &V_DAY, &V_TIME, &V_MOMENT,
        &V_STAMP, &V_OTHER, &V_RAW,
    ],
);

/// Neden: her veritabanı değeri kendi türünde saklar; bir tür yanlış çevrilirse tutar, gün veya an
/// sessizce bozulur. Nasıl: sınırdaki değerler ve boşlar yazılıp geri okunur.\
/// Why: every database stores a value in its own type; if one is turned wrongly an amount, a day or a
/// moment is silently spoiled. How: values at the limits and empty ones are written and read back.
async fn values(db: &Db) -> Result<()> {
    let schema = Schema::new("values", &[&VALUES]);
    schema.upgrade(db).await.expect("tablo kurulur");
    let day = |year, month, day| Date::new(year, month, day).expect("gün geçerli");
    let time = |hour, minute| Time::new(hour, minute).expect("saat geçerli");
    let long = "Şişli'de \"%_\\ çay\" \u{1FAD6}\n".repeat(600);
    let days = [
        (day(1, 1, 1), time(0, 0), -62_135_596_800_000),
        (day(1969, 12, 31), time(23, 59), -1),
        (day(2026, 2, 28), time(14, 30), 1_772_289_000_123),
        (day(9999, 12, 31), time(23, 59), 253_402_300_799_999),
    ];
    let numbers = [i64::MIN, -1, 1_250, i64::MAX];
    for ((date, clock, stamp), number) in days.into_iter().zip(numbers) {
        let (id, other) = (Id::new(), Id::new());
        let moment = DateTime::new(date, clock);
        let row = VALUES
            .insert()
            .set(&V_ID, id)
            .set(&V_FLAG, number > 0)
            .set(&V_WHOLE, number)
            .set(&V_MONEY, number)
            .set(&V_RATE, number)
            .set(&V_TEXT, "İğdır'ın \"çayı\" \u{1FAD6}".to_owned())
            .set(&V_NOTE, long.clone())
            .set(&V_DAY, date)
            .set(&V_TIME, clock)
            .set(&V_MOMENT, moment)
            .set(&V_STAMP, Stamp(stamp))
            .set(&V_OTHER, other)
            .set(&V_RAW, vec![0, 255, 7]);
        assert_eq!(db.run(&row).await?, 1);
        let row = db.one(&VALUES.select().filter(V_ID.is(id))).await?;
        assert_eq!(row.get(&V_ID), id);
        assert_eq!(row.get(&V_FLAG), Some(number > 0));
        assert_eq!(row.get(&V_WHOLE), Some(number));
        assert_eq!(row.get(&V_MONEY), number);
        assert_eq!(row.get(&V_RATE), number);
        assert_eq!(
            row.get(&V_TEXT).as_deref(),
            Some("İğdır'ın \"çayı\" \u{1FAD6}")
        );
        assert_eq!(row.get(&V_NOTE).as_deref(), Some(long.as_str()));
        assert_eq!(row.get(&V_DAY), Some(date));
        assert_eq!(row.get(&V_TIME), Some(clock));
        assert_eq!(row.get(&V_MOMENT), Some(moment));
        assert_eq!(row.get(&V_STAMP), Some(Stamp(stamp)));
        assert_eq!(row.get(&V_OTHER), Some(other));
        assert_eq!(row.get(&V_RAW), Some(vec![0, 255, 7]));
        // Aynı değer koşulda da bulunur.
        // The same value is found in a condition too.
        let same = Filter::all([
            V_MONEY.is(number),
            V_DAY.is(date),
            V_TIME.is(clock),
            V_MOMENT.is(moment),
            V_STAMP.is(Stamp(stamp)),
            V_OTHER.is(other),
        ]);
        assert_eq!(db.count(&VALUES.select().filter(same)).await?, 1);
    }
    let id = Id::new();
    let empty = VALUES
        .insert()
        .set(&V_ID, id)
        .set(&V_MONEY, 0)
        .set(&V_RATE, 0);
    db.run(&empty).await?;
    let row = db.one(&VALUES.select().filter(V_ID.is(id))).await?;
    assert_eq!(row.get(&V_FLAG), None);
    assert_eq!(row.get(&V_WHOLE), None);
    assert_eq!(row.get(&V_TEXT), None);
    assert_eq!(row.get(&V_DAY), None);
    assert_eq!(row.get(&V_TIME), None);
    assert_eq!(row.get(&V_MOMENT), None);
    assert_eq!(row.get(&V_STAMP), None);
    assert_eq!(row.get(&V_OTHER), None);
    assert_eq!(row.get(&V_RAW), None);

    // Uygulamanın kendi yazdığı komut da aynı türlerle okunur.
    // A command the app wrote itself is read with the same types too.
    let total = Sql::new("SELECT SUM(money) AS money FROM every_value WHERE money = ")
        .value(&V_MONEY, 1_250)
        .gives(&[&V_MONEY]);
    assert_eq!(db.read_sql(&total).await?[0].get(&V_MONEY), 1_250);
    Ok(())
}

const C_ID: Column<Id> = Column::new("id");
const C_NAME: Column<String> = Column::text("name", 60).searched().sorted(Locale::TURKISH);
const C_CITY: Column<Option<String>> = Column::text("city", 60).sorted(Locale::TURKISH);
const C_LIMIT: Column<Option<i64>> = Column::new("credit");
const CITIES: Table = Table::new("listed", &[&C_ID, &C_NAME, &C_CITY, &C_LIMIT]);

/// Neden: sıralama ve arama veritabanının dil ayarına bırakılsa Türkçe harfler her veritabanında başka
/// yere düşerdi; ekrandaki tabloyla sunucunun sırası da ayrılırdı. Nasıl: Türkçe adlar karışık eklenir;
/// sıra, boşların yeri, arama, sayfa ve sayım beklenen değerlerle karşılaştırılır.\
/// Why: if sorting and searching were left to the language setting of the database, Turkish letters
/// would fall in another place on every database, and the order of the server would differ from that
/// of the table on the screen. How: Turkish names are added mixed; the order, the place of empty ones,
/// the search, the page and the count are compared with the expected values.
async fn queries(db: &Db) -> Result<()> {
    let schema = Schema::new("queries", &[&CITIES]);
    schema.upgrade(db).await.expect("tablo kurulur");
    let rows = [
        ("Şule", Some("İzmir"), Some(30)),
        ("Çağla", None, Some(10)),
        ("ışıl", Some("Iğdır"), None),
        ("Zeynep", Some("Ankara"), Some(20)),
        ("İpek", Some("Çorum"), Some(10)),
        ("Cem", Some("Ağrı"), Some(-5)),
        ("Sedat", None, None),
        ("Öykü %1_", Some("Ordu"), Some(0)),
    ];
    for (name, city, limit) in rows {
        let row = CITIES
            .insert()
            .set(&C_ID, Id::new())
            .set(&C_NAME, name)
            .set(&C_CITY, city.map(str::to_owned))
            .set(&C_LIMIT, limit);
        db.run(&row).await?;
    }
    let all = CITIES.select();
    let names = async |select: &crate::Select| -> Result<Vec<String>> {
        Ok(db
            .read(select)
            .await?
            .iter()
            .map(|row| row.get(&C_NAME))
            .collect())
    };
    let sorted = [
        "Cem",
        "Çağla",
        "ışıl",
        "İpek",
        "Öykü %1_",
        "Sedat",
        "Şule",
        "Zeynep",
    ];
    assert_eq!(names(&all.clone().up(&C_NAME)).await?, sorted);
    let mut back = sorted;
    back.reverse();
    assert_eq!(names(&all.clone().down(&C_NAME)).await?, back);
    // Boşlar her iki yönde sondadır.
    // Empty ones are last in both directions.
    let up = names(&all.clone().up(&C_CITY).up(&C_NAME)).await?;
    assert_eq!(
        up,
        [
            "Cem",
            "Zeynep",
            "İpek",
            "ışıl",
            "Şule",
            "Öykü %1_",
            "Çağla",
            "Sedat"
        ]
    );
    let down = names(&all.clone().down(&C_LIMIT).up(&C_NAME)).await?;
    assert_eq!(
        down,
        [
            "Şule",
            "Zeynep",
            "Çağla",
            "İpek",
            "Öykü %1_",
            "Cem",
            "ışıl",
            "Sedat"
        ]
    );

    // Sayfalar birbirini tamamlar.
    // The pages complete each other.
    let mut pages = Vec::new();
    for page in 1..=4 {
        pages.extend(names(&all.clone().up(&C_NAME).page(page, 3)).await?);
    }
    assert_eq!(pages, sorted);
    assert_eq!(db.count(&all).await?, 8);
    assert_eq!(db.count(&all.clone().page(2, 3)).await?, 8);
    assert_eq!(db.count_to(&all, 5).await?, 5);

    let found = async |filter: Filter| names(&CITIES.select().filter(filter).up(&C_NAME)).await;
    assert_eq!(found(CITIES.search("IŞ")).await?, ["ışıl"]);
    assert_eq!(found(CITIES.search("ipek")).await?, ["İpek"]);
    assert_eq!(found(CITIES.search("%1_")).await?, ["Öykü %1_"]);
    assert_eq!(found(CITIES.search(" ")).await?.len(), 8);
    assert_eq!(found(C_NAME.starts_with("ş")).await?, ["Şule"]);
    // Aranmayan sütunda yazı aynen aranır.
    // In a column that is not searched the text is looked for as it is.
    assert_eq!(found(C_CITY.holds("ağ")).await?.len(), 0);
    assert_eq!(found(C_CITY.holds("ğr")).await?, ["Cem"]);

    assert_eq!(found(C_LIMIT.is(10)).await?, ["Çağla", "İpek"]);
    assert_eq!(
        found(C_LIMIT.more(0).and(C_LIMIT.at_most(20))).await?.len(),
        3
    );
    assert_eq!(
        found(C_LIMIT.less(0).or(C_LIMIT.at_least(30))).await?,
        ["Cem", "Şule"]
    );
    assert_eq!(found(C_LIMIT.is_empty()).await?, ["ışıl", "Sedat"]);
    assert_eq!(found(C_LIMIT.is_empty().not()).await?.len(), 6);
    // Boş değer “10 değil” koşuluna da uyar.
    // An empty value fits the condition “not 10” too.
    assert_eq!(found(C_LIMIT.is_not(10)).await?.len(), 6);
    assert_eq!(found(C_LIMIT.is_one_of([10, 20])).await?.len(), 3);
    assert_eq!(found(C_LIMIT.is_one_of(Vec::<i64>::new())).await?.len(), 0);
    assert_eq!(found(Filter::any([])).await?.len(), 0);

    let only = all.clone().only(&[&C_NAME]).first(1).up(&C_NAME);
    let row = db.one(&only).await?;
    assert_eq!(row.get(&C_NAME), "Cem");
    assert!(row.value("city").is_none());
    let none = all.filter(C_NAME.is("yok"));
    assert!(db.first(&none).await?.is_none());
    assert_eq!(refused(db.one(&none).await).0, Kind::NotFound);
    Ok(())
}

const K_ID: Column<Id> = Column::new("id");
const K_MAIL: Column<Option<String>> = Column::text("email", 100).unique();
const K_NAME: Column<String> = Column::text("name", 10).searched();
const K_BALANCE: Column<i64> = Column::decimal("balance", 2).default(Fixed::Number(0));
const K_VERSION: Column<i64> = Column::version("version");
const PEOPLE: Table = Table::new("people", &[&K_ID, &K_MAIL, &K_NAME, &K_BALANCE, &K_VERSION]);
const O_OWNER: Column<Id> = Column::new("owner").links(&PEOPLE);
const O_LINE: Column<i64> = Column::new("line");
const O_CODE: Column<String> = Column::text("code", 20);
const ORDERS: Table = Table::new("orders", &[&O_OWNER, &O_LINE, &O_CODE])
    .key(&["owner", "line"])
    .indexes(&[Index::unique(&["owner", "code"])]);

fn person(name: &str) -> (Id, Write) {
    let id = Id::new();
    (id, PEOPLE.insert().set(&K_ID, id).set(&K_NAME, name))
}

/// Neden: aynı hata her veritabanında başka sayıyla gelir; ekran ise hep aynı sade cümleyi göstermeli ve
/// tekrar eden alanı bilmelidir. Nasıl: tekrar eden, bağlı, bulunamayan ve arada değişen kayıtlarla
/// hatanın türüne ve sütununa bakılır.\
/// Why: the same error comes with another number on every database, while the screen must always show
/// the same plain sentence and know which field is repeated. How: the kind and the column of the error
/// are looked at with repeated, linked, missing and changed records.
async fn writes(db: &Db) -> Result<()> {
    let schema = Schema::new("writes", &[&PEOPLE, &ORDERS]);
    schema.upgrade(db).await.expect("tablolar kurulur");
    let (ada, row) = person("Ada");
    db.run(&row.set(&K_MAIL, "ada@example.com".to_owned()))
        .await?;
    let (can, row) = person("Can");
    let same = row.clone().set(&K_MAIL, "ada@example.com".to_owned());
    let email = Some("email".to_owned());
    assert_eq!(refused(db.run(&same).await), (Kind::AlreadyExists, email));
    // Boş değerler tekrar sayılmaz.
    // Empty values do not count as repeated.
    db.run(&row).await?;
    db.run(&person("Eda").1).await?;
    assert_eq!(refused(db.run(&row).await), (Kind::AlreadyExists, None));

    let long = db.run(&person("Uzun bir ad").1).await;
    assert_eq!(refused(long), (Kind::InvalidInput, Some("name".to_owned())));
    let nameless = PEOPLE.insert().set(&K_ID, Id::new());
    assert_eq!(refused(db.run(&nameless).await).0, Kind::InvalidInput);

    let order = |owner, line, code: &str| {
        let row = ORDERS.insert().set(&O_OWNER, owner).set(&O_LINE, line);
        row.set(&O_CODE, code)
    };
    db.run(&order(ada, 1, "a")).await?;
    let both = Some("owner_code".to_owned());
    let again = db.run(&order(ada, 2, "a")).await;
    assert_eq!(refused(again), (Kind::AlreadyExists, both));
    assert_eq!(
        refused(db.run(&order(Id::new(), 1, "a")).await).0,
        Kind::NotFound
    );
    assert_eq!(
        refused(db.run(&PEOPLE.delete(K_ID.is(ada))).await).0,
        Kind::InUse
    );

    let named = |id, name: &str| PEOPLE.update(K_ID.is(id)).set(&K_NAME, name);
    assert_eq!(db.run(&named(ada, "Işık").version(1)).await?, 1);
    let late = db.run(&named(ada, "Ece").version(1)).await;
    assert_eq!(refused(late).0, Kind::ChangedByOther);
    assert_eq!(
        refused(db.run(&named(Id::new(), "Ece").version(1)).await).0,
        Kind::NotFound
    );
    assert_eq!(
        refused(db.run(&named(Id::new(), "Ece")).await).0,
        Kind::NotFound
    );
    let found = db
        .one(&PEOPLE.select().filter(PEOPLE.search("IŞIK")))
        .await?;
    assert_eq!((found.get(&K_ID), found.get(&K_VERSION)), (ada, 2));

    db.run(&PEOPLE.update(K_ID.is(ada)).add(&K_BALANCE, 1_005))
        .await?;
    db.run(&PEOPLE.update(K_ID.is(ada)).add(&K_BALANCE, -5))
        .await?;
    let found = db.one(&PEOPLE.select().filter(K_ID.is(ada))).await?;
    assert_eq!((found.get(&K_BALANCE), found.get(&K_VERSION)), (1_000, 4));

    assert_eq!(
        db.run(&PEOPLE.update_all(Filter::all([])).add(&K_BALANCE, 1))
            .await?,
        3
    );
    assert_eq!(db.run(&PEOPLE.delete(K_ID.is(can))).await?, 1);
    assert_eq!(
        refused(db.run(&PEOPLE.delete(K_ID.is(can))).await).0,
        Kind::NotFound
    );
    assert_eq!(db.run(&PEOPLE.delete_all(K_NAME.is("yok"))).await?, 0);
    Ok(())
}

/// Neden: birlikte yapılan işin yarısı yazılırsa para bir hesaptan çıkar, ötekine girmez. Nasıl: iş
/// yazılarak, geri alınarak, bırakılarak ve ortada hata alarak bitirilir; her birinden sonra kayıtlara
/// bakılır.\
/// Why: if half of the work done together is written, money leaves one account and does not enter the
/// other. How: the work is ended by writing it, undoing it, letting it go and failing halfway; the
/// records are looked at after each.
async fn work(db: &Db) -> Result<()> {
    let count = async || db.count(&PEOPLE.select()).await;
    let before = count().await?;
    let (id, row) = person("Bir");
    let mut work = db.begin().await?;
    work.run(&row).await?;
    assert_eq!(work.count(&PEOPLE.select()).await?, before + 1);
    work.commit().await?;
    assert_eq!(count().await?, before + 1);

    let mut work = db.begin().await?;
    work.run(&PEOPLE.delete(K_ID.is(id))).await?;
    work.undo().await?;
    assert_eq!(count().await?, before + 1);

    let mut work = db.begin().await?;
    work.run(&PEOPLE.delete(K_ID.is(id))).await?;
    drop(work);
    assert_eq!(count().await?, before + 1);

    // Hatadan sonra gelen komut yazılmaz; işin sonunda da hata söylenir.
    // A command after an error is not written, and the error is told at the end of the work too.
    let mut work = db.begin().await?;
    work.run(&person("İki").1).await?;
    assert_eq!(refused(work.run(&row).await).0, Kind::AlreadyExists);
    assert_eq!(
        refused(work.run(&person("Üç").1).await).0,
        Kind::AlreadyExists
    );
    assert_eq!(refused(work.commit().await).0, Kind::AlreadyExists);
    assert_eq!(count().await?, before + 1);

    // Hiç gönderilmeyen yanlış değer ve bulunamayan kayıt işi bozmaz.
    // A wrong value that is never sent and a record that is not found do not spoil the work.
    let mut work = db.begin().await?;
    assert_eq!(
        refused(work.run(&person("Çok uzun bir ad").1).await).0,
        Kind::InvalidInput
    );
    assert_eq!(
        refused(work.run(&PEOPLE.delete(K_ID.is(Id::new()))).await).0,
        Kind::NotFound
    );
    work.run(&person("Dört").1).await?;
    work.commit().await?;
    assert_eq!(count().await?, before + 2);
    Ok(())
}

/// Neden: veritabanları bir komutta gönderilebilen değer sayısını sınırlar; sınır aşılırsa toplu kayıt
/// düşer. Nasıl: her sınırı aşacak kadar kayıt eklenir, son kaydı yanlış olan ikinci küme eklenmeye
/// çalışılır ve hiçbir kaydının kalmadığına bakılır.\
/// Why: databases limit how many values a command can send; adding many records fails if the limit is
/// passed. How: enough records to pass every limit are added, then a second set whose last record is
/// wrong is tried and none of its records may stay.
async fn many(db: &Db) -> Result<()> {
    let before = db.count(&PEOPLE.select()).await?;
    let mut rows: Vec<Write> = (0..12_000)
        .map(|number| person(&number.to_string()).1)
        .collect();
    assert_eq!(db.insert_all(&rows).await?, 12_000);
    assert_eq!(db.count(&PEOPLE.select()).await?, before + 12_000);
    let last = rows.pop().expect("son kayıt");
    rows = (0..1_500)
        .map(|number| person(&number.to_string()).1)
        .collect();
    rows.push(last);
    assert_eq!(refused(db.insert_all(&rows).await).0, Kind::AlreadyExists);
    assert_eq!(db.count(&PEOPLE.select()).await?, before + 12_000);
    assert_eq!(db.insert_all(&[]).await?, 0);
    Ok(())
}

/// Neden: iki kişi aynı anda yazınca biri ötekinin yaptığını silmemelidir. Nasıl: aynı bakiyeye
/// birçok iş birden ekler; toplamın tam çıktığına bakılır.\
/// Why: when two people write at the same time one must not wipe out what the other did. How: many
/// pieces of work add to the same balance at once; the total must come out whole.
async fn together(db: &Db) -> Result<()> {
    let (id, row) = person("Ortak");
    db.run(&row).await?;
    let tasks: Vec<_> = (0..20)
        .map(|_| {
            let db = db.clone();
            tokio::spawn(async move {
                let mut work = db.begin().await?;
                work.run(&PEOPLE.update(K_ID.is(id)).add(&K_BALANCE, 5))
                    .await?;
                work.commit().await
            })
        })
        .collect();
    for task in tasks {
        task.await.expect("iş durmaz")?;
    }
    let found = db.one(&PEOPLE.select().filter(K_ID.is(id))).await?;
    assert_eq!((found.get(&K_BALANCE), found.get(&K_VERSION)), (100, 21));
    Ok(())
}

const S_ID: Column<Id> = Column::new("id");
const S_NAME: Column<String> = Column::text("name", 50);
const S_OLD: Column<Option<String>> = Column::text("phone", 20);
const SHOPS_1: Table = Table::new("shops", &[&S_ID, &S_NAME, &S_OLD]);
const GONE: Table = Table::new("gone", &[&S_ID]);

// Aynı tablonun üçüncü sürümdeki tanımı; eski sütunlar çıkarıldıkları sürümle birlikte kalır.
// The same table as defined in its third version; the old columns stay with the version they left at.
const S_NAME_3: Column<String> = S_NAME.searched_since(2).sorted_since(Locale::TURKISH, 3);
const S_PHONE: Column<Option<String>> = Column::text("phone", 20).until(3);
const S_MOBILE: Column<Option<String>> = Column::text("mobile", 20).since(2);
const S_KIND: Column<String> = Column::text("kind", 20)
    .default(Fixed::Text("o'reilly"))
    .since(2);
const S_RATE: Column<Option<i64>> = Column::decimal("rate", 2)
    .default(Fixed::Number(-5))
    .since(2)
    .until(3);
const S_OPEN: Column<bool> = Column::new("open").default(Fixed::Flag(true)).since(3);
const SHOPS_3: Table = Table::new(
    "shops",
    &[
        &S_ID, &S_NAME_3, &S_PHONE, &S_MOBILE, &S_KIND, &S_RATE, &S_OPEN,
    ],
)
.indexes(&[
    Index::on(&["name"]).since(2).until(3),
    Index::unique(&["mobile"]).since(3),
]);
const GONE_3: Table = GONE.until(3);
const L_ID: Column<Id> = Column::new("id");
const L_SHOP: Column<Id> = Column::new("shop").links(&SHOPS_3);
const BRANCHES: Table = Table::new("branches", &[&L_ID, &L_SHOP]).since(3);

/// Neden: müşterideki eski tablolar yeni sürüme geçerken kayıt kaybolursa geri dönüşü yoktur. Nasıl:
/// birinci sürüm kayıtlarla kurulur, üçüncü sürüme geçilir; yeni, çıkan ve taşınan bilgilere,
/// yarıda kalan geçişin geri alındığına ve sürüm denetiminin yanıtlarına bakılır.\
/// Why: if records are lost while the old tables of a customer move to a new version there is no way
/// back. How: the first version is made with records and moved to the third; the new, the removed and
/// the moved information, a move that stops halfway and the answers of the version check are looked at.
async fn versions(db: &Db) {
    let first = Schema::new("shop", &[&SHOPS_1, &GONE]);
    assert!(matches!(
        first.check(db).await,
        Err(Stop::Old {
            found: 0,
            wanted: 1
        })
    ));
    first.upgrade(db).await.expect("birinci sürüm");
    first.check(db).await.expect("sürüm aynı");
    let rows: Vec<_> = (0..1_200)
        .map(|number| {
            let row = SHOPS_1.insert().set(&S_ID, Id::new());
            let row = row.set(&S_NAME, format!("Işık {number}"));
            row.set(&S_OLD, format!("05{number}"))
        })
        .collect();
    db.insert_all(&rows).await.expect("kayıtlar eklenir");

    let tables: [&Table; 3] = [&SHOPS_3, &GONE_3, &BRANCHES];
    // Adımı olmayan ikinci sürüm yerine geçer, üçüncü sürüm yarıda kalır.
    // The second version, which has no step, goes through; the third stops halfway.
    let broken = Schema::new("shop", &tables).step(3, |work| {
        Box::pin(async move {
            let wrong = Sql::new("UPDATE olmayan SET x = 1");
            work.run_sql(&wrong).await.map(|_| ())
        })
    });
    let stopped = broken.upgrade(db).await;
    assert!(
        matches!(stopped, Err(Stop::Failed { version: 3, .. })),
        "{stopped:?}"
    );
    assert_eq!(broken.found(db).await.expect("sürüm"), 2);

    let whole = Schema::new("shop", &tables).step(3, |work| {
        Box::pin(async move {
            let text = "UPDATE shops SET mobile = phone WHERE phone IS NOT NULL";
            work.run_sql(&Sql::new(text)).await.map(|_| ())
        })
    });
    let stop = whole.check(db).await.expect_err("veritabanı eski");
    for locale in [Locale::TURKISH, Locale::ENGLISH, Locale::ARABIC] {
        assert!(!stop.text(&locale).contains('{'), "{}", stop.text(&locale));
    }
    let moved = whole.upgrade(db).await.expect("üçüncü sürüm");
    assert_eq!((moved.from, moved.to), (2, 3));
    let moved = whole.upgrade(db).await.expect("yapılacak iş yok");
    assert_eq!((moved.from, moved.to), (3, 3));
    assert!(matches!(
        first.check(db).await,
        Err(Stop::New {
            found: 3,
            wanted: 1
        })
    ));

    let list = SHOPS_3.select().filter(SHOPS_3.search("ışık 1199"));
    let row = db
        .one(&list.up(&S_NAME_3))
        .await
        .expect("eski kayıt aranır");
    assert_eq!(row.get(&S_MOBILE).as_deref(), Some("051199"));
    assert_eq!(row.get(&S_KIND), "o'reilly");
    assert!(row.get(&S_OPEN));
    assert!(row.value("phone").is_none());
    let branch = BRANCHES.insert().set(&L_ID, Id::new());
    let branch = branch.set(&L_SHOP, row.get(&S_ID));
    db.run(&branch).await.expect("yeni tabloya yazılır");
    assert!(db.count(&GONE.select()).await.is_err(), "tablo çıkarıldı");

    // Bir güncelleme sürerken ikincisi başlamaz.
    // A second update does not start while one is running.
    let slow = Schema::new("slow", &[&GONE]).step(1, |_| {
        Box::pin(async {
            tokio::time::sleep(Duration::from_millis(700)).await;
            Ok(())
        })
    });
    let task = {
        let (slow, db) = (slow.clone(), db.clone());
        tokio::spawn(async move { slow.upgrade(&db).await })
    };
    tokio::time::sleep(Duration::from_millis(250)).await;
    let two = slow.upgrade(db).await;
    let one = task.await.expect("iş durmaz");
    one.expect("ilki biter");
    assert!(matches!(two, Err(Stop::Busy)), "{two:?}");
}
