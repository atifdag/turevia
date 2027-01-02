use std::collections::VecDeque;
use std::time::UNIX_EPOCH;
use std::{fmt, io};

use serde_json::{Value, json};
use tracing::Level;

use crate::{Line, Place, levels};

/// Hizmete ulaşılamazken bekletilen en çok satır; fazlasında en eskiler bırakılır.\
/// The largest number of lines kept while the service cannot be reached; beyond it the oldest ones
/// are dropped.
const WAITING: usize = 4 * 1024;

type Send = Box<dyn FnMut(&str) -> io::Result<()> + std::marker::Send>;

/// Günlüğü dış toplama hizmetine gönderir. Yazım, izleme hizmetlerinin ortak kuralı olan
/// OpenTelemetry'nin JSON yazımıdır. Hizmete ulaşılamazsa satırlar bekletilir ve sonraki yazmada
/// yeniden gönderilir.\
/// Sends the log to an external collector. The form is the JSON form of OpenTelemetry, the common
/// rule of monitoring services. If the service cannot be reached the lines wait and are sent again
/// with the next write.
pub struct Collector {
    service: String,
    send: Send,
    waiting: VecDeque<Value>,
}

impl fmt::Debug for Collector {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Collector")
            .field("service", &self.service)
            .field("waiting", &self.waiting.len())
            .finish_non_exhaustive()
    }
}

impl Collector {
    /// Satırları uygulamanın kendi yoluyla gönderir; şifreli bağlantı veya giriş isteyen hizmette
    /// kullanılır. `service` uygulamanın adıdır, `send` JSON yazısını alır.\
    /// Sends the lines in the app's own way; it is used for a service that needs an encrypted
    /// connection or a sign in. `service` is the name of the app, `send` gets the JSON text.
    #[must_use]
    pub fn new(
        service: impl Into<String>,
        send: impl FnMut(&str) -> io::Result<()> + std::marker::Send + 'static,
    ) -> Self {
        Self {
            service: service.into(),
            send: Box::new(send),
            waiting: VecDeque::new(),
        }
    }

    /// Satırları aynı bilgisayarda veya kapalı ağda çalışan toplayıcıya gönderir; `address` çoğu kez
    /// `http://localhost:4318/v1/logs` olur. Bağlantı şifresizdir.\
    /// Sends the lines to a collector that runs on the same computer or in a closed network;
    /// `address` is mostly `http://localhost:4318/v1/logs`. The connection is not encrypted.
    #[cfg(feature = "http")]
    #[must_use]
    pub fn http(service: impl Into<String>, address: impl Into<String>) -> Self {
        let address = address.into();
        let config = ureq::Agent::config_builder()
            .timeout_global(Some(std::time::Duration::from_secs(5)))
            .build();
        let agent = config.new_agent();
        Self::new(service, move |text| {
            let request = agent.post(&address);
            let request = request.header("content-type", "application/json");
            request.send(text).map_err(io::Error::other)?;
            Ok(())
        })
    }
}

impl Place for Collector {
    fn write(&mut self, lines: &[Line]) -> io::Result<()> {
        self.waiting.extend(lines.iter().map(record));
        let extra = self.waiting.len().saturating_sub(WAITING);
        self.waiting.drain(..extra);
        let body = json!({ "resourceLogs": [{
            "resource": { "attributes": [attribute("service.name", &self.service)] },
            "scopeLogs": [{
                "scope": { "name": "turevia-log" },
                "logRecords": self.waiting,
            }],
        }] });
        (self.send)(&body.to_string())?;
        self.waiting.clear();
        Ok(())
    }
}

fn record(line: &Line) -> Value {
    let context = &line.context;
    let known = [
        ("request", context.request.as_ref()),
        ("user", context.user.as_ref()),
        ("tenant", context.tenant.as_ref()),
        ("module", context.module.as_ref()),
    ];
    let known = known.into_iter();
    let known = known.filter_map(|(name, value)| Some(attribute(name, value?)));
    let fields = line
        .fields
        .iter()
        .map(|(name, value)| attribute(name, value));
    let path = std::iter::once(attribute("code.namespace", &line.path));
    let time = line.time.duration_since(UNIX_EPOCH).unwrap_or_default();
    json!({
        "timeUnixNano": time.as_nanos().to_string(),
        "severityNumber": severity(line.level),
        "severityText": levels::name(line.level),
        "body": { "stringValue": line.text },
        "attributes": path.chain(known).chain(fields).collect::<Vec<_>>(),
    })
}

fn attribute(name: &str, value: &str) -> Value {
    json!({ "key": name, "value": { "stringValue": value } })
}

/// Düzeyin ortak kuraldaki sayısı.\
/// The number of the level in the common rule.
const fn severity(level: Level) -> u8 {
    match level {
        Level::TRACE => 1,
        Level::DEBUG => 5,
        Level::INFO => 9,
        Level::WARN => 13,
        Level::ERROR => 17,
    }
}
