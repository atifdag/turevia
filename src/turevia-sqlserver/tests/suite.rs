//! Ortak sınama takımının SQL Server'da koşulması. Sunucunun adresi `TUREVIA_TEST_SQLSERVER` ortam
//! değişkeninden okunur.\
//! The shared tests run on SQL Server. The address of the server is read from the environment variable
//! `TUREVIA_TEST_SQLSERVER`.

use turevia_db::{Address, Id, Options, Sql, Tenants, suite};

/// Neden: kurallar veritabanına göre değişmemelidir. Nasıl: takım, sunucuda bu sınama için açılan boş
/// bir veritabanında, kurumların ayrılığı bir de her kuruma ayrı açılan veritabanlarında koşulur; hepsi
/// sonunda silinir.\
/// Why: the rules must not change with the database. How: the tests run in an empty database made on
/// the server for this test, and the separation of tenants also in databases made for each of them; all
/// of them are deleted at the end.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "TUREVIA_TEST_SQLSERVER ister"]
async fn common_rules_hold() {
    let text = std::env::var("TUREVIA_TEST_SQLSERVER").expect("TUREVIA_TEST_SQLSERVER verilmeli");
    let server = Address::parse(&text, turevia_sqlserver::PORT).expect("adres okunur");
    let admin =
        turevia_sqlserver::open(&server, Options::default().connections(1)).expect("açılır");
    let name = format!("turevia_test_{}", Id::new().to_string().replace('-', ""));
    // Ortak takımın, kurum listesinin ve üç kurumun veritabanları.
    // The databases of the shared tests, of the list of tenants and of three tenants.
    let ends = ["", "_list", "_kuzey", "_guney", "_bati"];
    for end in ends {
        let make: &'static str = format!("CREATE DATABASE {name}{end}").leak();
        let made = admin.run_sql(&Sql::new(make)).await;
        made.expect("boş veritabanı açılır");
    }

    let open = {
        let name = name.clone();
        move |end: &str| {
            let name = format!("{name}{end}");
            let own = Address {
                name,
                ..server.clone()
            };
            turevia_sqlserver::open(&own, Options::default())
        }
    };
    let (db, list) = (open("").expect("açılır"), open("_list").expect("açılır"));
    // Sınama dursa bile veritabanı silinsin diye ayrı görevde koşulur.
    // It runs in a task of its own so that the database is deleted even if the test stops.
    let done = tokio::spawn(async move {
        suite::all(&db).await;
        let open = move |tenant: &turevia_db::Tenant| open(&format!("_{}", tenant.address()));
        suite::tenants(&Tenants::separate(&list, open)).await;
    })
    .await;
    for end in ends {
        let name = format!("{name}{end}");
        let drop = format!(
            "ALTER DATABASE {name} SET SINGLE_USER WITH ROLLBACK IMMEDIATE; DROP DATABASE {name}"
        );
        let gone = admin.run_sql(&Sql::new(drop.leak())).await;
        gone.expect("veritabanı silinir");
    }
    done.expect("ortak kurallar tutar");
}
