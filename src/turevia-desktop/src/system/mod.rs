//! İşletim sistemiyle konuşan bölüm. Elle yazılmış `unsafe` yalnız bu klasördedir.
//! The section that talks to the operating system. Hand-written `unsafe` is only in this folder.

pub(crate) mod glass;
mod language;
pub(crate) mod link;
mod settings;

pub use glass::glass;
pub use language::system_locale;
pub use settings::{Settings, settings};
