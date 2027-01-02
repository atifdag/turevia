//! Değişiklik izinin sınaması; aynı takım üç veritabanında koşulur.\
//! Tests of the record of changes; the same tests run on three databases.
#![cfg(feature = "database")]

use std::time::Duration;

use turevia_audit::{
    Broken, Checked, Entry, Event, Field, History, LISTED, Mark, Told, Trail, Who, column,
    name_rows, people_in, records_in, schema, tenant_schema,
};
use turevia_data::Filter;
use turevia_db::{
    Access, Across, Clock, Column, Db, Id, Result, Schema, Sql, Stamp, Table, TenantDb,
    TenantTable, Tenants, Zone,
};
use turevia_locale::Locale;
use turevia_server::Listing;
use turevia_testing::{TestDatabase, clock};
use turevia_validation::Kind;

const ID: Column<Id> = Column::new("id");
const NAME: Column<String> = Column::text("name", 120);
const LIMIT: Column<Option<i64>> = Column::decimal("credit_limit", 2);
const IBAN: Column<Option<String>> = Column::text("iban", 34).secret();
const VISITS: Column<i64> = Column::new("visits");
const VERSION: Column<i64> = Column::version("version");
const PEOPLE: Table = Table::new("people", &[&ID, &NAME, &LIMIT, &IBAN, &VISITS, &VERSION]);
const M_ID: Column<Id> = Column::new("id").person();
const PHONE: Column<Option<String>> = Column::text("phone", 20).personal();
const CITY: Column<String> = Column::text("city", 40);
const MEMBERS: Table = Table::new("members", &[&M_ID, &PHONE, &CITY]);
const NOTES: TenantTable = TenantTable::new("notes", &[&ID, &NAME]);

fn shop() -> Schema {
    Schema::new("shop", &[&PEOPLE, &MEMBERS])
}

fn ada() -> Who {
    Who::user("user-7").request("req-41")
}

async fn all<A: Access>(trail: &Trail, db: &A) -> Vec<Entry> {
    let rows = db.read(&trail.entries().up(&column::NUMBER)).await;
    let mut all: Vec<_> = rows.expect("iz okunur").iter().map(Entry::from).collect();
    all.reverse();
    all
}

fn told(field: &Field) -> (&str, Option<&str>, Option<&str>) {
    (&field.name, field.before.as_deref(), field.after.as_deref())
}

/// Neden: iz eksik veya yanlış değer yazarsa anlaşmazlıkta işe yaramaz; gizli değeri yazarsa kendisi bir
/// açık olur. Nasıl: bir kayıt eklenir, değişir ve silinir; her adımın yazdığı alanlara bakılır.\
/// Why: if the record misses a value or writes a wrong one it is of no use in a dispute, and if it writes a
/// secret one it becomes a leak itself. How: a record is added, changed and deleted, and the fields written
/// by each step are looked at.
async fn changes_are_written_by_themselves(db: &TestDatabase) {
    let clock = clock();
    let trail = Trail::new().with_clock(clock.clone());
    let id = Id::new();
    let mut work = trail.begin::<Db>(db, &ada()).await.expect("iş açılır");
    let add = PEOPLE
        .insert()
        .set(&ID, id)
        .set(&NAME, "Ada ")
        .set(&VISITS, 1);
    let add = add.set(&LIMIT, 1250).set(&IBAN, "gizli-1".to_owned());
    work.run(&add).await.expect("eklenir");
    let change = PEOPLE.update(ID.is(id)).version(1).add(&VISITS, 2);
    let change = change.set(&NAME, "Ada").set(&LIMIT, None);
    let change = change.set(&IBAN, "gizli-2".to_owned());
    work.run(&change).await.expect("değişir");
    // Değeri aynı kalan kayıt ize girmez.
    // A record whose values stay the same is not recorded.
    let same = PEOPLE.update(ID.is(id)).set(&NAME, "Ada");
    work.run(&same).await.expect("değişmez");
    work.run(&PEOPLE.delete(ID.is(id))).await.expect("silinir");
    work.note(
        Event::new("report_read")
            .about("reports", "sales")
            .with("month", "2027-01"),
    );
    work.commit().await.expect("yazılır");

    let found = all::<Db>(&trail, db).await;
    let [added, changed, deleted, read] = found.as_slice() else {
        panic!("dört kayıt beklenir: {found:?}");
    };
    assert_eq!(
        (added.number, added.at, &added.who),
        (1, clock.now(), &ada())
    );
    assert_eq!(
        (added.action.as_str(), added.subject.as_str()),
        ("added", "people")
    );
    assert_eq!(added.record, id.to_string());
    let fields: Vec<_> = added.fields.iter().map(told).collect();
    let expected = [
        ("name", None, Some("Ada")),
        ("credit_limit", None, Some("12.50")),
        ("iban", None, None),
        ("visits", None, Some("1")),
    ];
    assert_eq!(fields, expected);
    assert!(added.fields[2].secret);
    let fields: Vec<_> = changed.fields.iter().map(told).collect();
    let expected = [
        ("credit_limit", Some("12.50"), None),
        ("iban", None, None),
        ("visits", Some("1"), Some("3")),
    ];
    assert_eq!(fields, expected);
    assert_eq!((deleted.number, deleted.action.as_str()), (3, "deleted"));
    assert_eq!(told(&deleted.fields[0]), ("name", Some("Ada"), None));
    assert_eq!(
        (read.action.as_str(), read.record.as_str()),
        ("report_read", "sales")
    );
    assert_eq!(told(&read.fields[0]), ("month", None, Some("2027-01")));

    let quiet = Trail::new().without_values();
    let mut work = quiet
        .begin::<Db>(db, &Who::job("night"))
        .await
        .expect("iş açılır");
    work.run(&add).await.expect("eklenir");
    work.commit().await.expect("yazılır");
    let last = all::<Db>(&quiet, db).await.pop().expect("iz vardır");
    assert_eq!((last.record, last.fields), (id.to_string(), Vec::new()));
}

