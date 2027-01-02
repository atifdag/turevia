//! Kayıt tutan örneğin sunucusu. Müşterileri, ayarları ve kimin neyi değiştirdiğini veritabanında tutar;
//! ekranın listelerini ve formlarını yanıtlar.
//! The server of the example that keeps records. It keeps the customers, the settings and who changed what
//! in a database and answers the lists and the forms of the screen.
//!
//! ```bash
//! cargo run -p records-server
//! cargo run -p records-server -- customers.db
//! ```
//!
//! Dosya adı verilmezse kayıtlar bellekte durur ve sunucu kapanınca silinir.
//! If no file name is given the records are in memory and are deleted when the server closes.

mod changes;
mod customers;
mod settings;

use std::error::Error;
use std::time::Duration;

use axum::routing::{get, post, put};
use axum::{Router, middleware};
use turevia_audit::Trail;
use turevia_axum::requests;
use turevia_db::{Db, Options};
use turevia_log::{Format, Levels, Screen, Setup};
use turevia_server::{Keys, Listing};

/// Bütün isteklerin ortak kullandıkları.
/// What all requests share.
#[derive(Clone)]
struct App {
    db: Db,
    keys: Keys,
    customers: Listing,
    trail: Trail,
    changes: Listing,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // Günlük terminale yazılır; her istek bir satırdır.
    // The log is written to the terminal; each request is one line.
    let _log = Setup::new(Levels::default())
        .to(Screen::new(Format::Plain))
        .start()?;
    let db = match std::env::args().nth(1) {
        Some(file) => turevia_sqlite::open(file, Options::default()),
        None => turevia_sqlite::memory(),
    };
    let app = open(db).await?;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8090").await?;
    println!("http://{}", listener.local_addr()?);
    axum::serve(listener, routes(app)).await?;
    Ok(())
}

/// Tabloları kurar ve boşsa örnek müşterilerle doldurur.
/// Makes the tables and fills them with example customers if they are empty.
async fn open(db: Db) -> Result<App, Box<dyn Error>> {
    customers::schema().upgrade(&db).await?;
    turevia_server::schema().upgrade(&db).await?;
    turevia_audit::schema().upgrade(&db).await?;
    turevia_settings::schema().upgrade(&db).await?;
    customers::fill(&db).await?;
    let trail = Trail::new();
    Ok(App {
        keys: Keys::database(&db, Duration::from_secs(24 * 60 * 60)),
        customers: customers::listing(),
        changes: changes::listing(&trail),
        trail,
        db,
    })
}

fn routes(app: App) -> Router {
    Router::new()
        .route("/customers", post(customers::add))
        .route("/customers/list", post(customers::list))
        .route(
            "/customers/{id}",
            get(customers::one)
                .put(customers::change)
                .delete(customers::delete),
        )
        .route("/customers/{id}/changes", post(changes::of_customer))
        .route("/changes/list", post(changes::list))
        .route("/settings", get(settings::read).put(settings::save))
        .route("/settings/{name}/back", post(settings::back))
        .route("/settings/{name}/limit", put(settings::limit))
        .layer(middleware::from_fn(requests))
        .with_state(app)
}

#[cfg(test)]
mod tests {
    use axum::body::{Body, to_bytes};
    use axum::http::Request;
    use gallery_common::{
        DUE_DAYS, History, NAME_TAKEN, customer_form, customer_table, history, rules,
    };
    use tower::ServiceExt;
    use turevia_api::{Own, REQUEST_KEY, read_answer, read_fault, write_form, write_query};
    use turevia_data::{Filter, Total};
    use turevia_form::Value;
    use turevia_locale::Locale;
    use turevia_settings::Source;
    use turevia_validation::{Code, Kind};

    use super::*;

    async fn ask(app: &Router, method: &str, path: &str, body: String) -> (u16, String) {
        let request = Request::builder().method(method).uri(path);
        let request = request.header(REQUEST_KEY, "01J8ZK3V9QWX7M2N4P5R6T8Y");
        let request = request.body(Body::from(body)).expect("istek");
        let response = app.clone().oneshot(request).await.expect("yanıt");
        let status = response.status().as_u16();
        let body = to_bytes(response.into_body(), 1_000_000)
            .await
            .expect("gövde");
        (status, String::from_utf8(body.to_vec()).expect("yazı"))
    }

