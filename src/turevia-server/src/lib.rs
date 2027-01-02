//! Sunucunun ekrandaki tabloya ve forma yanıt veren bölümü. Hiçbir sunucu kütüphanesine bağlanmaz;
//! Axum için hazır bağlantı `turevia-axum` paketindedir.\
//! The part of the server that answers the table and the form on the screen. It depends on no server
//! library; a ready connection for Axum is in the `turevia-axum` package.
//!
//! # Bölümler / Parts
//! * [`Listing`]: tablonun sorusunu veritabanından sayfa sayfa yanıtlar.\
//!   [`Listing`]: answers the query of a table from the database, page by page.
//! * [`Keys`]: yeniden gönderilen kayıt isteğini işlemez, ilk yanıtı verir.\
//!   [`Keys`]: does not do a save request that is sent again; it gives the first response.

mod keys;
mod listing;

pub use keys::{Keys, Reply, Slot, Turn, schema, tenant_schema};
pub use listing::Listing;
