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

use crate::{
    Across, AnyTable, Column, Db, Error, Filter, Fixed, Id, Index, Keyring, Result, Row, Schema,
    Select, Sql, Stamp, Stop, Table, TenantDb, TenantTable, Tenants, Write,
};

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
    sealed(db).await.expect("şifreli alan");
    tenants(&Tenants::shared(db)).await;
}

const P_ID: Column<Id> = Column::new("id");
const P_CITY: Column<String> = Column::text("city", 40);
const P_IDENTITY: Column<String> = Column::text("card_no", 20).sealed().matched().unique();
const P_CODE: Column<Option<i64>> = Column::new("code").sealed().matched();
const P_BORN: Column<Option<Date>> = Column::new("born").sealed();
const P_NOTE: Column<Option<String>> = Column::long_text("note").sealed();
const P_CODES: &[Index] = &[Index::unique(&["city", "code"])];
const SEALED: Table = Table::new(
    "sealed_people",
    &[&P_ID, &P_CITY, &P_IDENTITY, &P_CODE, &P_BORN, &P_NOTE],
)
.indexes(P_CODES);
const SEALED_TENANT: TenantTable = TenantTable::new(
    "sealed_tenant_people",
    &[&P_ID, &P_CITY, &P_IDENTITY, &P_CODE, &P_BORN, &P_NOTE],
)
.indexes(P_CODES);
/// Anahtarı numara olmayan tablo.\
/// A table whose key is not a number.
const SN_NAME: Column<String> = Column::text("name", 20);
const SN_PART: Column<i64> = Column::new("part");
const SN_VALUE: Column<Option<String>> = Column::text("value", 40).sealed();
const SEALED_NAMES: TenantTable =
    TenantTable::new("sealed_names", &[&SN_NAME, &SN_PART, &SN_VALUE]).key(&["name", "part"]);

/// Şifreli tablolardaki baytlar, açılmadan.\
/// The bytes in the sealed table, without opening them.
async fn stored(db: &Db) -> Result<Vec<Row>> {
    const IDENTITY: Column<Vec<u8>> = Column::new("card_no");
    const DIGEST: Column<String> = Column::text("card_no_match", 64);
    const NOTE: Column<Option<Vec<u8>>> = Column::new("note");
    let all = Sql::new("SELECT card_no, card_no_match, note FROM sealed_people ORDER BY id");
    db.read_sql(&all.gives(&[&IDENTITY, &DIGEST, &NOTE])).await
}

