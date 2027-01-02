//! Ayarların sınaması; aynı takım üç veritabanında koşulur.\
//! Tests of the settings; the same tests run on three databases.
#![cfg(feature = "database")]

use turevia_audit::{Entry, Trail, Who};
use turevia_db::{Across, Db, Keyring, Result, Schema, Sql, TenantDb, Tenants};
use turevia_form::{Submit, Value};
use turevia_locale::Locale;
use turevia_settings::{
    AnySetting, Changes, Secret, Setting, Settings, Source, schema, tenant_schema,
};
use turevia_testing::TestDatabase;
use turevia_validation::{Code, Kind};

const DUE_DAYS: Setting<i64> = Setting::number("invoice.due_days", 30).range(1, 365);
const RATE: Setting<i64> = Setting::decimal("invoice.rate", 2, 1850).range(0, 10_000);
const CURRENCY: Setting<String> =
    Setting::choice("invoice.currency", &["TRY", "EUR", "USD"], "TRY");
const REMIND: Setting<bool> = Setting::flag("mail.remind", true);
const SIGNATURE: Setting<String> = Setting::text("mail.signature", "", 20);
const SERVER: Setting<String> = Setting::text("mail.server", "localhost", 60).system();
const PASSWORD: Setting<Secret> = Setting::secret("mail.password", 30);
const SECRETS: &[&dyn AnySetting] = &[&PASSWORD];
const UNKNOWN: Setting<bool> = Setting::flag("unknown", false);
const INVOICE: &[&dyn AnySetting] = &[&DUE_DAYS, &RATE, &CURRENCY];
const MAIL: &[&dyn AnySetting] = &[&REMIND, &SIGNATURE, &SERVER];

struct Place {
    settings: Settings,
    db: Db,
    north: TenantDb,
    south: TenantDb,
}

impl Place {
    async fn system(&self, changes: Changes) -> Result<()> {
        let who = Who::user("yonetici-1");
        let settings = &self.settings;
        settings
            .change_system(&self.db, &Trail::new(), &who, &changes)
            .await
    }

    async fn north(&self, changes: Changes) -> Result<()> {
        let (trail, who) = (Trail::new(), Who::user("user-7"));
        let settings = &self.settings;
        settings
            .change_tenant(&self.db, &self.north, &trail, &who, &changes)
            .await
    }

    async fn entries(&self) -> Vec<Entry> {
        let entries = self.north.read(&Trail::new().entries()).await;
        entries
            .expect("iz okunur")
            .iter()
            .map(Entry::from)
            .collect()
    }
}

fn named(done: Result<()>) -> String {
    let error = done.expect_err("hata beklenir");
    assert_eq!(error.kind(), Kind::InvalidInput);
    error.column_name().unwrap_or_default().to_owned()
}

