//! Yetki yollarının sınaması.\
//! Tests of the routes of permissions.

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::FromRef;
use axum::http::Request;
use tower::ServiceExt;
use turevia_access::{Actor, Book, Guard, MANAGE, MenuRow, Module, OwnAccess, Permission, Told};
use turevia_account::{Accounts, NewAccount, Next, Place, Visit};
use turevia_api::{Own, read_fault, write_form};
use turevia_audit::Who;
use turevia_axum::{AccessRoutes, Gate};
use turevia_db::{Across, Id, Tenants};
use turevia_form::Form;
use turevia_locale::Locale;
use turevia_validation::Kind;

const PASSWORD: &str = "mavi kedi dokuz tepe";
const READ: Permission = Permission::new("customers.read");
const SALES: Module = Module::new("sales")
    .open()
    .permissions(&[READ])
    .menu(&[MenuRow::new("/customers").needs(READ)]);

#[derive(Clone)]
struct App {
    gate: Gate,
    access: AccessRoutes,
}

impl FromRef<App> for Gate {
    fn from_ref(app: &App) -> Self {
        app.gate.clone()
    }
}

impl FromRef<App> for AccessRoutes {
    fn from_ref(app: &App) -> Self {
        app.access.clone()
    }
}

struct Server {
    app: Router,
    accounts: Accounts,
    north: Id,
}

async fn server() -> Server {
    let db = turevia_sqlite::memory();
    for schema in [turevia_audit::schema(), turevia_account::schema()] {
        schema.upgrade(&db).await.expect("tablolar kurulur");
    }
    let tenants = Tenants::shared(&db);
    for schema in [
        turevia_audit::tenant_schema(),
        turevia_access::tenant_schema(),
    ] {
        tenants.upgrade(&schema).await.expect("kurum tabloları");
    }
    let accounts = Accounts::new(&db).tenants(&tenants);
    let guard = Guard::new(&[SALES, MANAGE]).edited_menu();
    let (guard, accounts) = guard.with_tenants(accounts, &tenants);
    let north = tenants.add("kuzey", "Kuzey").await.expect("kurum eklenir");
    let open = tenants
        .open(Across::Record(north.id()))
        .await
        .expect("açılır");
    let setup = Who::job("setup");
    let role = ["manage.administrator".to_owned()];
    for name in ["ada", "bora"] {
        let new = NewAccount::new(format!("{name}@example.com"), name).password(PASSWORD);
        let id = accounts.add(&setup, new).await.expect("hesap eklenir");
        if name == "ada" {
            let actor = Actor::trusted(setup.clone());
            let given = guard.set_roles(&open, &actor, id, &role);
            given.await.expect("rol verilir");
        }
    }
    let gate = Gate::new(accounts.clone());
    let access = AccessRoutes::tenants(guard, &tenants);
    let app = Router::new()
        .merge(gate.routes())
        .merge(access.routes())
        .with_state(App { gate, access });
    let north = north.id();
    Server {
        app,
        accounts,
        north,
    }
}

impl Server {
    async fn key(&self, place: Place) -> String {
        let visit = Visit::new("203.0.113.7", "Firefox, Linux");
        let next = self
            .accounts
            .password("ada@example.com", PASSWORD, place, &visit)
            .await;
        let Ok(Next::Open(opened)) = next else {
            panic!("oturum açılmalı");
        };
        opened.access.reveal().to_owned()
    }

    async fn ask(&self, key: &str, method: &str, path: &str, form: Option<&Form>) -> (u16, String) {
        let request = Request::builder().method(method).uri(path);
        let request = request.header("authorization", format!("Bearer {key}"));
        let body = form.map(write_form).unwrap_or_default();
        let request = request.body(Body::from(body)).expect("istek");
        let answer = self.app.clone().oneshot(request).await.expect("yanıt");
        let status = answer.status().as_u16();
        let body = to_bytes(answer.into_body(), 1_000_000)
            .await
            .expect("gövde");
        (status, String::from_utf8(body.to_vec()).expect("yazı"))
    }
}

fn silent(_: Told<'_>) -> Option<String> {
    None
}

