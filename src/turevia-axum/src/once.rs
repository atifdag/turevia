use axum::http::HeaderMap;
use axum::response::{IntoResponse, Response};
use turevia_api::REQUEST_KEY;
use turevia_db::{Access, Together};
use turevia_server::{Keys, Reply, Slot, Turn};

use crate::{Fail, json};

/// Kayıt ekleyen isteğin başında çağrılır. İstek daha önce işlendiyse `Err` ile ilk yanıtı verir; yol
/// onu olduğu gibi döndürür. Anahtar taşımayan istekte `Ok(None)` döner.\
/// Called at the start of a request that adds a record. If the request was done before, it gives the
/// first response as `Err`; the route returns it as it is. For a request without a key it returns
/// `Ok(None)`.
///
/// # Errors
///
/// İlk yanıt, reddedilen anahtarın hatası veya veritabanının hatası.\
/// The first response, the fault of a refused key or the error of the database.
///
/// ```
/// use axum::http::HeaderMap;
/// use axum::response::Response;
/// use turevia_axum::{Fail, begin, commit};
/// use turevia_db::{Column, Db, Id, Table};
/// use turevia_server::{Keys, Reply};
///
/// const ID: Column<Id> = Column::new("id");
/// const ORDERS: Table = Table::new("orders", &[&ID]);
///
/// async fn order(db: Db, keys: Keys, headers: HeaderMap, body: String) -> Result<Response, Fail> {
///     // Anahtar kullanıcıya aittir; başkası aynı anahtarla onun yanıtını göremez.
///     // The key belongs to the user; someone else cannot see the response with the same key.
///     let slot = match begin(&keys, "user-7", &headers, &body).await {
///         Ok(slot) => slot,
///         Err(response) => return Ok(response),
///     };
///     let id = Id::new();
///     let mut work = db.begin().await?;
///     work.run(&ORDERS.insert().set(&ID, id)).await?;
///     let body = format!("{{\"id\":\"{id}\"}}");
///     // Sipariş ile yanıtı birlikte kalıcı olur.
///     // The order and its response last together.
///     commit(slot, work, Reply { status: 201, body }).await
/// }
/// ```
pub async fn begin<A: Access>(
    keys: &Keys<A>,
    owner: &str,
    headers: &HeaderMap,
    body: &str,
) -> Result<Option<Slot<A>>, Response> {
    let Some(key) = headers.get(REQUEST_KEY) else {
        return Ok(None);
    };
    match keys
        .take(owner, key.to_str().unwrap_or_default(), body)
        .await
    {
        Ok(Turn::New(slot)) => Ok(Some(slot)),
        Ok(Turn::Done(reply)) => Err(json(reply.status, reply.body)),
        Ok(Turn::Refused(fault)) => Err(Fail(fault).into_response()),
        Err(error) => Err(Fail::from(error).into_response()),
    }
}

/// İşlemi bitirir, yanıtı istek anahtarıyla saklar ve gönderir.\
/// Ends the transaction, keeps the response with the request key and sends it.
///
/// # Errors
///
/// Veritabanı yanıt vermezse; o zaman kayıt eklenmemiştir ve istek yeniden denenebilir.\
/// If the database does not answer; the record was then not added and the request can be tried again.
pub async fn commit<A: Access>(
    slot: Option<Slot<A>>,
    work: A::Work,
    reply: Reply,
) -> Result<Response, Fail> {
    match slot {
        Some(slot) => slot.commit(work, &reply).await?,
        None => work.commit().await?,
    }
    Ok(json(reply.status, reply.body))
}
