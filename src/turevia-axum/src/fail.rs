use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use turevia_api::{status, write_fault};
use turevia_validation::Fault;

/// Hatanın yanıtı. Yolun işlevi `Result<Response, Fail>` döndürür; veritabanı hatası da `?` ile buna
/// çevrilir. Ayrıntı günlüğe yazılır, yanıtta yalnız tür, alan hataları ve hata kodu bulunur.\
/// The response of a fault. The function of a route returns `Result<Response, Fail>`; a database error
/// turns into it with `?` too. The detail is written to the log; the response holds only the kind, the
/// field errors and the error code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fail(pub Fault);

impl From<Fault> for Fail {
    fn from(fault: Fault) -> Self {
        Self(fault)
    }
}

impl From<turevia_db::Error> for Fail {
    fn from(error: turevia_db::Error) -> Self {
        let mut fault = Fault::from(&error);
        fault.code = turevia_log::fault(error.kind(), &error).code;
        Self(fault)
    }
}

impl IntoResponse for Fail {
    fn into_response(self) -> Response {
        let Self(fault) = self;
        let mut response = json(status(fault.kind), write_fault(&fault));
        if let Some(wait) = fault.wait {
            let seconds = HeaderValue::from(wait.as_secs().max(1));
            response.headers_mut().insert(header::RETRY_AFTER, seconds);
        }
        response
    }
}

/// Hazır JSON yazısının yanıtı; `turevia_api::write_answer` gibi işlevlerin yazısı bununla döner.\
/// The response for ready JSON text; the text of functions such as `turevia_api::write_answer` is
/// returned with it.
///
/// Yanıt ara sunucuda ve tarayıcıda saklanmaz; kullanıcıya özel kayıtlar içerir.\
/// The response is not stored by a proxy or the browser; it holds records of the user.
#[must_use]
pub fn json(status: u16, body: String) -> Response {
    let status = StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    let headers = [
        (header::CONTENT_TYPE, "application/json"),
        (header::CACHE_CONTROL, "no-store"),
    ];
    (status, headers, body).into_response()
}
