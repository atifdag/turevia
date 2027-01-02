//! Günlüğün veritabanına yazılması ve aranması.\
//! Writing the log to a database and searching it.
#![cfg(feature = "database")]

use std::path::Path;
use std::time::Duration;

use tracing::level_filters::LevelFilter;
use tracing::{Level, debug, error, info};
use turevia_db::{Options, Stamp};
use turevia_log::{Database, Levels, LogSearch, Request, Setup, schema};

/// Neden: kullanıcı hata kodunu söyleyince bütün satırlar bulunmalı, saklama süresi dolan satırlar da
/// silinmelidir; yazma sırasında çalışan komutlar günlüğü kendi kendine doldurmamalıdır. Nasıl: en
/// ayrıntılı düzeyde iki istek yazılır; istek, kullanıcı, düzey ve yazıyla aranır, sonra süre
/// kısaltılıp eski satırların silindiğine bakılır.\
/// Why: when the user tells the error code all lines must be found, and lines whose time is up must be
/// deleted; the commands that run while writing must not fill the log by themselves. How: two requests
/// are written at the most detailed level; they are searched by request, user, level and text, then
/// the time is made short and the old lines must be gone.
#[tokio::test(flavor = "multi_thread")]
async fn lines_are_found_in_the_database() {
    let file =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("log-{}.db", std::process::id()));
    let db = turevia_sqlite::open(&file, Options::default());
    schema().upgrade(&db).await.expect("tablo kurulur");

    let levels = Levels::new(LevelFilter::TRACE);
    let week = Duration::from_secs(7 * 24 * 60 * 60);
    let log = Setup::new(levels)
        .to(Database::new(&db, week))
        .start()
        .expect("günlük bir kez kurulur");
    let (first, second) = (Request::new(), Request::new());
    first.span().in_scope(|| {
        first.user("42");
        debug!("başladı");
        error!(order = 7, password = "a1b2", "kayıt\0 yazılamadı");
    });
    second.span().in_scope(|| info!("başka iş"));
    log.flush();

    let find = async |search: LogSearch| search.read(&db, 1, 50).await.expect("aranır");
    let number = first.id().to_string().to_lowercase();
    let lines = find(LogSearch::new().request(&number)).await;
    assert_eq!(lines.len(), 2);
    let failed = lines.iter().find(|line| line.level == Level::ERROR);
    let failed = failed.expect("hata satırı");
    assert_eq!(failed.text, "kayıt\u{FFFD} yazılamadı");
    assert_eq!(failed.context.user.as_deref(), Some("42"));
    let fields = [("order", "7"), ("password", "***")];
    assert!(
        failed
            .fields
            .iter()
            .map(|(name, value)| (&**name, &**value))
            .eq(fields)
    );
    assert_eq!(
        find(LogSearch::new().user("42").least(Level::WARN))
            .await
            .len(),
        1
    );
    assert_eq!(find(LogSearch::new().text("başka")).await.len(), 1);
    let hour = Duration::from_secs(3600);
    assert_eq!(
        find(LogSearch::new().until(Stamp::now().before(hour)))
            .await
            .len(),
        0
    );

    // Günlüğün kendi yazma komutları satır eklemez; yalnız bu sınamanın okumaları sonradan gelir.
    // The log's own write commands add no line; only the reads of this test come afterwards.
    log.set_levels(Levels::new(LevelFilter::OFF));
    log.flush();
    let before = LogSearch::new().count(&db, 1_000).await.expect("sayılır");
    tokio::time::sleep(Duration::from_millis(300)).await;
    log.flush();
    assert_eq!(
        LogSearch::new().count(&db, 1_000).await.expect("sayılır"),
        before
    );

    // Yeni kurulan yer ilk yazmada eskileri siler.
    // A place that is newly set up deletes the old ones with its first write.
    let mut place = Database::new(&db, Duration::ZERO);
    tokio::task::spawn_blocking(move || turevia_log::Place::write(&mut place, &[]))
        .await
        .expect("iş durmaz")
        .expect("silinir");
    assert_eq!(
        LogSearch::new().count(&db, 1_000).await.expect("sayılır"),
        0
    );
    drop(log);
    drop(db);
    for end in ["", "-wal", "-shm", ".lock"] {
        let _ = std::fs::remove_file(format!("{}{end}", file.display()));
    }
}