/// Neden: izi yazılamayan değişiklik de kalmamalıdır. Nasıl: kişinin numarası sütuna sığmayacak kadar uzun
/// verilir, bir de iş yazılmadan bırakılır; ikisinde de kaydın ve izin eklenmediğine bakılır.\
/// Why: a change whose record cannot be written must not remain either. How: a person number too long for
/// its column is given, and another piece of work is let go without being written; in both the record and
/// its entry must be absent.
async fn without_a_record_there_is_no_change(db: &TestDatabase) {
    let trail = Trail::new();
    let count = async || {
        let people = db.count(&PEOPLE.select()).await.expect("sayılır");
        (people, all::<Db>(&trail, db).await.len())
    };
    let before = count().await;
    let add = PEOPLE
        .insert()
        .set(&ID, Id::new())
        .set(&NAME, "Bob")
        .set(&VISITS, 0);
    let long = Who::user("x".repeat(101));
    let mut work = trail.begin::<Db>(db, &long).await.expect("iş açılır");
    work.run(&add).await.expect("eklenir");
    let error = work.commit().await.expect_err("iz yazılamaz");
    assert_eq!(error.kind(), Kind::InvalidInput);
    assert_eq!(count().await, before);

    let mut work = trail.begin::<Db>(db, &ada()).await.expect("iş açılır");
    work.run(&add).await.expect("eklenir");
    drop(work);
    assert_eq!(count().await, before);
}

/// Neden: iki istek aynı numarayı alırsa zincir kopar, numara atlanırsa silinmiş kayıt gibi görünür. Nasıl:
/// iki kurumda sekizer iş aynı anda yapılır; numaraların boşluksuz ve zincirin bütün olduğuna bakılır.\
/// Why: if two requests take the same number the chain breaks, and a skipped number looks like a deleted
/// entry. How: eight pieces of work are done at once in two tenants; the numbers must leave no gaps and the
/// chain must be whole.
async fn numbers_leave_no_gaps(north: &TenantDb, south: &TenantDb) {
    let trail = Trail::new();
    let one = async |db: TenantDb, trail: Trail| -> Result<()> {
        let mut work = trail.begin(&db, &ada()).await?;
        work.run(&NOTES.insert().set(&ID, Id::new()).set(&NAME, "a"))
            .await?;
        work.run(&NOTES.insert().set(&ID, Id::new()).set(&NAME, "b"))
            .await?;
        work.commit().await
    };
    let mut jobs = Vec::new();
    for at in 0..16 {
        let db = if at % 2 == 0 {
            north.clone()
        } else {
            south.clone()
        };
        jobs.push(tokio::spawn(one(db, trail.clone())));
    }
    for job in jobs {
        job.await.expect("biter").expect("yazılır");
    }
    for db in [north, south] {
        let numbers: Vec<_> = all(&trail, db).await.iter().map(|one| one.number).collect();
        assert_eq!(numbers, (1..=16).collect::<Vec<_>>());
        let Checked::Whole(mark) = trail.check(db, None).await.expect("okunur") else {
            panic!("iz bütün olmalı");
        };
        assert_eq!(mark.number(), 16);
    }
}

