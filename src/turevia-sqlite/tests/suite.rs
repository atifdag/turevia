//! Ortak sınama takımının SQLite'ta koşulması.\
//! The shared tests run on SQLite.

use turevia_db::{Options, suite};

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
