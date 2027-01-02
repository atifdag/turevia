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
//! Dosya adı verilmezse kayıtlar bellekte durur ve sunucu kapanınca silinir. Verilirse şifreli ayarların
//! anahtarı, yanındaki `customers.db.key` dosyasına yazılır.
//! If no file name is given the records are in memory and are deleted when the server closes. If one is given
//! the key of the encrypted settings is written to the file `customers.db.key` next to it.

mod changes;
mod customers;
mod people;
mod person;
mod settings;

use std::error::Error;
use std::net::SocketAddr;
use std::time::Duration;

use axum::routing::{get, post, put};
use axum::{Router, middleware};
use turevia_audit::Trail;
use turevia_axum::{Gate, Signed, requests};
use turevia_db::{Common, Db, Keyring, Options};
use turevia_log::{Format, Levels, Screen, Setup};
use turevia_privacy::People;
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
    people: People<Common>,
    gate: Gate,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // Günlük terminale yazılır; her istek bir satırdır.
    // The log is written to the terminal; each request is one line.
    let _log = Setup::new(Levels::default())
        .to(Screen::new(Format::Plain))
        .start()?;
    let db = match std::env::args().nth(1) {
        Some(file) => {
            let keys = Keyring::file_or_new(format!("{file}.key"))?;
            turevia_sqlite::open(file, Options::default()).with_keys(keys)
        }
        None => in_memory()?,
    };
    let app = open(db).await?;
    let listener = tokio::net::TcpListener::bind("127.0.0.1:8090").await?;
    println!("http://{}", listener.local_addr()?);
    println!("{} / {}", people::FIRST.0, people::FIRST.2);
    // Girişte deneme sınırı için isteğin geldiği adres de verilir.
    // The address a request comes from is given too, for the limit on tries while signing in.
    let app = routes(app).into_make_service_with_connect_info::<SocketAddr>();
    axum::serve(listener, app).await?;
    Ok(())
}

