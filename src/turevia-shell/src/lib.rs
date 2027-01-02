//! Uygulama çerçevesinin ekran çizmeyen bölümü: gezinme, menüler, komut arama, kısayollar,
//! paneller ve bildirimler.\
//! The part of the application frame that draws no screen: navigation, menus, command search,
//! shortcuts, panels and notices.
//!
//! Yan menü hangi bölümü açık tutar, pencere daralınca hangi panel gizlenir, aynı anda kaç
//! bildirim görünür: kullanıcı bu ayrıntıları ancak yanlış çalışınca fark eder. Bu paket onları
//! bir kez kurar; web, masaüstü ve telefon aynı biçimde davranır.\
//! Which section the side menu keeps open, which panel is hidden when the window gets narrow, how
//! many notices are seen at once: users notice these details only when they go wrong. This package
//! sets them up once; the web, the desktop and the phone behave the same way.
//!
//! # Paketin bölümleri / What is inside
//! * [`Navigation`] ve [`NavItem`]: bölümleri açılıp kapanan ve aranan gezinme menüsü.\
//!   [`Navigation`] and [`NavItem`]: a navigation menu whose sections open and close and which can
//!   be searched.
//! * [`Palette`] ve [`Command`]: işlerin adıyla arandığı komut paleti; son kullanılanlar
//!   üsttedir.\
//!   [`Palette`] and [`Command`]: the command palette, where actions are searched by name; the
//!   recent ones are on top.
//! * [`Shortcut`]: Windows, Linux ve Apple'da doğru yazılan klavye kısayolu.\
//!   [`Shortcut`]: a keyboard shortcut written correctly on Windows, Linux and Apple.
//! * [`FrameLayout`] ve [`Panel`]: pencerenin enine göre yer değiştiren paneller.\
//!   [`FrameLayout`] and [`Panel`]: panels that change place with the width of the window.
//! * [`NoticeQueue`]: ekrandaki bildirimlerin sırası.\
//!   [`NoticeQueue`]: the queue of the notices on the screen.
//! * [`Store`] ve [`Preferences`]: tercihlerin, düzenlerin ve yarım kalan formların saklandığı
//!   yer.\
//!   [`Store`] and [`Preferences`]: the place where preferences, layouts and unfinished forms are
//!   kept.
//! * [`Menu`], [`badge_text`] ve [`initials`]: menüde klavyeyle gezinme, köşedeki sayı ve resmi
//!   olmayan kişinin harfleri.\
//!   [`Menu`], [`badge_text`] and [`initials`]: walking a menu with the keyboard, the number at a
//!   corner and the letters of a person without a picture.
//!
//! # Örnek / Example
//! Kullanıcı işin tam adını bilmese de bulur; büyük küçük harf fark etmez:\
//! Users find an action even if they do not know its exact name; capital letters make no
//! difference:
//!
//! ```
//! use turevia_locale::Locale;
//! use turevia_messages::Words;
//! use turevia_shell::{Command, Palette};
//!
//! let words = Words::of(&Locale::TURKISH);
//! let commands = [Command::new("save", words.save), Command::new("delete", words.delete)];
//! let mut palette = Palette::default();
//! palette.search("KAY");
//! let found = palette.found(&commands);
//! assert_eq!(found.len(), 1);
//! assert_eq!(found[0].id, "save");
//! ```

mod badge;
mod crash;
mod frame;
mod initials;
mod menu;
mod navigation;
mod notices;
mod palette;
mod panel;
mod region;
mod renewal;
mod shortcut;
mod store;

pub use badge::badge_text;
pub use crash::Crash;
pub use frame::{FrameLayout, PaneLook, Room};
pub use initials::initials;
pub use menu::{Menu, MenuKey};
pub use navigation::{NavItem, NavRow, Navigation, places};
pub use notices::{NoticeLook, NoticePlace, NoticeQueue, NoticeStyle, Shown};
pub use palette::{Command, Palette};
pub use panel::Panel;
pub use region::Region;
pub use renewal::{Renewal, renew_after, renew_again_after};
pub use shortcut::Shortcut;
pub use store::{Preferences, Store};
