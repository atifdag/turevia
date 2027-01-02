//! Dış giriş hizmetinin yolları.\
//! The routes of external sign-in services.

use std::collections::HashMap;

use axum::extract::{Query, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use turevia_account::{Arrived, Next, Trip};
use turevia_api::{Fields, Returned, write_returned};
use turevia_config::Secret;
use turevia_validation::{Fault, Kind};

use crate::account::{Visitor, done, id, place, step, sure};
use crate::{Fail, Gate, Signed, json};

/// Dönüş adresleri.\
/// The addresses people come back to.
#[derive(Clone, Default)]
pub(crate) struct Outside {
    /// Hizmetin tarayıcıyı gönderdiği adres.\
    /// The address the service sends the browser to.
    pub back: String,
    /// Sonra açılan sayfa.\
    /// The page opened afterwards.
    pub after: String,
    /// Tarayıcı olmayan uygulamaların dönüş adresleri.\
    /// The addresses of apps that are not a browser.
    pub apps: Vec<String>,
}

const TRIP: &str = "trip";

/// Gidişle dönüş arasında tanınan süre; sunucudaki kaydın ömrü de bu kadardır.\
/// The time given between going and coming back; the record on the server lives as long.
const LIFE: u64 = 10 * 60;

/// Giriş ekranında gösterilecek hizmetler; `?tenant=` ile kurumunkiler de gelir.\
/// The services to be shown on the sign-in screen; with `?tenant=` those of the tenant come too.
pub(crate) async fn services(
    State(gate): State<Gate>,
    Query(asked): Query<HashMap<String, String>>,
) -> Result<Response, Fail> {
    let tenant = asked.get("tenant").map(|one| id(one)).transpose()?;
    let all = gate.accounts.services(tenant).await?.into_iter();
    let all = all.fold(Fields::new(), |all, one| {
        all.with(one.id.to_string(), one.name)
    });
    Ok(json(200, all.write()))
}

/// Dönüş adresi: tarayıcıda sunucunun yolu, öteki uygulamada eklenmiş adreslerden biri.\
/// The address to come back to: the route of the server in a browser, one of the added addresses in another
/// app.
fn back_of(visitor: &Visitor) -> Result<&str, Fail> {
    let outside = &visitor.gate.outside;
    let asked = visitor.fields.text("back");
    let found = if visitor.in_body {
        outside.apps.iter().find(|one| *one == asked)
    } else {
        Some(&outside.back)
    };
    let found = found.filter(|one| !one.is_empty());
    found
        .map(String::as_str)
        .ok_or_else(|| Fail(Fault::new(Kind::NotFound)))
}

fn sent(visitor: &Visitor, trip: &Trip) -> Response {
    let fields = Fields::new().with("address", trip.address.as_str());
    if visitor.in_body {
        return json(200, fields.with("key", trip.key.reveal()).write());
    }
    let gate = &visitor.gate;
    let mut response = json(200, fields.write());
    let path = format!("{}/external/back", gate.path);
    gate.cookie(&mut response, TRIP, trip.key.reveal(), &path, Some(LIFE));
    response
}

/// Girişi veya daveti kabul etmeyi dış hizmetle başlatır.\
/// Starts signing in or accepting an invitation with an external service.
pub(crate) async fn go(visitor: Visitor) -> Result<Response, Fail> {
    let (accounts, fields) = (&visitor.gate.accounts, &visitor.fields);
    let (service, back) = (id(fields.text("service"))?, back_of(&visitor)?);
    let invite = fields.text("invite");
    let trip = if invite.is_empty() {
        let place = place(fields.text("place"))?;
        accounts
            .depart(service, place, back, &visitor.visit)
            .await?
    } else {
        accounts
            .depart_to_accept(service, invite, back, &visitor.visit)
            .await?
    };
    Ok(sent(&visitor, &trip))
}

pub(crate) async fn add(Signed(own): Signed, visitor: Visitor) -> Result<Response, Fail> {
    let gate = &visitor.gate;
    sure(gate, &own, &visitor.fields).await?;
    let service = id(visitor.fields.text("service"))?;
    let back = back_of(&visitor)?;
    let trip = gate.accounts.depart_to_add(&own, service, back).await?;
    Ok(sent(&visitor, &trip))
}

pub(crate) async fn remove(Signed(own): Signed, visitor: Visitor) -> Result<Response, Fail> {
    let gate = &visitor.gate;
    let account = sure(gate, &own, &visitor.fields).await?;
    let one = id(visitor.fields.text("id"))?;
    gate.accounts
        .remove_identity(&own.who(), account, one)
        .await?;
    Ok(done())
}

/// Hizmetin gönderdiği tarayıcıyı karşılar ve uygulamanın sayfasına yönlendirir.\
/// Meets the browser the service sent and leads it to the page of the app.
pub(crate) async fn back(
    Query(given): Query<HashMap<String, String>>,
    visitor: Visitor,
) -> Response {
    let gate = &visitor.gate;
    let part = |name: &str| given.get(name).map(String::as_str).unwrap_or_default();
    let key = gate.read_cookie(&visitor.headers, TRIP).map(Secret::new);
    let arrived = match key {
        // Kişi hizmetin sayfasında vazgeçtiyse kod gelmez.
        // If the person gave up on the page of the service there is no code.
        Some(key) if !part("code").is_empty() => {
            let arrived = gate
                .accounts
                .arrive(&key, part("state"), part("code"), &visitor.visit);
            arrived.await.map_err(Fail::from)
        }
        _ => Err(Fail(Fault::new(Kind::SignInRequired))),
    };
    let (mut response, result) = match arrived {
        Ok(Arrived::SignIn(Next::Open(opened))) => (gate.opened(&opened, &visitor), None),
        Ok(Arrived::SignIn(next)) => {
            let result = step(&next).map_or_else(Returned::Failed, Returned::Step);
            (done(), Some(result))
        }
        Ok(_) => (done(), Some(Returned::Added)),
        Err(Fail(fault)) => (done(), Some(Returned::Failed(fault))),
    };
    let after = &gate.outside.after;
    let address = match result {
        Some(result) => format!("{after}#{}", write_returned(&result)),
        None => after.clone(),
    };
    let path = format!("{}/external/back", gate.path);
    gate.cookie(&mut response, TRIP, "", &path, Some(0));
    let Ok(address) = HeaderValue::from_str(&address) else {
        return Fail(Fault::new(Kind::Unexpected)).into_response();
    };
    response.headers_mut().insert(header::LOCATION, address);
    // Adreste hizmetin kodu vardır; sonraki sayfaya nereden gelindiği yazılmaz.
    // The code of the service is in the address; the next page is not told where the person came from.
    let none = HeaderValue::from_static("no-referrer");
    response.headers_mut().insert(header::REFERRER_POLICY, none);
    *response.status_mut() = StatusCode::SEE_OTHER;
    response
}

/// Tarayıcı olmayan uygulama, dönüş adresinde bulduğu değerleri ve sakladığı anahtarı gönderir.\
/// An app that is not a browser sends the values it found in the address and the key it kept.
pub(crate) async fn arrive(visitor: Visitor) -> Result<Response, Fail> {
    let fields = &visitor.fields;
    let key = Secret::new(fields.text("key"));
    let (state, code) = (fields.text("state"), fields.text("code"));
    let accounts = &visitor.gate.accounts;
    match accounts.arrive(&key, state, code, &visitor.visit).await? {
        Arrived::SignIn(next) => visitor.gate.next(&next, &visitor),
        _ => Ok(done()),
    }
}
