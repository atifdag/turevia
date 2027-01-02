//! Ekran ile sunucunun ortak dili. Aynı paket iki uçta da kullanılır; biri yazar, öteki okur.\
//! The common language of the screen and the server. The same package is used at both ends; one
//! writes and the other reads.
//!
//! Paket ağ isteği göndermez ve sunucu kütüphanesine bağlanmaz; yazıyı hazırlar ve okur.\
//! The package sends no network requests and does not depend on a server library; it prepares and
//! reads the texts.
//!
//! # Bölümler / Parts
//! * [`write_query`] ve [`read_answer`]: ekrandaki tablonun sorusu ve gelen sayfa; karşıda
//!   [`read_query`] ve [`write_answer`] durur.\
//!   [`write_query`] and [`read_answer`]: the query of the table on the screen and the page that
//!   comes; [`read_query`] and [`write_answer`] are at the other end.
//! * [`write_form`] ve [`read_form`]: formun değerleri; sunucu aynı kuralları yeniden çalıştırır.\
//!   [`write_form`] and [`read_form`]: the values of a form; the server runs the same rules again.
//! * [`write_fault`], [`read_fault`] ve [`status`]: sunucunun hata yanıtı.\
//!   [`write_fault`], [`read_fault`] and [`status`]: the error response of the server.
//! * [`new_request_key`] ve [`new_code`]: yeniden denenen isteğin anahtarı ve hata kodu.\
//!   [`new_request_key`] and [`new_code`]: the key of a request that is tried again, and the error
//!   code.
//! * [`keep_report`], [`waiting_reports`] ve [`read_reports`]: cihazda oluşan hatanın sunucuya
//!   bildirilmesi.\
//!   [`keep_report`], [`waiting_reports`] and [`read_reports`]: reporting an error on a device to the
//!   server.
//!
//! # Örnek / Example
//! ```
//! use turevia_api::{Own, read_fault, status, write_fault};
//! use turevia_validation::{Code, Error, Fault, Kind};
//!
//! const TAKEN: Code = Code::Custom("email_taken");
//!
//! // Sunucu: adres başka bir hesapta kayıtlı.
//! // The server: the address belongs to another account.
//! let fault = Fault::new(Kind::InvalidInput).field("email", Error::new(TAKEN));
//! let (number, body) = (status(fault.kind), write_fault(&fault));
//!
//! // Ekran: yanıtı okur, `form.receive(&fault)` hatayı alanın altına yazar.
//! // The screen: reads the response; `form.receive(&fault)` writes the error below the field.
//! let own = Own { codes: &[TAKEN], ..Own::default() };
//! assert_eq!(read_fault(number, &body, own), fault);
//! ```

mod account;
mod fault;
mod form;
mod id;
mod query;
mod report;

pub use account::{
    Fields, Returned, SessionInfo, SessionKeys, SignInStep, read_returned, read_sessions,
    read_step, write_returned, write_sessions, write_step,
};
pub use fault::{Own, read_fault, status, write_fault};
pub use form::{read_form, write_form};
pub use id::{REQUEST_KEY, new_code, new_request_key};
pub use query::{read_answer, read_query, write_answer, write_query};
pub use report::{
    LARGEST_REPORTS, Report, add_report, drop_reports, keep_report, read_reports, reports_sent,
    waiting_reports,
};
