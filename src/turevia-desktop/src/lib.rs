//! Windows, macOS ve Linux uygulamaları için hazır ekran parçaları; Iced ile yazılmıştır.\
//! Ready screen parts for Windows, macOS and Linux apps, written with Iced.
//!
//! Düğme, form, tablo, grafik, menü ve hazır ekranlar web'deki parçalarla aynı kurallarla
//! çalışır; görünüşleri ve alışkanlıkları çalıştıkları işletim sistemine uyar. Iced klavyeyle
//! gezinmeyi ve ekran okuyucuyu kendisi bilmez; bu paket ikisini de ekler.\
//! Buttons, forms, tables, charts, menus and ready screens work by the same rules as the parts for
//! the web; their look and habits follow the operating system they run on. Iced itself does not
//! know about moving with the keyboard or about screen readers; this package adds both.
//!
//! # Nasıl kullanılır / How to use it
//! * [`Ui`] ile görünümü bir kez kurun: tema, açık veya koyu görünüm ve dil. Her parça onu alır.\
//!   Set up the look once with [`Ui`]: the theme, the light or dark look and the language. Every
//!   part takes it.
//! * Pencereyi [`window_settings`] ayarlarıyla açın ve ekranın tamamını [`Reader::screen`] ile
//!   sarın; ekran okuyucu parçaları böyle tanır.\
//!   Open the window with the [`window_settings`] and wrap the whole screen with
//!   [`Reader::screen`]; this is how a screen reader gets to know the parts.
//! * [`tabs`] ile Tab tuşunu dinleyin, gelen değeri [`tab`] işlevine verin.\
//!   Listen to the Tab key with [`tabs`] and give the value that arrives to [`tab`].
//! * Kendi çizdiğiniz bir parçayı [`Part`] ile sarın; adını ekran okuyucu okur, klavye onu bulur.\
//!   Wrap a part you draw yourself with [`Part`]; the screen reader reads its name and the keyboard
//!   finds it.
//!
//! ```
//! use iced::Element;
//! use turevia_desktop::{Button, Ui};
//! use turevia_messages::Words;
//! use turevia_theme::{ButtonKind, Icon, Theme};
//!
//! #[derive(Clone)]
//! enum Message {
//!     Save,
//! }
//!
//! fn view<'a>(saving: bool) -> Element<'a, Message> {
//!     let ui = Ui::new(Theme::TUREVIA, false);
//!     let save = Button::new(&ui, Words::of(&ui.locale).save)
//!         .kind(ButtonKind::Primary)
//!         .icon(Icon::Save)
//!         .busy(saving)
//!         .on_press(Message::Save);
//!     ui.card(save).into()
//! }
//! # let _ = view(false);
//! ```
//!
//! # Paketin bölümleri / What is inside
//! * Temel parçalar: [`Button`], [`Segments`], [`Tabs`], [`Dialog`], [`Notices`].\
//!   Basic parts: [`Button`], [`Segments`], [`Tabs`], [`Dialog`], [`Notices`].
//! * Form: [`FormView`], [`TextBox`], [`PasswordBox`], [`Select`], [`DateBox`], [`FilePicker`].\
//!   Forms: [`FormView`], [`TextBox`], [`PasswordBox`], [`Select`], [`DateBox`], [`FilePicker`].
//! * Veri: [`TableView`], [`FilterBar`], [`ChartView`], [`TreeView`], [`SheetView`],
//!   [`BoardView`].\
//!   Data: [`TableView`], [`FilterBar`], [`ChartView`], [`TreeView`], [`SheetView`], [`BoardView`].
//! * Uygulama çerçevesi: [`AppFrame`], [`MenuButton`], [`EntryScreen`], [`SplashScreen`].\
//!   Application frame: [`AppFrame`], [`MenuButton`], [`EntryScreen`], [`SplashScreen`].
//! * Hazır ekranlar: [`AgendaView`], [`TaskBoardView`], [`ChatView`], [`MailView`],
//!   [`NotesView`], [`CodeEditor`].\
//!   Ready screens: [`AgendaView`], [`TaskBoardView`], [`ChatView`], [`MailView`], [`NotesView`],
//!   [`CodeEditor`].
//!
//! # Seçmeli özellikler / Optional features
//! * `gpu`: ekranı ekran kartıyla çizer; kart kullanılamazsa işlemci çizer. Açılmazsa çizim
//!   yöntemini uygulama Iced'in özelliklerinden seçer.\
//!   `gpu`: draws the screen with the graphics card; if the card cannot be used, the processor
//!   draws. If it is off, the app chooses how to draw from the features of Iced.
//! * `export`: Excel'e aktarma ve yazdırma menüsünü ekler.\
//!   `export`: adds the menu for exporting to Excel and printing.
//! * `vault`: oturum anahtarlarını işletim sisteminin şifreli kasasında tutan [`Vault`] parçasını açar.\
//!   `vault`: opens [`Vault`], which keeps session keys in the encrypted vault of the operating system.

