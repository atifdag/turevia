//! Yazışma: sohbetlerin listesi ve iletilerin öbekleri.\
//! Chat: the list of the chats and the groups of messages.

use turevia_locale::search::find;
use turevia_locale::{Date, DateTime};
use turevia_messages::Words;

/// İletinin gidişi.\
/// The delivery of a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Delivery {
    /// Gönderiliyor.\
    /// Being sent.
    Sending,
    /// Gitti.\
    /// Sent.
    #[default]
    Sent,
    /// Okundu.\
    /// Read.
    Read,
    /// Gönderilemedi.\
    /// Could not be sent.
    Failed,
}

impl Delivery {
    /// Kullanıcının gördüğü adı.\
    /// The name the user sees.
    #[must_use]
    pub const fn name(self, words: &Words) -> &'static str {
        match self {
            Self::Sending => words.sending,
            Self::Sent => words.sent,
            Self::Read => words.read,
            Self::Failed => words.not_sent,
        }
    }
}

/// Bir ileti.\
/// A message.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ChatMessage {
    /// Değişmeyen kısa adı.\
    /// Its short name that never changes.
    pub id: String,
    /// Yazanın adı; kullanıcının kendisiyse yoktur.\
    /// The name of the writer; none if it is the user.
    pub from: Option<String>,
    /// Yazılan.\
    /// What was written.
    pub text: String,
    /// Yazıldığı an.\
    /// The moment it was written.
    pub at: DateTime,
    /// Gidişi.\
    /// Its delivery.
    pub delivery: Delivery,
}

/// Art arda gelen, aynı kişinin aynı gün yazdığı iletiler.\
/// Messages one after the other that the same person wrote on the same day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatGroup<'a> {
    /// Öbek yeni bir gün başlatıyorsa o gün.\
    /// The day if the group starts a new one.
    pub day: Option<Date>,
    /// Yazanın adı; kullanıcının kendisiyse yoktur.\
    /// The name of the writer; none if it is the user.
    pub from: Option<&'a str>,
    /// İletiler.\
    /// The messages.
    pub messages: Vec<&'a ChatMessage>,
}

/// Bir sohbet.\
/// A chat.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Chat {
    /// Değişmeyen kısa adı.\
    /// Its short name that never changes.
    pub id: String,
    /// Kişinin veya topluluğun adı.\
    /// The name of the person or the group.
    pub name: String,
    /// İletiler, eskiden yeniye.\
    /// The messages from old to new.
    pub messages: Vec<ChatMessage>,
    /// Okunmamış ileti sayısı.\
    /// The number of unread messages.
    pub unread: u32,
}

impl Chat {
    /// İletilerin öbekleri. Gün değişince veya yazan değişince yeni öbek başlar.\
    /// The groups of the messages. A new group starts when the day or the writer changes.
    #[must_use]
    pub fn groups(&self) -> Vec<ChatGroup<'_>> {
        let mut groups: Vec<ChatGroup<'_>> = Vec::new();
        let mut day = None;
        for message in &self.messages {
            let new_day = day != Some(message.at.date);
            let from = message.from.as_deref();
            match groups.last_mut() {
                Some(last) if !new_day && last.from == from => last.messages.push(message),
                _ => groups.push(ChatGroup {
                    day: new_day.then_some(message.at.date),
                    from,
                    messages: vec![message],
                }),
            }
            day = Some(message.at.date);
        }
        groups
    }
}

/// Sohbet listesinin araması, süzgeci ve açık sohbeti.\
/// The search and the filter of the chat list and the open chat.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ChatList {
    /// Aranan.\
    /// What is searched for.
    pub query: String,
    /// Yalnız okunmamışlar mı?\
    /// Only the unread ones?
    pub unread: bool,
    /// Açık sohbetin kısa adı.\
    /// The short name of the open chat.
    pub open: Option<String>,
}

impl ChatList {
    /// Aramaya uyan sohbetler, son iletisi yeni olan üstte. Arama ada ve iletilere bakar.\
    /// The chats that match the search with the newest last message on top. The search looks at
    /// the name and the messages.
    #[must_use]
    pub fn found<'a>(&self, chats: &'a [Chat]) -> Vec<&'a Chat> {
        let query = self.query.trim();
        let holds = |chat: &&Chat| {
            let open = self.open.as_deref() == Some(chat.id.as_str());
            let mut texts = chat.messages.iter().map(|message| &message.text);
            (!self.unread || chat.unread > 0 || open)
                && (query.is_empty()
                    || find(&chat.name, query).is_some()
                    || texts.any(|text| find(text, query).is_some()))
        };
        let mut found: Vec<_> = chats.iter().filter(holds).collect();
        found.sort_by_key(|chat| std::cmp::Reverse(chat.messages.last().map(|last| last.at)));
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(id: &str, from: Option<&str>, at: &str) -> ChatMessage {
        ChatMessage {
            id: id.to_owned(),
            from: from.map(str::to_owned),
            text: format!("ileti {id}"),
            at: at.parse().unwrap(),
            delivery: Delivery::Sent,
        }
    }

    fn chat(id: &str, unread: u32, messages: Vec<ChatMessage>) -> Chat {
        Chat {
            id: id.to_owned(),
            name: format!("Kişi {id}"),
            messages,
            unread,
        }
    }

    /// Her iletide ad ve gün yinelenirse yazışma okunmaz. Aynı kişinin ardışık, başka kişinin ve
    /// ertesi günün iletileri verilir; kümelere ve gün başlıklarına bakılır.
    /// If the name and day are repeated on every message, a chat is hard to read. Messages in a row
    /// from one person, from another and from the next day are given; the groups and day headings
    /// are checked.
    #[test]
    fn messages_are_grouped_by_writer_and_day() {
        let chat = chat(
            "a",
            0,
            vec![
                message("1", Some("Ada"), "2026-12-24T10:00"),
                message("2", Some("Ada"), "2026-12-24T10:01"),
                message("3", None, "2026-12-24T10:02"),
                message("4", None, "2026-12-25T09:00"),
            ],
        );
        let groups = chat.groups();
        let sizes: Vec<_> = groups.iter().map(|group| group.messages.len()).collect();
        assert_eq!(sizes, [2, 1, 1]);
        let days: Vec<_> = groups.iter().map(|group| group.day.is_some()).collect();
        assert_eq!(days, [true, false, true]);
    }

    /// Okunmamışlar süzülürken açılan yazışma okundu diye elin altından kaybolmamalı. Süzgeç
    /// açılır, okunmuş bir yazışma seçilir ve arama yapılır.
    /// While unread chats are filtered, the opened one must not vanish because it was read. The
    /// filter is turned on, a read chat is opened and a search is made.
    #[test]
    fn open_chat_stays_in_the_unread_list() {
        let chats = [
            chat("a", 0, vec![message("1", None, "2026-12-24T10:00")]),
            chat("b", 2, vec![message("2", None, "2026-12-25T10:00")]),
            chat("c", 0, vec![]),
        ];
        let mut list = ChatList::default();
        let ids = |list: &ChatList| {
            list.found(&chats)
                .iter()
                .map(|chat| chat.id.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(ids(&list), ["b", "a", "c"]);
        list.unread = true;
        assert_eq!(ids(&list), ["b"]);
        list.open = Some("a".to_owned());
        assert_eq!(ids(&list), ["b", "a"]);
        list.query = "İLETİ 1".to_owned();
        assert_eq!(ids(&list), ["a"]);
    }
}