    /// Neyi: ekranın gönderdiği soru ve formun veritabanına kadar gidip dönmesi. Niçin: parçalar tek
    /// tek doğruyken adları tutmazsa ekran boş kalır. Nasıl: form Arapça doldurulup iki kez
    /// gönderilir, sonra aynı ad başka kayıtla denenir; liste süzülerek okunur.
    /// What: the query and the form sent by the screen go to the database and back. Why: even if each
    /// part is right, the screen stays empty when their names do not match. How: the form is filled in
    /// Arabic and sent twice, then the same name is tried with another record; the list is read with a
    /// filter.
    #[tokio::test]
    async fn a_record_goes_to_the_database_and_back() {
        let app = routes(open(turevia_sqlite::memory()).await.expect("sunucu açılır"));
        let mut form = customer_form(Locale::ARABIC, None);
        form.write("name", "Umut Ürün");
        form.write("orders", "٧");
        form.set("city", Value::Choice("atlantis".to_owned()));
        let (status, body) = ask(&app, "POST", "/customers", write_form(&form)).await;
        assert_eq!((status, body.contains("city")), (422, true), "{body}");
        form.set("city", Value::Choice("konya".to_owned()));
        let first = ask(&app, "POST", "/customers", write_form(&form)).await;
        assert_eq!(first.0, 201);
        let again = ask(&app, "POST", "/customers", write_form(&form)).await;
        assert_eq!(again, first);

        let mut table = customer_table();
        table.search("ürün");
        table.set_filter("orders", Filter::Between(Some(7), Some(7)));
        let list = |query: String| ask(&app, "POST", "/customers/list", query);
        let (_, body) = list(write_query(&table.query())).await;
        let answer = read_answer(&body, &table).expect("yanıt okunur");
        assert_eq!((answer.rows.len(), answer.total), (1, Total::Exact(1)));

        let id = &answer.rows[0].id;
        form.write("name", "Arda Acar 1");
        let (status, body) = ask(&app, "PUT", &format!("/customers/{id}"), write_form(&form)).await;
        let own = Own {
            codes: &[NAME_TAKEN],
            ..Own::default()
        };
        let fault = read_fault(status, &body, own);
        assert_eq!(fault.fields[0].1.code, NAME_TAKEN);

        assert_eq!(
            ask(&app, "DELETE", &format!("/customers/{id}"), String::new())
                .await
                .0,
            200
        );
        let (status, body) = ask(&app, "GET", &format!("/customers/{id}"), String::new()).await;
        assert_eq!(read_fault(status, &body, own).kind, Kind::NotFound);

        table.clear_filters();
        let (_, body) = list(write_query(&table.query())).await;
        let answer = read_answer(&body, &table).expect("yanıt okunur");
        assert_eq!((answer.total, answer.more), (Total::Over(10_000), true));
        let (status, body) = list(r#"{"sort":[["password","up"]]}"#.to_owned()).await;
        let fault = read_fault(status, &body, own);
        assert_eq!(fault.fields[0].1.code, Code::NotAccepted);
    }
    /// Neyi: müşteride ve ayarda yapılan değişikliğin iz listesine düşmesi. Niçin: ekran, sunucu ve iz ayrı
    /// ayrı doğruyken adları tutmazsa liste boş veya okunmaz kalır. Nasıl: bir müşteri eklenip değiştirilir,
    /// ayar değiştirilip sınır çizilir ve geri alınır; ardından bütün liste ve tek müşterinin geçmişi ekranın
    /// diliyle okunur.
    /// What: a change made in a customer and in a setting appears in the list of changes. Why: even if the
    /// screen, the server and the record are each right, the list stays empty or unreadable when their names
    /// do not match. How: a customer is added and changed, a setting is changed, limited and let go of; then
    /// the whole list and the history of the single customer are read in the language of the screen.
    #[tokio::test]
    async fn changes_are_seen_in_the_list() {
        let app = routes(open(turevia_sqlite::memory()).await.expect("sunucu açılır"));
        let locale = Locale::TURKISH;
        let mut form = customer_form(locale, None);
        form.write("name", "Umut Ürün");
        form.set("city", Value::Choice("konya".to_owned()));
        let (_, body) = ask(&app, "POST", "/customers", write_form(&form)).await;
        let id = body.split('"').nth(3).expect("numara").to_owned();
        form.set("city", Value::Choice("izmir".to_owned()));
        let path = format!("/customers/{id}");
        assert_eq!(ask(&app, "PUT", &path, write_form(&form)).await.0, 200);

        let read = |body: String| rules().current(&body).expect("ayarlar okunur");
        let now = read(ask(&app, "GET", "/settings", String::new()).await.1);
        let mut form = now.form(locale);
        form.set("invoice.due_days", Value::Number(45));
        let now = read(ask(&app, "PUT", "/settings", write_form(&form)).await.1);
        assert_eq!(now.source(&DUE_DAYS), Source::System);
        let mut form = now.limit_form(DUE_DAYS.name(), locale).expect("sınır");
        form.set("least", Value::Number(50));
        let limit = "/settings/invoice.due_days/limit";
        let (status, body) = ask(&app, "PUT", limit, write_form(&form)).await;
        assert_eq!(
            status, 422,
            "sistemin değeri sınırın dışında kalamaz: {body}"
        );
        form.set("least", Value::Number(10));
        assert_eq!(ask(&app, "PUT", limit, write_form(&form)).await.0, 200);
        let back = "/settings/invoice.due_days/back";
        let now = read(ask(&app, "POST", back, String::new()).await.1);
        assert_eq!(now.source(&DUE_DAYS), Source::Default);

        let table = History::table();
        let query = write_query(&table.query());
        let told = |body: &str| {
            let answer = read_answer(body, &table).expect("yanıt okunur");
            history().moments(&answer.rows, &locale)
        };
        let (_, body) = ask(&app, "POST", "/changes/list", query.clone()).await;
        let all = told(&body);
        assert_eq!(all.len(), 5);
        let limited = &all[1];
        assert_eq!(limited.record.as_ref().expect("ayar").1, "Vade günü");
        assert_eq!(limited.changes[0].after, "Kurumlarda 10 ile 365 arası");

        let (_, body) = ask(&app, "POST", &format!("{path}/changes"), query).await;
        let own = told(&body);
        assert_eq!(own.len(), 2);
        assert_eq!(own[0].person.as_ref().expect("kişi").name, "Ada Brook");
        assert_eq!(own[0].record.as_ref().expect("müşteri").1, "Umut Ürün");
        let city = &own[0].changes[0];
        assert_eq!((&*city.before, &*city.after), ("Konya", "İzmir"));
    }
}
