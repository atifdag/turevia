//! Örnek sohbetler, e-postalar ve notlar.
//! Sample chats, emails and notes.

use turevia_locale::DateTime;
use turevia_screens::{Chat, ChatMessage, Delivery, Folder, Mail, Note, Tag};

use crate::{GalleryTexts, at};

/// Örnek sohbetler.
/// Sample chats.
pub fn sample_chats(texts: &GalleryTexts) -> Vec<Chat> {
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

/// Örnek e-postalar.
/// Sample emails.
pub fn sample_mails(texts: &GalleryTexts) -> Vec<Mail> {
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

/// Örnek notlar.
/// Sample notes.
pub fn sample_notes(texts: &GalleryTexts) -> Vec<Note> {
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

/// Notların etiketleri.
/// The labels of the notes.
pub fn note_tags(texts: &GalleryTexts) -> Vec<Tag> {
    vec![
        Tag::new("sales", texts.label_sales, 0),
        Tag::new("legal", texts.legal, 4),
        Tag::new("it", texts.computing, 2),
    ]
}