/// Bellekteki kayıtların anahtarı da bellekte durur.
/// The key of the records in memory is in memory too.
fn in_memory() -> turevia_db::Result<Db> {
    let keys = Keyring::read(&Keyring::fresh()?)?;
    Ok(turevia_sqlite::memory().with_keys(keys))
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
    let gate = people::open(&db, &trail).await?;
    Ok(App {
        keys: Keys::database(&db, Duration::from_secs(24 * 60 * 60)),
        customers: customers::listing(),
        changes: changes::listing(&trail),
        people: People::of(&customers::schema()),
        trail,
        gate,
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
        .route(
            "/customers/{id}/person",
            get(person::export).delete(person::erase),
        )
        .route("/changes/list", post(changes::list))
        .route("/settings", get(settings::read).put(settings::save))
        .route("/settings/{name}/back", post(settings::back))
        .route("/settings/{name}/limit", put(settings::limit))
        // Yukarıdaki yollara yalnız girmiş kişi ulaşır; giriş yolları sonra eklendiği için açıktır.
        // Only a signed-in person reaches the routes above; the sign-in routes are open as they are added
        // afterwards.
        .route_layer(middleware::from_extractor_with_state::<Signed, App>(
            app.clone(),
        ))
        .merge(app.gate.routes())
        .layer(middleware::from_fn(requests))
        .with_state(app)
}

#[cfg(test)]
mod tests {
    use axum::body::{Body, to_bytes};
    use axum::http::Request;
    use gallery_common::{
        DUE_DAYS, History, NAME_TAKEN, PASSWORD, customer_form, customer_table, history, rules,
    };
    use tower::ServiceExt;
    use turevia_api::{
        Fields, Own, REQUEST_KEY, SignInStep, read_answer, read_fault, read_step, write_form,
        write_query,
    };
    use turevia_axum::KEYS_IN_BODY;
    use turevia_data::{Filter, Total};
    use turevia_form::Value;
    use turevia_locale::Locale;
    use turevia_settings::Source;
    use turevia_validation::{Code, Kind};

    use super::*;

    /// Sunucu ve girmiş kişinin anahtarı.
    /// The server and the key of the signed-in person.
    struct Server {
        app: Router,
        access: String,
    }

    async fn server() -> Server {
        let db = in_memory().expect("anahtar üretilir");
        let mut server = Server {
            app: routes(open(db).await.expect("sunucu açılır")),
            access: String::new(),
        };
        let typed = Fields::new()
            .with("email", people::FIRST.0)
            .with("password", people::FIRST.2);
        let (_, body) = ask(&server, "POST", "/account/sign-in", typed.write()).await;
        let Ok(SignInStep::Open(open)) = read_step(&body) else {
            panic!("oturum açılmalı: {body}");
        };
        server.access = open.keys.expect("anahtarlar").0;
        server
    }

    async fn ask(server: &Server, method: &str, path: &str, body: String) -> (u16, String) {
        let app = &server.app;
        let request = Request::builder().method(method).uri(path);
        let request = request.header(KEYS_IN_BODY, "1");
        let request = request.header("authorization", format!("Bearer {}", server.access));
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
        let app = server().await;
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
        let app = server().await;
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
        // Yazılan parola ne yanıtta ne de iz listesinde görünür.
        // The password that is written is seen neither in the answer nor in the list of changes.
        let mut form = now.form(locale);
        form.set("mail.password", Value::Text("posta-gizlisi".to_owned()));
        let (status, body) = ask(&app, "PUT", "/settings", write_form(&form)).await;
        assert_eq!((status, body.contains("gizlisi")), (200, false), "{body}");
        assert_eq!(read(body).source(&PASSWORD), Source::System);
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
        assert!(!body.contains("gizlisi"));
        // Altı değişiklik; öncesinde kişinin eklenmesi ve girmesi vardır.
        // Six changes; before them are adding the person and the sign-in.
        assert_eq!(all.len(), 8);
        let limited = &all[2];
        assert_eq!(limited.record.as_ref().expect("ayar").1, "Vade günü");
        assert_eq!(limited.changes[0].after, "Kurumlarda 10 ile 365 arası");

        let (_, body) = ask(&app, "POST", &format!("{path}/changes"), query).await;
        let own = told(&body);
        assert_eq!(own.len(), 2);
        assert_eq!(own[0].person.as_ref().expect("kişi").name, "Ada Brook");
        assert_eq!(own[0].record.as_ref().expect("müşteri").1, "Umut Ürün");
        let city = &own[0].changes[0];
        assert_eq!((&*city.before, &*city.after), ("Konya", "İzmir"));

        // Müşterinin verisi verilir, silinir ve adı izden de gider.
        // The data of the customer is given, erased and the name goes from the record of changes too.
        let person = format!("{path}/person");
        let (_, body) = ask(&app, "GET", &person, String::new()).await;
        assert!(body.contains("Umut Ürün"), "{body}");
        assert_eq!(ask(&app, "DELETE", &person, String::new()).await.0, 200);
        let (_, body) = ask(&app, "GET", &person, String::new()).await;
        assert!(!body.contains("Umut Ürün"), "{body}");
        let query = write_query(&table.query());
        let (_, body) = ask(&app, "POST", "/changes/list", query).await;
        assert!(!body.contains("Umut Ürün"), "{body}");
    }
    /// Neyi: girmemiş ve çıkmış kişinin hiçbir kayda ulaşamaması. Niçin: tek bir yol açık unutulursa bütün
    /// kayıtlar herkese açılır. Nasıl: çıkıştan önce ve sonra aynı yollar istenir, yanlış parola da denenir.
    /// What: a person who has not signed in or has signed out cannot reach any record. Why: if a single route
    /// is left open, all the records are open to everyone. How: the same routes are asked for before and after
    /// signing out, and a wrong password is tried too.
    #[tokio::test]
    async fn nothing_is_open_without_a_session() {
        let server = server().await;
        let all = [
            ("POST", "/customers/list"),
            ("GET", "/customers/1"),
            ("POST", "/changes/list"),
            ("GET", "/settings"),
        ];
        let query = write_query(&customer_table().query());
        let (status, _) = ask(&server, "POST", "/customers/list", query).await;
        assert_eq!(status, 200);
        let (status, _) = ask(&server, "POST", "/account/sign-out", String::new()).await;
        assert_eq!(status, 200);
        for (method, path) in all {
            let (status, body) = ask(&server, method, path, String::new()).await;
            let fault = read_fault(status, &body, Own::default());
            assert_eq!(fault.kind, Kind::SignInRequired, "{path}");
        }
        let typed = Fields::new()
            .with("email", people::FIRST.0)
            .with("password", "yanlış parola");
        let (status, body) = ask(&server, "POST", "/account/sign-in", typed.write()).await;
        let fault = read_fault(status, &body, Own::default());
        assert_eq!(fault.kind, Kind::WrongSignIn);
    }
}
