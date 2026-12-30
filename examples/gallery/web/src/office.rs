//! Sohbet, e-posta ve not sayfaları. Göndermek taklittir.
//! The chat, email and notes pages. Sending is imitated.

use std::time::Duration;

use gallery_common::{
    GalleryTexts, TODAY, at, note_tags, sample_chats, sample_mails, sample_notes,
};
use leptos::prelude::*;
use turevia::messages::Words;
use turevia::screens::{Chat, ChatMessage, Delivery, MailAct};
use turevia::web::{ChatView, MailView, NotesView, Notice, use_locale, use_notices};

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

/// Notlar sayfası.
/// The notes page.
#[component]
pub fn Notes() -> impl IntoView {
    let locale = use_locale();
    let notes = RwSignal::new(sample_notes(GalleryTexts::of(&locale.get_untracked())));
    let tags = Signal::derive(move || note_tags(GalleryTexts::of(&locale.get())));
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
