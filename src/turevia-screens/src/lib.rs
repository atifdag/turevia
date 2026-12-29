//! Hazır ekranların davranışı: takvim, iş panosu, akış, onay akışı, yazışma, e-posta, notlar ve kayan
//! kartlar.
//! The behavior of the ready screens: calendar, task board, stream, approval flow, chat, email, notes and sliding
//! cards.

mod agenda;
mod chat;
mod day;
mod flow;
mod mailbox;
mod notes;
mod slides;
mod tasks;

pub use agenda::{Agenda, Event, Strip, Week};
pub use chat::{Chat, ChatGroup, ChatList, ChatMessage, Delivery};
pub use day::{DayName, by_day};
pub use flow::{Flow, FlowPlace, FlowStep, StepKind};
pub use mailbox::{Folder, Mail, MailAct, MailShow, Mailbox};
pub use notes::{Note, NoteAct, NoteList};
pub use slides::Slides;
pub use tasks::{Priority, TaskBoard, TaskColumn, TaskStep};
