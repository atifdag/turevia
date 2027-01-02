use serde_json::{Value, json};
use turevia_shell::{Crash, Store};

use crate::id::{new_code, now};

const RECORD: &str = "turevia-reports";

/// Cihazda bekleyen en çok bildirim; fazlasında en eskisi bırakılır.\
/// The largest number of reports waiting on the device; beyond it the oldest one is dropped.
const WAITING: usize = 20;

/// Bir yazının en uzun boyu, karakter olarak.\
/// The longest length of a text, in characters.
const LONGEST: usize = 4_000;

/// Sunucunun bir seferde okuduğu en büyük yazı, bayt olarak.\
/// The largest text the server reads at once, in bytes.
pub const LARGEST_REPORTS: usize = 512 * 1024;

/// Cihazda oluşan bir hatanın sunucuya giden bildirimi.\
/// The report of an error on a device, on its way to the server.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Report {
    /// Kullanıcıya gösterilen hata kodu; sunucunun günlüğünde de bununla bulunur.\
    /// The error code shown to the user; it is found with this in the log of the server too.
    pub code: String,
    /// Oluştuğu an, cihazın saatine göre 1970'ten bu yana milisaniye.\
    /// The moment it happened, in milliseconds since 1970 by the clock of the device.
    pub time: u64,
    /// Uygulamanın adı, sürümü ve ortamı, örneğin `shop 1.2 web`.\
    /// The name, version and environment of the app, for example `shop 1.2 web`.
    pub app: String,
    /// Hatanın kendisi.\
    /// The error itself.
    pub text: String,
    /// Oluştuğu yer.\
    /// Where it happened.
    pub place: String,
}

impl Report {
    /// Yakalanan hatadan yeni bir kodla bildirim yapar.\
    /// Makes a report with a new code from an error that was caught.
    #[must_use]
    pub fn new(app: impl Into<String>, crash: &Crash) -> Self {
        Self {
            code: new_code(),
            time: now(),
            app: app.into(),
            text: crash.text.clone(),
            place: crash.place.clone(),
        }
    }
}

/// Bekleyenlere bir bildirim ekler ve saklanacak yazıyı verir. Aynı yazı sunucuya olduğu gibi
/// gönderilir. Kendi saklama yeri olan uygulama bunu kullanır; [`Store`] için [`keep_report`]
/// vardır.\
/// Adds a report to the waiting ones and gives the text to keep. The same text is sent to the server
/// as it is. An app with its own place to keep things uses this; for a [`Store`] there is
/// [`keep_report`].
#[must_use]
pub fn add_report(kept: Option<&str>, report: &Report) -> String {
    let mut all = kept.map(read_reports).unwrap_or_default();
    all.push(report.clone());
    let extra = all.len().saturating_sub(WAITING);
    write(&all[extra..])
}

/// Gönderilen bildirimleri çıkarır; gönderilirken eklenenler kalır. Bekleyen kalmadıysa `None`.\
/// Takes out the reports that were sent; the ones added while sending stay. `None` if none is
/// waiting.
#[must_use]
pub fn drop_reports(kept: &str, sent: &str) -> Option<String> {
    let sent = read_reports(sent);
    let mut all = read_reports(kept);
    all.retain(|one| sent.iter().all(|sent| sent.code != one.code));
    (!all.is_empty()).then(|| write(&all))
}

/// Bildirimi gönderilmek üzere saklar ve kullanıcıya gösterilecek hata kodunu verir.\
/// Keeps the report to be sent and gives the error code to show the user.
pub fn keep_report(store: &dyn Store, app: &str, crash: &Crash) -> String {
    let report = Report::new(app, crash);
    let text = add_report(store.read(RECORD).as_deref(), &report);
    store.write(RECORD, Some(&text));
    report.code
}

/// Sunucuya gönderilecek yazı; bekleyen bildirim yoksa `None`. Gönderildikten sonra
/// [`reports_sent`] çağrılır.\
/// The text to send to the server; `None` if no report is waiting. [`reports_sent`] is called after
/// it is sent.
#[must_use]
pub fn waiting_reports(store: &dyn Store) -> Option<String> {
    store
        .read(RECORD)
        .filter(|text| !read_reports(text).is_empty())
}

