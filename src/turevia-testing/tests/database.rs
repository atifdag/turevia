//! Geçici veritabanının sunucuda açılıp silinmesi.\
//! Making the temporary database on a server and deleting it.
#![cfg(all(feature = "postgres", feature = "sqlserver"))]

use turevia_db::{Address, Column, Id, Options, Schema, Sql, Table};
use turevia_testing::TestDatabase;

const ID: Column<Id> = Column::new("id");
const COUNT: Column<i64> = Column::new("count");
const CUSTOMERS: Table = Table::new("customers", &[&ID]);

/// Neden: silinmeyen geçici veritabanları sunucuyu doldurur; sınama yarıda kalsa da silinmelidir.
/// Nasıl: iki sunucuda açılır, içine yazılır, duran bir görevde bırakılır; ardından bu adla başlayan
/// veritabanı kalmadığına bakılır.\
/// Why: temporary databases that are not deleted fill the server; they must be deleted even if the test
/// stops halfway. How: one is made on two servers, written to and let go in a task that stops; then no
/// database whose name starts this way may be left.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "TUREVIA_TEST_POSTGRES ve TUREVIA_TEST_SQLSERVER ister"]
async fn nothing_is_left_on_the_server() {
    let read = |name| std::env::var(name).expect("sunucunun adresi verilmeli");
    for text in [
        read("TUREVIA_TEST_POSTGRES"),
        read("TUREVIA_TEST_SQLSERVER"),
    ] {
        let address = text.clone();
        let stopped = tokio::spawn(async move {
            let db = TestDatabase::server(&address, &Schema::new("shop", &[&CUSTOMERS])).await;
            db.run(&CUSTOMERS.insert().set(&ID, Id::new()))
                .await
                .expect("yazılır");
            panic!("sınama yarıda kalır");
        });
        assert!(stopped.await.is_err());
        let server = Address::parse(&text, 0).expect("adres okunur");
        let (db, command) = if text.starts_with("postgres") {
            (
                turevia_postgres::open(&server, Options::default()),
                "SELECT COUNT(*) FROM pg_database WHERE datname LIKE 'turevia_test_%'",
            )
        } else {
            (
                turevia_sqlserver::open(&server, Options::default()),
                "SELECT COUNT(*) FROM sys.databases WHERE name LIKE 'turevia_test_%'",
            )
        };
        let left = Sql::new(command).gives(&[&COUNT]);
        let rows = db.expect("açılır").read_sql(&left).await.expect("sayılır");
        assert_eq!(rows[0].get(&COUNT), 0);
    }
}