/// Neden: veritabanını ele geçiren biri şifreli değeri görmemeli, uygulama ise onu öteki sütunlar gibi
/// kullanabilmelidir; anahtar değişince hiçbir değer kaybolmamalıdır. Nasıl: şifreli değerler yazılır,
/// okunur, aranır ve veritabanındaki baytlarda aranır; sonra anahtar değiştirilir ve eski anahtar
/// bırakılır.\
/// Why: someone who gets hold of the database must not see a sealed value, while the app must be able to use
/// it like the other columns; no value may be lost when the key changes. How: sealed values are written, read
/// and looked for, and looked for in the bytes in the database; then the key is changed and the old key is
/// let go.
async fn sealed(plain: &Db) -> Result<()> {
    let old = [1; 32];
    let db = plain.clone().with_keys(Keyring::new(old, &[]));
    let schema = Schema::new("sealed", &[&SEALED, &SEALED_TENANT, &SEALED_NAMES]);
    schema.upgrade(&db).await.expect("tablolar kurulur");
    let person = |id: Id, number: i64| {
        SEALED
            .insert()
            .set(&P_ID, id)
            .set(&P_CITY, "Ankara")
            .set(&P_IDENTITY, format!("kimlik-{number}"))
            .set(&P_CODE, number)
            .set(&P_BORN, Date::new(1990, 2, 28))
            .set(&P_NOTE, "gizli not".repeat(500))
    };
    let one = Id::new();
    db.run(&person(one, 1)).await?;
    let row = db
        .one(&SEALED.select().filter(P_IDENTITY.is("kimlik-1")))
        .await?;
    assert_eq!(row.get(&P_ID), one);
    assert_eq!(row.get(&P_CODE), Some(1));
    assert_eq!(row.get(&P_BORN), Date::new(1990, 2, 28));
    assert_eq!(row.get(&P_NOTE), Some("gizli not".repeat(500)));
    // Anahtar istenmese de değer açılır.
    // The value opens even if the key was not asked for.
    let only = SEALED.select().only(&[&P_CODE]);
    assert_eq!(db.one(&only).await?.get(&P_CODE), Some(1));

    let count = async |filter| db.count(&SEALED.select().filter(filter)).await;
    assert_eq!(count(P_CODE.is(1)).await?, 1);
    assert_eq!(count(P_CODE.is_not(1)).await?, 0);
    assert_eq!(count(P_CODE.is_not(2)).await?, 1);
    assert_eq!(count(P_CODE.is_one_of([1, 2])).await?, 1);
    assert_eq!(count(P_BORN.is_empty()).await?, 0);
    let again = db.run(&person(Id::new(), 1)).await;
    let (kind, column) = refused(again);
    assert_eq!(kind, Kind::AlreadyExists);
    assert!(column.is_none_or(|column| !column.contains("match")));

    // Veritabanında değer de değerin anahtarsız özeti de bulunmaz.
    // Neither the value nor a digest made without the key is in the database.
    for row in stored(&db).await? {
        for value in &row.values {
            let text = match value {
                crate::Value::Bytes(bytes) => String::from_utf8_lossy(bytes).into_owned(),
                crate::Value::Text(text) => text.clone(),
                _ => String::new(),
            };
            assert!(!text.is_empty() && !text.contains("kimlik") && !text.contains("gizli"));
        }
    }
    let (kind, _) = refused(plain.read(&SEALED.select()).await);
    assert_eq!(kind, Kind::Unexpected);
    assert!(plain.run(&person(Id::new(), 7)).await.is_err());
    assert!(
        plain
            .count(&SEALED.select().filter(P_CODE.is(1)))
            .await
            .is_err()
    );

    // Değişiklik kaydı anahtarıyla gösterir; başka kayda taşınan değer açılmaz.
    // A change points to the record by its key; a value moved to another record does not open.
    let change = SEALED.update(P_ID.is(one)).set(&P_CODE, 5);
    assert_eq!(db.run(&change).await?, 1);
    let loose = SEALED.update_all(P_CITY.is("Ankara"));
    assert!(db.run(&loose.clone().set(&P_CODE, 5)).await.is_err());
    assert!(
        db.run(&SEALED.update(P_ID.is(one)).set(&P_ID, Id::new()))
            .await
            .is_err()
    );
    assert_eq!(db.run(&loose.set(&P_BORN, None)).await?, 1);
    let two = Id::new();
    db.run(&person(two, 2)).await?;
    const RAW: Column<Vec<u8>> = Column::new("note");
    let bytes = stored(&db)
        .await?
        .iter()
        .find_map(|row| match row.value("note") {
            Some(crate::Value::Bytes(bytes)) => Some(bytes.clone()),
            _ => None,
        });
    let bytes = bytes.expect("şifreli not var");
    db.run_sql(&Sql::new("UPDATE sealed_people SET note = ").value(&RAW, bytes))
        .await?;
    assert!(db.read(&SEALED.select()).await.is_err());
    db.run(&SEALED.update(P_ID.is(one)).set(&P_NOTE, None))
        .await?;
    db.run(&SEALED.update(P_ID.is(two)).set(&P_NOTE, None))
        .await?;

    resealed(plain, &schema, old).await
}