/// Gönderilen bildirimleri siler.\
/// Deletes the reports that were sent.
pub fn reports_sent(store: &dyn Store, sent: &str) {
    let rest = store
        .read(RECORD)
        .and_then(|kept| drop_reports(&kept, sent));
    store.write(RECORD, rest.as_deref());
}

/// Bildirimleri okur. Sunucuda da bu kullanılır: çok büyük yazı hiç okunmaz, fazla bildirim ve uzun
/// yazı kesilir, eksik olan atlanır.\
/// Reads the reports. The server uses this too: a text that is too large is not read at all, extra
/// reports and long texts are cut, and incomplete ones are skipped.
#[must_use]
pub fn read_reports(text: &str) -> Vec<Report> {
    if text.len() > LARGEST_REPORTS {
        return Vec::new();
    }
    let all = serde_json::from_str::<Value>(text).unwrap_or_default();
    let all = all.as_array().into_iter().flatten();
    all.filter_map(read).take(WAITING).collect()
}

fn read(one: &Value) -> Option<Report> {
    let text = |name: &str| Some(short(one[name].as_str()?));
    let code = text("code")?;
    let valid = |sign: u8| sign.is_ascii_alphanumeric() || sign == b'-';
    let valid = (8..=64).contains(&code.len()) && code.bytes().all(valid);
    valid.then(|| {
        Some(Report {
            time: one["time"].as_u64()?,
            app: text("app")?,
            text: text("text")?,
            place: text("place")?,
            code,
        })
    })?
}

fn write(all: &[Report]) -> String {
    let all = all.iter().map(|one| {
        json!({
            "code": one.code,
            "time": one.time,
            "app": short(&one.app),
            "text": short(&one.text),
            "place": short(&one.place),
        })
    });
    Value::Array(all.collect()).to_string()
}

fn short(text: &str) -> String {
    text.chars().take(LONGEST).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(code: &str) -> Report {
        Report {
            code: code.to_owned(),
            time: 1,
            app: "shop 1.0 web".to_owned(),
            text: "x".repeat(LONGEST + 1),
            place: "cart.rs:7".to_owned(),
        }
    }

    /// Neden: bağlantı uzun süre yokken cihazın belleği dolmamalı, gönderilirken eklenen bildirim de
    /// kaybolmamalıdır. Nasıl: sınırdan çok bildirim eklenir, bir bölümü gönderilmiş sayılır.\
    /// Why: the memory of the device must not fill up while there is no connection for long, and a
    /// report added while sending must not be lost. How: more reports than the limit are added and
    /// some of them are counted as sent.
    #[test]
    fn reports_wait_within_a_limit_and_only_the_sent_ones_go() {
        let mut kept = None;
        for at in 0..WAITING + 5 {
            kept = Some(add_report(
                kept.as_deref(),
                &report(&format!("REPORT-{at}")),
            ));
        }
        let sent = kept.expect("bildirimler");
        let waiting = read_reports(&sent);
        assert_eq!(waiting.len(), WAITING);
        assert_eq!(waiting[0].code, "REPORT-5");
        assert_eq!(waiting[0].text.len(), LONGEST);

        let kept = add_report(Some(&sent), &report("REPORT-NEW"));
        let rest = drop_reports(&kept, &sent).expect("yeni bildirim kaldı");
        assert_eq!(read_reports(&rest).len(), 1);
        assert_eq!(drop_reports(&rest, &rest), None);
    }

    /// Neden: bu yazı giriş yapmamış birinden de gelebilir. Nasıl: bozuk, eksik ve çok büyük yazılar
    /// okunur.\
    /// Why: this text can also come from someone who has not signed in. How: broken, incomplete and
    /// very large texts are read.
    #[test]
    fn a_broken_text_gives_no_report() {
        let large = format!("[\"{}\"]", "x".repeat(LARGEST_REPORTS));
        let line = r#"[{"code":"A\nERROR b","time":1,"app":"","text":"","place":""}]"#;
        for text in ["", "{}", "[1, {\"code\": \"ABCDEFGH\"}]", line, &large] {
            assert!(read_reports(text).is_empty());
        }
    }
}
