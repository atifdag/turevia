//! Uygulama çerçevesinin davranışı: gezinme, menü, komut paleti, kısayollar, paneller ve
//! bildirimlerin sırası.
//! The behavior of the application frame: navigation, menu, command palette, shortcuts, panels and
//! the queue of notices.

mod badge;
mod initials;
mod menu;
mod navigation;
mod notices;
mod palette;
mod panel;
mod shortcut;

pub use badge::badge_text;
pub use initials::initials;
pub use menu::{Menu, MenuKey};
pub use navigation::{NavItem, NavRow, NavWidth, Navigation, places};
pub use notices::{NoticeLook, NoticePlace, NoticeQueue, NoticeStyle, Shown};
pub use palette::{Command, Palette};
pub use panel::Panel;
pub use shortcut::Shortcut;
