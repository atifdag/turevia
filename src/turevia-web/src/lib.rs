//! Web sayfası için hazır ekran parçaları; Leptos ile yazılmıştır.\
//! Ready screen parts for web pages, written with Leptos.
//!
//! Düğmeden veri tablosuna, giriş ekranından iş panosuna kadar bir uygulamanın sayfasını kuran
//! parçalar buradadır. Hepsi klavyeyle ve ekran okuyucuyla kullanılır; Türkçe, İngilizce ve
//! Arapça hazır gelir, sağdan sola yazılan dillerde yerleşim kendiliğinden döner. Aynı parça
//! sunucuda da tarayıcıda da çizilir.\
//! The parts that make up the pages of an app are here, from a button to a data table and from a
//! sign-in screen to a task board. All of them work with a keyboard and a screen reader; Turkish,
//! English and Arabic are ready, and the layout turns around by itself in right-to-left languages.
//! The same part is drawn both on the server and in the browser.
//!
//! # Nasıl kullanılır / How to use it
//! * Uygulamada Leptos'un `csr`, `ssr` veya `hydrate` özelliğini seçin. `csr` yalnız tarayıcıda
//!   çizer; sunucuda hazırlanan sayfada sunucu `ssr`, tarayıcı `hydrate` ister.\
//!   Choose the `csr`, `ssr` or `hydrate` feature of Leptos in your app. `csr` draws only in the
//!   browser; for a page prepared on the server, the server needs `ssr` and the browser needs
//!   `hydrate`.
//! * [`style`] ile gelen stil yazısını sayfaya bir kez ekleyin.\
//!   Add the style text that [`style`] gives to the page once.
//! * Bütün parçaları [`ThemeRoot`] içine koyun. Temayı, açık veya koyu görünümü ve dili o
//!   belirler; bunlar değişince sayfa yeniden yüklenmez.\
//!   Put all parts into [`ThemeRoot`]. It decides the theme, the light or dark look and the
//!   language; the page is not loaded again when they change.
//! * Etiketleri [`text`] ile verin; dil değişince yazı da değişir.\
//!   Give the labels with [`text`]; when the language changes, the text changes too.
//!
//! ```
//! use leptos::prelude::*;
//! use turevia_messages::Words;
//! use turevia_theme::{ButtonKind, Icon, Look, Theme};
//! use turevia_web::{Button, Card, ThemeRoot, style, text};
//!
//! #[component]
//! fn App() -> impl IntoView {
//!     let look = RwSignal::new(Look::System);
//!     let saving = RwSignal::new(false);
//!     view! {
//!         <style inner_html=style(&Theme::ALL)></style>
//!         <ThemeRoot theme=Theme::TUREVIA look>
//!             <Card>
//!                 <Button
//!                     label=text(|w: &Words| w.save)
//!                     kind=ButtonKind::Primary
//!                     icon=Icon::Save
//!                     busy=saving
//!                     on_press=move || saving.set(true)
//!                 />
//!             </Card>
//!         </ThemeRoot>
//!     }
//! }
//! ```
//!
//! # Paketin bölümleri / What is inside
//! * Temel parçalar: [`Button`](fn@Button), [`IconButton`](fn@IconButton), [`Card`](fn@Card),
//!   [`Tabs`](fn@Tabs), [`Tooltip`](fn@Tooltip), [`Dialog`](fn@Dialog).\
//!   Basic parts: [`Button`](fn@Button), [`IconButton`](fn@IconButton), [`Card`](fn@Card),
//!   [`Tabs`](fn@Tabs), [`Tooltip`](fn@Tooltip), [`Dialog`](fn@Dialog).
//! * Form: [`FormView`](fn@FormView), [`FormField`](fn@FormField), [`TextBox`](fn@TextBox),
//!   [`Select`](fn@Select), [`Calendar`](fn@Calendar), [`FilePicker`](fn@FilePicker).\
//!   Forms: [`FormView`](fn@FormView), [`FormField`](fn@FormField), [`TextBox`](fn@TextBox),
//!   [`Select`](fn@Select), [`Calendar`](fn@Calendar), [`FilePicker`](fn@FilePicker).
//! * Veri: [`TableView`](fn@TableView), [`FilterBar`](fn@FilterBar), [`ChartView`](fn@ChartView),
//!   [`TreeView`](fn@TreeView), [`SheetView`](fn@SheetView), [`BoardView`](fn@BoardView).\
//!   Data: [`TableView`](fn@TableView), [`FilterBar`](fn@FilterBar), [`ChartView`](fn@ChartView),
//!   [`TreeView`](fn@TreeView), [`SheetView`](fn@SheetView), [`BoardView`](fn@BoardView).
//! * Uygulama çerçevesi: [`AppFrame`](fn@AppFrame), [`MenuButton`](fn@MenuButton),
//!   [`CommandPalette`](fn@CommandPalette), [`EntryScreen`](fn@EntryScreen), [`use_notices`].\
//!   Application frame: [`AppFrame`](fn@AppFrame), [`MenuButton`](fn@MenuButton),
//!   [`CommandPalette`](fn@CommandPalette), [`EntryScreen`](fn@EntryScreen), [`use_notices`].
//! * Hazır ekranlar: [`AgendaView`](fn@AgendaView), [`TaskBoardView`](fn@TaskBoardView),
//!   [`ChatView`](fn@ChatView), [`MailView`](fn@MailView), [`NotesView`](fn@NotesView),
//!   [`Timeline`](fn@Timeline).\
//!   Ready screens: [`AgendaView`](fn@AgendaView), [`TaskBoardView`](fn@TaskBoardView),
//!   [`ChatView`](fn@ChatView), [`MailView`](fn@MailView), [`NotesView`](fn@NotesView),
//!   [`Timeline`](fn@Timeline).

