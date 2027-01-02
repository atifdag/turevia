use std::future::poll_fn;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::pin::pin;
use std::time::Instant;

use axum::extract::Request;
use axum::http::HeaderValue;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use tracing::{Instrument, error, info};
use turevia_validation::{Fault, Kind};

use crate::Fail;

/// İstek numarasını taşıyan başlığın adı.\
/// The name of the header that carries the request number.
pub const REQUEST_NUMBER: &str = "x-request-id";

/// Her isteğe numara verir, günlüğe bir satır yazar ve beklenmeyen hatayı yakalar.
/// `axum::middleware::from_fn(requests)` ile bütün yolların çevresine konur.\
/// Gives each request a number, writes one line to the log and catches an unexpected error. It is put
/// around all routes with `axum::middleware::from_fn(requests)`.
///
/// Numara yanıtta da bulunur ve kullanıcının gördüğü hata koduyla aynıdır. Öndeki sunucu numara
/// verdiyse o kullanılır. Günlüğe adresin yalnız yolu yazılır; `?` işaretinden sonrası yazılmaz.\
/// The number is in the response too and is the same as the error code the user sees. If a server in
/// front gave a number, that one is used. Only the path of the address is written to the log; what comes
/// after the `?` is not.
///
/// Uygulama kullanıcıyı ve kurumu, istekten `turevia_log::Request` alıp bildirir.\
/// The app tells the user and the organization by taking `turevia_log::Request` from the request.
pub async fn requests(mut request: Request, next: Next) -> Response {
    let given = request.headers().get(REQUEST_NUMBER);
    let given = given.and_then(|one| one.to_str().ok()).unwrap_or_default();
    let own = turevia_log::Request::from(given);
    request.extensions_mut().insert(own.clone());
    let (method, path) = (request.method().clone(), request.uri().path().to_owned());

    let work = async {
        let start = Instant::now();
        let mut work = pin!(next.run(request));
        let done = poll_fn(|context| {
            // Hata veren iş bir daha çalıştırılmaz; yarım kalan durumuna dokunulmaz.
            // Work that failed is not run again; its half-finished state is not touched.
            let step = catch_unwind(AssertUnwindSafe(|| work.as_mut().poll(context)));
            match step {
                Ok(step) => step.map(Ok),
                Err(cause) => std::task::Poll::Ready(Err(cause)),
            }
        })
        .await;
        let response = done.unwrap_or_else(|cause| {
            let text = cause.downcast_ref::<&str>().map(|text| (*text).to_owned());
            let text = text.or_else(|| cause.downcast_ref::<String>().cloned());
            error!("panic: {}", text.unwrap_or_default());
            Fail(Fault::new(Kind::Unexpected).code(own.id())).into_response()
        });
        let (status, time) = (response.status().as_u16(), start.elapsed().as_millis());
        info!(%method, path, status, time = time as u64, "request");
        response
    };
    let mut response = work.instrument(own.span().clone()).await;
    if let Ok(number) = HeaderValue::from_str(own.id()) {
        response.headers_mut().insert(REQUEST_NUMBER, number);
    }
    response
}
