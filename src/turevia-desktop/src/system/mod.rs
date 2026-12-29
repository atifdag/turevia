//! İşletim sistemiyle konuşan bölüm. Elle yazılmış `unsafe` yalnız bu klasördedir.
//! The section that talks to the operating system. Hand-written `unsafe` is only in this folder.

mod clock;
#[cfg(feature = "export")]
mod export;
pub(crate) mod glass;
mod language;
pub(crate) mod link;
mod settings;

pub(crate) use clock::now;
#[cfg(feature = "export")]
pub use export::Export;
pub use glass::glass;
pub use language::system_locale;
pub use settings::{Settings, settings};
