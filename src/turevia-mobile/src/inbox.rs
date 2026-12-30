//! Yazışmayı ve e-posta kutusunu telefonun ekranına açar.
//! Opens chat and the mailbox to the phone's screen.

use std::sync::{Mutex, MutexGuard, PoisonError};

use turevia_locale::DateTime;
use turevia_locale::Locale;
use turevia_messages::Words;
use turevia_screens::{
    Chat, ChatGroup, ChatList, DayName, Delivery, Folder, Mail, MailAct, MailShow, Mailbox,
    short_moment,
};

use crate::people::{given, told};
use crate::{Day, Language, TableOption};

/// Sohbetin veya e-postanın listedeki satırı.
/// The row of a chat or an email in the list.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct InboxLine {
    /// Kısa adı.
    /// The short name.
    pub id: String,
    /// Kişinin adı.
    /// The name of the person.
    pub name: String,
    /// Zamanı.
    /// The time.
    pub time: String,
    /// Konusu; sohbette yoktur.
    /// The subject; none in a chat.
    pub subject: Option<String>,
    /// Son iletinin veya metnin başı, tek satırda.
    /// The start of the last message or the text, on one line.
    pub text: String,
    /// Okunmamış ileti sayısı.
    /// The number of unread messages.
    pub unread: i32,
    /// Yıldızlı mı?
    /// Is it starred?
    pub starred: bool,
    /// Ekli dosyası var mı?
    /// Does it have an attached file?
    pub has_files: bool,
    /// Açık olan mı?
    /// Is it the open one?
    pub open: bool,
    /// Ekran okuyucunun okuduğu.
    /// What the screen reader reads.
    pub told: String,
}

/// Açık sohbet.
/// The open chat.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ChatPage {
    /// Kısa adı.
    /// The short name.
    pub id: String,
    /// Kişinin veya topluluğun adı.
    /// The name of the person or the group.
    pub name: String,
    /// İletilerin öbekleri, eskiden yeniye.
    /// The groups of the messages, from old to new.
    pub groups: Vec<ChatRun>,
}

/// Aynı kişinin aynı gün art arda yazdıkları.
/// What the same person wrote one after the other on the same day.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ChatRun {
    /// Öbek yeni bir gün başlatıyorsa o günün adı.
    /// The name of the day if the group starts a new one.
    pub day: Option<String>,
    /// Yazanın adı; kullanıcının kendisiyse yoktur.
    /// The name of the writer; none if it is the user.
    pub from: Option<String>,
    /// İletiler.
    /// The messages.
    pub messages: Vec<ChatLine>,
}

/// Bir ileti.
/// A message.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ChatLine {
    /// Kısa adı.
    /// The short name.
    pub id: String,
    /// Yazılan.
    /// What was written.
    pub text: String,
    /// Saati ve kullanıcının kendi iletisinde gidişi.
    /// The time and, for the user's own message, its delivery.
    pub note: String,
    /// Gönderilemedi mi?
    /// Could it not be sent?
    pub failed: bool,
}

/// Telefondaki yazışma. Uygulamanın Rust bölümü kurar, ekran çizer.
/// Chat on the phone. The Rust part of the app builds it and the screen draws it.
#[derive(Debug, uniffi::Object)]
pub struct PhoneChats {
    inner: Mutex<(ChatList, Vec<Chat>)>,
}

impl PhoneChats {
    /// Verilen sohbetlerle kurar.
    /// Builds it with the given chats.
    #[must_use]
    pub fn new(chats: Vec<Chat>) -> Self {
        Self {
            inner: Mutex::new((ChatList::default(), chats)),
        }
    }

    /// Rust'ta sohbetlere doğrudan ulaşır; gelen ileti böyle eklenir.
    /// Reaches the chats directly in Rust; an incoming message is added this way.
    pub fn with<T>(&self, act: impl FnOnce(&mut Vec<Chat>) -> T) -> T {
        act(&mut self.lock().1)
    }

