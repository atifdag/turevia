//! İzin, rol, üye, birim, modül ve menü yolları.\
//! The routes of permissions, roles, members, units, modules and the menu.

use std::fmt;

use axum::extract::{FromRef, Path, State};
use axum::response::Response;
use axum::routing::{delete, get, post, put};
use axum::{Extension, Router};
use turevia_access::{Actor, Book, Guard, Part, Told};
use turevia_account::Session;
use turevia_api::read_form;
use turevia_db::{Across, Db, Id, Tenants};
use turevia_form::{Field, Form, Values};
use turevia_locale::Locale;
use turevia_validation::{Fault, Kind};

use crate::{Fail, Gate, Signed, json};

/// Hazır yetki yolları: kişinin izinleri ve menüsü ile yönetim ekranları. Hangi kurumun kayıtlarına
/// bakılacağı istekten değil oturumdan okunur.\
/// The ready routes of permissions: the permissions and the menu of the person, and the management screens. Which
/// tenant's records are looked at is read from the session, not from the request.
///
/// ```
/// use axum::{Router, extract::FromRef};
/// use turevia_access::{Guard, MANAGE};
/// use turevia_account::Accounts;
/// use turevia_axum::{AccessRoutes, Gate};
/// use turevia_db::{Db, Tenants};
///
/// #[derive(Clone)]
/// struct App {
///     gate: Gate,
///     access: AccessRoutes,
/// }
///
/// impl FromRef<App> for Gate {
///     fn from_ref(app: &App) -> Self {
///         app.gate.clone()
///     }
/// }
///
/// impl FromRef<App> for AccessRoutes {
///     fn from_ref(app: &App) -> Self {
///         app.access.clone()
///     }
/// }
///
/// fn app(db: &Db, tenants: &Tenants) -> Router {
///     let accounts = Accounts::new(db).tenants(tenants);
///     let (guard, accounts) = Guard::new(&[MANAGE]).with_tenants(accounts, tenants);
///     let (gate, access) = (Gate::new(accounts), AccessRoutes::tenants(guard, tenants));
///     Router::new()
///         .merge(gate.routes())
///         .merge(access.routes())
///         .with_state(App { gate, access })
/// }
/// ```
#[derive(Clone)]
#[must_use]
pub struct AccessRoutes {
    tenants: Option<(Guard, Tenants)>,
    system: Option<(Guard, Db)>,
    path: &'static str,
}

impl fmt::Debug for AccessRoutes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AccessRoutes")
            .field("path", &self.path)
            .finish_non_exhaustive()
    }
}

/// Oturumun yerindeki kayıtları açar ve işi orada yapar. Kurumun ve ortak veritabanının türü ayrı olduğu
/// için iş iki kez yazılmasın diye makrodur.\
/// Opens the records of the place of the session and does the work there. The types of the database of a tenant and
/// of the common one differ; this is a macro so that the work is not written twice.
macro_rules! at_place {
    ($routes:expr, $session:expr, |$guard:ident, $db:ident| $work:expr) => {
        match ($session.tenant, &$routes.tenants, &$routes.system) {
            (Some(tenant), Some(($guard, tenants)), _) => {
                let $db = &tenants.open(Across::Record(tenant)).await?;
                $work
            }
            (None, _, Some(($guard, $db))) => $work,
            _ => return Err(Fail(Fault::new(Kind::NotAllowed))),
        }
    };
}

impl AccessRoutes {
    /// Kurum ayrımı olan uygulama. Yollar `/access` altında durur.\
    /// An app that separates tenants. The routes are under `/access`.
    pub fn tenants(guard: Guard, tenants: &Tenants) -> Self {
        Self {
            tenants: Some((guard, tenants.clone())),
            system: None,
            path: "/access",
        }
    }

    /// Kurum ayrımı olmayan uygulama.\
    /// An app that does not separate tenants.
    pub fn new(guard: Guard, db: &Db) -> Self {
        Self {
            tenants: None,
            system: Some((guard, db.clone())),
            path: "/access",
        }
    }