/// Neden: bir kurumun değeri ötekini etkilerse veya sistemin sınırı aşılırsa kurum, izin verilmeyen bir
/// kuralla çalışır. Nasıl: sistem değer ve sınır verir, kurum kendi değerini yazar; her adımda iki kurumun
/// gördüğü değere bakılır.\
/// Why: if the value of one tenant affects the other or the limit of the system is passed, a tenant works
/// with a rule that is not allowed. How: the system gives values and limits and a tenant writes its own
/// value; the values the two tenants see are looked at in every step.
async fn values_come_from_three_layers(place: &Place) {
    let Place {
        settings,
        db,
        north,
        south,
    } = place;
    let seen = async |tenant: &TenantDb| settings.tenant(db, tenant).await.expect("okunur");
    let now = seen(north).await;
    assert_eq!(
        (now.get(&DUE_DAYS), now.source(&DUE_DAYS)),
        (30, Source::Default)
    );

    place
        .system(Changes::new().set(&DUE_DAYS, 45).limit(&DUE_DAYS, 10, 60))
        .await
        .expect("yazılır");
    place
        .north(Changes::new().set(&DUE_DAYS, 60).set(&RATE, 2000))
        .await
        .expect("yazılır");
    let (one, other) = (seen(north).await, seen(south).await);
    assert_eq!(
        (one.get(&DUE_DAYS), one.source(&DUE_DAYS)),
        (60, Source::Tenant)
    );
    assert_eq!(
        (other.get(&DUE_DAYS), other.source(&DUE_DAYS)),
        (45, Source::System)
    );
    assert_eq!((one.get(&RATE), other.get(&RATE)), (2000, 1850));

    // Sistemin ve kodun sınırının dışı yazılmaz; biri yazılamazsa ötekiler de yazılmaz.
    // What is outside the limits of the system and the code is not written; if one cannot be written the
    // others are not either.
    let wide = Changes::new().set(&RATE, 1).set(&DUE_DAYS, 61);
    assert_eq!(named(place.north(wide).await), "invoice.due_days");
    assert_eq!(seen(north).await.get(&RATE), 2000);
    assert_eq!(
        named(place.system(Changes::new().set(&DUE_DAYS, 400)).await),
        "invoice.due_days"
    );
    let outside = Changes::new().limit(&DUE_DAYS, 50, 60);
    assert_eq!(named(place.system(outside).await), "invoice.due_days");
    let long = Changes::new().set(&SIGNATURE, "ğ".repeat(21));
    assert_eq!(named(place.north(long).await), "mail.signature");

    // Sınır daralınca dışında kalan eski değer uygulanmaz; genişleyince geri gelir.
    // When the limit narrows an old value left outside is not used; when it widens the value comes back.
    place
        .system(Changes::new().limit(&DUE_DAYS, 10, 50))
        .await
        .expect("yazılır");
    let now = seen(north).await;
    assert_eq!(
        (now.get(&DUE_DAYS), now.source(&DUE_DAYS)),
        (45, Source::System)
    );
    place
        .system(Changes::new().free(&DUE_DAYS))
        .await
        .expect("yazılır");
    assert_eq!(seen(north).await.get(&DUE_DAYS), 60);

    // Kapalı ayarı ve yalnız sistemin olan ayarı kurum değiştiremez.
    // A tenant cannot change a closed setting or one that belongs only to the system.
    place
        .system(
            Changes::new()
                .fix(&DUE_DAYS)
                .only(&CURRENCY, &["TRY", "EUR"]),
        )
        .await
        .expect("yazılır");
    assert_eq!(seen(north).await.get(&DUE_DAYS), 45);
    for closed in [
        Changes::new().set(&DUE_DAYS, 20),
        Changes::new().set(&SERVER, "kotu.example"),
        Changes::new().set(&CURRENCY, "USD"),
        Changes::new().limit(&RATE, 0, 1),
    ] {
        named(place.north(closed).await);
    }
    assert_eq!(seen(north).await.options(&CURRENCY), ["TRY", "EUR"]);
    let unknown = place.north(Changes::new().set(&UNKNOWN, true)).await;
    assert_eq!(unknown.expect_err("tanımsız").kind(), Kind::Unexpected);

    place
        .north(Changes::new().reset(&RATE))
        .await
        .expect("yazılır");
    assert_eq!(seen(north).await.source(&RATE), Source::Default);
    assert_eq!(
        settings.system(db).await.expect("okunur").get(&SERVER),
        "localhost"
    );

    // Elle bozulan sınır gevşemez, ayarı kapatır.
    // A limit broken by hand does not become loose; it closes the setting.
    let text = "UPDATE turevia_settings SET limits = 'bozuk' WHERE name = 'invoice.currency'";
    db.run_sql(&Sql::new(text)).await.expect("çalışır");
    assert_eq!(
        named(place.north(Changes::new().set(&CURRENCY, "EUR")).await),
        "invoice.currency"
    );
}

/// Neden: kimin hangi ayarı değiştirdiği sorulduğunda yanıt izde bulunmalıdır. Nasıl: kurumun izinde ayarın
/// adına, eski ve yeni değerine bakılır; reddedilen değişikliğin izi olmamalıdır.\
/// Why: when it is asked who changed which setting, the answer must be in the record of changes. How: the
/// name, the old and the new value of the setting are looked at in the record of the tenant; a refused
/// change must leave no entry.
async fn every_change_is_recorded(place: &Place) {
    place
        .north(Changes::new().set(&RATE, 1250))
        .await
        .expect("yazılır");
    place
        .north(Changes::new().set(&RATE, 1500))
        .await
        .expect("yazılır");
    let before = place.entries().await;
    let last = &before[0];
    assert_eq!(
        (last.action.as_str(), last.record.as_str()),
        ("changed", "invoice.rate")
    );
    assert_eq!(last.who, Who::user("user-7"));
    let field = &last.fields[0];
    assert_eq!(
        (field.before.as_deref(), field.after.as_deref()),
        (Some("12.50"), Some("15.00"))
    );
    named(place.north(Changes::new().set(&RATE, 10_001)).await);
    assert_eq!(place.entries().await.len(), before.len());
}

