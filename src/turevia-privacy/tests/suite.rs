//! Kişisel verinin sınaması; aynı takım üç veritabanında koşulur.\
//! Tests of personal data; the same tests run on three databases.

use std::time::Duration;

use turevia_audit::{Checked, Entry, Trail, Who};
use turevia_db::{
    Across, Column, Id, Index, Keyring, Schema, Stamp, TenantDb, TenantTable, Tenants,
};
use turevia_privacy::{Consent, Consents, People, tenant_schema};
use turevia_testing::{TestDatabase, clock};

const ID: Column<Id> = Column::new("id").person();
const NAME: Column<String> = Column::text("name", 120).personal();
const CARD: Column<String> = Column::text("card_no", 40)
    .personal()
    .sealed()
    .matched()
    .unique();
const EMAIL: Column<String> = Column::text("email", 120).personal();
const BORN: Column<Option<turevia_locale::Date>> = Column::new("born").personal();
const CITY: Column<String> = Column::text("city", 60);
const CUSTOMERS: TenantTable =
    TenantTable::new("customers", &[&ID, &NAME, &CARD, &EMAIL, &BORN, &CITY])
        .indexes(&[Index::unique(&["email"])]);

const NUMBER: Column<Id> = Column::new("id");
const OWNER: Column<Id> = Column::new("customer").links_tenant(&CUSTOMERS).person();
const STREET: Column<String> = Column::text("street", 200).personal();
const ADDRESSES: TenantTable = TenantTable::new("addresses", &[&NUMBER, &OWNER, &STREET]);

const NOTE: Column<Option<String>> = Column::text("note", 200).personal();
const TOTAL: Column<i64> = Column::decimal("total", 2);
const ORDERS: TenantTable = TenantTable::new("orders", &[&NUMBER, &OWNER, &NOTE, &TOTAL]);

const PRICE: Column<i64> = Column::decimal("price", 2);
const PRODUCTS: TenantTable = TenantTable::new("products", &[&NUMBER, &PRICE]);

fn shop() -> Schema {
    Schema::new("shop", &[&CUSTOMERS, &ADDRESSES, &ORDERS, &PRODUCTS])
}

fn who() -> Who {
    Who::user("user-7")
}

/// Bir müşteriyi, adresini ve siparişini izi tutularak ekler.\
/// Adds a customer with an address and an order, recorded.
async fn add(db: &TenantDb, name: &str) -> Id {
    let id = Id::new();
    let mut work = Trail::new().begin(db, &who()).await.expect("iş açılır");
    let customer = CUSTOMERS
        .insert()
        .set(&ID, id)
        .set(&NAME, format!("{name} gizli-ad"))
        .set(&CARD, format!("{name} gizli-kart"))
        .set(&EMAIL, format!("{name}@gizli-posta"))
        .set(&BORN, turevia_locale::Date::new(1990, 2, 28))
        .set(&CITY, "Ankara");
    let address = ADDRESSES
        .insert()
        .set(&NUMBER, Id::new())
        .set(&OWNER, id)
        .set(&STREET, format!("{name} gizli-sokak"));
    let order = ORDERS
        .insert()
        .set(&NUMBER, Id::new())
        .set(&OWNER, id)
        .set(&NOTE, format!("{name} gizli-not"))
        .set(&TOTAL, 1250);
    for write in [customer, address, order] {
        work.run(&write).await.expect("eklenir");
    }
    work.commit().await.expect("yazılır");
    id
}

/// Bütün tablolarda ve izde duran yazılar.\
/// The texts that stand in all tables and in the record of changes.
async fn everything(db: &TenantDb) -> String {
    let mut all = Vec::new();
    for table in [CUSTOMERS, ADDRESSES, ORDERS] {
        let rows = db.read(&table.select()).await.expect("okunur");
        all.extend(rows.iter().map(|row| format!("{row:?}")));
    }
    let entries = db.read(&Trail::new().entries()).await.expect("iz okunur");
    all.extend(entries.iter().map(|row| format!("{row:?}")));
    all.join("\n")
}