    /// Kurum ayrımı olan uygulamada sistem yöneticilerinin kendi izinlerini ekler. Kurum seçmeden açılan
    /// oturum bu izinlerle çalışır; eklenmezse hiçbir yetki yolunu kullanamaz.\
    /// Adds the own permissions of the system administrators in an app that separates tenants. A session opened
    /// without a tenant works with these; if they are not added it can use none of these routes.
    pub fn system(mut self, guard: Guard, db: &Db) -> Self {
        self.system = Some((guard, db.clone()));
        self
    }

    /// Yolların başını değiştirir; `/` ile başlar ve `/` ile bitmez.\
    /// Changes the start of the routes; it starts with `/` and does not end with it.
    pub const fn at(mut self, path: &'static str) -> Self {
        self.path = path;
        self
    }

    /// Hazır yollar. `GET /access` kişinin izinlerini ve menüsünü verir, ekran
    /// [`OwnAccess::read`](turevia_access::OwnAccess::read) ile okur. Yönetim ekranının kayıtları
    /// `GET /access/manage/roles` gibi bir adrestedir ve [`Book::read`] ile okunur; bölümler `modules`,
    /// `roles`, `members`, `units` ve `menu` olur.\
    /// The ready routes. `GET /access` gives the permissions and the menu of the person, which the screen reads with
    /// [`OwnAccess::read`](turevia_access::OwnAccess::read). The records of a management screen are at an address
    /// like `GET /access/manage/roles` and are read with [`Book::read`]; the parts are `modules`, `roles`, `members`,
    /// `units` and `menu`.
    ///
    /// Ekranın formu `turevia-api` paketindeki `write_form` ile yazılıp aynı adrese gönderilir: `POST` yeni
    /// kaydı ekler, modülleri ve menüyü topluca yazar; `PUT …/{numara}` eldeki kaydı değiştirir, `DELETE
    /// …/{numara}` siler. Hepsi bölümün yeni kayıtlarını döner.\
    /// The form of the screen is written with `write_form` of the `turevia-api` package and sent to the same address:
    /// `POST` adds a new record, and writes the modules and the menu as a whole; `PUT …/{number}` changes a record
    /// and `DELETE …/{number}` deletes it. All of them return the new records of the part.
    pub fn routes<S>(&self) -> Router<S>
    where
        S: Clone + Send + Sync + 'static,
        Gate: FromRef<S>,
        Self: FromRef<S>,
    {
        let at = |path: &str| format!("{}{path}", self.path);
        Router::new()
            .route(&at(""), get(own))
            .route(&at("/manage/{part}"), get(read))
            .route(&at("/manage/{part}"), post(add))
            .route(&at("/manage/{part}/{id}"), put(change))
            .route(&at("/manage/{part}/{id}"), delete(remove))
            .route(&at("/invites/{id}"), delete(withdraw))
    }

    async fn show(&self, caller: &Caller, part: Part) -> Result<Response, Fail> {
        let book = at_place!(self, caller.session, |guard, db| {
            guard.book(db, &caller.actor, part).await?
        });
        Ok(json(200, book.write()))
    }

    async fn save(
        &self,
        caller: &Caller,
        part: Part,
        id: Option<&str>,
        body: &str,
    ) -> Result<Response, Fail> {
        at_place!(self, caller.session, |guard, db| {
            let book = guard.book(db, &caller.actor, part).await?;
            let values = values(&book, part, id, body)?;
            let saved = guard.save(db, &caller.actor, part, &book, id, &values);
            saved.await?;
        });
        self.show(caller, part).await
    }
}

