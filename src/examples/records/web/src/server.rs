//! Sunucuya giden istekler ve yanıtlarının okunması.
//! The requests that go to the server and reading their responses.

use gallery_common::{Current, History, NAME_TAKEN, customer_table, rules};
use gloo_net::http::{Method, RequestBuilder};
use turevia::data::{Answer, Query, Row};
use turevia::form::Form;
use turevia::locale::Locale;
use turevia::validation::{Fault, Kind};
use turevia_api::{
    Fields, Own, REQUEST_KEY, SessionInfo, SignInStep, new_request_key, read_answer, read_fault,
    read_sessions, read_step, write_form, write_query,
};

/// Uygulamanın kendi alan hataları; sunucudan gelince tanınsın diye verilir.
/// The app's own field errors; given so that they are recognized when they come from the server.
const OWN: Own<'_> = Own {
    kinds: &[],
    codes: &[NAME_TAKEN],
};

/// İsteği gönderir; yanıtın yazısını veya hatayı verir. Yanıt gelmediyse durum sıfırdır.
/// Sends the request and gives the text of the response or the fault. If no response came the status
/// is zero.
async fn send(
    method: Method,
    path: &str,
    locale: Locale,
    key: Option<&str>,
    body: Option<String>,
) -> Result<String, Fault> {
    let mut request = RequestBuilder::new(path)
        .method(method)
        .header("accept-language", locale.id)
        .header("content-type", "application/json");
    if let Some(key) = key {
        request = request.header(REQUEST_KEY, key);
    }
    let request = match body {
        Some(body) => request.body(body),
        None => request.build(),
    };
    let lost = |_| read_fault(0, "", OWN);
    let response = request.map_err(lost)?.send().await.map_err(lost)?;
    let (status, text) = (response.status(), response.text().await.map_err(lost)?);
    if response.ok() {
        Ok(text)
    } else {
        Err(read_fault(status, &text, OWN))
    }
}

/// Girişin ve hesabın istekleri. Anahtarlar çerezde gider; burada hiç görünmez.
/// The requests of signing in and of the account. The keys go in cookies and are never seen here.
pub async fn account(path: &str, fields: Fields, locale: Locale) -> Result<String, Fault> {
    let path = format!("/account/{path}");
    send(Method::POST, &path, locale, None, Some(fields.write())).await
}

/// Oturumu yeniler; yeni anahtarın kalan saniyesini verir.
/// Renews the session and gives the seconds left of the new key.
pub async fn renew(locale: Locale) -> Result<u64, Fault> {
    let body = account("renew", Fields::new(), locale).await?;
    match read_step(&body)? {
        SignInStep::Open(open) => Ok(open.left),
        _ => Err(Fault::new(Kind::Unexpected)),
    }
}

/// Kişinin adı ve hesabı.
/// The name and the account of the person.
pub async fn me(locale: Locale) -> Result<Fields, Fault> {
    Fields::read(&send(Method::GET, "/account/me", locale, None, None).await?)
}

pub async fn sessions(locale: Locale) -> Result<Vec<SessionInfo>, Fault> {
    read_sessions(&send(Method::GET, "/account/sessions", locale, None, None).await?)
}

/// Kişinin kurduğu ikinci adımlar.
/// The second steps the person has set up.
pub async fn steps(locale: Locale) -> Result<Fields, Fault> {
    Fields::read(&send(Method::GET, "/account/steps", locale, None, None).await?)
}

/// Tablonun istediği kayıtlar.
/// The records the table wants.
pub async fn list(query: Query, locale: Locale) -> Result<Answer, Fault> {
    let body = Some(write_query(&query));
    let text = send(Method::POST, "/customers/list", locale, None, body).await?;
    read_answer(&text, &customer_table())
}

/// Düzenlenecek kaydın sunucudaki son hâli.
/// The latest state on the server of the record to edit.
pub async fn one(id: &str, locale: Locale) -> Result<Row, Fault> {
    let path = format!("/customers/{id}");
    let text = send(Method::GET, &path, locale, None, None).await?;
    let answer = read_answer(&text, &customer_table())?;
    answer
        .rows
        .into_iter()
        .next()
        .ok_or_else(|| Fault::new(Kind::NotFound))
}

pub async fn delete(id: &str, locale: Locale) -> Result<(), Fault> {
    let path = format!("/customers/{id}");
    send(Method::DELETE, &path, locale, None, None)
        .await
        .map(drop)
}

/// Kimin neyi değiştirdiği; `customer` verilirse yalnız onun geçmişi.
/// Who changed what; only the history of `customer` if it is given.
pub async fn changes(
    query: Query,
    customer: Option<String>,
    locale: Locale,
) -> Result<Answer, Fault> {
    let path = match customer {
        Some(id) => format!("/customers/{id}/changes"),
        None => "/changes/list".to_owned(),
    };
    let body = Some(write_query(&query));
    let text = send(Method::POST, &path, locale, None, body).await?;
    read_answer(&text, &History::table())
}

/// Ayarların sunucudaki değerleri.
/// The values of the settings on the server.
pub async fn settings(locale: Locale) -> Result<Current, Fault> {
    change_settings(Method::GET, "/settings", None, locale).await
}

pub async fn save_settings(form: String, locale: Locale) -> Result<Current, Fault> {
    change_settings(Method::PUT, "/settings", Some(form), locale).await
}

/// Ayarın sistemdeki değerini bırakır.
/// Lets go of the value of the setting in the system.
pub async fn leave_setting(name: &str, locale: Locale) -> Result<Current, Fault> {
    let path = format!("/settings/{name}/back");
    change_settings(Method::POST, &path, None, locale).await
}

pub async fn save_limit(name: &str, form: String, locale: Locale) -> Result<Current, Fault> {
    let path = format!("/settings/{name}/limit");
    change_settings(Method::PUT, &path, Some(form), locale).await
}

async fn change_settings(
    method: Method,
    path: &str,
    body: Option<String>,
    locale: Locale,
) -> Result<Current, Fault> {
    let text = send(method, path, locale, None, body).await?;
    rules()
        .current(&text)
        .ok_or_else(|| Fault::new(Kind::Unexpected))
}

/// Kaydetme isteği. Yanıt gelmeden bağlantı koparsa aynı değerler aynı anahtarla yeniden gönderilir;
/// sunucu kaydı ikinci kez eklemez. Değerler değişince anahtar da değişir.
/// The save request. If the connection drops before the response comes, the same values are sent again
/// with the same key and the server does not add the record twice. When the values change, so does the
/// key.
#[derive(Debug, Clone, Default)]
pub struct Save {
    body: String,
    key: String,
}

impl Save {
    pub fn of(&mut self, form: &Form) -> Self {
        let body = write_form(form);
        if self.body != body {
            (self.body, self.key) = (body, new_request_key());
        }
        self.clone()
    }

    /// Kısa adı verilmeyen kayıt yenidir.
    /// The record without a short name is new.
    pub async fn send(self, id: Option<String>, locale: Locale) -> Result<(), Fault> {
        let (method, path) = match id {
            Some(id) => (Method::PUT, format!("/customers/{id}")),
            None => (Method::POST, "/customers".to_owned()),
        };
        let sent = send(method, &path, locale, Some(&self.key), Some(self.body));
        sent.await.map(drop)
    }
}
