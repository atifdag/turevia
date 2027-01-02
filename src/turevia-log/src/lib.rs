//! Uygulamanın günlüğü: çalışırken ne yaptığının ve nerede takıldığının teknik kaydı.\
//! The log of an app: the technical record of what it does while running and where it gets stuck.
//!
//! Kod, yaygın `tracing` kütüphanesiyle yazar. Bu paket satırlara isteğin numarasını, kullanıcıyı,
//! kurumu ve modülü ekler, gizli değerleri yıldızlar ve satırları seçtiğiniz yerlere yazar. Kimin
//! neyi değiştirdiğinin kalıcı kaydı bu değildir.\
//! The code writes with the common `tracing` library. This package adds the number of the request,
//! the user, the organization and the module to the lines, masks secret values and writes the lines
//! to the places you choose. It is not the permanent record of who changed what.
//!
//! # Bölümler / Parts
//! * [`Setup`] ve [`Log`]: günlüğü kurmak ve çalışırken düzeyini değiştirmek.\
//!   [`Setup`] and [`Log`]: setting up the log and changing its level at run time.
//! * [`Request`] ve [`current_request`]: isteğin numarası.\
//!   [`Request`] and [`current_request`]: the number of the request.
//! * [`fault`] ve [`write_report`]: hatanın ayrıntısını günlüğe, sade hâlini yanıta vermek.\
//!   [`fault`] and [`write_report`]: giving the details of an error to the log and its plain form to
//!   the response.
//! * [`Levels`]: genel düzey ve modüllerin kendi düzeyi.\
//!   [`Levels`]: the general level and the own level of modules.
//! * [`Screen`], [`RollingFile`], [`Collector`] ve [`Place`]: satırların yazıldığı yerler.\
//!   [`Screen`], [`RollingFile`], [`Collector`] and [`Place`]: the places the lines are written to.
//!
//! `database` özelliği açılınca satırlar veritabanına da yazılır ve orada aranır.\
//! When the `database` feature is on the lines are written to a database too and searched there.
//!
//! # Örnek / Example
//! ```
//! use turevia_log::{Format, Levels, Request, Screen, Setup};
//!
//! // `log`, uygulama kapanana kadar tutulur; bırakılınca bekleyen satırlar yazılır.
//! // `log` is kept until the app closes; when it is dropped the waiting lines are written.
//! let log = Setup::new(Levels::default())
//!     .to(Screen::new(Format::Plain))
//!     .start()
//!     .expect("the log is set up once");
//!
//! let request = Request::new();
//! request.span().in_scope(|| {
//!     tracing::info!(order = 7, password = "a1b2", "order saved");
//! });
//! // 2027-01-02T10:28:47.773Z INFO  shop request=7K3M9QX2V0AB: order saved order=7 password=***
//! log.flush();
//! ```

mod collect;
mod collector;
#[cfg(feature = "database")]
mod database;
mod fault;
mod file;
mod levels;
mod line;
mod mask;
mod request;
mod screen;
mod setup;
mod worker;

pub use collector::Collector;
#[cfg(feature = "database")]
pub use database::{Database, LogSearch, schema};
pub use fault::{fault, write_report};
pub use file::RollingFile;
pub use levels::Levels;
pub use line::{Context, Format, Line};
pub use request::{Request, current_request};
pub use screen::Screen;
pub use setup::{AlreadyStarted, Log, Setup};
pub use worker::Place;
