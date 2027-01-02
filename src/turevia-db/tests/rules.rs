//! Veritabanı istemeyen kuralların sınaması.\
//! Tests of the rules that need no database.

use std::panic::{AssertUnwindSafe, catch_unwind};

use turevia_db::{Address, Column, Fixed, Id, Index, Schema, Stamp, Table};

/// Neden: adres elle yazılır; yanlış okunursa uygulama başka sunucuya bağlanır veya parolayı günlüğe
/// yazar. Nasıl: geçerli ve bozuk adresler okunur, yazımında parola aranır.\
/// Why: an address is typed by hand; if it is read wrong the app connects to another server or writes
/// the password to the log. How: valid and broken addresses are read and the password is looked for in
/// the way one is written.
#[test]
fn addresses_are_read_and_hide_the_password() {
    let read = |text| Address::parse(text, 5432);
    let near = read("postgres://ada:s%2Fr:1@[::1]:6000/shop").expect("geçerli");
    assert_eq!((near.host.as_str(), near.port), ("::1", 6000));
    assert_eq!(
        (near.user.as_str(), near.password.as_str()),
        ("ada", "s/r:1")
    );
    assert!(!near.encrypted);
    assert_eq!(format!("{near:?}"), "ada:***@::1:6000/shop");
    let far = read("postgres://ada:x@db.example.com/shop?ca=%2Fetc%2Froot.pem").expect("geçerli");
    assert!(far.encrypted);
    assert_eq!(far.certificate, Some("/etc/root.pem".into()));
    let bare = read("postgres://ada:x@db.example.com/shop?tls=off").expect("geçerli");
    assert!(!bare.encrypted);
    for wrong in [
        "",
        "ada:x@db/shop",
        "postgres://db/shop",
        "postgres://ada:x@db",
        "postgres://ada:x@/shop",
        "postgres://ada:x@db:99999/shop",
        "postgres://ada:x@db/shop?tls=maybe",
        "postgres://ada:%zz@db/shop",
    ] {
        assert!(read(wrong).is_err(), "{wrong}");
    }
}

/// Neden: kayıt numarası sıralı değilse büyük tabloda yeni kayıt eklemek yavaşlar. Nasıl: art arda
/// üretilen numaraların arttığına ve yazıdan geri okunduğuna bakılır.\
/// Why: if record numbers are not in order, adding a record to a large table slows down. How: numbers
/// made one after another must go up and be read back from text.
#[test]
fn record_numbers_go_up() {
    let ids: Vec<Id> = (0..10_000).map(|_| Id::new()).collect();
    assert!(ids.is_sorted_by(|one, next| one < next));
    assert_eq!(ids[0].to_string().parse(), Ok(ids[0]));
    assert!("0190".parse::<Id>().is_err());
}

/// Neden: tablodaki an ekranda gün ve saat olarak gösterilir. Nasıl: bilinen anlar çevrilir.\
/// Why: a moment in a table is shown as a day and a time on the screen. How: known moments are turned.
#[test]
fn moments_become_days() {
    let text = |stamp: i64| Stamp(stamp).date_time().map(|moment| moment.to_string());
    assert_eq!(text(0).as_deref(), Some("1970-01-01T00:00"));
    assert_eq!(text(-1).as_deref(), Some("1969-12-31T23:59"));
    assert_eq!(text(i64::MAX), None);
}

const ID: Column<Id> = Column::new("id");
const LATE: Column<String> = Column::text("late", 10).since(2);
const LONG: Column<String> = Column::text("long", 401);
const TWICE: Column<Id> = Column::new("id");
const READY: Column<String> = Column::text("ready", 10).default(Fixed::Text("")).since(2);

/// Neden: tanımdaki çelişki müşteride değil, geliştiricinin ilk çalıştırmasında görülmelidir. Nasıl:
/// her çelişkili tanımın durdurulduğuna, doğru olanın geçtiğine bakılır.\
/// Why: a contradiction in a definition must be seen the first time the developer runs the app, not at
/// a customer. How: every contradicting definition must be stopped and the right one must pass.
#[test]
fn wrong_definitions_are_stopped() {
    const MISSING: Table = Table::new("a", &[&ID]).indexes(&[Index::on(&["name"])]);
    const UNREADY: Table = Table::new("a", &[&ID, &LATE]);
    const TOO_LONG: Table = Table::new("a", &[&ID, &LONG]).indexes(&[Index::on(&["long"])]);
    const DOUBLE: Table = Table::new("a", &[&ID, &TWICE]);
    for table in [MISSING, UNREADY, TOO_LONG, DOUBLE] {
        let made = catch_unwind(AssertUnwindSafe(|| Schema::new("shop", &[&table])));
        assert!(made.is_err(), "{table:?}");
    }
    const RIGHT: Table = Table::new("a", &[&ID, &READY]);
    assert_eq!(Schema::new("shop", &[&RIGHT]).version(), 2);
}