mod agenda;
mod app_frame;
mod app_layout;
mod app_panes;
mod bar;
mod board;
mod button;
mod calendar;
mod carry;
mod cells;
mod chart;
mod chat;
mod choice;
mod code;
mod color_box;
mod console;
mod dialog;
mod edge;
mod edit_menu;
mod entry;
mod entry_steps;
#[cfg(feature = "export")]
mod export;
mod fault;
mod files;
mod filter_bar;
mod flow;
mod focus;
mod form;
mod frame;
mod grid;
mod history;
mod inbox;
mod layout;
mod list;
mod local;
mod log;
mod long_text;
mod look_menu;
mod mail;
mod menu;
mod motion;
mod nav;
mod notes;
mod notice;
mod opener;
mod over;
mod pad;
mod page;
mod palette;
mod panes;
mod part;
mod people;
mod popup;
mod range;
mod reader;
mod remote;
mod row;
mod rtl;
mod screen;
mod segments;
mod session;
mod setting;
mod shade;
mod sheet;
mod sheet_cells;
mod short;
mod shortcuts;
mod slides;
mod status;
mod stay;
mod system;
mod table;
mod tabs;
mod tasks;
mod text_box;
mod tiles;
mod timed;
mod timeline;
mod transfer;
mod tree;
mod typed;
mod ui;
mod watch;
mod window;
mod wrap;

pub use agenda::AgendaView;
pub use app_frame::AppFrame;
pub use bar::Tool;
pub use board::BoardView;
pub use button::Button;
pub use calendar::{DateBox, DayLimits, Moment};
pub use chart::ChartView;
pub use chat::ChatView;
pub use choice::{Checkbox, Checks, Options, Radios};
pub use code::CodeEditor;
pub use color_box::ColorBox;
pub use console::ConsoleView;
pub use dialog::Dialog;
pub use entry::{EntryScreen, SignIn, SignInForm, SplashScreen};
pub use entry_steps::{
    AuthenticatorSetup, CodeForm, DeviceList, InvitationForm, NewPasswordForm, ResetForm,
    TenantChoice,
};
pub use files::{FileEvent, FilePicker};
pub use filter_bar::FilterBar;
pub use flow::FlowEditor;
pub use focus::{focus, tab, tabs};
pub use form::{FormAnswer, FormEvent, FormField, FormView, add_files};
pub use frame::Naming;
pub use grid::Grid;
pub use history::HistoryView;
pub use list::{SearchChecks, SearchSelect, Select};
pub use log::LogView;
pub use long_text::LongText;
pub use mail::MailView;
pub use menu::{ContextMenu, MenuButton, MenuItem, SplitButton};
pub use notes::NotesView;
pub use notice::{Notice, NoticeEvent, Notices};
pub use page::Collapse;
pub use panes::PanelView;
pub use part::Part;
pub use people::PeopleFilter;
pub use range::Range;
pub use reader::{answer, read};
pub use remote::{all_records, ask_records};
pub use row::Row;
pub use screen::Reader;
pub use segments::Segments;
pub use session::session_clock;
pub use setting::SettingsView;
pub use sheet::SheetView;
pub use slides::Carousel;
#[cfg(feature = "export")]
pub use system::Export;
#[cfg(feature = "vault")]
pub use system::Vault;
pub use system::{FileStore, Settings, glass, settings, system_locale};
pub use table::TableView;
pub use tabs::Tabs;
pub use tasks::TaskBoardView;
pub use text_box::{PasswordBox, TextBox};
pub use timeline::Timeline;
pub use transfer::Transfer;
pub use tree::TreeView;
pub use turevia_shell::{Crash, NoticeLook, NoticePlace, NoticeStyle};
pub use ui::Ui;
pub use window::{WindowWork, window_settings};

pub use accesskit::Role;
