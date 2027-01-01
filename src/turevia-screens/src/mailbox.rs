//! E-posta kutusu.\
//! The mailbox.

use turevia_locale::DateTime;
use turevia_locale::search::find;
use turevia_messages::Words;
use turevia_theme::Icon;

/// E-postanın durduğu klasör.\
/// The folder an email is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Folder {
    /// Gelenler.\
    /// Inbox.
    #[default]
    Inbox,
    /// Gönderilenler.\
    /// Sent.
    Sent,
    /// Silinenler.\
    /// Deleted.
    Trash,
}

impl Folder {
    /// Simgesi.\
    /// Its icon.
    #[must_use]
    pub const fn icon(self) -> Icon {
        match self {
            Self::Inbox => Icon::Mail,
            Self::Sent => Icon::Send,
            Self::Trash => Icon::Delete,
        }
    }
}

/// Bir e-posta.\
/// An email.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Mail {
    /// Değişmeyen kısa adı.\
    /// Its short name that never changes.
    pub id: String,
    /// Klasörü.\
    /// Its folder.
    pub folder: Folder,
    /// Gönderenin adı; gönderilen e-postada alıcının adı.\
    /// The name of the sender; in a sent email the name of the receiver.
    pub person: String,
    /// Konusu.\
    /// Its subject.
    pub subject: String,
    /// Metni.\
    /// Its text.
    pub text: String,
    /// Geldiği veya gittiği an.\
    /// The moment it came or went.
    pub at: DateTime,
    /// Okunmadı mı?\
    /// Is it unread?
    pub unread: bool,
    /// Yıldızlı mı?\
    /// Is it starred?
    pub starred: bool,
    /// Ekli dosyaların adları.\
    /// The names of the attached files.
    pub files: Vec<String>,
}

impl Mail {
    /// Silinirken söylenecek adı: konusu, yoksa kişisi.\
    /// The name told when it is deleted: its subject, or its person if there is none.
    #[must_use]
    pub fn name(&self) -> &str {
        match self.subject.trim() {
            "" => &self.person,
            subject => subject,
        }
    }
}

/// Listede gösterilenler.\
/// What is shown in the list.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum MailShow {
    /// Hepsi.\
    /// All.
    #[default]
    All,
    /// Okunmamışlar.\
    /// The unread ones.
    Unread,
    /// Yıldızlılar.\
    /// The starred ones.
    Starred,
}

/// Kutunun açık klasörü, araması, süzgeci ve açık e-postası.\
/// The open folder, the search, the filter and the open email of the box.
///
/// ```
/// use turevia_screens::{Folder, Mail, MailShow, Mailbox};
///
/// let mail = |id: &str, subject: &str, unread| Mail {
///     id: id.into(),
///     folder: Folder::Inbox,
///     person: "Ada".into(),
///     subject: subject.into(),
///     text: String::new(),
///     at: "2026-05-06T14:30".parse().unwrap(),
///     unread,
///     starred: false,
///     files: Vec::new(),
/// };
/// let mails = [mail("1", "TR-104", true), mail("2", "TR-205", false)];
///
/// let mailbox = Mailbox { query: "205".into(), ..Mailbox::default() };
/// assert_eq!(mailbox.found(&mails)[0].id, "2");
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Mailbox {
    /// Açık klasör.\
    /// The open folder.
    pub folder: Folder,
    /// Listede gösterilenler.\
    /// What is shown in the list.
    pub show: MailShow,
    /// Aranan.\
    /// What is searched for.
    pub query: String,
    /// Açık e-postanın kısa adı.\
    /// The short name of the open email.
    pub open: Option<String>,
}

impl Mailbox {
    /// Klasörler ve adları. “Gelen”in yanında okunmamışların sayısı yazar.\
    /// The folders and their names. The number of unread ones is written beside “Inbox”.
    #[must_use]
    pub fn folders(mails: &[Mail], words: &Words) -> [(Folder, String); 3] {
        let is_new = |mail: &&Mail| mail.unread && mail.folder == Folder::Inbox;
        let inbox = match mails.iter().filter(is_new).count() {
            0 => words.inbox.to_owned(),
            count => format!("{} ({count})", words.inbox),
        };
        [
            (Folder::Inbox, inbox),
            (Folder::Sent, words.sent_mail.to_owned()),
            (Folder::Trash, words.trash.to_owned()),
        ]
    }

    /// Klasörü açar; açık e-posta ve süzgeç kapanır.\
    /// Opens the folder; the open email and the filter are closed.
    pub fn go(&mut self, folder: Folder) {
        *self = Self {
            folder,
            ..Self::default()
        };
    }