/// Neden: form tanımdan çıkmazsa ekran sunucunun reddedeceği değeri kabul eder. Nasıl: değerler ekrana
/// gönderilir gibi yazılıp okunur, formu doldurulur; sınıra, kapalı ayara ve yalnız değişenin yazıldığına
/// bakılır.\
/// Why: if the form does not come from the definitions the screen accepts a value the server will refuse.
/// How: the values are written and read as if they were sent to the screen and the form is filled; the limit,
/// the closed setting and that only the changed one is written are looked at.
async fn the_form_comes_from_the_definitions(place: &Place) {
    let limits = Changes::new()
        .fix(&DUE_DAYS)
        .limit(&RATE, 1000, 3000)
        .free(&CURRENCY);
    place.system(limits).await.expect("yazılır");
    let now = place
        .settings
        .tenant(&place.db, &place.north)
        .await
        .expect("okunur");
    let now = place.settings.current(&now.write()).expect("ekran okur");
    assert_eq!((now.get(&RATE), now.source(&RATE)), (1500, Source::Tenant));

    let mut form = now.form(Locale::TURKISH);
    let names: Vec<_> = form.fields().map(|field| field.name()).collect();
    assert_eq!(
        names,
        [
            "invoice.rate",
            "invoice.currency",
            "mail.remind",
            "mail.signature"
        ]
    );
    assert_eq!(form.text("invoice.rate"), "15,00");
    assert!(form.is_on("mail.remind"));
    form.write("invoice.rate", "30,01");
    form.leave("invoice.rate");
    assert_eq!(
        form.error("invoice.rate").map(|error| error.code),
        Some(Code::TooLarge)
    );
    form.write("invoice.rate", "30");
    form.tick("mail.remind", false);
    let Submit::Ready(values) = form.submit() else {
        panic!("form gönderilmeli");
    };
    let changes = now.changes(&values);
    assert_eq!(changes, Changes::new().set(&RATE, 3000).set(&REMIND, false));
    place.north(changes).await.expect("yazılır");
    let now = place
        .settings
        .tenant(&place.db, &place.north)
        .await
        .expect("okunur");
    assert_eq!((now.get(&RATE), now.get(&REMIND)), (3000, false));
    assert_eq!(now.source(&CURRENCY), Source::Default);
    assert!(matches!(
        now.form(Locale::TURKISH).value("invoice.rate"),
        Some(Value::Number(3000))
    ));
    assert!(place.settings.current("{}").is_none());
}

