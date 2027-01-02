//! Hazır ekranların ekran çizmeyen bölümü: takvim, iş panosu, onay akışı, yazışma, e-posta ve
//! ötekiler.\
//! The part of the ready screens that draws no screen: calendar, task board, approval flow, chat,
//! email and others.
//!
//! Çoğu iş uygulamasında aynı ekranlar vardır: toplantıların durduğu bir takvim, kartların
//! sütunlar arasında taşındığı bir pano, imza bekleyen bir belge. Bu paket onların kurallarını
//! taşır. Hangi olay hangi güne düşer, kart nereye taşınabilir, belge kimi bekler, listede ne
//! görünür soruları burada yanıtlanır; ekranı web ve masaüstü parçaları çizer. Kayıtları uygulama
//! saklar.\
//! Most business apps have the same screens: a calendar of meetings, a board where cards move
//! between columns, a document waiting for a signature. This package carries their rules. Which
//! event falls on which day, where a card can move, whom a document waits for and what is seen in a
//! list are answered here; the web and desktop parts draw the screen. The app stores the records.
//!
//! # Paketin bölümleri / What is inside
//! * [`Agenda`]: olayların aylık takvimi; birkaç gün süren olay haftalara bölünür.\
//!   [`Agenda`]: a monthly calendar of events; an event of several days is divided into weeks.
//! * [`TaskBoard`]: kartları sürükleyerek veya klavyeyle taşınan iş panosu.\
//!   [`TaskBoard`]: a task board whose cards are moved by dragging or with the keyboard.
//! * [`Flow`]: onay, imza, inceleme ve bilgi adımlarından geçen belge.\
//!   [`Flow`]: a document that goes through steps of approval, signature, review and information.
//! * [`ChatList`] ve [`Chat`]: sohbet listesi ve kişiye göre öbeklenen iletiler.\
//!   [`ChatList`] and [`Chat`]: the list of chats and the messages grouped by person.
//! * [`Mailbox`]: klasörleri, araması ve süzgeciyle e-posta kutusu.\
//!   [`Mailbox`]: a mailbox with its folders, search and filter.
//! * [`NoteList`]: sabitlenen, etiketlenen ve arşivlenen notlar.\
//!   [`NoteList`]: notes that are pinned, labelled and archived.
//! * [`Moment`] ve [`by_day`]: günlere bölünen zaman çizelgesi.\
//!   [`Moment`] and [`by_day`]: a timeline divided into days.
//! * [`SettingGroup`] ve [`SettingLine`]: ayar ekranının bölümleri ve satırları.\
//!   [`SettingGroup`] and [`SettingLine`]: the parts and rows of the settings screen.
//! * [`SignedDevice`], [`CodeWay`] ve [`QrCode`]: açık oturumlar, doğrulama kodunun yolları ve karekod.\
//!   [`SignedDevice`], [`CodeWay`] and [`QrCode`]: open sessions, the ways of a verification code and the QR
//!   code.
//! * [`Slides`]: yana kayan kartlar.\
//!   [`Slides`]: cards that slide sideways.
//! * [`CodeLines`], [`Console`] ve [`Log`]: renklendirilen kod, komut yazılan konsol ve günlük.\
//!   [`CodeLines`], [`Console`] and [`Log`]: colored code, a console for typing commands and a log.
//!
//! # Örnek / Example
//! Üç gün süren bir olay takvimde her günün altında görünür:\
//! An event of three days is seen under each of its days in the calendar:
//!
//! ```
//! use turevia_locale::{Date, Locale, Weekday};
//! use turevia_messages::Words;
//! use turevia_screens::{Agenda, Event};
//!
//! let day = |day| Date::new(2026, 5, day).unwrap();
//! let title = Words::of(&Locale::TURKISH).notes;
//! let events = [Event::days("visit", title, day(5), day(7))];
//! assert_eq!(Agenda::on(&events, day(6)).len(), 1);
//! assert_eq!(Agenda::on(&events, day(8)).len(), 0);
//!
//! let mut agenda = Agenda::new(day(6), Weekday::Monday);
//! agenda.turn(1);
//! assert_eq!(agenda.day().month(), 6);
//! ```

mod agenda;
mod chat;
mod code;
mod console;
mod day;
mod device;
mod entry;
mod flow;
mod log;
mod mailbox;
mod moment;
mod notes;
mod people;
mod qr;
mod setting;
mod slides;
mod tasks;

pub use agenda::{Agenda, Event, Strip, Week};
pub use chat::{Chat, ChatGroup, ChatList, ChatMessage, Delivery};
pub use code::{CodeLines, CodePart, Language};
pub use console::{Console, ConsoleKind, Recall};
pub use day::{DayName, by_day, short_moment};
pub use device::{CodeWay, SignedDevice, device_name, is_phone};
pub use entry::{
    LEAST_PASSWORD, code_form, invitation_detail, invitation_form, new_password_form,
    password_help, reset_form, sign_in_form, spaced_key,
};
pub use flow::{Flow, FlowPlace, FlowStep, StepKind};
pub use log::{Log, LogLevel, LogLine};
pub use mailbox::{Folder, Mail, MailAct, MailShow, Mailbox};
pub use moment::{Change, Moment};
pub use notes::{Note, NoteAct, NoteList};
pub use people::{Person, Tag};
pub use qr::QrCode;
pub use setting::{SettingGroup, SettingLine};
pub use slides::Slides;
pub use tasks::{Priority, TaskBoard, TaskCard, TaskColumn, TaskStep};
