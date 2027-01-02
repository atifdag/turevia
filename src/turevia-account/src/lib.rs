//! Hesap, giriş ve oturum. Kişinin kurulum genelinde tek hesabı vardır ve kurumlara üyelikle bağlanır.
//! Oturum kısa ömürlü bir giriş anahtarı ve her kullanımda yenilenen bir yenileme anahtarıyla sürer.\
//! Accounts, signing in and sessions. A person has one account in the whole installation and belongs to
//! tenants by membership. A session goes on with a short-lived access key and a renewal key that changes with
//! every use.
//!
//! Paket henüz bağımsız gözden geçirilmedi.\
//! The package has not had an independent review yet.
//!
//! Kod hiçbir anahtarı ve parolayı veritabanına yazmaz; yalnız özetleri durur.\
//! The code writes no key or password to the database; only their digests stand there.
//!
//! # Örnek / Example
//! ```
//! use turevia_account::{Accounts, NewAccount, Next, Place, Visit};
//! use turevia_audit::Who;
//!
//! # #[tokio::main(flavor = "current_thread")]
//! # async fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # let db = turevia_sqlite::memory();
//! turevia_audit::schema().upgrade(&db).await?;
//! turevia_account::schema().upgrade(&db).await?;
//! let accounts = Accounts::new(&db);
//!
//! let ada = NewAccount::new("ada@example.com", "Ada").password("mavi kedi dokuz tepe");
//! accounts.add(&Who::job("setup"), ada).await?;
//!
//! // Giriş ekranından gelenler ve isteğin geldiği yer.
//! // What came from the sign-in screen and where the request came from.
//! let visit = Visit::new("203.0.113.7", "Firefox, Linux");
//! let next = accounts
//!     .password("ada@example.com", "mavi kedi dokuz tepe", Place::Any, &visit)
//!     .await?;
//! let Next::Open(opened) = next else { unreachable!("tek adımlı giriş") };
//!
//! // Her istekte giriş anahtarı gelir; oturum kapatıldıysa kabul edilmez.
//! // The access key comes with every request; it is not accepted if the session was closed.
//! let session = accounts.session(opened.access.reveal()).await?;
//! accounts.sign_out(&session).await?;
//! assert!(accounts.session(opened.access.reveal()).await.is_err());
//! # Ok(())
//! # }
//! ```

mod account;
#[cfg(feature = "external")]
mod external;
#[cfg(feature = "external")]
mod fetch;
mod key;
mod link;
mod member;
mod message;
#[cfg(feature = "external")]
mod oidc;
#[cfg(feature = "password")]
mod password;
mod rules;
mod second;
mod service;
mod session;
mod sign_in;
mod tries;

pub use account::{Account, Accounts, NewAccount, schema};
#[cfg(feature = "external")]
pub use external::{Arrived, Identity, NewService, Service, Trip};
#[cfg(feature = "external")]
pub use fetch::Ask;
pub use link::{Accepted, Invite, Invited};
pub use message::{About, By, Message};
#[cfg(feature = "password")]
pub use password::Passwords;
pub use rules::Rules;
#[cfg(feature = "authenticator")]
pub use second::NewAuthenticator;
pub use second::Way;
pub use session::{Opened, Session, Times};
pub use sign_in::{Method, Next, Place, Visit};
pub use tries::Limit;