    fn lock(&self) -> MutexGuard<'_, (ChatList, Vec<Chat>)> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[uniffi::export]
impl PhoneChats {
    /// Görünen sohbetler, son yazışılan üstte.
    /// The chats that are seen, with the latest one on top.
    pub fn lines(&self, language: &Language, today: Day) -> Vec<InboxLine> {
        let ((list, chats), locale) = (&*self.lock(), language.locale());
        let words = Words::of(&locale);
        let line = |chat: &Chat| {
            let last = chat.messages.last();
            let text = last.map(|last| one_line(&last.text)).unwrap_or_default();
            let time = last.map(|last| short_moment(last.at, given(Some(today)), &locale));
            let time = time.unwrap_or_default();
            let unread = match chat.unread {
                0 => String::new(),
                count => format!("{count} {}", words.unread),
            };
            InboxLine {
                id: chat.id.clone(),
                name: chat.name.clone(),
                told: told([chat.name.clone(), time.clone(), text.clone(), unread]),
                time,
                subject: None,
                text,
                unread: i32::try_from(chat.unread).unwrap_or(i32::MAX),
                starred: false,
                has_files: false,
                open: list.open.as_ref() == Some(&chat.id),
            }
        };
        list.found(chats).into_iter().map(line).collect()
    }

    /// Adda ve iletilerde arar.
    /// Searches the names and the messages.
    pub fn search(&self, query: String) {
        self.lock().0.query = query;
    }

    /// Yalnız okunmamışları gösterir veya hepsine döner.
    /// Shows only the unread ones or goes back to all.
    pub fn show_unread(&self, unread: bool) {
        self.lock().0.unread = unread;
    }

    /// Yalnız okunmamışlar mı görünüyor?
    /// Are only the unread ones shown?
    pub fn shows_unread(&self) -> bool {
        self.lock().0.unread
    }

    /// Sohbeti açar ve iletilerini okunmuş sayar; ad verilmezse açık olanı kapatır.
    /// Opens the chat and counts its messages as read; closes the open one if no name is given.
    pub fn open(&self, id: Option<String>) {
        let (list, chats) = &mut *self.lock();
        for chat in chats
            .iter_mut()
            .filter(|chat| Some(&chat.id) == id.as_ref())
        {
            chat.unread = 0;
        }
        list.open = id;
    }

    /// Açık sohbet.
    /// The open chat.
    pub fn page(&self, language: &Language, today: Day) -> Option<ChatPage> {
        let (list, chats) = &*self.lock();
        let chat = chats
            .iter()
            .find(|chat| Some(&chat.id) == list.open.as_ref())?;
        let locale = language.locale();
        let groups = chat.groups();
        Some(ChatPage {
            id: chat.id.clone(),
            name: chat.name.clone(),
            groups: groups
                .iter()
                .map(|group| run(group, today, &locale))
                .collect(),
        })
    }
}

fn run(group: &ChatGroup<'_>, today: Day, locale: &Locale) -> ChatRun {
    let (words, own) = (Words::of(locale), group.from.is_none());
    let day = group.day.map(|day| {
        let today = given(Some(today));
        let name = today.map_or(DayName::On(day), |today| DayName::of(day, today));
        name.text(locale)
    });
    let messages = group.messages.iter().map(|message| {
        let time = locale.times.format(message.at.time);
        ChatLine {
            id: message.id.clone(),
            text: message.text.clone(),
            note: if own {
                format!("{time} {}", message.delivery.name(words))
            } else {
                time
            },
            failed: own && message.delivery == Delivery::Failed,
        }
    });
    ChatRun {
        day,
        from: group.from.map(str::to_owned),
        messages: messages.collect(),
    }
}

/// Satır sonlarını boşluğa çevirir.
/// Turns line ends into spaces.
fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Kullanıcının e-postaya yaptığı.
/// What the user did to an email.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum MailWork {
    /// Yeni e-posta yazar.
    /// Writes a new email.
    Write,
    /// Açtı; okunmuş sayılır.
    /// Opened it; it counts as read.
    Open {
        /// Kısa adı.
        /// The short name.
        id: String,
    },
    /// Yıldızlar veya yıldızını kaldırır.
    /// Stars it or removes the star.
    Star {
        /// Kısa adı.
        /// The short name.
        id: String,
    },
    /// Yanıtlar.
    /// Replies to it.
    Reply {
        /// Kısa adı.
        /// The short name.
        id: String,
    },
    /// İletir.
    /// Forwards it.
    Forward {
        /// Kısa adı.
        /// The short name.
        id: String,
    },
    /// Silinenlere taşır; oradakini bütünüyle siler.
    /// Moves it to the deleted ones; deletes it completely if it is already there.
    Delete {
        /// Kısa adı.
        /// The short name.
        id: String,
    },
}

