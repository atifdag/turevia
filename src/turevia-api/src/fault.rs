use std::time::Duration;

use serde_json::{Map, Value, json};
use turevia_locale::{Date, DateTime, Time};
use turevia_validation::{Code, Error, Fault, Kind, Limit};

/// Uygulamanın kendi hata türleri ve alan kodları. Yanıttaki adlar bunlarla tanınır.\
/// The app's own fault kinds and field codes. The names in a response are recognized with them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Own<'a> {
    /// Hata türleri: `Kind::Custom("stock_empty")`.\
    /// Fault kinds: `Kind::Custom("stock_empty")`.
    pub kinds: &'a [Kind],
    /// Alan kodları: `Code::Custom("email_taken")`.\
    /// Field codes: `Code::Custom("email_taken")`.
    pub codes: &'a [Code],
}

/// Hatanın yanıttaki durum sayısı. Uygulamanın kendi türü 422 olur.\
/// The status number of the fault in the response. The app's own kind becomes 422.
#[must_use]
pub const fn status(kind: Kind) -> u16 {
    match kind {
        Kind::SignInRequired => 401,
        Kind::NotAllowed => 403,
        Kind::NotFound => 404,
        Kind::AlreadyExists | Kind::InUse => 409,
        Kind::ChangedByOther => 412,
        Kind::TooManyRequests => 429,
        Kind::Unexpected => 500,
        Kind::Temporary => 503,
        _ => 422,
    }
}

/// Hatanın yanıttaki yazımı.\
/// The form of the fault in the response.
///
/// ```
/// use turevia_api::{Own, read_fault, write_fault};
/// use turevia_validation::{Code, Error, Fault, Kind, Limit};
///
/// let short = Error::with_limit(Code::TooShort, Limit::Length(3));
/// let fault = Fault::new(Kind::InvalidInput).field("name", short).code("7K3M9QX2V0AB");
/// let text = write_fault(&fault);
/// assert_eq!(read_fault(422, &text, Own::default()), fault);
/// ```
#[must_use]
pub fn write_fault(fault: &Fault) -> String {
    let mut all = Map::new();
    all.insert("kind".to_owned(), fault.kind.id().into());
    if let Some(code) = &fault.code {
        all.insert("code".to_owned(), code.as_str().into());
    }
    if let Some(wait) = fault.wait {
        all.insert("wait".to_owned(), wait.as_secs().into());
    }
    if !fault.fields.is_empty() {
        let fields = fault.fields.iter().map(|(name, error)| {
            let mut one = json!({ "name": name, "code": error.code.id() });
            if let Some(limit) = error.limit.and_then(write_limit) {
                one["limit"] = limit;
            }
            one
        });
        all.insert("fields".to_owned(), fields.collect());
    }
    Value::Object(all).to_string()
}

/// Yanıttaki hatayı okur. Yazı hata yanıtı değilse, örneğin aradaki bir sunucu kendi sayfasını
/// döndürdüyse, tür durum sayısından anlaşılır.\
/// Reads the fault in a response. If the text is not an error response, for example because a server
/// in between returned a page of its own, the kind is understood from the status number.
#[must_use]
pub fn read_fault(status: u16, text: &str, own: Own<'_>) -> Fault {
    let all = serde_json::from_str::<Value>(text).unwrap_or_default();
    let Some(kind) = all["kind"].as_str() else {
        return Fault::new(kind_of(status));
    };
    let mut fault = Fault::new(Kind::from_id(kind, own.kinds));
    fault.code = all["code"].as_str().map(str::to_owned);
    fault.wait = all["wait"].as_u64().map(Duration::from_secs);
    for field in all["fields"].as_array().into_iter().flatten() {
        let (Some(name), Some(code)) = (field["name"].as_str(), field["code"].as_str()) else {
            continue;
        };
        let code = Code::from_id(code, own.codes);
        let error = match read_limit(&field["limit"]) {
            Some(limit) => Error::with_limit(code, limit),
            None => Error::new(code),
        };
        fault = fault.field(name, error);
    }
    fault
}

const fn kind_of(status: u16) -> Kind {
    match status {
        401 => Kind::SignInRequired,
        403 => Kind::NotAllowed,
        404 | 410 => Kind::NotFound,
        409 => Kind::AlreadyExists,
        412 => Kind::ChangedByOther,
        429 => Kind::TooManyRequests,
        400 | 413 | 415 | 422 => Kind::InvalidInput,
        // 0, yanıtın hiç gelmediği durumdur.
        // 0 is when no response came at all.
        0 | 408 | 502 | 503 | 504 => Kind::Temporary,
        _ => Kind::Unexpected,
    }
}

