use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

/// İletinin gönderildiği yol.\
/// The way a message is sent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Channel {
    /// E-posta.\
    /// Email.
    Email,
    /// SMS.\
    /// SMS.
    Sms,
}

/// Gönderilmiş bir ileti.\
/// A message that was sent.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sent {
    /// Yol.\
    /// The way.
    pub channel: Channel,
    /// Alıcının adresi veya numarası.\
    /// The address or number of the receiver.
    pub to: String,
    /// Konu; SMS'te boştur.\
    /// The subject; it is empty in an SMS.
    pub subject: String,
    /// İletinin yazısı.\
    /// The text of the message.
    pub text: String,
}

impl Sent {
    /// İletideki tek kullanımlık kod: yan yana 4 ile 8 rakam.\
    /// The one-time code in the message: 4 to 8 digits next to each other.
    #[must_use]
    pub fn code(&self) -> Option<&str> {
        let parts = self.text.split(|letter: char| !letter.is_ascii_digit());
        parts.into_iter().find(|part| (4..=8).contains(&part.len()))
    }

    /// İletideki ilk bağlantı.\
    /// The first link in the message.
    #[must_use]
    pub fn link(&self) -> Option<&str> {
        let start = self
            .text
            .find("https://")
            .or_else(|| self.text.find("http://"))?;
        let rest = &self.text[start..];
        let end = rest.find(|letter: char| letter.is_whitespace() || "<>\"".contains(letter));
        Some(rest[..end.unwrap_or(rest.len())].trim_end_matches(['.', ',', ')']))
    }
}

/// Hiçbir şey göndermeyen, verilen iletileri saklayan kutu. Uygulamanın ileti gönderen parçasına
/// sınamada bu verilir. Kopyası aynı kutudur.\
/// A box that sends nothing and keeps the messages it is given. In a test it is given to the part of
/// the app that sends messages. A copy is the same box.
///
/// ```
/// use turevia_testing::Outbox;
///
/// let outbox = Outbox::new();
/// outbox.sms("+905000000000", "Giriş kodunuz: 482913");
/// let sent = outbox.last("+905000000000").unwrap();
/// assert_eq!(sent.code(), Some("482913"));
/// assert!(outbox.last("+905000000001").is_none());
/// ```
#[derive(Debug, Clone, Default)]
pub struct Outbox(Arc<Mutex<Vec<Sent>>>);

impl Outbox {
    /// Boş kutu.\
    /// An empty box.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn all(&self) -> MutexGuard<'_, Vec<Sent>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// E-postayı kutuya koyar.\
    /// Puts an email in the box.
    pub fn email(&self, to: &str, subject: &str, text: &str) {
        self.put(Channel::Email, to, subject, text);
    }

    /// SMS'i kutuya koyar.\
    /// Puts an SMS in the box.
    pub fn sms(&self, to: &str, text: &str) {
        self.put(Channel::Sms, to, "", text);
    }

    fn put(&self, channel: Channel, to: &str, subject: &str, text: &str) {
        self.all().push(Sent {
            channel,
            to: to.to_owned(),
            subject: subject.to_owned(),
            text: text.to_owned(),
        });
    }

    /// Bu alıcıya giden son ileti.\
    /// The last message that went to this receiver.
    #[must_use]
    pub fn last(&self, to: &str) -> Option<Sent> {
        self.all().iter().rev().find(|sent| sent.to == to).cloned()
    }

    /// Bütün iletiler, gönderildikleri sırayla.\
    /// All messages, in the order they were sent.
    #[must_use]
    pub fn sent(&self) -> Vec<Sent> {
        self.all().clone()
    }

    /// Kutuyu boşaltır.\
    /// Empties the box.
    pub fn clear(&self) {
        self.all().clear();
    }
}