/// Neden: izin değeri, sonradan oynandığının anlaşılmasındadır. Nasıl: kayıtlar veritabanında elle
/// değiştirilir, silinir ve baştan yazılır; denetimin her birini doğru yerde bulduğuna bakılır.\
/// Why: the worth of the record is that tampering can be noticed. How: entries are changed, deleted and
/// written again by hand in the database; the check must find each one at the right place.
async fn tampering_is_found(db: &TestDatabase) {
    let trail = Trail::new();
    let run = async |text: &'static str| {
        db.run_sql(&Sql::new(text)).await.expect("komut çalışır");
    };
    let check = async |kept: Option<&Mark>| trail.check::<Db>(db, kept).await.expect("okunur");
    let write = async |count: usize| {
        for _ in 0..count {
            let event = Event::new("seen").with("page", "1");
            trail.note::<Db>(db, &ada(), event).await.expect("yazılır");
        }
    };
    run("DELETE FROM turevia_audit").await;
    run("DELETE FROM turevia_audit_head").await;
    write(4).await;
    let Checked::Whole(mark) = check(None).await else {
        panic!("iz bütün olmalı");
    };
    let kept: Mark = mark.to_string().parse().expect("nokta okunur");
    assert_eq!(kept, mark);
    assert!("41:x".parse::<Mark>().is_err());

    run("UPDATE turevia_audit SET who = 'user-8' WHERE number = 2").await;
    assert_eq!(check(None).await, Checked::Broken(Broken::Changed(2)));
    run("UPDATE turevia_audit SET who = 'user-7' WHERE number = 2").await;
    run("UPDATE turevia_audit SET digest = NULL WHERE number = 4").await;
    assert_eq!(check(None).await, Checked::Broken(Broken::Changed(4)));
    run("DELETE FROM turevia_audit WHERE number = 4").await;
    assert_eq!(check(None).await, Checked::Broken(Broken::Missing(4)));
    run("DELETE FROM turevia_audit WHERE number = 2").await;
    assert_eq!(check(None).await, Checked::Broken(Broken::Missing(2)));

    // Bütün izi baştan yazan kişiyi yalnız dışarıda saklanan nokta yakalar.
    // Only a mark kept outside catches a person who writes the whole record again.
    run("DELETE FROM turevia_audit").await;
    run("DELETE FROM turevia_audit_head").await;
    write(3).await;
    assert!(matches!(check(None).await, Checked::Whole(_)));
    assert_eq!(
        check(Some(&kept)).await,
        Checked::Broken(Broken::Rewritten(4))
    );
    write(2).await;
    assert_eq!(
        check(Some(&kept)).await,
        Checked::Broken(Broken::Rewritten(4))
    );
}

