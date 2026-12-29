//! Sohbet, e-posta ve not sayfaları. Göndermek taklittir.
//! The chat, email and notes pages. Sending is imitated.

use std::time::Duration;

use gallery_common::GalleryTexts;
use leptos::prelude::*;
use turevia::locale::DateTime;
use turevia::messages::Words;
use turevia::screens::{Chat, ChatMessage, Delivery, Folder, Mail, MailAct, Note};
use turevia::web::{ChatView, MailView, NotesView, Notice, Tag, use_locale, use_notices};

use crate::work::{TODAY, at};

/// Sohbet sayfası. İlk gönderilen ileti gitmez; yeniden deneme böyle görülür.
/// The chat page. The first message sent does not go, which shows trying again.
#[component]
pub fn Chats() -> impl IntoView {
    let locale = use_locale();
    let chats = RwSignal::new(sample_chats(GalleryTexts::of(&locale.get_untracked())));
    let find = move |chat: &str, work: &dyn Fn(&mut Chat)| {
        chats.try_update(|chats| {
            if let Some(chat) = chats.iter_mut().find(|one| one.id == chat) {
                work(chat);
            }
        });
    };
    let deliver = move |chat: String, message: String, to: Delivery| {
        let mark = move |delivery: Delivery| {
            find(&chat, &|chat: &mut Chat| {
                if let Some(one) = chat.messages.iter_mut().find(|one| one.id == message) {
                    one.delivery = delivery;
                }
            });
        };
        mark(Delivery::Sending);
        set_timeout(move || mark(to), Duration::from_millis(500));
    };
    let count = StoredValue::new(0_u8);
    let send = move |(chat, text): (String, String)| {
        count.update_value(|count| *count = count.wrapping_add(1));
        let id = format!("own-{}", count.get_value());
        find(&chat, &|chat: &mut Chat| {
            chat.messages.push(ChatMessage {
                id: id.clone(),
                from: None,
                text: text.clone(),
                at: at(25, 15, count.get_value() % 60),
                delivery: Delivery::Sending,
            });
        });
        let first = count.get_value() == 1;
        deliver(
            chat,
            id,
            if first {
                Delivery::Failed
            } else {
                Delivery::Read
            },
        );
    };
    view! {
        <ChatView
            id="chat"
            chats
            on_open=move |id: String| find(&id, &|chat: &mut Chat| chat.unread = 0)
            on_send=send
            on_retry=move |(chat, message)| deliver(chat, message, Delivery::Read)
            today=TODAY
        />
    }
}

fn sample_chats(texts: &GalleryTexts) -> Vec<Chat> {
    let said = |id: &str, from: Option<&str>, text: &str, at: DateTime| ChatMessage {
        id: id.to_owned(),
        from: from.map(ToOwned::to_owned),
        text: text.to_owned(),
        at,
        delivery: Delivery::Read,
    };
    let chat = |id: &str, name: &str, unread, messages| Chat {
        id: id.to_owned(),
        name: name.to_owned(),
        messages,
        unread,
    };
    vec![
        chat(
            "grace",
            "Grace Field",
            2,
            vec![
                said("1", None, texts.say_ready, at(24, 17, 10)),
                said("2", Some("Grace Field"), texts.say_time, at(25, 9, 12)),
                said("3", Some("Grace Field"), texts.say_slides, at(25, 9, 13)),
            ],
        ),
        chat(
            "team",
            texts.sales_team,
            0,
            vec![
                said("1", Some("Omar Salim"), texts.say_order, at(24, 11, 30)),
                said("2", None, texts.say_thanks, at(24, 11, 42)),
            ],
        ),
        chat(
            "deniz",
            "Deniz Kaya",
            0,
            vec![said(
                "1",
                Some("Deniz Kaya"),
                texts.say_ready,
                at(18, 8, 50),
            )],
        ),
    ]
}

/// E-posta sayfası.
/// The email page.
#[component]
pub fn Mails() -> impl IntoView {
    let locale = use_locale();
    let notices = use_notices();
    let mails = RwSignal::new(sample_mails(GalleryTexts::of(&locale.get_untracked())));
    let act = move |act: MailAct| {
        let words = Words::of(&locale.get_untracked());
        let said = match act {
            MailAct::Write => Some(words.write_mail),
            MailAct::Reply(_) => Some(words.reply),
            MailAct::Forward(_) => Some(words.forward),
            _ => None,
        };
        if let Some(said) = said {
            notices.show(Notice::success(said));
        }
        mails.update(|mails| act.apply(mails));
    };
    view! { <MailView id="mail" mails on_act=act today=TODAY /> }
}

fn sample_mails(texts: &GalleryTexts) -> Vec<Mail> {
    let mail = |id: &str, person: &str, subject: &str, text: &str, at, unread| Mail {
        id: id.to_owned(),
        folder: Folder::Inbox,
        person: person.to_owned(),
        subject: subject.to_owned(),
        text: text.to_owned(),
        at,
        unread,
        starred: false,
        files: Vec::new(),
    };
    let offer = texts.mail_offer_text;
    vec![
        Mail {
            files: vec!["teklif-2026.pdf".to_owned()],
            ..mail(
                "offer",
                "Omar Salim",
                texts.mail_offer,
                offer,
                at(25, 10, 5),
                true,
            )
        },
        Mail {
            starred: true,
            ..mail(
                "visit",
                "Grace Field",
                texts.event_visit,
                texts.say_time,
                at(24, 15, 20),
                false,
            )
        },
        mail(
            "training",
            "Deniz Kaya",
            texts.task_training,
            texts.say_ready,
            at(12, 9, 0),
            false,
        ),
        Mail {
            folder: Folder::Sent,
            ..mail(
                "thanks",
                "Omar Salim",
                texts.mail_offer,
                texts.say_thanks,
                at(25, 11, 0),
                false,
            )
        },
    ]
}

/// Notlar sayfası.
/// The notes page.
#[component]
pub fn Notes() -> impl IntoView {
    let locale = use_locale();
    let notes = RwSignal::new(sample_notes(GalleryTexts::of(&locale.get_untracked())));
    let tags = Signal::derive(move || {
        let texts = GalleryTexts::of(&locale.get());
        vec![
            Tag::new("sales", texts.label_sales, 0),
            Tag::new("legal", texts.legal, 4),
            Tag::new("it", texts.computing, 2),
        ]
    });
    let count = StoredValue::new(0_u32);
    let new_id = move |()| {
        count.update_value(|count| *count += 1);
        format!("new-{}", count.get_value())
    };
    view! {
        <NotesView
            id="notes"
            notes
            tags
            new_id
            on_act=move |act: turevia::screens::NoteAct| notes.update(|notes| act.apply(notes))
        />
    }
}

fn sample_notes(texts: &GalleryTexts) -> Vec<Note> {
    let note = |id: &str, title: &str, label: &str| Note {
        id: id.to_owned(),
        title: title.to_owned(),
        labels: vec![label.to_owned()],
        ..Note::default()
    };
    vec![
        Note {
            pinned: true,
            todos: vec![
                (texts.task_offer.to_owned(), true),
                (texts.event_call.to_owned(), false),
                (texts.task_contract.to_owned(), false),
            ],
            ..note("week", texts.note_week, "sales")
        },
        Note {
            text: texts.note_server_text.to_owned(),
            ..note("server", texts.task_server, "it")
        },
        Note {
            text: texts.say_slides.to_owned(),
            ..note("meeting", texts.event_meeting, "sales")
        },
        Note {
            archived: true,
            text: texts.say_order.to_owned(),
            ..note("old", texts.event_fair, "legal")
        },
    ]
}
