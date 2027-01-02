//! Kişiye gönderilecek iletiler.\
//! The messages to be sent to a person.

use std::error::Error as StdError;
use std::fmt;
use std::pin::Pin;
use std::sync::Arc;

use turevia_config::Secret;
use turevia_db::{Error, Id, Result};
use turevia_validation::Kind;

use crate::Accounts;

/// Gönderilecek ileti. Yazısını uygulama kendi diliyle ve kendi adresiyle kurar.\
/// A message to be sent. The app writes its text in its own language and with its own address.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Message {
    /// Gönderileceği yol.\
    /// The way it is sent.
    pub by: By,
    /// Kişinin dilinin kısaltması, örneğin `tr`.\
    /// The short name of the person's language, for example `tr`.
    pub language: String,
    /// İçindeki bilgi.\
    /// The information in it.
    pub about: About,
}

/// İletinin yolu ve alıcısı.\
/// The way of a message and its receiver.
#[derive(Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum By {
    /// E-posta adresi.\
    /// An e-mail address.
    Email(String),
    /// SMS gidecek telefon numarası.\
    /// The phone number an SMS goes to.
    Sms(String),
}

/// Adres ve numara günlüğe düşmesin diye yalnız yol görünür.\
/// Only the way is shown, so that the address and the number do not fall into the log.
impl fmt::Debug for By {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Email(_) => "Email",
            Self::Sms(_) => "Sms",
        })
    }
}

/// İletinin konusu. Anahtarlar bir kez kullanılır; uygulama onları kendi sayfasının adresine koyar.\
/// What a message is about. The keys are used once; the app puts them into the address of its own page.
#[derive(Debug, Clone)]
#[non_exhaustive]
pub enum About {
    /// Girişin ikinci adımında veya telefon eklenirken yazılacak kod; 5 dakika geçerlidir.\
    /// The code to be written in the second step of signing in or while a phone is added; it is valid for 5
    /// minutes.
    Code(Secret),
    /// Davet; 7 gün geçerlidir ve [`Accounts::accept`] ile kabul edilir.\
    /// An invitation; it is valid for 7 days and is accepted with [`Accounts::accept`].
    Invite {
        /// Davetin anahtarı.\
        /// The key of the invitation.
        key: Secret,
        /// Davet edilen kurum.\
        /// The tenant the person is invited to.
        tenant: Option<Id>,
    },
    /// Parola yenileme anahtarı; 30 dakika geçerlidir.\
    /// The key for renewing the password; it is valid for 30 minutes.
    Reset(Secret),
    /// Parola değişti. Bunu kendisi yapmayan kişi böylece haberdar olur.\
    /// The password was changed. Someone who did not do it learns of it this way.
    PasswordChanged,
}

type Done = Pin<Box<dyn Future<Output = Result<(), Box<dyn StdError + Send + Sync>>> + Send>>;

/// Uygulamanın ileti gönderen işlevi.\
/// The function of the app that sends messages.
#[derive(Clone)]
pub(crate) struct Sender(Arc<dyn Fn(Message) -> Done + Send + Sync>);

impl fmt::Debug for Sender {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Sender")
    }
}

impl Accounts {
    /// E-posta ve SMS gönderen işlevi bağlar. Davet, parola yenileme ve kod iletileri buradan gider; işlev
    /// bağlanmadıysa bunlar çalışmaz.\
    /// Connects the function that sends e-mails and SMS messages. Invitations, password renewals and codes go
    /// through it; they do not work if none is connected.
    ///
    /// ```
    /// use turevia_account::{About, Accounts, By, Message};
    ///
    /// async fn send(message: Message) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    ///     let text = match &message.about {
    ///         About::Code(code) => format!("Kodunuz: {}", code.reveal()),
    ///         About::Reset(key) => format!("https://example.com/reset#{}", key.reveal()),
    ///         _ => return Ok(()),
    ///     };
    ///     if let By::Email(address) = &message.by {
    ///         // Burada e-posta hizmeti çağrılır.
    ///         // The e-mail service is called here.
    ///         let _ = (address, text);
    ///     }
    ///     Ok(())
    /// }
    ///
    /// # let db = turevia_sqlite::memory();
    /// let accounts = Accounts::new(&db).sends(send);
    /// # let _ = accounts;
    /// ```
    pub fn sends<F>(mut self, send: impl Fn(Message) -> F + Send + Sync + 'static) -> Self
    where
        F: Future<Output = Result<(), Box<dyn StdError + Send + Sync>>> + Send + 'static,
    {
        self.sender = Some(Sender(Arc::new(move |message| Box::pin(send(message)))));
        self
    }

    pub(crate) async fn send(&self, by: By, language: &str, about: About) -> Result<()> {
        let Some(Sender(send)) = &self.sender else {
            let text = "no function was given to send messages";
            return Err(Error::new(Kind::Unexpected, text));
        };
        let language = language.to_owned();
        let sent = send(Message {
            by,
            language,
            about,
        });
        sent.await
            .map_err(|cause| Error::new(Kind::Temporary, cause))
    }
}