impl From<MailWork> for MailAct {
    fn from(work: MailWork) -> Self {
        match work {
            MailWork::Write => Self::Write,
            MailWork::Open { id } => Self::Open(id),
            MailWork::Star { id } => Self::Star(id),
            MailWork::Reply { id } => Self::Reply(id),
            MailWork::Forward { id } => Self::Forward(id),
            MailWork::Delete { id } => Self::Delete(id),
        }
    }
}

/// Listede gösterilen e-postalar.
/// The emails shown in the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum MailFilter {
    /// Hepsi.
    /// All.
    All,
    /// Okunmamışlar.
    /// The unread ones.
    Unread,
    /// Yıldızlılar.
    /// The starred ones.
    Starred,
}

/// Kutunun görünen hâli.
/// The box as it is seen.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct MailState {
    /// Klasörler; “Gelen”in yanında okunmamış sayısı yazar.
    /// The folders; the number of unread ones is written beside “Inbox”.
    pub folders: Vec<TableOption>,
    /// Açık klasör.
    /// The open folder.
    pub folder: String,
    /// Listenin süzgeci.
    /// The filter of the list.
    pub filter: MailFilter,
    /// Görünen e-postalar.
    /// The emails that are seen.
    pub lines: Vec<InboxLine>,
}

/// Açık e-posta.
/// The open email.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct MailPage {
    /// Kısa adı.
    /// The short name.
    pub id: String,
    /// Silinirken söylenecek adı.
    /// The name told when it is deleted.
    pub name: String,
    /// Kişinin adı.
    /// The name of the person.
    pub person: String,
    /// Konusu.
    /// The subject.
    pub subject: String,
    /// Metni.
    /// The text.
    pub text: String,
    /// Günü ve saati.
    /// The day and the time.
    pub when: String,
    /// Ekli dosyaların adları.
    /// The names of the attached files.
    pub files: Vec<String>,
    /// Yıldızlı mı?
    /// Is it starred?
    pub starred: bool,
    /// Silinince geri gelmez mi?
    /// Does it not come back when deleted?
    pub last_delete: bool,
}

/// Klasörler ve kısa adları.
/// The folders and their short names.
const FOLDERS: [(Folder, &str); 3] = [
    (Folder::Inbox, "inbox"),
    (Folder::Sent, "sent"),
    (Folder::Trash, "trash"),
];

fn folder_id(folder: Folder) -> String {
    let own = FOLDERS.iter().find(|one| one.0 == folder);
    own.map(|one| one.1.to_owned()).unwrap_or_default()
}

/// Telefondaki e-posta kutusu. Uygulamanın Rust bölümü kurar, ekran çizer.
/// The mailbox on the phone. The Rust part of the app builds it and the screen draws it.
#[derive(Debug, uniffi::Object)]
pub struct PhoneMails {
    inner: Mutex<(Mailbox, Vec<Mail>)>,
}

impl PhoneMails {
    /// Verilen e-postalarla kurar.
    /// Builds it with the given emails.
    #[must_use]
    pub fn new(mails: Vec<Mail>) -> Self {
        Self {
            inner: Mutex::new((Mailbox::default(), mails)),
        }
    }