/// Anahtarın değişmesi; kurumların tabloları ve numarasız anahtarlar da içindedir.\
/// The change of the key; the tables of tenants and keys that are not numbers are in it too.
async fn resealed(plain: &Db, schema: &Schema, old: [u8; 32]) -> Result<()> {
    let db = plain.clone().with_keys(Keyring::new(old, &[]));
    let tenant = |name: &str| crate::Tenant {
        id: Id::new(),
        address: name.to_owned(),
        name: name.to_owned(),
        open: true,
    };
    let (north, south) = (tenant("kuzey"), tenant("guney"));
    let in_old = |tenant: &crate::Tenant| TenantDb::new(db.clone(), tenant.clone());
    let row = |id, number: i64| {
        SEALED_TENANT
            .insert()
            .set(&P_ID, id)
            .set(&P_CITY, "İzmir")
            .set(&P_IDENTITY, format!("kimlik-{number}"))
            .set(&P_CODE, number)
    };
    let many: Vec<_> = (0..450).map(|number| row(Id::new(), number)).collect();
    in_old(&north).insert_all(&many).await?;
    // Aynı değer iki kurumda ayrı ayrı bulunabilir.
    // The same value can stand in two tenants apart from each other.
    in_old(&south).run(&row(Id::new(), 1)).await?;
    for (name, part) in [("a", 1), ("a", 2), ("b", 1)] {
        let row = SEALED_NAMES
            .insert()
            .set(&SN_NAME, name)
            .set(&SN_PART, part);
        let row = row.set(&SN_VALUE, format!("{name}{part}"));
        in_old(&north).run(&row).await?;
    }

    let new = [2; 32];
    let both = plain.clone().with_keys(Keyring::new(new, &[old]));
    let north_both = TenantDb::new(both.clone(), north.clone());
    // Değişim bitmeden de eski değer bulunur ve aynısı ikinci kez yazılamaz.
    // Before the change ends the old value is found too and the same one cannot be written again.
    let find = SEALED_TENANT.select().filter(P_IDENTITY.is("kimlik-7"));
    let seven = north_both.one(&find).await?.get(&P_ID);
    let twin = north_both.run(&row(Id::new(), 7)).await;
    assert_eq!(
        refused(twin),
        (Kind::AlreadyExists, Some("card_no".to_owned()))
    );
    let twin = row(Id::new(), 900).set(&P_CODE, 7);
    assert_eq!(
        refused(north_both.insert_all(&[twin]).await).0,
        Kind::AlreadyExists
    );
    let same = SEALED_TENANT
        .update(P_ID.is(seven))
        .set(&P_IDENTITY, "kimlik-7");
    assert_eq!(north_both.run(&same).await?, 1);
    let other = SEALED_TENANT
        .update(P_ID.is(seven))
        .set(&P_IDENTITY, "kimlik-8");
    assert_eq!(refused(north_both.run(&other).await).0, Kind::AlreadyExists);

    let done = schema.reseal(&both).await?;
    assert!(done.changed >= 450 && done.seen >= done.changed, "{done:?}");
    assert_eq!(schema.reseal(&both).await?.changed, 0);
    let db = plain.clone().with_keys(Keyring::new(new, &[]));
    assert_eq!(db.read(&SEALED.select()).await?.len(), 2);
    let north = TenantDb::new(db.clone(), north);
    let rows = north.read(&SEALED_TENANT.select()).await?;
    let mut codes: Vec<_> = rows.iter().filter_map(|row| row.get(&P_CODE)).collect();
    codes.sort_unstable();
    assert_eq!(codes, (0..450).collect::<Vec<_>>());
    assert_eq!(north.count(&find).await?, 1);
    let names = north
        .read(&SEALED_NAMES.select().up(&SN_NAME).up(&SN_PART))
        .await?;
    let names: Vec<_> = names.iter().filter_map(|row| row.get(&SN_VALUE)).collect();
    assert_eq!(names, ["a1", "a2", "b1"]);
    assert!(
        plain
            .clone()
            .with_keys(Keyring::new(old, &[]))
            .read(&SEALED.select())
            .await
            .is_err()
    );
    Ok(())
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
    let same = C_LIMIT.is_in(&CITIES, &C_LIMIT, C_NAME.is("İpek"));
    assert_eq!(found(same).await?, ["Çağla", "İpek"]);
    let mixed = C_NAME.is_in(&STAFF_1, &T_NAME, Filter::all([]));
    assert_eq!(refused(found(mixed).await).0, Kind::Unexpected);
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

    let tables: [&dyn AnyTable; 3] = [&SHOPS_3, &GONE_3, &BRANCHES];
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

const T_ID: Column<Id> = Column::new("id");
const T_NAME: Column<String> = Column::text("name", 60);
const T_MAIL: Column<Option<String>> = Column::text("email", 100).unique();
// Tablo kendini gösterdiği için ikisi de `static`.
// Both are `static` because the table points to itself.
static T_ABOVE: Column<Option<Id>> = Column::new("above").links_tenant(&STAFF_1);
const T_VERSION: Column<i64> = Column::version("version");
static STAFF_1: TenantTable =
    TenantTable::new("staff", &[&T_ID, &T_NAME, &T_MAIL, &T_ABOVE, &T_VERSION]);
const U_CODE: Column<String> = Column::text("code", 20);
const U_TITLE: Column<String> = Column::text("title", 60);
const UNITS_1: TenantTable = TenantTable::new("units", &[&U_CODE, &U_TITLE]);
// İkinci sürüm: aranan ad, sonradan eklenen bağ, birlikte tek olan iki sütun.
// The second version: a searched name, a link added later, two columns unique together.
const T_NAME_2: Column<String> = T_NAME.searched_since(2).sorted_since(Locale::TURKISH, 2);
static T_HELPER: Column<Option<Id>> = Column::new("helper").links_tenant(&STAFF_1).since(2);
static STAFF_2: TenantTable = TenantTable::new(
    "staff",
    &[&T_ID, &T_NAME_2, &T_MAIL, &T_ABOVE, &T_VERSION, &T_HELPER],
)
.indexes(&[Index::unique(&["name", "above"]).since(2)]);
const U_TITLE_2: Column<String> = U_TITLE.searched_since(2);
const UNITS_2: TenantTable = TenantTable::new("units", &[&U_CODE, &U_TITLE_2]);

fn worker(name: &str) -> (Id, Write<crate::Tenanted>) {
    let id = Id::new();
    (id, STAFF_1.insert().set(&T_ID, id).set(&T_NAME, name))
}

/// Kurumların ayrılığını sınar. [`all`] ortak tabloları bununla sınar; veritabanı paketi, kurumların
/// ayrı veritabanında durduğu yolu kendi sınamasında çağırır. Kurumların adresleri `kuzey`, `guney` ve
/// `bati` olur.\
/// Tests that tenants are kept apart. [`all`] tests the shared tables with it; a database package calls
/// it in its own test for the way in which tenants have separate databases. The addresses of the tenants
/// are `kuzey`, `guney` and `bati`.
///
/// # Panics
///
/// Bir beklenti tutmazsa durur.\
/// Stops if an expectation does not hold.
pub async fn tenants(tenants: &Tenants) {
    let done = separated(tenants).await;
    done.expect("kurumlar ayrı durur");
}

/// Neden: bir kurumun kaydı ötekine görünürse müşterinin bilgisi sızmış olur ve bu sonradan geri
/// alınamaz. Nasıl: iki kuruma aynı değerleri taşıyan kayıtlar eklenir; biri ötekinin kaydını okumaya,
/// değiştirmeye, silmeye ve göstermeye çalışır. Her yanıt, hiç olmayan kayda verilen yanıtla
/// karşılaştırılır.\
/// Why: if a record of one tenant is seen by another, the information of a customer has leaked and that
/// cannot be undone. How: records with the same values are added to two tenants; one tries to read,
/// change, delete and point to a record of the other. Every answer is compared with the one given for a
/// record that does not exist.
async fn separated(tenants: &Tenants) -> Result<()> {
    Tenants::schema()
        .upgrade(&tenants.list())
        .await
        .expect("kurum listesi kurulur");
    tenants.add("kuzey", "Kuzey Ltd.").await?;
    tenants.add(" Guney ", "Güney A.Ş.").await?;
    let again = tenants.add("GUNEY", "Başka").await;
    let taken = (Kind::AlreadyExists, Some("address".to_owned()));
    assert_eq!(refused(again), taken);
    let wrong = tenants.add("kuzey.com", "Kuzey").await;
    let wrong_address = (Kind::InvalidInput, Some("address".to_owned()));
    assert_eq!(refused(wrong), wrong_address);

    let first = Schema::new("staff", &[&STAFF_1, &UNITS_1]);
    for one in tenants.upgrade(&first).await.expect("kurumlar gezilir") {
        assert_eq!(one.done.expect("tablolar kurulur").to, 1);
    }
    let north = tenants.open(Across::Address("KUZEY")).await?;
    let south = tenants.open(Across::Address("guney")).await?;
    assert_eq!(south.tenant().name(), "Güney A.Ş.");

    // Aynı değer iki kurumda bulunabilir, bir kurumda ikinci kez bulunamaz.
    // The same value can be in two tenants but not twice in one.
    let mut own = Vec::new();
    for db in [&north, &south] {
        let (id, add) = worker("Ada");
        db.run(&add.set(&T_MAIL, "ada@example.com".to_owned()))
            .await?;
        let unit = UNITS_1.insert().set(&U_CODE, "IK").set(&U_TITLE, "İnsan");
        db.run(&unit).await?;
        let (_, second) = worker("Can");
        let same = second.set(&T_MAIL, "ada@example.com".to_owned());
        let taken = (Kind::AlreadyExists, Some("email".to_owned()));
        assert_eq!(refused(db.run(&same).await), taken);
        assert_eq!(refused(db.run(&unit).await).0, Kind::AlreadyExists);
        own.push(id);
    }
    let (theirs, ours) = (own[0], own[1]);
    strange(&south, theirs, ours).await?;
    linked(&south, theirs, ours).await?;
    alone(&north, &south, theirs).await?;

    later(tenants, &north, &south).await?;

    // Kapalı kurum, hiç olmayan kurumla aynı yanıtı alır; destek yolu yine açar.
    // A closed tenant gets the same answer as one that does not exist; the support way still opens it.
    let id = north.tenant().id();
    tenants.set_open(id, false).await?;
    let closed = refused(tenants.open(Across::Address("kuzey")).await);
    assert_eq!(closed, refused(tenants.open(Across::Address("yok")).await));
    assert_eq!(refused(tenants.open(Across::Record(id)).await), closed);
    let reason = "talep 41";
    let support = Across::Support {
        tenant: id,
        who: "destek-3",
        reason,
    };
    // Açılışı yazılamayan kurum açılmaz.
    // A tenant whose opening cannot be written is not opened.
    let unwritten = tenants.clone().watched(async |opening| {
        assert_eq!(opening.who, "destek-3");
        Err(Error::new(Kind::Temporary, "iz yazılamadı"))
    });
    assert_eq!(refused(unwritten.open(support).await).0, Kind::Temporary);
    let seen = tenants.open(support).await?;
    assert!(seen.count(&STAFF_1.select()).await? > 0);
    let several = refused(tenants.only("Tek").await);
    assert_eq!(several.0, Kind::Unexpected);
    Ok(())
}

/// Öteki kurumun kaydına giden okuma ve yazma.\
/// Reading and writing aimed at a record of the other tenant.
async fn strange(db: &TenantDb, theirs: Id, ours: Id) -> Result<()> {
    let missing = (Kind::NotFound, None);
    for id in [theirs, Id::new()] {
        let one = STAFF_1.select().filter(T_ID.is(id));
        assert_eq!(db.first(&one).await?, None);
        assert_eq!(refused(db.one(&one).await), missing);
        assert_eq!(db.count_to(&one, 10).await?, 0);
        let change = STAFF_1.update(T_ID.is(id)).set(&T_NAME, "Yabancı");
        assert_eq!(refused(db.run(&change).await), missing);
        // Sürümü tutmayan kayıt “değişti” der; yabancı kayıt var olduğunu bununla da ele vermez.
        // A record whose version does not match says “changed”; a foreign record does not give away
        // that it exists with this either.
        assert_eq!(refused(db.run(&change.clone().version(9)).await), missing);
        let delete = STAFF_1.delete(T_ID.is(id));
        assert_eq!(refused(db.run(&delete).await), missing);
    }
    // “Veya” ile genişletilen koşul kurumun dışına çıkmaz.
    // A condition widened with “or” does not go outside the tenant.
    let either = || T_ID.is(theirs).or(T_ID.is(ours));
    let rows = db.read(&STAFF_1.select().filter(either())).await?;
    assert_eq!(
        rows.iter().map(|row| row.get(&T_ID)).collect::<Vec<_>>(),
        [ours]
    );
    let all = STAFF_1.update_all(either()).set(&T_NAME, "Ada B.");
    assert_eq!(db.run(&all).await?, 1);
    let all = UNITS_1.update_all(Filter::all([])).set(&U_TITLE, "Kadro");
    assert_eq!(db.run(&all).await?, 1);

    let count = Column::<i64>::new("count");
    let text = "SELECT COUNT(*) AS count FROM staff";
    let open = Sql::new(text).gives(&[&count]);
    assert_eq!(refused(db.read_sql(&open).await).0, Kind::Unexpected);
    let own = Sql::new("SELECT CAST(COUNT(*) AS BIGINT) AS count FROM staff WHERE tenant_id = ");
    let rows = db.read_sql(&own.tenant().gives(&[&count])).await?;
    assert_eq!(rows[0].get(&count), 1);
    Ok(())
}

/// Öteki kurumun kaydını gösteren bağ.\
/// A link that points to a record of the other tenant.
async fn linked(db: &TenantDb, theirs: Id, ours: Id) -> Result<()> {
    let missing = (Kind::NotFound, None);
    for id in [theirs, Id::new()] {
        let (_, add) = worker("Bora");
        let add = add.set(&T_ABOVE, id);
        assert_eq!(refused(db.run(&add).await), missing);
        assert_eq!(refused(db.insert_all(&[add]).await), missing);
        let change = STAFF_1.update(T_ID.is(ours)).set(&T_ABOVE, id);
        assert_eq!(refused(db.run(&change).await), missing);
        let mut work = db.begin().await?;
        work.run(&worker("Cem").1).await?;
        assert_eq!(refused(work.run(&change).await), missing);
        assert_eq!(refused(work.commit().await), missing);
    }
    assert_eq!(db.count(&STAFF_1.select()).await?, 1);
    // Birlikte eklenen kayıtlar birbirini, sonradan eklenen de var olanı gösterebilir.
    // Records added together can point to each other, and one added later to one that is there.
    let (above, chief) = worker("Derya");
    let (_, below) = worker("Ege");
    let (_, other) = worker("Filiz");
    let rows = [chief, below.set(&T_ABOVE, above), other.set(&T_ABOVE, ours)];
    assert_eq!(db.insert_all(&rows).await?, 3);
    // Başka tabloya bakan koşul da kurumun içinde kalır: öteki kurumun kaydı koşula uysa bile sayılmaz.
    // A condition that looks at another table stays within the tenant too: a record of the other tenant does
    // not count even if it fits the condition.
    let led = |name: &str| T_ABOVE.is_in(&STAFF_1, &T_ID, T_NAME.is(name));
    assert_eq!(db.count(&STAFF_1.select().filter(led("Derya"))).await?, 1);
    assert_eq!(db.count(&STAFF_1.select().filter(led("Ege"))).await?, 0);
    let gone = STAFF_1.delete(T_ID.is(above));
    assert_eq!(refused(db.run(&gone).await).0, Kind::InUse);
    Ok(())
}

/// Bir kurumun kayıtlarının tamamı silinince öteki kurumunkiler durur.\
/// When all records of one tenant are deleted those of the other stay.
async fn alone(north: &TenantDb, south: &TenantDb, theirs: Id) -> Result<()> {
    let mut work = south.begin().await?;
    assert_eq!(work.count(&STAFF_1.select()).await?, 4);
    let low = STAFF_1.delete_all(T_ABOVE.is_empty().not());
    assert_eq!(work.run(&low).await?, 2);
    assert_eq!(work.run(&STAFF_1.delete_all(Filter::all([]))).await?, 2);
    work.undo().await?;
    assert_eq!(south.count(&STAFF_1.select()).await?, 4);
    assert_eq!(south.run(&UNITS_1.delete_all(Filter::all([]))).await?, 1);
    assert_eq!(north.count(&UNITS_1.select()).await?, 1);
    let like = T_VERSION.is_in(&STAFF_1, &T_VERSION, T_NAME.is("Derya"));
    let like = STAFF_1.select().filter(like);
    assert_eq!(
        (south.count(&like).await?, north.count(&like).await?),
        (3, 0)
    );
    let row = north.one(&STAFF_1.select().filter(T_ID.is(theirs))).await?;
    assert_eq!(row.get(&T_NAME), "Ada");
    assert_eq!(row.get(&T_VERSION), 1);
    Ok(())
}

/// Yeni sürüme geçen tablolarda da ayrılık sürer; sonradan eklenen kurumun tabloları da kurulur.\
/// The separation goes on in tables that moved to a new version; the tables of a tenant added later are
/// made too.
async fn later(tenants: &Tenants, north: &TenantDb, south: &TenantDb) -> Result<()> {
    tenants.add("bati", "Batı Ltd.").await?;
    let second = Schema::new("staff", &[&STAFF_2, &UNITS_2]);
    for one in tenants.upgrade(&second).await.expect("kurumlar gezilir") {
        assert_eq!(one.done.expect("tablolar yeni sürüme geçer").to, 2);
    }
    for one in tenants.versions(&second).await? {
        assert_eq!(one.version?, 2);
    }
    for one in tenants.upgrade(&second).await.expect("kurumlar gezilir") {
        let done = one.done.expect("yapılacak iş kalmamıştır");
        assert_eq!((done.from, done.to), (2, 2));
    }
    let named = |name| STAFF_2.select().filter(STAFF_2.search(name)).up(&T_NAME_2);
    let names = async |db: &TenantDb, select: Select<crate::Tenanted>| -> Result<Vec<String>> {
        let rows = db.read(&select).await?;
        Ok(rows.iter().map(|row| row.get(&T_NAME)).collect())
    };
    assert_eq!(names(north, named("ADA")).await?, ["Ada"]);
    assert_eq!(names(south, named("ada")).await?, ["Ada B."]);
    assert_eq!(names(south, named("")).await?.len(), 4);
    let units = UNITS_2.select().filter(UNITS_2.search("insan"));
    assert_eq!(north.count(&units).await?, 1);

    let north_one = north.one(&STAFF_2.select()).await?.get(&T_ID);
    let change = STAFF_2
        .update(T_NAME.is("Ada B."))
        .set(&T_HELPER, north_one);
    assert_eq!(refused(south.run(&change).await).0, Kind::NotFound);
    let west = tenants.open(Across::Address("bati")).await?;
    assert_eq!(west.count(&STAFF_2.select()).await?, 0);
    Ok(())
}