    /// Listede görünen e-postalar, yeni olan üstte. Açık e-posta okununca listeden düşmez.\
    /// The emails seen in the list with the newest on top. The open one does not leave the list
    /// when it is read.
    #[must_use]
    pub fn found<'a>(&self, mails: &'a [Mail]) -> Vec<&'a Mail> {
        let query = self.query.trim();
        let holds = |mail: &&Mail| {
            let open = self.open.as_deref() == Some(mail.id.as_str());
            let shown = match self.show {
                MailShow::All => true,
                MailShow::Unread => mail.unread || open,
                MailShow::Starred => mail.starred || open,
            };
            let mut texts = [&mail.person, &mail.subject, &mail.text].into_iter();
            mail.folder == self.folder
                && shown
                && (query.is_empty() || texts.any(|text| find(text, query).is_some()))
        };
        let mut found: Vec<_> = mails.iter().filter(holds).collect();
        found.sort_by_key(|mail| std::cmp::Reverse(mail.at));
        found
    }
}

/// Kullanıcının e-postaya yaptığı.\
/// What the user did to an email.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MailAct {
    /// Yeni e-posta yazar.\
    /// Writes a new email.
    Write,
    /// Açtı; okunmuş sayılır.\
    /// Opened it; it counts as read.
    Open(String),
    /// Yıldızlar veya yıldızını kaldırır.\
    /// Stars it or removes the star.
    Star(String),
    /// Yanıtlar.\
    /// Replies to it.
    Reply(String),
    /// İletir.\
    /// Forwards it.
    Forward(String),
    /// Silinenlere taşır; oradakini bütünüyle siler.\
    /// Moves it to the deleted ones; deletes it completely if it is already there.
    Delete(String),
}

impl MailAct {
    /// Yapılanı bellekteki e-postalara uygular. Yazma, yanıtlama ve iletme uygulamanındır.\
    /// Applies what was done to the emails in memory. Writing, replying and forwarding belong to
    /// the app.
    pub fn apply(&self, mails: &mut Vec<Mail>) {
        let place = |id: &str| mails.iter().position(|mail| mail.id == id);
        match self {
            Self::Open(id) => {
                if let Some(at) = place(id) {
                    mails[at].unread = false;
                }
            }
            Self::Star(id) => {
                if let Some(at) = place(id) {
                    mails[at].starred = !mails[at].starred;
                }
            }
            Self::Delete(id) => match place(id) {
                Some(at) if mails[at].folder == Folder::Trash => {
                    mails.remove(at);
                }
                Some(at) => mails[at].folder = Folder::Trash,
                None => {}
            },
            Self::Write | Self::Reply(_) | Self::Forward(_) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Yanlışlıkla silinen ileti geri alınabilmeli, ikinci silmede ise gerçekten gitmeli. Bir ileti
    /// açılır, yıldızlanır ve iki kez silinir.
    /// A message deleted by mistake must be recoverable, and gone for good on the second time. A
    /// message is opened, starred and deleted twice.
    #[test]
    fn deleting_twice_removes_it() {
        let mut mails = vec![Mail {
            id: "1".to_owned(),
            folder: Folder::Inbox,
            person: String::new(),
            subject: String::new(),
            text: String::new(),
            at: "2026-12-25T10:00".parse().unwrap(),
            unread: true,
            starred: false,
            files: Vec::new(),
        }];
        MailAct::Open("1".to_owned()).apply(&mut mails);
        MailAct::Star("1".to_owned()).apply(&mut mails);
        assert!(!mails[0].unread && mails[0].starred);
        MailAct::Delete("1".to_owned()).apply(&mut mails);
        assert_eq!(mails[0].folder, Folder::Trash);
        MailAct::Delete("1".to_owned()).apply(&mut mails);
        assert!(mails.is_empty());
    }

    /// Okunmamışlar süzülürken okunan ileti açıkken listeden düşmemeli. Üç ileti klasör, okunmamış
    /// ve arama süzgeçlerinden geçirilir.
    /// While unread messages are filtered, the one being read must not drop from the list. Three
    /// messages go through the folder, unread and search filters.
    #[test]
    fn list_is_filtered_and_the_open_one_stays() {
        let mail = |id: &str, folder, unread, starred| Mail {
            id: id.to_owned(),
            folder,
            person: "Ada".to_owned(),
            subject: format!("Teklif {id}"),
            text: "IŞIK".to_owned(),
            at: format!("2026-12-2{id}T10:00").parse().unwrap(),
            unread,
            starred,
            files: Vec::new(),
        };
        let mails = [
            mail("1", Folder::Inbox, true, false),
            mail("2", Folder::Inbox, false, true),
            mail("3", Folder::Sent, false, false),
        ];
        let ids = |mailbox: &Mailbox| {
            mailbox
                .found(&mails)
                .iter()
                .map(|mail| mail.id.clone())
                .collect::<Vec<_>>()
        };
        let mut mailbox = Mailbox::default();
        assert_eq!(ids(&mailbox), ["2", "1"]);
        mailbox.show = MailShow::Unread;
        mailbox.open = Some("2".to_owned());
        assert_eq!(ids(&mailbox), ["2", "1"]);
        mailbox.query = "teklif 1".to_owned();
        assert_eq!(ids(&mailbox), ["1"]);
        mailbox.go(Folder::Sent);
        assert_eq!(ids(&mailbox), ["3"]);
    }
}