/// Neden: silinen kişinin bilgisi izde kalırsa veri silinmemiş olur; izden satır silinirse iz bozulur.
/// Nasıl: iki kişinin kaydı değişir, biri unutulur; izin bütün kaldığına, yalnız onun değerlerinin gittiğine
/// ve duran kişisel değerle oynanınca bunun bulunduğuna bakılır.\
/// Why: if the information of an erased person stays in the record the data is not erased; if rows are
/// deleted from the record it breaks. How: the records of two persons change and one is forgotten; the
/// record must stay whole, only the values of that person must be gone, and tampering with a personal value
/// that is left must be found.
async fn a_forgotten_person_leaves_only_a_number(db: &TestDatabase) {
    let trail = Trail::new();
    let (one, two) = (Id::new(), Id::new());
    let mut work = trail.begin::<Db>(db, &ada()).await.expect("iş açılır");
    for (id, phone) in [(one, "0530 111"), (two, "0530 222")] {
        let add = MEMBERS.insert().set(&M_ID, id).set(&CITY, "Ankara");
        let add = add.set(&PHONE, phone.to_owned());
        work.run(&add).await.expect("eklenir");
    }
    let call = Event::new("called").person(one);
    work.note(
        call.with_personal("number", "0530 111")
            .with("minutes", "3"),
    );
    work.commit().await.expect("yazılır");
    let Checked::Whole(mark) = trail.check::<Db>(db, None).await.expect("okunur") else {
        panic!("iz bütün olmalı");
    };
    let values = async || {
        let entries = all::<Db>(&trail, db).await.into_iter().rev().take(4);
        let fields = entries.flat_map(|entry| entry.fields);
        fields.filter_map(|field| field.after).collect::<Vec<_>>()
    };
    assert_eq!(
        values()
            .await
            .iter()
            .filter(|one| one.contains("0530"))
            .count(),
        3
    );

    let mut work = trail.begin::<Db>(db, &ada()).await.expect("iş açılır");
    let clear = MEMBERS.update(M_ID.is(one)).set(&PHONE, None);
    work.run(&clear).await.expect("değişir");
    assert_eq!(work.forget(one).await.expect("unutulur"), 2);
    work.commit().await.expect("yazılır");
    let left = values().await;
    assert!(!left.contains(&"0530 111".to_owned()), "{left:?}");
    assert!(left.contains(&"0530 222".to_owned()) && left.contains(&"3".to_owned()));
    let last = all::<Db>(&trail, db).await.pop().expect("iz var");
    assert_eq!((last.record, last.fields.len()), (one.to_string(), 1));
    assert!(last.fields[0].personal && last.fields[0].before.is_none());
    let kept = trail.check::<Db>(db, Some(&mark)).await.expect("okunur");
    assert!(matches!(kept, Checked::Whole(_)), "{kept:?}");

    let tamper = "UPDATE turevia_audit SET personal = '{}' WHERE personal IS NOT NULL";
    db.run_sql(&Sql::new(tamper)).await.expect("komut çalışır");
    let found = trail.check::<Db>(db, None).await.expect("okunur");
    assert!(matches!(found, Checked::Broken(Broken::Changed(_))));
}

/// Neden: destek veren kişinin kuruma baktığı o kurumun izinde görünmelidir. Nasıl: kurum destek için
/// açılır ve izine bakılır; öteki kurumun izi değişmemelidir.\
/// Why: that a support person looked at a tenant must be seen in the record of that tenant. How: a tenant
/// is opened for support and its record is looked at; the record of the other tenant must not change.
async fn support_is_recorded(tenants: &Tenants, north: &TenantDb, south: &TenantDb) {
    let trail = Trail::new().without_values();
    let (before, other) = (
        all(&trail, north).await.len(),
        all(&trail, south).await.len(),
    );
    let support = Across::Support {
        tenant: north.tenant().id(),
        who: "person-3",
        reason: "talep 41",
    };
    trail
        .watch(tenants.clone())
        .open(support)
        .await
        .expect("açılır");
    let found = all(&trail, north).await;
    assert_eq!(found.len(), before + 1);
    let last = found.last().expect("iz vardır");
    assert_eq!(
        (last.action.as_str(), &last.who),
        ("support_opened", &Who::support("person-3"))
    );
    assert_eq!(told(&last.fields[0]), ("reason", None, Some("talep 41")));
    assert_eq!(all(&trail, south).await.len(), other);
}