fn write_limit(limit: Limit) -> Option<Value> {
    Some(match limit {
        Limit::Length(count) => json!({ "length": count }),
        Limit::Decimals(count) => json!({ "decimals": count }),
        Limit::Number { value, decimals } => json!({ "number": value, "decimals": decimals }),
        Limit::Date(date) => json!({ "date": date.to_string() }),
        Limit::Time(time) => json!({ "time": time.to_string() }),
        Limit::DateTime(moment) => json!({ "date_time": moment.to_string() }),
        Limit::Bytes(count) => json!({ "bytes": count }),
        _ => return None,
    })
}

fn read_limit(limit: &Value) -> Option<Limit> {
    let decimals = || u8::try_from(limit["decimals"].as_u64()?).ok();
    let text = |name: &str| limit[name].as_str();
    if let Some(count) = limit["length"].as_u64() {
        return usize::try_from(count).ok().map(Limit::Length);
    }
    if let Some(value) = limit["number"].as_i64() {
        let decimals = decimals()?;
        return Some(Limit::Number { value, decimals });
    }
    if let Some(date) = text("date") {
        return date.parse::<Date>().ok().map(Limit::Date);
    }
    if let Some(time) = text("time") {
        return time.parse::<Time>().ok().map(Limit::Time);
    }
    if let Some(moment) = text("date_time") {
        return moment.parse::<DateTime>().ok().map(Limit::DateTime);
    }
    if let Some(count) = limit["bytes"].as_u64() {
        return Some(Limit::Bytes(count));
    }
    decimals().map(Limit::Decimals)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neden: sunucunun yazdığı sınır ekranda eksik okunursa kullanıcı yanlış bir cümle görür.
    /// Nasıl: her türden sınır ve her hata kodu yazılıp geri okunur.\
    /// Why: if a limit written by the server is read incompletely on the screen, the user sees a wrong
    /// sentence. How: a limit of every kind and every error code is written and read back.
    #[test]
    fn what_is_written_is_read_back() {
        let day = Date::new(2026, 2, 28).expect("gün");
        let time = Time::new(9, 5).expect("saat");
        let limits = [
            Limit::Length(3),
            Limit::Decimals(2),
            Limit::Number {
                value: -5,
                decimals: 2,
            },
            Limit::Date(day),
            Limit::Time(time),
            Limit::DateTime(DateTime::new(day, time)),
            Limit::Bytes(5_242_880),
        ];
        for kind in Kind::ALL {
            let mut fault = Fault::new(*kind).wait(Duration::from_secs(5));
            for (at, code) in Code::ALL.iter().enumerate() {
                let error = Error::with_limit(*code, limits[at % limits.len()]);
                fault = fault.field(code.id(), error);
            }
            let read = read_fault(status(*kind), &write_fault(&fault), Own::default());
            assert_eq!(read, fault);
            // İki tür aynı durum sayısını taşır; yazısı okunamayan yanıtta ilki sayılır.
            // Two kinds have the same status number; the first is taken if the text cannot be read.
            let bare = match kind {
                Kind::InUse => Kind::AlreadyExists,
                Kind::WrongSignIn => Kind::InvalidInput,
                kind => *kind,
            };
            assert_eq!(read_fault(status(*kind), "", Own::default()).kind, bare);
        }
    }

    /// Neden: aradaki sunucunun sayfası veya yeni sürümün bilinmeyen adı ekranı bozmamalıdır. Nasıl:
    /// hata yanıtı olmayan yazılar ve bilinmeyen adlar okunur.\
    /// Why: the page of a server in between or an unknown name of a newer version must not break the
    /// screen. How: texts that are not error responses and unknown names are read.
    #[test]
    fn a_strange_response_is_still_a_fault() {
        let read = |status, text| read_fault(status, text, Own::default());
        assert_eq!(read(502, "<html>").kind, Kind::Temporary);
        assert_eq!(read(500, "[1]").kind, Kind::Unexpected);
        let new = r#"{"kind":"new","fields":[{"name":"a","code":"b"},{"name":1}]}"#;
        let new = read(422, new);
        assert_eq!(new.kind, Kind::Unexpected);
        assert_eq!(
            new.fields,
            [("a".to_owned(), Error::new(Code::NotAccepted))]
        );
        let codes = [Code::Custom("b")];
        let own = Own {
            kinds: &[Kind::Custom("new")],
            codes: &codes,
        };
        let known = read_fault(
            422,
            r#"{"kind":"new","fields":[{"name":"a","code":"b"}]}"#,
            own,
        );
        assert_eq!(known.kind, Kind::Custom("new"));
        assert_eq!(known.fields[0].1.code, codes[0]);
    }
}
