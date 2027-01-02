//! Günlüğün satırları, düzeyleri ve yazıldığı yerler.\
//! The lines and levels of the log and the places it is written to.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::{env, fs, io, process, thread};

use tracing::level_filters::LevelFilter;
use tracing::subscriber::with_default;
use turevia_api::{Report, add_report, read_reports, write_fault};
use turevia_log::{
    Collector, Format, Levels, Line, Place, Request, RollingFile, Setup, current_request, fault,
    write_report,
};
use turevia_shell::Crash;
use turevia_validation::Kind;

/// Satırları sınamanın okuyacağı yerde tutar.\
/// Keeps the lines where the test can read them.
#[derive(Clone, Default)]
struct Kept(Arc<Mutex<Vec<Line>>>);

impl Place for Kept {
    fn write(&mut self, lines: &[Line]) -> io::Result<()> {
        self.0.lock().expect("kilit").extend_from_slice(lines);
        Ok(())
    }
}

impl Kept {
    fn lines(&self) -> Vec<Line> {
        self.0.lock().expect("kilit").clone()
    }
}

/// Neden: bir isteğin satırları numarasıyla bulunur; aynı anda çalışan isteklerin bilgisi
/// karışmamalıdır. Nasıl: iki istek ayrı işlerde birlikte yazar.\
/// Why: the lines of a request are found by its number; the details of requests running at the same
/// time must not mix. How: two requests write together in separate threads.
#[test]
fn every_line_carries_the_request_it_belongs_to() {
    let kept = Kept::default();
    let (subscriber, log) = Setup::new(Levels::default()).to(kept.clone()).build();
    let dispatch = tracing::Dispatch::new(subscriber);
    let work = |user: &'static str| {
        let dispatch = dispatch.clone();
        thread::spawn(move || {
            tracing::dispatcher::with_default(&dispatch, || {
                let request = Request::new();
                request.span().in_scope(|| {
                    request.user(user);
                    request.tenant("acme");
                    tracing::info_span!("save", module = "orders", order = 7).in_scope(|| {
                        assert_eq!(current_request().as_deref(), Some(request.id()));
                        for _ in 0..50 {
                            tracing::info!("saved");
                        }
                    });
                });
                assert_eq!(current_request(), None);
                request.id().to_owned()
            })
        })
    };
    let ids = ["1", "2"].map(|user| (user, work(user)));
    let ids = ids.map(|(user, work)| (user, work.join().expect("iş bitti")));
    log.flush();
    for (user, id) in ids {
        let lines = kept.lines();
        let own = lines
            .iter()
            .filter(|line| line.context.request.as_ref() == Some(&id));
        let own: Vec<_> = own.collect();
        assert_eq!(own.len(), 50);
        for line in own {
            assert_eq!(line.context.user.as_deref(), Some(user));
            assert_eq!(line.context.tenant.as_deref(), Some("acme"));
            assert_eq!(line.context.module.as_deref(), Some("orders"));
            assert_eq!(line.fields, [("order".to_owned(), "7".to_owned())]);
        }
    }
}

/// Neden: günlüğe düşen parola geri alınamaz. Nasıl: gizli değer bilinen adla, uygulamanın adıyla,
/// yazının içinde ve işin başında verilir; iki biçimde de aranır.\
/// Why: a password that falls into the log cannot be taken back. How: the secret value is given with
/// a known name, with the app's own name, inside a text and at the start of the work; it is looked
/// for in both formats.
#[test]
fn a_secret_value_is_in_no_line() {
    let kept = Kept::default();
    let setup = Setup::new(Levels::default())
        .to(kept.clone())
        .hide(["blood_type"]);
    let (subscriber, log) = setup.build();
    with_default(subscriber, || {
        let span = tracing::info_span!("sign_in", api_key = "gizli1");
        span.in_scope(|| {
            tracing::info!(
                password = "gizli2",
                blood_type = "gizli3",
                "sent token=gizli4"
            );
            tracing::info!(body = ?Some("{\"pin\": \"gizli5\"}"), "read");
        });
    });
    log.flush();
    assert_eq!(kept.lines().len(), 2);
    for line in kept.lines() {
        for format in [Format::Plain, Format::Json] {
            let text = line.text(format);
            assert!(!text.contains("gizli"), "{text}");
            assert!(text.contains("***"), "{text}");
        }
    }
}

/// Neden: ayrıntı, uygulama durdurulmadan yalnız bakılan modülde açılmalıdır. Nasıl: aynı satırlar
/// düzey değişmeden önce ve sonra yazılır; yalnız hatalar yazılırken de isteğin numarası kalır.\
/// Why: it must be possible to open the details only in the module being looked at, without stopping
/// the app. How: the same lines are written before and after the level changes; the number of the
/// request stays even when only errors are written.
#[test]
fn the_level_changes_while_the_app_runs() {
    let kept = Kept::default();
    let (subscriber, log) = Setup::new(Levels::new(LevelFilter::ERROR))
        .to(kept.clone())
        .build();
    with_default(subscriber, || {
        let request = Request::new();
        let write = || {
            request.span().in_scope(|| {
                tracing::debug!(target: "shop::orders::save", "detail");
                tracing::debug!(target: "shop::orders_old", "detail");
                tracing::error!(target: "shop", "broken");
            });
            log.flush();
        };
        write();
        assert_eq!(kept.lines().len(), 1);
        assert_eq!(
            kept.lines()[0].context.request.as_deref(),
            Some(request.id())
        );
        log.set_levels(log.levels().module("shop::orders", LevelFilter::DEBUG));
        write();
        let lines = kept.lines();
        let paths: Vec<_> = lines.iter().map(|line| line.path.as_str()).collect();
        assert_eq!(paths, ["shop", "shop::orders::save", "shop"]);
    });
}

