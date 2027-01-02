//! Dış giriş hizmetiyle konuşma.\
//! Talking to an external sign-in service.

use std::error::Error as StdError;
use std::fmt;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use rustls::crypto::aws_lc_rs;
use turevia_config::Secret;
use turevia_db::{Error, Result};
use turevia_validation::Kind;
use ureq::tls::{Certificate, RootCerts, TlsConfig};

/// Yanıtın en büyük boyu; hizmet sunucunun belleğini dolduramaz.\
/// The largest size of an answer; a service cannot fill the memory of the server.
const LARGEST: u64 = 1024 * 1024;
const LONGEST: Duration = Duration::from_secs(10);

type Any = Box<dyn StdError + Send + Sync>;
type Done = Pin<Box<dyn Future<Output = Result<String, Any>> + Send>>;

/// Dış hizmete gidecek istek.\
/// A request to an external service.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Ask {
    /// Adres; her zaman `https` ile başlar.\
    /// The address; it always starts with `https`.
    pub address: String,
    /// Gönderilecek form. `None` ise `GET`, değilse `POST` isteğidir.\
    /// The form to be sent. With `None` it is a `GET` request, otherwise a `POST` request.
    pub form: Option<Vec<(&'static str, Secret)>>,
    /// Varsa istekle gönderilecek kimlik: ad ve parola (“Basic”).\
    /// The identity sent with the request if there is one: a name and a password (“Basic”).
    pub basic: Option<(String, Secret)>,
}

/// İsteği gönderen işlev.\
/// The function that sends a request.
#[derive(Clone)]
pub(crate) struct Fetch(Arc<dyn Fn(Ask) -> Done + Send + Sync>);

impl fmt::Debug for Fetch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Fetch")
    }
}

impl Default for Fetch {
    /// Bilgisayarın güvendiği sertifikalarla bağlanan hazır işlev.\
    /// The ready function, which connects with the certificates the computer trusts.
    fn default() -> Self {
        let agent = Arc::new(std::sync::OnceLock::new());
        Self::new(move |ask| {
            let agent = Arc::clone(&agent);
            async move {
                let send = move || send(agent.get_or_init(connector), &ask);
                tokio::task::spawn_blocking(send).await?
            }
        })
    }
}

impl Fetch {
    pub(crate) fn new<F>(fetch: impl Fn(Ask) -> F + Send + Sync + 'static) -> Self
    where
        F: Future<Output = Result<String, Any>> + Send + 'static,
    {
        Self(Arc::new(move |ask| Box::pin(fetch(ask))))
    }

    pub(crate) async fn run(&self, ask: Ask) -> Result<String> {
        if !ask.address.starts_with("https://") {
            let text = "an external service must be reached with https";
            return Err(Error::new(Kind::Unexpected, text));
        }
        (self.0)(ask)
            .await
            .map_err(|cause| Error::new(Kind::Temporary, cause))
    }
}

fn connector() -> ureq::Agent {
    let trusted = rustls_native_certs::load_native_certs().certs;
    let trusted = trusted
        .iter()
        .map(|one| Certificate::from_der(one).to_owned());
    let tls = TlsConfig::builder()
        .unversioned_rustls_crypto_provider(Arc::new(aws_lc_rs::default_provider()))
        .root_certs(RootCerts::new_with_certs(&trusted.collect::<Vec<_>>()))
        .build();
    // Yönlendirme izlenmez; gizli bilgi başka bir adrese gidemez.
    // Redirects are not followed; the secret cannot go to another address.
    ureq::Agent::config_builder()
        .https_only(true)
        .max_redirects(0)
        .timeout_global(Some(LONGEST))
        .tls_config(tls)
        .build()
        .into()
}

fn send(agent: &ureq::Agent, ask: &Ask) -> Result<String, Any> {
    let mut answer = match &ask.form {
        None => agent.get(&ask.address).call()?,
        Some(form) => {
            let mut post = agent.post(&ask.address);
            if let Some((name, password)) = &ask.basic {
                let both = format!("{}:{}", escaped(name), escaped(password.reveal()));
                let both = crate::oidc::wide(both.as_bytes());
                post = post.header("authorization", format!("Basic {both}"));
            }
            let fields = form.iter().map(|(name, value)| (*name, value.reveal()));
            post.send_form(fields)?
        }
    };
    Ok(answer
        .body_mut()
        .with_config()
        .limit(LARGEST)
        .read_to_string()?)
}

/// Adresin soru bölümünde veya “Basic” kimlikte geçebilecek yazı.\
/// A text that can stand in the query of an address or in a “Basic” identity.
pub(crate) fn escaped(text: &str) -> String {
    let mut all = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            all.push(char::from(byte));
        } else {
            all.push('%');
            all.push_str(&crate::key::written(&[byte]).to_uppercase());
        }
    }
    all
}