mod agenda;
mod app;
mod app_panes;
mod board;
mod button;
mod calendar;
mod chart;
mod chat;
mod choice;
mod css;
mod dialog;
mod edge;
mod entry;
mod entry_steps;
#[cfg(feature = "export")]
mod export;
mod fault;
mod files;
mod filter_bar;
mod flow;
mod form;
mod frame;
mod history;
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
mod remote;
mod renewal;
mod search_list;
mod segments;
mod settings;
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
pub use entry_steps::*;
#[cfg(feature = "export")]
pub use export::{ExportMenu, ExportRecords};
pub use fault::{FaultView, catch_crashes};
pub use files::*;
pub use filter_bar::*;
pub use flow::FlowEditor;
pub use form::*;
pub use frame::*;
pub use history::HistoryView;
pub use keep::{BrowserStore, provide_store, use_preferences, use_store};
pub use layout::*;
pub use look_menu::{LanguageMenu, LookMenu};
pub use menu::{ContextMenu, MenuButton, MenuItem, SplitButton};
pub use notes::NotesView;
pub use notice::{Notice, Notices, use_notices};
pub use palette::{CommandPalette, use_shortcuts};
pub use people::{People, PeopleFilter, PersonCard, SearchBox, Tags};
pub use popup::PopupButton;
pub use range::*;
pub use remote::Records;
pub use renewal::{Renewal, use_renewal};
pub use search_list::*;
pub use segments::*;
pub use settings::SettingsView;
pub use sheet::SheetView;
pub use slides::Carousel;
pub use status::*;
pub use table::*;
pub use tasks::{TaskBoardView, Timeline};
pub use text_box::*;
pub use tooltip::*;
pub use transfer::*;
pub use tree::{PathBar, TreeView};
pub use turevia_shell::{Crash, NoticeLook, NoticePlace, NoticeStyle, Preferences, Store};

use turevia_theme::{Theme, output};

/// Temaların ve parçaların stili. İlk tema, seçim yapılmamışsa kullanılır.\
/// The style of the themes and the parts. The first theme is used when no choice was made.
///
/// # Panics
///
/// Temanın kısa adında küçük harf, rakam ve tireden, yazı tipinin adında harf, rakam, boşluk ve
/// tireden başka karakter varsa durur.\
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