/// Neden: dışa verilen veride eksik, silinen veride fazla kalırsa kişinin hakkı yerine gelmez; iz bozulursa
/// öteki kayıtlar da kanıt olmaktan çıkar. Nasıl: iki müşterinin verisi yazılır, birininki dışa verilip
/// silinir; bütün tablolarda ve izde onun değerleri aranır, izin bütün kaldığına ve ötekinin durduğuna
/// bakılır.\
/// Why: if something is missing in the exported data or left after erasing, the right of the person is not
/// met; if the record breaks, the other entries stop being proof too. How: the data of two customers is
/// written and that of one is exported and erased; its values are looked for in all tables and in the record,
/// the record must stay whole and the other customer must stay.
async fn a_person_is_exported_and_erased(north: &TenantDb, south: &TenantDb) {
    let trail = Trail::new();
    let (ada, lina) = (add(north, "ada").await, add(north, "lina").await);
    let people = People::of(&shop()).deletes(&ADDRESSES);

    let export = people.export(north, ada).await.expect("dışa verilir");
    let names: Vec<_> = export.tables.iter().map(|table| table.name).collect();
    assert_eq!(names, ["customers", "addresses", "orders"]);
    let json = export.json();
    for text in [
        "gizli-ad",
        "gizli-kart",
        "gizli-posta",
        "gizli-sokak",
        "gizli-not",
        "1990-02-28",
    ] {
        assert!(json.contains(text), "{text}: {json}");
    }
    assert!(!json.contains("lina") && !json.contains("Ankara"));
    // Öteki kurum bu kişiyi göremez ve silemez.
    // The other tenant cannot see or erase this person.
    assert!(
        people
            .export(south, ada)
            .await
            .expect("okunur")
            .tables
            .is_empty()
    );
    let none = people
        .erase(south, &trail, &who(), ada)
        .await
        .expect("çalışır");
    assert_eq!(none.cleared + none.deleted + none.entries, 0);

    let Checked::Whole(mark) = trail.check(north, None).await.expect("okunur") else {
        panic!("iz bütün olmalı");
    };
    let done = people
        .erase(north, &trail, &who(), ada)
        .await
        .expect("silinir");
    assert_eq!((done.cleared, done.deleted, done.entries), (2, 1, 3));
    let left = everything(north).await;
    for text in ["ada gizli", "ada@gizli"] {
        assert!(!left.contains(text), "{text} kaldı");
    }
    assert!(left.contains("lina gizli-ad") && left.contains("lina@gizli-posta"));
    let count = async |table: TenantTable| north.count(&table.select()).await.expect("sayılır");
    assert_eq!((count(ADDRESSES).await, count(ORDERS).await), (1, 2));
    let order = ORDERS.select().filter(OWNER.is(ada));
    let order = north.one(&order).await.expect("sipariş durur");
    assert_eq!((order.get(&NOTE), order.get(&TOTAL)), (None, 1250));
    let whole = trail.check(north, Some(&mark)).await.expect("okunur");
    assert!(matches!(whole, Checked::Whole(_)), "{whole:?}");
    let entries = north.read(&trail.entries().first(1)).await.expect("okunur");
    let last = Entry::from(&entries[0]);
    assert_eq!(
        (last.action.as_str(), last.record),
        ("person_erased", ada.to_string())
    );

    // İkinci kez silinecek bir şey kalmaz; tek olan sütunlar ikinci kişide de çakışmaz.
    // Nothing is left to erase a second time; the unique columns do not clash for a second person either.
    let again = people
        .erase(north, &trail, &who(), ada)
        .await
        .expect("çalışır");
    assert_eq!(again.cleared + again.deleted + again.entries, 0);
    let other = people
        .erase(north, &trail, &who(), lina)
        .await
        .expect("silinir");
    assert_eq!((other.cleared, other.deleted), (2, 1));
    assert!(!everything(north).await.contains("gizli"));
}

/// Neden: rızanın kime, neye ve ne zaman verildiği bilinmezse rıza kanıtlanamaz; eski metne verilen rıza
/// yenisinde geçerli sayılırsa da haksız yere kullanılır. Nasıl: rıza verilir, geri alınır ve metnin sürümü
/// değişir; her adımda sorulacaklara ve geçmişe bakılır.\
/// Why: if it is not known who consented to what and when, consent cannot be proved; and if consent to an old
/// text counts for a new one it is used wrongly. How: consent is given, withdrawn and the version of the text
/// changes; what is to be asked and the history are looked at in every step.
async fn consent_follows_the_text(north: &TenantDb, south: &TenantDb) {
    const NEWS: Consent = Consent::new("newsletter", 1);
    const CALLS: Consent = Consent::new("calls", 3);
    const NEWER: Consent = Consent::new("newsletter", 2);
    let clock = clock();
    let consents = Consents::new(&[NEWS, CALLS]).with_clock(clock.clone());
    let ada = Id::new();
    let ask = async |consents: &Consents| consents.to_ask(north, ada).await.expect("okunur");
    assert_eq!(ask(&consents).await, [NEWS, CALLS]);
    consents
        .give(north, ada, NEWS, "user-7")
        .await
        .expect("yazılır");
    consents
        .refuse(north, ada, CALLS, "user-7")
        .await
        .expect("yazılır");
    assert!(ask(&consents).await.is_empty());
    let given = async |one| consents.is_given(north, ada, one).await.expect("okunur");
    assert!(given(NEWS).await && !given(CALLS).await);
    assert!(!consents.is_given(south, ada, NEWS).await.expect("okunur"));

    let changed = Consents::new(&[NEWER, CALLS]);
    assert_eq!(ask(&changed).await, [NEWER]);
    assert!(!given(NEWER).await);
    clock.advance(Duration::from_secs(60));
    consents
        .refuse(north, ada, NEWER, "clerk-2")
        .await
        .expect("yazılır");
    assert!(ask(&changed).await.is_empty());
    let history = consents.history(north, ada).await.expect("okunur");
    let last = &history[0];
    assert_eq!(
        (last.version, last.given, last.who.as_str()),
        (2, false, "clerk-2")
    );
    assert_eq!(history.len(), 3);
    assert!(history[1].at < last.at && history[1].at > Stamp(0));
}

async fn suite(db: TestDatabase) {
    let tenants = Tenants::shared(&db.clone().with_keys(Keyring::new([4; 32], &[])));
    for schema in [turevia_audit::tenant_schema(), tenant_schema(), shop()] {
        for one in tenants.upgrade(&schema).await.expect("kurumlar gezilir") {
            one.done.expect("tablolar kurulur");
        }
    }
    let mut open = Vec::new();
    for name in ["kuzey", "guney"] {
        tenants.add(name, name).await.expect("eklenir");
        open.push(tenants.open(Across::Address(name)).await.expect("açılır"));
    }
    a_person_is_exported_and_erased(&open[0], &open[1]).await;
    consent_follows_the_text(&open[0], &open[1]).await;
}

fn empty() -> Schema {
    Schema::new("empty", &[])
}

#[tokio::test(flavor = "multi_thread")]
async fn sqlite() {
    suite(TestDatabase::memory(&empty()).await).await;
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
    suite(TestDatabase::server(&address, &empty()).await).await;
}