    /// Rust'ta e-postalara doğrudan ulaşır.
    /// Reaches the emails directly in Rust.
    pub fn with<T>(&self, act: impl FnOnce(&mut Vec<Mail>) -> T) -> T {
        act(&mut self.lock().1)
    }

    fn lock(&self) -> MutexGuard<'_, (Mailbox, Vec<Mail>)> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[uniffi::export]
impl PhoneMails {
    /// Kutunun görünen hâli.
    /// The box as it is seen.
    pub fn state(&self, language: &Language, today: Day) -> MailState {
        let ((own, mails), locale) = (&*self.lock(), language.locale());
        let words = Words::of(&locale);
        let line = |mail: &Mail| {
            let time = short_moment(mail.at, given(Some(today)), &locale);
            let text = one_line(&mail.text);
            let mark = |on, word: &str| if on { word.to_owned() } else { String::new() };
            let parts = [
                mail.person.clone(),
                time.clone(),
                mail.subject.clone(),
                text.clone(),
                mark(mail.starred, words.starred),
                mark(mail.unread, words.unread),
            ];
            InboxLine {
                id: mail.id.clone(),
                name: mail.person.clone(),
                time,
                subject: Some(mail.subject.clone()),
                text,
                unread: i32::from(mail.unread),
                starred: mail.starred,
                has_files: !mail.files.is_empty(),
                open: own.open.as_ref() == Some(&mail.id),
                told: told(parts),
            }
        };
        let folders = Mailbox::folders(mails, words);
        MailState {
            folders: folders
                .map(|(folder, label)| TableOption {
                    id: folder_id(folder),
                    label,
                })
                .into(),
            folder: folder_id(own.folder),
            filter: match own.show {
                MailShow::All => MailFilter::All,
                MailShow::Unread => MailFilter::Unread,
                MailShow::Starred => MailFilter::Starred,
            },
            lines: own.found(mails).into_iter().map(line).collect(),
        }
    }

    /// Açık e-posta.
    /// The open email.
    pub fn page(&self, language: &Language) -> Option<MailPage> {
        let (own, mails) = &*self.lock();
        let holds = |mail: &&Mail| Some(&mail.id) == own.open.as_ref() && mail.folder == own.folder;
        let mail = mails.iter().find(holds)?;
        let when = |at: DateTime| language.locale().format_date_time(at);
        Some(MailPage {
            id: mail.id.clone(),
            name: mail.name().to_owned(),
            person: mail.person.clone(),
            subject: mail.subject.clone(),
            text: mail.text.clone(),
            when: when(mail.at),
            files: mail.files.clone(),
            starred: mail.starred,
            last_delete: mail.folder == Folder::Trash,
        })
    }

    /// Klasörü açar; açık e-posta, arama ve süzgeç kapanır.
    /// Opens the folder; the open email, the search and the filter are closed.
    pub fn go(&self, folder: &str) {
        if let Some((folder, _)) = FOLDERS.iter().find(|one| one.1 == folder) {
            self.lock().0.go(*folder);
        }
    }

    /// Kişide, konuda ve metinde arar.
    /// Searches the person, the subject and the text.
    pub fn search(&self, query: String) {
        self.lock().0.query = query;
    }

    /// Listeyi süzer.
    /// Filters the list.
    pub fn show(&self, filter: MailFilter) {
        self.lock().0.show = match filter {
            MailFilter::All => MailShow::All,
            MailFilter::Unread => MailShow::Unread,
            MailFilter::Starred => MailShow::Starred,
        };
    }

    /// Açık e-postayı kapatır.
    /// Closes the open email.
    pub fn close_mail(&self) {
        self.lock().0.open = None;
    }

    /// Kullanıcının yaptığını e-postalara işler. Yazma, yanıtlama ve iletme uygulamanındır.
    /// Takes what the user did to the emails. Writing, replying and forwarding belong to the app.
    pub fn apply(&self, work: MailWork) {
        let (own, mails) = &mut *self.lock();
        if let MailWork::Open { id } = &work {
            own.open = Some(id.clone());
        }
        MailAct::from(work).apply(mails);
    }
}

#[cfg(test)]
mod tests {
    use turevia_screens::ChatMessage;

