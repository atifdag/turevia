//! Oturumun saati.\
//! The clock of the session.

use std::thread;
use std::time::Duration;

use iced::Subscription;
use iced::futures::channel::mpsc::{Receiver, channel};

/// Saate ne sıklıkla bakılır?\
/// How often is the clock looked at?
const EVERY: Duration = Duration::from_secs(5);

/// Birkaç saniyede bir haber verir; uygulama o sırada oturumun yenilenip yenilenmeyeceğini
/// `turevia_shell::Renewal` ile sorar. Oturum kapalıyken abonelik verilmez.\
/// Tells every few seconds; the app then asks with `turevia_shell::Renewal` whether the session is to be renewed.
/// The subscription is not given while the session is closed.
///
/// ```
/// use std::time::{Duration, SystemTime};
///
/// use iced::{Subscription, Task};
/// use turevia_desktop::session_clock;
/// use turevia_shell::Renewal;
/// use turevia_validation::{Fault, Kind};
///
/// struct App {
///     signed_in: bool,
///     renewal: Renewal,
/// }
///
/// #[derive(Debug, Clone)]
/// enum Message {
///     Tick,
///     // Yeni giriş anahtarının kalan saniyesi.
///     // The seconds left of the new access key.
///     Renewed(Result<u64, Fault>),
/// }
///
/// async fn renew() -> Result<u64, Fault> {
///     // `/account/renew` istenir ve yeni anahtarlar kasaya yazılır.
///     // `/account/renew` is asked for and the new keys are written to the vault.
///     Ok(900)
/// }
///
/// impl App {
///     fn subscription(&self) -> Subscription<Message> {
///         if self.signed_in {
///             session_clock().map(|()| Message::Tick)
///         } else {
///             Subscription::none()
///         }
///     }
///
///     fn update(&mut self, message: Message) -> Task<Message> {
///         let now = SystemTime::now();
///         match message {
///             Message::Tick if self.renewal.begin(now) => {
///                 return Task::perform(renew(), Message::Renewed);
///             }
///             Message::Tick => {}
///             Message::Renewed(Ok(left)) => self.renewal.opened(now, Duration::from_secs(left)),
///             Message::Renewed(Err(fault)) if fault.kind == Kind::SignInRequired => {
///                 self.renewal.closed();
///                 self.signed_in = false;
///             }
///             Message::Renewed(Err(_)) => self.renewal.failed(now),
///         }
///         Task::none()
///     }
/// }
/// ```
pub fn session_clock() -> Subscription<()> {
    Subscription::run(ticks)
}

fn ticks() -> Receiver<()> {
    let (mut told, ticks) = channel(1);
    // Iced'in saati, uygulamanın seçtiği yürütücüye bağlıdır; ayrı iş parçacığı hepsinde çalışır.
    // The clock of Iced depends on the executor the app chooses; a thread of its own works with all of them.
    thread::spawn(move || {
        while !told.is_closed() {
            // Uygulama öncekine bakmadıysa yenisi beklemez.
            // If the app has not looked at the one before, the new one does not wait.
            let _ = told.try_send(());
            thread::sleep(EVERY);
        }
    });
    ticks
}