/// Neden: dışarıdan gelen yazı sahte bir satır ekleyebilir. Nasıl: iletiye ve değere satır sonu
/// konur.\
/// Why: a text from outside could add a false line. How: a line end is put into the message and the
/// value.
#[test]
fn a_text_from_outside_cannot_add_a_line() {
    let kept = Kept::default();
    let (subscriber, log) = Setup::new(Levels::default()).to(kept.clone()).build();
    with_default(subscriber, || {
        tracing::info!(name = "a\nERROR b", "first\r\nsecond \u{1b}[31m\u{202e}");
    });
    log.flush();
    let line = &kept.lines()[0];
    for format in [Format::Plain, Format::Json] {
        assert!(!line.text(format).contains(['\n', '\r', '\u{1b}']));
    }
    assert!(line.text(Format::Plain).ends_with("name=\"a\\nERROR b\""));
}

/// Neden: günlük diski doldurmamalı, başkasının dosyasını da silmemelidir. Nasıl: küçük dosyalarla
/// çok satır yazılır; klasörde yabancı bir dosya durur.\
/// Why: the log must not fill the disk, and must not delete somebody else's file. How: many lines are
/// written with small files; a foreign file stands in the folder.
#[test]
fn files_roll_and_only_the_last_ones_stay() {
    let folder = env::temp_dir().join(format!("turevia-log-{}", process::id()));
    fs::create_dir_all(&folder).expect("klasör");
    fs::write(folder.join("shop.notes.log"), "x").expect("yabancı dosya");
    let file = || RollingFile::new(&folder, "shop").size(200).keep(3);
    for _ in 0..2 {
        // İkinci açılış, günün son dosyasından sürer.
        // The second start goes on from the last file of the day.
        let (subscriber, log) = Setup::new(Levels::default()).to(file()).build();
        with_default(subscriber, || {
            (0..20).for_each(|at| tracing::info!("line {at}"))
        });
        drop(log);
    }
    let all = fs::read_dir(&folder)
        .expect("klasör")
        .map(|one| one.expect("dosya").path());
    let (foreign, own): (Vec<_>, Vec<PathBuf>) =
        all.partition(|one| one.ends_with("shop.notes.log"));
    assert_eq!((foreign.len(), own.len()), (1, 3));
    let last = own.iter().filter(|one| {
        let text = fs::read_to_string(one).expect("dosya");
        text.contains("line 19")
    });
    assert_eq!(last.count(), 1);
    fs::remove_dir_all(&folder).expect("klasör");
}

/// Neden: toplama hizmeti kısa süre kapanınca satırlar kaybolmamalıdır. Nasıl: ilk gönderim
/// başarısız olur, ikincisi iki satırı da taşır.\
/// Why: the lines must not be lost when the collector is closed for a short time. How: the first
/// send fails and the second carries both lines.
#[test]
fn lines_wait_while_the_collector_is_closed() {
    let sent = Arc::new(Mutex::new(Vec::new()));
    let (own, mut tries) = (Arc::clone(&sent), 0);
    let collector = Collector::new("shop", move |text| {
        tries += 1;
        if tries == 1 {
            return Err(io::ErrorKind::ConnectionRefused.into());
        }
        own.lock().expect("kilit").push(text.to_owned());
        Ok(())
    });
    let (subscriber, log) = Setup::new(Levels::default()).to(collector).build();
    with_default(subscriber, || {
        tracing::info!("first");
        log.flush();
        tracing::warn!("second");
        log.flush();
    });
    let sent = sent.lock().expect("kilit");
    let body: serde_json::Value = serde_json::from_str(&sent[0]).expect("JSON");
    let records = &body["resourceLogs"][0]["scopeLogs"][0]["logRecords"];
    assert_eq!(records[0]["body"]["stringValue"], "first");
    assert_eq!(records[1]["severityNumber"], 13);
}

/// Neden: kullanıcının söylediği kodla hatanın ayrıntısı bulunmalı, ayrıntının kendisi yanıtta
/// bulunmamalıdır. Nasıl: sunucuda ve cihazda oluşan birer hata günlüğe yazılır.\
/// Why: the details of an error must be found with the code the user tells, and the details must not
/// be in the response. How: an error on the server and an error on a device are written to the log.
#[test]
fn an_error_is_found_with_the_code_the_user_sees() {
    let kept = Kept::default();
    let (subscriber, log) = Setup::new(Levels::default()).to(kept.clone()).build();
    let report = Report::new(
        "shop 1.0 web",
        &Crash {
            text: "index out of bounds token=gizli".to_owned(),
            place: "cart.rs:7".to_owned(),
        },
    );
    let (request, answer) = with_default(subscriber, || {
        let request = Request::new();
        let cause = io::Error::other("table orders is locked");
        let answer = request.span().in_scope(|| fault(Kind::Unexpected, &cause));
        for report in read_reports(&add_report(None, &report)) {
            write_report(&report);
        }
        (request, answer)
    });
    log.flush();
    let answer = write_fault(&answer);
    assert!(
        answer.contains(request.id()) && !answer.contains("orders"),
        "{answer}"
    );
    let lines = kept.lines();
    assert_eq!(lines[0].context.request.as_deref(), Some(request.id()));
    assert!(lines[0].fields[0].1.contains("orders"));
    assert_eq!(
        lines[1].context.request.as_deref(),
        Some(report.code.as_str())
    );
    assert!(lines[1].text.contains("out of bounds") && !lines[1].text.contains("gizli"));
}
