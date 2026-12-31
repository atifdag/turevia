//! Web için ekran parçaları.
//! Screen parts for the web.
//!
//! Aynı parça sunucuda ve tarayıcıda çizilir. Uygulama Leptos'un `csr`, `ssr` veya `hydrate`
//! özelliğini kendisi seçer, [`style`] metnini sayfaya ekler ve parçaları [`ThemeRoot`] içine
//! koyar.
//! The same part is drawn on the server and in the browser. The app itself chooses Leptos's `csr`,
//! `ssr` or `hydrate` feature, adds the [`style`] text to the page and puts the parts into
//! [`ThemeRoot`].

mod agenda;
mod app;
mod app_panes;
mod board;
mod button;
mod calendar;
mod chart;
mod chat;
mod choice;
mod dialog;
mod edge;
mod entry;
#[cfg(feature = "export")]
mod export;
mod files;
mod filter_bar;
mod flow;
mod form;
mod frame;
mod keep;
mod layout;
mod look_menu;
mod measure;
mod menu;
mod notes;
mod notice;
mod palette;
mod people;
mod popup;
mod range;
mod search_list;
mod segments;
mod sheet;
mod slides;
mod status;
mod table;
mod tasks;
mod text_box;
mod tooltip;
mod transfer;
mod tree;

pub use agenda::AgendaView;
pub use app::*;
pub use app_panes::FramePane;
pub use board::BoardView;
pub use button::*;
pub use calendar::*;
pub use chart::{ChartView, SummaryCard};
pub use chat::{ChatView, MailView};
pub use choice::*;
pub use dialog::*;
pub use entry::*;
#[cfg(feature = "export")]
pub use export::ExportMenu;
pub use files::*;
pub use filter_bar::*;
pub use flow::FlowEditor;
pub use form::*;
pub use frame::*;
pub use layout::*;
pub use look_menu::{LanguageMenu, LookMenu};
pub use menu::{ContextMenu, MenuButton, MenuItem, SplitButton};
pub use notes::NotesView;
pub use notice::{Notice, Notices, use_notices};
pub use palette::{CommandPalette, use_shortcuts};
pub use people::{People, PeopleFilter, PersonCard, SearchBox, Tags};
pub use popup::PopupButton;
pub use range::*;
pub use search_list::*;
pub use segments::*;
pub use sheet::SheetView;
pub use slides::Carousel;
pub use status::*;
pub use table::*;
pub use tasks::{TaskBoardView, Timeline};
pub use text_box::*;
pub use tooltip::*;
pub use transfer::*;
pub use tree::{PathBar, TreeView};
pub use turevia_shell::{NoticeLook, NoticePlace, NoticeStyle};

use turevia_theme::{Theme, output};

/// Temaların ve parçaların stili. İlk tema, seçim yapılmamışsa kullanılır.
/// The style of the themes and the parts. The first theme is used when no choice was made.
///
/// # Panics
///
/// Temanın kısa adında küçük harf, rakam ve tireden, yazı tipinin adında harf, rakam, boşluk ve
/// tireden başka karakter varsa durur.
/// Stops if the short name of the theme has a character other than lowercase letters, digits and
/// hyphens, or the font name one other than letters, digits, spaces and hyphens.
#[must_use]
pub fn style(themes: &[Theme]) -> String {
    output::css(themes) + include_str!("style.css")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tanımsız bir değişken, tarayıcının bütün satırı sessizce atmasına yol açar.
    /// An undefined variable makes the browser silently drop the whole line.
    #[test]
    fn every_variable_in_the_style_has_one_meaning() {
        let variables = output::css(&[Theme::TUREVIA]);
        for used in include_str!("style.css").split("var(").skip(1) {
            let name = &used[..used.find([')', ',']).expect("kapanan ayraç")];
            if name.starts_with("--tv-") {
                let count = variables.matches(&format!("{name}:")).count();
                assert_eq!(count, 1, "{name}");
            }
        }
    }
}
