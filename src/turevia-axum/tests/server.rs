//! Axum bağlantısının sınaması.\
//! Tests of the Axum connection.

use std::time::Duration;

use axum::body::{Body, to_bytes};
use axum::extract::{Extension, State};
use axum::http::{HeaderMap, Request};
use axum::response::Response;
use axum::routing::{get, post};
use axum::{Router, middleware};
use tower::ServiceExt;
use turevia_api::{Own, REQUEST_KEY, read_fault};
use turevia_axum::{Fail, Language, REQUEST_NUMBER, begin, commit, requests};
use turevia_db::{Column, Db, Id, Schema, Table};
use turevia_server::{Keys, Reply, schema};
use turevia_validation::{Code, Kind};

const ID: Column<Id> = Column::new("id");
const NAME: Column<String> = Column::text("name", 5).unique();
const ORDERS: Table = Table::new("orders", &[&ID, &NAME]);

#[derive(Clone)]
struct App {
    db: Db,
    keys: Keys,
}

async fn order(State(app): State<App>, headers: HeaderMap, name: String) -> Result<Response, Fail> {
    let slot = match begin(&app.keys, "ada", &headers, &name).await {
        Ok(slot) => slot,
        Err(response) => return Ok(response),
    };
    let id = Id::new();
    let mut work = app.db.begin().await?;
    work.run(&ORDERS.insert().set(&ID, id).set(&NAME, name))
        .await?;
    let body = id.to_string();
    commit(slot, work, Reply { status: 201, body }).await
}

async fn broken(Extension(request): Extension<turevia_log::Request>) -> &'static str {
    request.user("ada");
    panic!("gizli ayrıntı");
}

async fn app() -> (Router, Db) {
    let db = turevia_sqlite::memory();
    Schema::new("shop", &[&ORDERS])
        .upgrade(&db)
        .await
        .expect("tablolar");
    schema().upgrade(&db).await.expect("anahtar tablosu");
    let keys = Keys::database(&db, Duration::from_secs(60));
    let app = Router::new()
        .route("/orders", post(order))
        .route("/broken", get(broken))
        .route(
            "/language",
            get(async |Language(locale): Language| locale.id),
        )
        .layer(middleware::from_fn(requests))
        .with_state(App {
            db: db.clone(),
            keys,
        });
    (app, db)
}

async fn send(app: &Router, request: Request<Body>) -> (u16, HeaderMap, String) {
    let response = app.clone().oneshot(request).await.expect("yanıt");
    let (parts, body) = response.into_parts();
    let body = to_bytes(body, 10_000).await.expect("gövde");
    let body = String::from_utf8(body.to_vec()).expect("yazı");
    (parts.status.as_u16(), parts.headers, body)
}

/// Neden: bağlantı koptuğunda yeniden gönderilen istek ikinci kayıt oluşturmamalı, kabul edilmeyen
/// istek de anahtarı tüketmemelidir. Nasıl: aynı istek anahtarlı ve anahtarsız gönderilir, araya
/// uzunluğu aşan ve aynı adı taşıyan istekler konur.\
/// Why: a request sent again after the connection dropped must not make a second record, and a request
/// that is not accepted must not use up the key. How: the same request is sent with and without a key,
/// and requests with a name that is too long or taken are put in between.
#[tokio::test]
async fn a_request_sent_again_gets_the_first_response() {
    let (app, db) = app().await;
    let request = |key: Option<&str>, name: &str| {
        let request = Request::post("/orders");
        let request = match key {
            Some(key) => request.header(REQUEST_KEY, key),
            None => request,
        };
        request.body(Body::from(name.to_owned())).expect("istek")
    };
    let key = Some("01J8ZK3V9QWX7M2N4P5R6T8Y");
    let (status, _, body) = send(&app, request(key, "uzun ad")).await;
    let fault = read_fault(status, &body, Own::default());
    assert_eq!(fault.fields[0].0, "name");
    assert_eq!(fault.fields[0].1.code, Code::TooLong);

    // Bırakılan anahtarın silinmesi arkada sürer.
    // The key that was let go is deleted in the background.
    tokio::time::sleep(Duration::from_millis(50)).await;
    let first = send(&app, request(key, "bir")).await;
    assert_eq!(first.0, 201);
    let again = send(&app, request(key, "bir")).await;
    assert_eq!((again.0, &again.2), (201, &first.2));
    assert_eq!(db.count(&ORDERS.select()).await.expect("sayılır"), 1);

    let (status, headers, body) = send(&app, request(None, "bir")).await;
    let fault = read_fault(status, &body, Own::default());
    assert_eq!((status, fault.kind), (409, Kind::AlreadyExists));
    assert_eq!(headers["content-type"], "application/json");
}

/// Neden: beklenmeyen hata sunucuyu kapatmamalı, ayrıntısı da kullanıcıya gitmemelidir; kullanıcının
/// söylediği kod günlükteki numarayla aynı olmalıdır. Nasıl: duran bir yol, numaralı ve numarasız
/// çağrılır.\
/// Why: an unexpected error must not close the server and its detail must not go to the user; the code
/// the user tells must be the number in the log. How: a route that stops is called with and without a
/// number.
#[tokio::test]
async fn an_unexpected_error_is_told_by_its_number() {
    let (app, _) = app().await;
    let request = |number: &str| {
        let request = Request::get("/broken").header(REQUEST_NUMBER, number);
        request.body(Body::empty()).expect("istek")
    };
    let (status, headers, body) = send(&app, request("FRONT-SERVER-7")).await;
    let fault = read_fault(status, &body, Own::default());
    assert_eq!((status, fault.kind), (500, Kind::Unexpected));
    assert_eq!(fault.code.as_deref(), Some("FRONT-SERVER-7"));
    assert_eq!(headers[REQUEST_NUMBER], "FRONT-SERVER-7");
    assert!(!body.contains("gizli"));
    let (_, headers, _) = send(&app, request("a b")).await;
    assert_ne!(headers[REQUEST_NUMBER], "a b");

    let request = Request::get("/language").header("accept-language", "ar-EG,tr;q=0.5");
    let (_, _, body) = send(&app, request.body(Body::empty()).expect("istek")).await;
    assert_eq!(body, "ar");
}