/// Neden: ekran ile yollar ayrı yazılırsa form kaydedilmez veya oturumsuz istek kayıtları görür. Nasıl:
/// yönetici izinlerini okur, yolların hepsiyle rol ve birim ekler, değiştirir, siler ve menüyü yazar; oturumu
/// olmayan istek ve sınırı aşan değer geri çevrilir.\
/// Why: if the screen and the routes are written apart the form is not saved, or a request without a session sees the
/// records. How: the administrator reads their permissions, adds, changes and deletes a role and a unit and writes the
/// menu with all of the routes; a request without a session and a value beyond the limit are turned away.
#[tokio::test]
async fn the_management_screens_work_over_the_routes() {
    let server = server().await;
    let key = server.key(Place::Tenant(server.north)).await;
    let ask = async |method: &str, path: &str, form: Option<&Form>| {
        let (status, body) = server.ask(&key, method, path, form).await;
        assert_eq!(status, 200, "{method} {path}: {body}");
        body
    };
    let own = OwnAccess::read(&ask("GET", "/access", None).await).expect("okunur");
    assert!(own.has("customers.read"));
    assert_eq!(own.menu[0].name, "/customers");

    let roles = "/access/manage/roles";
    let book = Book::read(&ask("GET", roles, None).await).expect("okunur");
    let mut form = book.role_screen(None, &Locale::TURKISH, silent).form;
    form.write("name", "Okuyan");
    form.write("level", "5");
    form.choose("permission:customers.read", Some("all"));
    let book = Book::read(&ask("POST", roles, Some(&form)).await).expect("okunur");
    let role = book
        .roles
        .iter()
        .find(|one| one.name.is_some())
        .expect("rol");
    let one = format!("{roles}/{}", role.key);
    // Ekranın sınırı aşılmış olsa da sunucu kendi sınırını denetler.
    // The server checks its own limit even if that of the screen was passed.
    let mut wide = book.clone();
    wide.highest = 500;
    let mut form = wide.role_screen(Some(role), &Locale::TURKISH, silent).form;
    form.write("level", "100");
    let (status, body) = server.ask(&key, "PUT", &one, Some(&form)).await;
    let fault = read_fault(status, &body, Own::default());
    assert_eq!(
        (fault.kind, fault.fields[0].0.as_str()),
        (Kind::InvalidInput, "level")
    );
    form.write("level", "6");
    let book = Book::read(&ask("PUT", &one, Some(&form)).await).expect("okunur");
    assert!(book.roles.iter().any(|one| one.level == 6));
    let book = Book::read(&ask("DELETE", &one, None).await).expect("okunur");
    assert!(book.roles.iter().all(|one| one.name.is_none()));
    assert_eq!(server.ask(&key, "PUT", &one, Some(&form)).await.0, 404);

    // Boşaltılan alan da kaydedilir: birim en üste çıkar.
    // A field that is emptied is saved too: the unit goes to the top.
    let units = "/access/manage/units";
    let mut book = Book::read(&ask("GET", units, None).await).expect("okunur");
    for name in ["Satış", "Batı"] {
        let mut form = book.unit_screen(None, &Locale::TURKISH).form;
        form.write("name", name);
        form.choose("parent", book.units.first().map(|one| one.id.as_str()));
        book = Book::read(&ask("POST", units, Some(&form)).await).expect("okunur");
    }
    let low = book
        .units
        .iter()
        .find(|one| one.parent.is_some())
        .expect("alt birim");
    let mut form = book.unit_screen(Some(low), &Locale::TURKISH).form;
    form.choose("parent", None);
    let one = format!("{units}/{}", low.id);
    let book = Book::read(&ask("PUT", &one, Some(&form)).await).expect("okunur");
    assert!(book.units.iter().all(|one| one.parent.is_none()));

    let menu = "/access/manage/menu";
    let book = Book::read(&ask("GET", menu, None).await).expect("okunur");
    let mut form = book.menu_screen(&Locale::TURKISH, silent).form;
    form.choose("/customers", Some("=hidden"));
    ask("POST", menu, Some(&form)).await;
    let own = OwnAccess::read(&ask("GET", "/access", None).await).expect("okunur");
    assert!(own.menu.is_empty());

    assert_eq!(server.ask("yok", "GET", "/access", None).await.0, 401);
    assert_eq!(
        server
            .ask(&key, "GET", "/access/manage/modules", None)
            .await
            .0,
        403
    );
    assert_eq!(
        server.ask(&key, "GET", "/access/manage/yok", None).await.0,
        404
    );
}