/// Neden: gece yarısına yakın iş, dünya saatine bakılırsa yanlış günde listelenir; süzgeç de yanlış kaydı
/// gösterir. Nasıl: Türkiye saatiyle 3 Ocak 00.30'da yapılan iş, ekranın gönderdiği gün ve kişi süzgeciyle
/// aranır, adlar yazılır ve akıştaki yazılara bakılır.\
/// Why: work done near midnight is listed on the wrong day if world time is used, and the filter shows the
/// wrong record. How: work done at 00:30 on 3 January in the time of Türkiye is looked for with the day and
/// person filters the screen sends, the names are written and the texts of the timeline are looked at.
async fn the_list_follows_the_clock_of_the_region(db: &Db) {
    let night = "2027-01-02T21:30".parse::<turevia_locale::DateTime>();
    let clock = Clock::stopped(Stamp::from(night.expect("an")));
    let trail = Trail::new().with_clock(clock);
    let id = Id::new();
    let mut work = trail
        .begin(db, &Who::support("umut-9"))
        .await
        .expect("iş açılır");
    let add = PEOPLE
        .insert()
        .set(&ID, id)
        .set(&NAME, "Lina")
        .set(&VISITS, 1);
    work.run(&add).await.expect("eklenir");
    let change = PEOPLE
        .update(ID.is(id))
        .set(&LIMIT, 700)
        .set(&IBAN, "TR".to_owned());
    work.run(&change).await.expect("değişir");
    work.commit().await.expect("yazılır");

    let zone = Zone::fixed(180);
    let list = Listing::new(History::table(), trail.entries(), LISTED).zone(zone);
    let day = |text: &str| Some(text.parse().expect("gün"));
    let mut table = History::table();
    table.set_filter("who", Filter::OneOf(vec!["umut-9".to_owned()]));
    for (first, count) in [("2027-01-03", 2), ("2027-01-04", 0)] {
        table.set_filter("at", Filter::Days(day(first), day("2027-01-04")));
        let query = table.query();
        let found = list.answer(db, &query, |row| Entry::from(row).row(zone));
        assert_eq!(found.await.expect("okunur").rows.len(), count, "{first}");
    }

    let id = id.to_string();
    let table = History::of_record("people", &id);
    let query = table.query();
    let found = list.answer(db, &query, |row| Entry::from(row).row(zone));
    let mut rows = found.await.expect("okunur").rows;
    assert_eq!(people_in(&rows).len(), 1);
    assert!(records_in(&rows, "people").contains(id.as_str()));
    name_rows(&mut rows, |told| match told {
        Told::Support("umut-9") => Some("Umut".to_owned()),
        Told::Record {
            subject: "people", ..
        } => Some("Lina".to_owned()),
        _ => None,
    });
    let history = History::new(|told, _| match told {
        Told::Subject("people") => Some("Kişiler".to_owned()),
        Told::Field { name: "iban", .. } => Some("IBAN".to_owned()),
        _ => None,
    });
    let moments = history.moments(&rows, &Locale::TURKISH);
    let [changed, added] = moments.as_slice() else {
        panic!("iki kayıt beklenir: {moments:?}");
    };
    assert_eq!(changed.at.to_string(), "2027-01-03T00:30");
    assert_eq!(
        changed.person.as_ref().map(|one| one.name.as_str()),
        Some("Umut (destek)")
    );
    assert_eq!(
        changed.record,
        Some((format!("people/{id}"), "Lina".to_owned()))
    );
    assert_eq!(added.title, "Kişiler bölümünde kayıt ekledi");
    let told: Vec<_> = changed
        .changes
        .iter()
        .map(|one| [one.label.as_str(), &one.before, &one.after])
        .collect();
    assert!(told.contains(&["credit_limit", "Boş", "7.00"]), "{told:?}");
    assert!(told.contains(&["IBAN", "", "Gizli"]), "{told:?}");
    let options = history.options("record", &table, &rows, &Locale::TURKISH);
    assert_eq!(options, [(id, "Lina".to_owned())]);
}

async fn suite(db: TestDatabase) {
    schema().upgrade(&db).await.expect("iz tabloları kurulur");
    let tenants = Tenants::shared(&db);
    for schema in [Schema::new("notes", &[&NOTES]), tenant_schema()] {
        for one in tenants.upgrade(&schema).await.expect("kurumlar gezilir") {
            one.done.expect("tablolar kurulur");
        }
    }
    let mut open = Vec::new();
    for name in ["kuzey", "guney"] {
        tenants.add(name, name).await.expect("eklenir");
        open.push(tenants.open(Across::Address(name)).await.expect("açılır"));
    }
    changes_are_written_by_themselves(&db).await;
    without_a_record_there_is_no_change(&db).await;
    let time = Duration::from_secs(60);
    let all = numbers_leave_no_gaps(&open[0], &open[1]);
    tokio::time::timeout(time, all)
        .await
        .expect("işler birbirini kilitlemez");
    support_is_recorded(&tenants, &open[0], &open[1]).await;
    the_list_follows_the_clock_of_the_region(&db).await;
    a_forgotten_person_leaves_only_a_number(&db).await;
    tampering_is_found(&db).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn sqlite() {
    suite(TestDatabase::memory(&shop()).await).await;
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
    suite(TestDatabase::server(&address, &shop()).await).await;
}
