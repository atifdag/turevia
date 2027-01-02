//! Ortak sınama takımının SQL Server'da koşulması. Sunucunun adresi `TUREVIA_TEST_SQLSERVER` ortam
//! değişkeninden okunur.\
//! The shared tests run on SQL Server. The address of the server is read from the environment variable
//! `TUREVIA_TEST_SQLSERVER`.

use turevia_db::{Address, Id, Options, Sql, suite};

/// Neden: kurallar veritabanına göre değişmemelidir. Nasıl: takım, sunucuda bu sınama için açılan boş
/// bir veritabanında koşulur; veritabanı sonunda silinir.\
/// Why: the rules must not change with the database. How: the tests run in an empty database made on
/// the server for this test, which is deleted at the end.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "TUREVIA_TEST_SQLSERVER ister"]
async fn common_rules_hold() {
    let text = std::env::var("TUREVIA_TEST_SQLSERVER").expect("TUREVIA_TEST_SQLSERVER verilmeli");
    let server = Address::parse(&text, turevia_sqlserver::PORT).expect("adres okunur");
    let admin =
        turevia_sqlserver::open(&server, Options::default().connections(1)).expect("açılır");
    let name = format!("turevia_test_{}", Id::new().to_string().replace('-', ""));
    let make: &'static str = format!("CREATE DATABASE {name}").leak();
    admin
        .run_sql(&Sql::new(make))
        .await
        .expect("boş veritabanı açılır");

    let own = Address {
        name: name.clone(),
        ..server
    };
    let db = turevia_sqlserver::open(&own, Options::default()).expect("açılır");
    // Sınama dursa bile veritabanı silinsin diye ayrı görevde koşulur.
    // It runs in a task of its own so that the database is deleted even if the test stops.
    let done = tokio::spawn(async move { suite::all(&db).await }).await;
    let end = format!(
        "ALTER DATABASE {name} SET SINGLE_USER WITH ROLLBACK IMMEDIATE; DROP DATABASE {name}"
    );
    let end: &'static str = end.leak();
    admin
        .run_sql(&Sql::new(end))
        .await
        .expect("veritabanı silinir");
    done.expect("ortak kurallar tutar");
}
