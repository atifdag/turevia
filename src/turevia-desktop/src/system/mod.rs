//! İşletim sistemiyle konuşan bölüm. Elle yazılmış `unsafe` yalnız bu klasördedir.\
//! The section that talks to the operating system. Hand-written `unsafe` is only in this folder.

mod clock;
#[cfg(feature = "export")]
mod export;
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
mod font;
pub(crate) mod glass;
mod language;
pub(crate) mod link;
mod settings;
mod store;
#[cfg(feature = "vault")]
mod vault;

pub(crate) use clock::now;
#[cfg(feature = "export")]
pub use export::Export;
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
pub(crate) use font::use_system_font;
pub use glass::glass;
pub use language::system_locale;
pub use settings::{Settings, settings};
pub use store::FileStore;
#[cfg(feature = "vault")]
pub use vault::Vault;
