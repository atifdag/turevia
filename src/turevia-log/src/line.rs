use std::fmt::Write;
use std::time::{SystemTime, UNIX_EPOCH};

use tracing::Level;
use turevia_locale::Date;

use crate::levels;

/// Satırın hangi işe ait olduğu. Değerler isteğin başında verilir, sonraki bütün satırlara
/// kendiliğinden eklenir.\
/// Which work the line belongs to. The values are given at the start of the request and are added to
/// all later lines by themselves.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Context {
    /// İsteğin numarası.\
    /// The number of the request.
    pub request: Option<String>,
    /// İsteği yapan kullanıcı.\
    /// The user who made the request.
    pub user: Option<String>,
    /// İsteğin yapıldığı kurum.\
    /// The organization the request is made in.
    pub tenant: Option<String>,
    /// Uygulamanın bölümü.\
    /// The part of the app.
    pub module: Option<String>,
}

/// Günlüğün bir satırı; gizli değerler yıldızlanmıştır.\
/// A line of the log; the secret values are already masked.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Line {
    /// Yazıldığı an.\
    /// The moment it was written.
    pub time: SystemTime,
    /// Önemi.\
    /// How important it is.
    pub level: Level,
    /// Satırı yazan kodun yolu.\
    /// The path of the code that wrote the line.
    pub path: String,
    /// Ait olduğu iş.\
    /// The work it belongs to.
    pub context: Context,
    /// İleti.\
    /// The message.
    pub text: String,
    /// Yanında verilen bilgiler, verildikleri sırayla.\
    /// The details given with it, in the order they were given.
    pub fields: Vec<(String, String)>,
}

/// Satırın yazılışı.\
/// How a line is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Format {
    /// İnsanın okuduğu düz yazı.\
    /// Plain text read by people.
    #[default]
    Plain,
    /// Satır başına bir JSON nesnesi; makine okur.\
    /// One JSON object on each line; read by machines.
    Json,
}

impl Line {
    /// Satırı verilen biçimde yazar; sonunda satır sonu yoktur.\
    /// Writes the line in the given format; there is no line end after it.
    #[must_use]
    pub fn text(&self, format: Format) -> String {
        match format {
            Format::Plain => self.plain(),
            Format::Json => self.json(),
        }
    }

    fn known(&self) -> [(&'static str, Option<&String>); 4] {
        let context = &self.context;
        [
            ("request", context.request.as_ref()),
            ("user", context.user.as_ref()),
            ("tenant", context.tenant.as_ref()),
            ("module", context.module.as_ref()),
        ]
    }

    fn plain(&self) -> String {
        let level = levels::name(self.level);
        let mut out = format!("{} {level:5} {}", moment(self.time), self.path);
        for (name, value) in self.known() {
            if let Some(value) = value {
                let _ = write!(out, " {name}=");
                write_value(&mut out, value);
            }
        }
        out.push_str(": ");
        write_safe(&mut out, &self.text);
        for (name, value) in &self.fields {
            let _ = write!(out, " {name}=");
            write_value(&mut out, value);
        }
        out
    }

    fn json(&self) -> String {
        let mut all = serde_json::Map::new();
        let mut put = |name: &str, value: &str| all.insert(name.to_owned(), value.into());
        put("time", &moment(self.time));
        put("level", levels::name(self.level));
        put("path", &self.path);
        for (name, value) in self.known() {
            if let Some(value) = value {
                put(name, value);
            }
        }
        put("text", &self.text);
        if !self.fields.is_empty() {
            let fields = self.fields.iter();
            let fields = fields.map(|(name, value)| (name.clone(), value.as_str().into()));
            all.insert(
                "fields".to_owned(),
                serde_json::Value::Object(fields.collect()),
            );
        }
        serde_json::Value::Object(all).to_string()
    }
}

/// Boşluklu değer tırnakla yazılır; böylece nerede bittiği görünür.\
/// A value with spaces is written in quotes, so that it is clear where it ends.
fn write_value(out: &mut String, value: &str) {
    let plain = !value.is_empty() && !value.contains([' ', '"', '=']);
    if plain {
        write_safe(out, value);
    } else {
        out.push('"');
        write_safe(out, &value.replace('"', "\\\""));
        out.push('"');
    }
}

/// Satır sonunu ve denetim işaretlerini görünür yazar. Yoksa dışarıdan gelen bir yazı sahte bir
/// günlük satırı ekleyebilir veya uçbirimin görünüşünü bozabilirdi.\
/// Writes line ends and control characters visibly. Otherwise a text from outside could add a false
/// log line or spoil the look of the terminal.
fn write_safe(out: &mut String, text: &str) {
    for sign in text.chars() {
        // Yazının yönünü değiştiren görünmez işaretler de satırı başka okutur.
        // The invisible signs that change the direction of text also make a line read differently.
        let hidden = matches!(sign, '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
        if sign.is_control() || hidden {
            out.extend(sign.escape_default());
        } else {
            out.push(sign);
        }
    }
}

/// Anın `2027-01-02T10:28:47.773Z` yazımı; saat dilimi her yerde aynıdır.\
/// The form `2027-01-02T10:28:47.773Z` of a moment; the time zone is the same everywhere.
pub(crate) fn moment(time: SystemTime) -> String {
    let since = time.duration_since(UNIX_EPOCH).unwrap_or_default();
    let seconds = since.as_secs();
    let clock = seconds % 86_400;
    let (hour, minute, second) = (clock / 3_600, clock / 60 % 60, clock % 60);
    let millis = since.subsec_millis();
    format!(
        "{}T{hour:02}:{minute:02}:{second:02}.{millis:03}Z",
        day(time)
    )
}

/// Anın `2027-01-02` yazımlı günü.\
/// The day of a moment, written like `2027-01-02`.
pub(crate) fn day(time: SystemTime) -> String {
    let since = time.duration_since(UNIX_EPOCH).unwrap_or_default();
    let days = i32::try_from(since.as_secs() / 86_400).unwrap_or(i32::MAX);
    let date = Date::new(1970, 1, 1).and_then(|first| first.add_days(days));
    date.map_or_else(String::new, |date| {
        format!("{:04}-{:02}-{:02}", date.year(), date.month(), date.day())
    })
}
