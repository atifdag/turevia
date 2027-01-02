//! Ortak sınama takımının SQLite'ta koşulması.\
//! The shared tests run on SQLite.

use turevia_db::{Options, Tenants, suite};

/// Neden: kurallar veritabanına göre değişmemelidir. Nasıl: takım önce bellekte, sonra birden çok
/// bağlantının açıldığı dosyada koşulur.\
/// Why: the rules must not change with the database. How: the tests run first in memory, then in a
/// file where several connections are open.
#[tokio::test(flavor = "multi_thread")]
async fn common_rules_hold_in_memory() {
    suite::all(&turevia_sqlite::memory()).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn common_rules_hold_in_a_file() {
    let folder = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    let file = folder.join(format!("suite-{}.db", std::process::id()));
    let db = turevia_sqlite::open(&file, Options::default());
    suite::all(&db).await;
    drop(db);
    for end in ["", "-wal", "-shm", ".lock"] {
        let mut name = file.clone().into_os_string();
        name.push(end);
        let _ = std::fs::remove_file(name);
    }
}

/// Neden: kurumların kayıtları ayrı veritabanında durduğunda da uygulamanın kodu ve aldığı yanıtlar
/// değişmemelidir. Nasıl: aynı sınama, her kuruma kendi veritabanı açılarak koşulur.\
/// Why: the code of the app and the answers it gets must not change when the records of tenants are in
/// separate databases either. How: the same test runs with a database opened for each tenant.
#[tokio::test(flavor = "multi_thread")]
async fn tenants_with_their_own_databases_are_kept_apart() {
    let tenants = Tenants::separate(&turevia_sqlite::memory(), |_| Ok(turevia_sqlite::memory()));
    suite::tenants(&tenants).await;
}