    use super::*;

    const TODAY: Day = Day {
        year: 2026,
        month: 12,
        day: 25,
    };

    /// Neyi: okunmamış sohbetin açılınca okunmuş sayılması ve iletinin altındaki yazı. Niçin:
    /// kullanıcı iletisinin gidip gitmediğini yalnız bu yazıdan anlar. Nasıl: okunmamışlar
    /// gösterilirken sohbet açılır, gönderilemeyen iletisine bakılır.
    /// What: an unread chat counts as read when it is opened, and the note below a message. Why: the
    /// user learns only from this note whether their message has gone. How: a chat is opened while the
    /// unread ones are shown, and the message that could not be sent is looked at.
    #[test]
    fn an_opened_chat_is_read_and_a_failed_message_says_so() {
        let message = |id: &str, from: Option<&str>, at: &str, delivery| ChatMessage {
            id: id.to_owned(),
            from: from.map(str::to_owned),
            text: format!("{id}\nsatır"),
            at: at.parse().unwrap(),
            delivery,
        };
        let chats = PhoneChats::new(vec![Chat {
            id: "omar".to_owned(),
            name: "Omar".to_owned(),
            messages: vec![
                message("a", Some("Omar"), "2026-12-24T17:20", Delivery::Sent),
                message("b", None, "2026-12-25T09:05", Delivery::Failed),
            ],
            unread: 2,
        }]);
        let turkish = crate::choose_language("tr");
        chats.show_unread(true);
        let line = &chats.lines(&turkish, TODAY)[0];
        assert_eq!(line.told, "Omar, 09:05, b satır, 2 Okunmamış");
        chats.open(Some("omar".to_owned()));
        assert_eq!(chats.lines(&turkish, TODAY)[0].unread, 0);
        let groups = chats.page(&turkish, TODAY).unwrap().groups;
        assert_eq!(groups[0].day.as_deref(), Some("Dün"));
        assert_eq!(
            (
                groups[0].messages[0].note.as_str(),
                groups[0].messages[0].failed
            ),
            ("17:20", false)
        );
        assert_eq!(groups[1].messages[0].note, "09:05 Gönderilemedi");
        chats.open(None);
        assert!(chats.lines(&turkish, TODAY).is_empty());
    }

    /// Neyi: silinen e-postanın klasör değiştirmesi, oradan da silinince kalkması. Niçin: ilk
    /// silmede kaybolan e-posta geri alınamazdı. Nasıl: e-posta açılır, iki kez silinir.
    /// What: a deleted email changes folder, and leaves when it is deleted there too. Why: an email
    /// lost on the first delete could not be brought back. How: an email is opened and deleted twice.
    #[test]
    fn an_email_is_lost_only_on_the_second_delete() {
        let mails = PhoneMails::new(vec![Mail {
            id: "1".to_owned(),
            folder: Folder::Inbox,
            person: "Lina".to_owned(),
            subject: "Teklif".to_owned(),
            text: "Ekte.".to_owned(),
            at: "2026-12-25T09:05".parse().unwrap(),
            unread: true,
            starred: false,
            files: vec!["teklif.pdf".to_owned()],
        }]);
        let turkish = crate::choose_language("tr");
        let id = || "1".to_owned();
        assert_eq!(mails.state(&turkish, TODAY).folders[0].label, "Gelen (1)");
        mails.apply(MailWork::Open { id: id() });
        assert!(!mails.page(&turkish).unwrap().last_delete);
        mails.apply(MailWork::Delete { id: id() });
        assert!(mails.page(&turkish).is_none());
        mails.go("trash");
        assert_eq!(mails.state(&turkish, TODAY).lines[0].unread, 0);
        mails.apply(MailWork::Open { id: id() });
        assert!(mails.page(&turkish).unwrap().last_delete);
        mails.apply(MailWork::Delete { id: id() });
        assert!(mails.state(&turkish, TODAY).lines.is_empty());
    }
}