/// Neden: bir parola ekranda, günlükte, izde veya veritabanında açık görünürse gizli değildir; kuruma sızan
/// sistem parolası da bir açıktır. Nasıl: sistemin ve kurumun parolası yazılır, silinir ve boş bırakılır;
/// geçerli değere, ekrana giden yazıya, ize ve tablodaki baytlara bakılır.\
/// Why: a password that shows on the screen, in the log, in the record or in the database is not secret. How:
/// the password of the system and of a tenant is written, deleted and left empty; the value in use, the text
/// that goes to the screen, the record and the bytes in the table are looked at.
async fn secrets_are_written_but_never_shown(place: &Place) {
    let settings = Settings::new(INVOICE).and(MAIL).and(SECRETS);
    let (trail, who) = (Trail::new(), Who::user("yonetici-1"));
    let system = async |changes: Changes| {
        settings
            .change_system(&place.db, &trail, &who, &changes)
            .await
    };
    let used = async || {
        let found = settings.tenant_secret(&place.db, &place.north, &PASSWORD);
        found
            .await
            .expect("okunur")
            .map(|one| one.reveal().to_owned())
    };
    assert_eq!(used().await, None);
    let change = Changes::new().secret(&PASSWORD, "sistem-gizlisi ");
    assert!(!format!("{change:?}").contains("gizlisi"));
    system(change).await.expect("yazılır");
    assert_eq!(used().await.as_deref(), Some("sistem-gizlisi "));
    let long = system(Changes::new().secret(&PASSWORD, "x".repeat(31))).await;
    assert_eq!(named(long), "mail.password");

    let now = settings
        .tenant(&place.db, &place.north)
        .await
        .expect("okunur");
    assert_eq!(now.source(&PASSWORD), Source::System);
    let mut form = now.form(Locale::TURKISH);
    assert_eq!(form.value("mail.password"), None);
    let Submit::Ready(values) = form.submit() else {
        panic!("form gönderilmeli");
    };
    assert!(now.changes(&values).is_empty());
    let mut form = now.form(Locale::TURKISH);
    form.set("mail.password", Value::Text("kurum-gizlisi".to_owned()));
    let Submit::Ready(values) = form.submit() else {
        panic!("form gönderilmeli");
    };
    let change = now.changes(&values);
    let next = now.change(&change).expect("uyar");
    assert_eq!(next.source(&PASSWORD), Source::Tenant);
    for text in [next.write(), format!("{next:?}"), format!("{change:?}")] {
        assert!(!text.contains("gizlisi"), "{text}");
    }
    for value in ["kurum-gizlisi", "kurum-gizlisi-2"] {
        let change = Changes::new().secret(&PASSWORD, value);
        let change = settings.change_tenant(&place.db, &place.north, &trail, &who, &change);
        change.await.expect("yazılır");
        assert_eq!(used().await.as_deref(), Some(value));
    }
    for entry in place.entries().await.iter().take(2) {
        assert_eq!(entry.record, "mail.password");
        assert!(
            entry
                .fields
                .iter()
                .all(|one| one.secret && one.after.is_none())
        );
    }
    const RAW: turevia_db::Column<Vec<u8>> = turevia_db::Column::new("secret");
    let all = Sql::new("SELECT secret FROM turevia_tenant_settings WHERE secret IS NOT NULL");
    let all = place
        .db
        .read_sql(&all.gives(&[&RAW]))
        .await
        .expect("okunur");
    assert!(!String::from_utf8_lossy(&all[0].get(&RAW)).contains("gizlisi"));

    // Kurumun değeri silinince sistemin değeri, sınır kapanınca da yalnız o geçer.
    // When the value of the tenant is deleted that of the system is used; when it is closed only that one.
    let back = settings.reset("mail.password").expect("bilinir");
    let back = settings.change_tenant(&place.db, &place.north, &trail, &who, &back);
    back.await.expect("yazılır");
    assert_eq!(used().await.as_deref(), Some("sistem-gizlisi "));
    system(Changes::new().fix(&PASSWORD))
        .await
        .expect("yazılır");
    assert_eq!(used().await.as_deref(), Some("sistem-gizlisi "));
    let own = Changes::new().secret(&PASSWORD, "x");
    let own = settings.change_tenant(&place.db, &place.north, &trail, &who, &own);
    assert_eq!(named(own.await), "mail.password");
    system(Changes::new().reset(&PASSWORD))
        .await
        .expect("yazılır");
    assert_eq!(used().await, None);
}

async fn suite(db: TestDatabase) {
    for schema in [turevia_audit::schema(), schema()] {
        schema.upgrade(&db).await.expect("tablolar kurulur");
    }
    let sealed = db.clone().with_keys(Keyring::new([3; 32], &[]));
    let tenants = Tenants::shared(&sealed);
    for schema in [turevia_audit::tenant_schema(), tenant_schema()] {
        for one in tenants.upgrade(&schema).await.expect("kurumlar gezilir") {
            one.done.expect("tablolar kurulur");
        }
    }
    let mut open = Vec::new();
    for name in ["guney", "kuzey"] {
        tenants.add(name, name).await.expect("eklenir");
        open.push(tenants.open(Across::Address(name)).await.expect("açılır"));
    }
    let place = Place {
        settings: Settings::new(INVOICE).and(MAIL),
        db: sealed,
        north: open.pop().expect("kuzey"),
        south: open.pop().expect("guney"),
    };
    values_come_from_three_layers(&place).await;
    every_change_is_recorded(&place).await;
    the_form_comes_from_the_definitions(&place).await;
    secrets_are_written_but_never_shown(&place).await;
}

fn empty() -> Schema {
    Schema::new("shop", &[])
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
