//! İkinci adımın yolları: girişte sorulması, kurulması ve kaldırılması.\
//! The routes of the second step: asking for it while signing in, setting it up and removing it.

use axum::extract::State;
use axum::response::Response;
use turevia_account::Way;
use turevia_api::Fields;
#[cfg(any(feature = "authenticator", feature = "codes"))]
use turevia_db::Id;
use turevia_validation::{Fault, Kind};

use crate::account::{Visitor, done, sure};
use crate::{Fail, Gate, Signed, json};

fn way(fields: &Fields) -> Result<Way, Fail> {
    let found = Way::from_id(fields.text("way"));
    found.ok_or_else(|| Fail(Fault::new(Kind::InvalidInput)))
}

pub(crate) async fn second(visitor: Visitor) -> Result<Response, Fail> {
    let Visitor { gate, fields, .. } = &visitor;
    let (key, code) = (fields.text("key"), fields.text("code"));
    let next = gate
        .accounts
        .second(key, way(fields)?, code, &visitor.visit);
    gate.next(&next.await?, &visitor)
}

#[cfg(feature = "codes")]
pub(crate) async fn send(visitor: Visitor) -> Result<Response, Fail> {
    let fields = &visitor.fields;
    let accounts = &visitor.gate.accounts;
    accounts.send_code(fields.text("key"), way(fields)?).await?;
    Ok(done())
}

/// Girişin ortasında ikinci adımı kurar. Kod, girişi bitiren yola gönderilir.\
/// Sets up the second step in the middle of signing in. The code is sent to the route that finishes the
/// sign-in.
pub(crate) async fn set_up(visitor: Visitor) -> Result<Response, Fail> {
    let (gate, fields) = (&visitor.gate, &visitor.fields);
    let account = gate.accounts.setting_up(fields.text("key")).await?;
    match way(fields)? {
        #[cfg(feature = "authenticator")]
        Way::Authenticator => authenticator(gate, account).await,
        #[cfg(feature = "codes")]
        Way::Sms => phone(gate, account, fields).await,
        _ => {
            let _ = account;
            Err(Fail(Fault::new(Kind::NotAllowed)))
        }
    }
}

#[cfg(feature = "authenticator")]
async fn authenticator(gate: &Gate, account: Id) -> Result<Response, Fail> {
    let new = gate.accounts.add_authenticator(account, &gate.product);
    let new = new.await?;
    let fields = Fields::new()
        .with("text", new.text.reveal())
        .with("link", new.link.reveal());
    Ok(json(200, fields.write()))
}

#[cfg(feature = "codes")]
async fn phone(gate: &Gate, account: Id, fields: &Fields) -> Result<Response, Fail> {
    gate.accounts
        .add_phone(account, fields.text("phone"))
        .await?;
    Ok(done())
}

/// Kişinin kurduğu yollar; her birinin yazısı `true`.\
/// The ways the person has set up; the text of each is `true`.
pub(crate) async fn steps(State(gate): State<Gate>, Signed(own): Signed) -> Result<Response, Fail> {
    let all = gate.accounts.second_steps(own.owner()?).await?.into_iter();
    let all = all.fold(Fields::new(), |all, way| all.with(way.id(), "true"));
    Ok(json(200, all.write()))
}

pub(crate) async fn add_step(Signed(own): Signed, visitor: Visitor) -> Result<Response, Fail> {
    let (gate, fields) = (&visitor.gate, &visitor.fields);
    let account = sure(gate, &own, fields).await?;
    match way(fields)? {
        #[cfg(feature = "authenticator")]
        Way::Authenticator => authenticator(gate, account).await,
        #[cfg(feature = "codes")]
        Way::Sms => phone(gate, account, fields).await,
        _ => {
            let _ = account;
            Err(Fail(Fault::new(Kind::NotAllowed)))
        }
    }
}

pub(crate) async fn confirm_step(Signed(own): Signed, visitor: Visitor) -> Result<Response, Fail> {
    let (accounts, fields) = (&visitor.gate.accounts, &visitor.fields);
    let (account, who) = (own.owner()?, own.who());
    let code = fields.text("code");
    match way(fields)? {
        #[cfg(feature = "authenticator")]
        Way::Authenticator => {
            accounts.confirm_authenticator(&who, account, code).await?;
            Ok(done())
        }
        #[cfg(feature = "codes")]
        Way::Sms => {
            accounts.confirm_phone(&who, account, code).await?;
            Ok(done())
        }
        _ => {
            let _ = (accounts, account, who, code);
            Err(Fail(Fault::new(Kind::NotAllowed)))
        }
    }
}

pub(crate) async fn remove_step(Signed(own): Signed, visitor: Visitor) -> Result<Response, Fail> {
    let (gate, fields) = (&visitor.gate, &visitor.fields);
    let account = sure(gate, &own, fields).await?;
    let way = way(fields)?;
    gate.accounts
        .remove_second_step(&own.who(), account, way)
        .await?;
    Ok(done())
}
