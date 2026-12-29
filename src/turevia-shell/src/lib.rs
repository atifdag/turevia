//! Uygulama çerçevesinin davranışı: gezinme, menü, komut paleti, kısayollar, paneller ve
//! bildirimlerin sırası.
//! The behavior of the application frame: navigation, menu, command palette, shortcuts, panels and
//! the queue of notices.

mod badge;
mod menu;
mod navigation;
mod notices;
mod palette;
mod panel;
mod shortcut;

pub use badge::badge_text;
pub use menu::{Menu, MenuKey};
pub use navigation::{NavItem, NavRow, NavWidth, Navigation};
pub use notices::{NoticeQueue, Shown};
pub use palette::{Command, Palette};
pub use panel::Panel;
pub use shortcut::Shortcut;
