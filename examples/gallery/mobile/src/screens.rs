//! Hazır ekranların örnek verileri.
//! The sample data of the ready screens.

use std::sync::Arc;

use gallery_common::{
    GalleryTexts, ME, TODAY, at, column_title, event_color, events, first_board, moments,
    note_tags, ready_flow, sample_chats, sample_mails, sample_notes, tasks, team,
};
use turevia_mobile::{
    Day, Language, PhoneAgenda, PhoneBoard, PhoneChats, PhoneFlow, PhoneMails, PhoneNotes,
    PhonePerson, StreamDay, stream_days,
};
use turevia_screens::{Chat, ChatMessage, Delivery, TaskCard};

/// Örneğin “bugün”ü; ekran görüntüsü her gün aynı kalsın diye sabittir.
/// “Today” of the example; it is fixed so that the picture of the screen stays the same every day.
#[must_use]
#[uniffi::export]
pub fn sample_today() -> Day {
    TODAY.into()
}

/// Uygulamayı kullanan kişi.
/// The person using the app.
#[must_use]
#[uniffi::export]
pub fn sample_me() -> String {
    ME.to_owned()
}

/// Ekip.
/// The team.
#[must_use]
#[uniffi::export]
pub fn sample_team() -> Vec<PhonePerson> {
    team().iter().map(Into::into).collect()
}

fn titles(texts: &GalleryTexts) -> Vec<(String, String)> {
    let board = first_board();
    let columns = board.columns().iter();
    columns
        .map(|column| {
            (
                column.id.clone(),
                column_title(&column.id, texts).to_owned(),
            )
        })
        .collect()
}

fn cards(texts: &GalleryTexts) -> Vec<(String, TaskCard)> {
    let tasks = tasks().into_iter();
    tasks
        .map(|task| (task.id.clone(), task.card(texts)))
        .collect()
}

/// İş panosu.
/// The task board.
#[must_use]
#[uniffi::export]
pub fn task_board(language: &Language) -> Arc<PhoneBoard> {
    let texts = GalleryTexts::of(&language.locale());
    let board = PhoneBoard::new(first_board(), titles(texts), cards(texts));
    Arc::new(board)
}

/// Panonun yazılarını verilen dilde yeniden yazar.
/// Writes the texts of the board again in the given language.
#[uniffi::export]
pub fn fill_tasks(board: &PhoneBoard, language: &Language) {
    let texts = GalleryTexts::of(&language.locale());
    board.fill(titles(texts), cards(texts));
}

/// Olay takvimi.
/// The event calendar.
#[must_use]
#[uniffi::export]
pub fn event_agenda(language: &Language) -> Arc<PhoneAgenda> {
    let events = events(GalleryTexts::of(&language.locale()));
    Arc::new(PhoneAgenda::new(TODAY, events, event_color))
}

/// Olayları verilen dilde yeniden yazar.
/// Writes the events again in the given language.
#[uniffi::export]
pub fn fill_events(agenda: &PhoneAgenda, language: &Language) {
    agenda.fill(events(GalleryTexts::of(&language.locale())));
}

/// Son işler; `older`, eski kayıtların da geldiğini söyler. Kişi verilirse yalnız onların kayıtları.
/// The latest events; `older` tells that the old records have come too. Only the records of the given
/// people, if any are given.
#[must_use]
#[uniffi::export]
pub fn recent_work(language: &Language, older: bool, people: &[String]) -> Vec<StreamDay> {
    let locale = language.locale();
    let mut records = moments(&locale, older);
    records.retain(|one| {
        let person = one.person.as_ref();
        people.is_empty() || person.is_some_and(|person| people.contains(&person.name))
    });
    stream_days(&records, TODAY, &locale)
}

/// Kısa adı verilen hazır akış.
/// The ready flow with the given short name.
#[must_use]
#[uniffi::export]
pub fn sample_flow(kind: &str) -> Arc<PhoneFlow> {
    Arc::new(PhoneFlow::new(ready_flow(kind), team()))
}

/// Yazışmalar.
/// The chats.
#[must_use]
#[uniffi::export]
pub fn office_chats(language: &Language) -> Arc<PhoneChats> {
    let texts = GalleryTexts::of(&language.locale());
    Arc::new(PhoneChats::new(sample_chats(texts)))
}

/// Kullanıcının yazdığını sohbete ekler ve iletinin kısa adını verir.
/// Adds what the user wrote to the chat and returns the short name of the message.
#[must_use]
#[uniffi::export]
pub fn send_message(chats: &PhoneChats, chat: &str, text: String) -> String {
    chats.with(|chats| {
        let own = chats.iter().flat_map(|chat| &chat.messages);
        let sent = own.filter(|one| one.id.starts_with("own-")).count() + 1;
        let id = format!("own-{sent}");
        let minute = u8::try_from(sent % 60).unwrap_or(0);
        let message = ChatMessage {
            id: id.clone(),
            from: None,
            text,
            at: at(25, 15, minute),
            delivery: Delivery::Sending,
        };
        if let Some(chat) = chats.iter_mut().find(|one| one.id == chat) {
            chat.messages.push(message);
        }
        id
    })
}

/// Sunucunun yanıtı taklittir. İlk ileti gitmez; yeniden deneme böyle görülür.
/// The answer of the server is imitated. The first message does not go, which shows trying again.
#[uniffi::export]
pub fn deliver_message(chats: &PhoneChats, chat: &str, message: &str, again: bool) {
    let failed = message == "own-1" && !again;
    let delivery = if failed {
        Delivery::Failed
    } else {
        Delivery::Read
    };
    chats.with(|chats| mark(chats, chat, message, delivery));
}

/// İletiyi yeniden gönderilen sayar.
/// Counts the message as being sent again.
#[uniffi::export]
pub fn retry_message(chats: &PhoneChats, chat: &str, message: &str) {
    chats.with(|chats| mark(chats, chat, message, Delivery::Sending));
}

fn mark(chats: &mut [Chat], chat: &str, message: &str, delivery: Delivery) {
    let chat = chats.iter_mut().filter(|one| one.id == chat);
    let mut messages = chat.flat_map(|chat| &mut chat.messages);
    if let Some(own) = messages.find(|one| one.id == message) {
        own.delivery = delivery;
    }
}

/// E-postalar.
/// The emails.
#[must_use]
#[uniffi::export]
pub fn office_mails(language: &Language) -> Arc<PhoneMails> {
    let texts = GalleryTexts::of(&language.locale());
    Arc::new(PhoneMails::new(sample_mails(texts)))
}

/// Notlar.
/// The notes.
#[must_use]
#[uniffi::export]
pub fn office_notes(language: &Language) -> Arc<PhoneNotes> {
    let texts = GalleryTexts::of(&language.locale());
    let notes = PhoneNotes::new(sample_notes(texts), note_tags(texts));
    Arc::new(notes)
}

/// Etiketlerin adını verilen dilde yeniden yazar.
/// Writes the names of the labels again in the given language.
#[uniffi::export]
pub fn fill_labels(notes: &PhoneNotes, language: &Language) {
    notes.set_tags(note_tags(GalleryTexts::of(&language.locale())));
}
