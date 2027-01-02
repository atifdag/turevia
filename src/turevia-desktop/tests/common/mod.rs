//! Parçaların testlerinde ekranı bellekte açan yardımcı.
//! The helper that opens the screen in memory in the tests of the parts.
#![allow(dead_code, unused_imports)]

use iced::Size;
use turevia_desktop::Ui;
use turevia_locale::Locale;
pub use turevia_testing::desktop::{App, Draw, Screen, find, focused};
use turevia_theme::Theme;

pub const WINDOW: Size = Size::new(600.0, 300.0);

pub fn screen() -> Screen {
    Screen::new(WINDOW)
}

pub fn ui(locale: Locale) -> Ui {
    Ui {
        locale,
        ..Ui::new(Theme::TUREVIA, false)
    }
}