/// Formu sunucuda yeniden kurar ve denetler.\
/// Builds the form again on the server and checks it.
fn values(book: &Book, part: Part, id: Option<&str>, body: &str) -> Result<Values, Fail> {
    let none = || Fail(Fault::new(Kind::NotFound));
    let tell = |_: Told<'_>| None;
    let role = match (part, id) {
        (Part::Roles, Some(id)) => {
            let found = book.roles.iter().find(|one| one.key == id);
            Some(found.ok_or_else(none)?)
        }
        _ => None,
    };
    let member = match (part, id) {
        (Part::Members, Some(id)) => {
            let found = book.members.iter().find(|one| one.account == id);
            Some(found.ok_or_else(none)?)
        }
        _ => None,
    };
    let unit = match (part, id) {
        (Part::Units, Some(id)) => {
            let found = book.units.iter().find(|one| one.id == id);
            Some(found.ok_or_else(none)?)
        }
        (Part::Modules | Part::Menu, Some(_)) => return Err(none()),
        _ => None,
    };
    let form = |locale: Locale| -> Form {
        let screen = match part {
            Part::Modules => book.module_screen(&locale, tell),
            Part::Roles => book.role_screen(role, &locale, tell),
            Part::Members => book.member_screen(member, &locale, tell),
            Part::Units => book.unit_screen(unit, &locale),
            Part::Menu => book.menu_screen(&locale, tell),
        };
        // Boş bırakılan alan istekte bulunmaz; eski değeri formda kalırsa boşaltma kaydedilmez.
        // A field left empty is not in the request; if its old value stays in the form, emptying it is not saved.
        let mut form = screen.form;
        let names: Vec<_> = form.fields().map(Field::name).collect();
        for name in names {
            form.clear(name);
        }
        form
    };
    Ok(read_form(body, form)?)
}

/// İsteği yapan kişi; değişikliğin izinde isteğin numarası da durur.\
/// The person who makes the request; the number of the request is in the record of changes too.
struct Caller {
    session: Session,
    actor: Actor,
}

type Request = Option<Extension<turevia_log::Request>>;

fn caller(Signed(session): Signed, request: Request) -> Caller {
    let mut actor = Actor::session(&session);
    if let Some(Extension(request)) = request {
        actor = actor.request(request.id());
    }
    Caller { session, actor }
}

fn part(name: &str) -> Result<Part, Fail> {
    Ok(match name {
        "modules" => Part::Modules,
        "roles" => Part::Roles,
        "members" => Part::Members,
        "units" => Part::Units,
        "menu" => Part::Menu,
        _ => return Err(Fail(Fault::new(Kind::NotFound))),
    })
}

async fn own(
    State(routes): State<AccessRoutes>,
    signed: Signed,
    request: Request,
) -> Result<Response, Fail> {
    let caller = caller(signed, request);
    let own = at_place!(routes, caller.session, |guard, db| {
        guard.own_access(db, &caller.actor).await?
    });
    Ok(json(200, own.write()))
}

async fn read(
    State(routes): State<AccessRoutes>,
    Path(name): Path<String>,
    signed: Signed,
    request: Request,
) -> Result<Response, Fail> {
    routes.show(&caller(signed, request), part(&name)?).await
}

async fn add(
    State(routes): State<AccessRoutes>,
    Path(name): Path<String>,
    signed: Signed,
    request: Request,
    body: String,
) -> Result<Response, Fail> {
    let caller = caller(signed, request);
    routes.save(&caller, part(&name)?, None, &body).await
}

async fn change(
    State(routes): State<AccessRoutes>,
    Path((name, id)): Path<(String, String)>,
    signed: Signed,
    request: Request,
    body: String,
) -> Result<Response, Fail> {
    let caller = caller(signed, request);
    routes.save(&caller, part(&name)?, Some(&id), &body).await
}

async fn remove(
    State(routes): State<AccessRoutes>,
    Path((name, id)): Path<(String, String)>,
    signed: Signed,
    request: Request,
) -> Result<Response, Fail> {
    let (caller, part) = (caller(signed, request), part(&name)?);
    at_place!(routes, caller.session, |guard, db| {
        guard.remove(db, &caller.actor, part, &id).await?;
    });
    routes.show(&caller, part).await
}

async fn withdraw(
    State(routes): State<AccessRoutes>,
    Path(id): Path<String>,
    signed: Signed,
    request: Request,
) -> Result<Response, Fail> {
    let caller = caller(signed, request);
    let none = |_| Fail(Fault::new(Kind::NotFound));
    let id: Id = id.parse().map_err(none)?;
    at_place!(routes, caller.session, |guard, db| {
        guard.withdraw(db, &caller.actor, id).await?;
    });
    routes.show(&caller, Part::Members).await
}
