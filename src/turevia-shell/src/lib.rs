//! Uygulama çerçevesinin davranışı: gezinme, menü, komut paleti, kısayollar, paneller ve
//! bildirimlerin sırası.
//! The behavior of the application frame: navigation, menu, command palette, shortcuts, panels and
//! the queue of notices.

mod badge;
mod frame;
mod initials;
mod menu;
mod navigation;
mod notices;
mod palette;
mod panel;
mod region;
mod shortcut;

pub use badge::badge_text;
pub use frame::{FrameLayout, PaneLook, Room};
pub use initials::initials;
pub use menu::{Menu, MenuKey};
pub use navigation::{NavItem, NavRow, Navigation, places};
pub use notices::{NoticeLook, NoticePlace, NoticeQueue, NoticeStyle, Shown};
pub use palette::{Command, Palette};
pub use panel::Panel;
pub use region::Region;
pub use shortcut::Shortcut;
