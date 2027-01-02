//! Yakalanan beklenmeyen hata.\
//! An unexpected error that was caught.

use std::cell::{Cell, RefCell};
use std::panic::{self, AssertUnwindSafe, PanicHookInfo};
use std::sync::Once;

/// Uygulamanın beklemediği bir hata. Kullanıcıya gösterilmez; uygulama sunucuya bildirir.\
/// An error the app did not expect. It is not shown to the user; the app reports it to the server.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Crash {
    /// Hatanın yazısı.\
    /// The text of the error.
    pub text: String,
    /// Oluştuğu kod satırı.\
    /// The line of code where it happened.
    pub place: String,
}

thread_local! {
    static WATCHING: Cell<bool> = const { Cell::new(false) };
    static LAST: RefCell<Option<Crash>> = const { RefCell::new(None) };
}

impl Crash {
    /// Duran işin yazısını ve yerini alır.\
    /// Takes the text and the place of the work that stopped.
    #[must_use]
    pub fn from_panic(info: &PanicHookInfo<'_>) -> Self {
        Self {
            text: info.payload_as_str().unwrap_or_default().to_owned(),
            place: info.location().map(ToString::to_string).unwrap_or_default(),
        }
    }

    /// İşi çalıştırır; iş beklenmeyen bir hatayla durursa uygulamayı kapatmak yerine hatayı verir.
    /// Masaüstünde ve sunucuda kullanılır. Yarıda kalan işin değiştirdiği değerler yarım kalmış
    /// olabilir; hata ekranından dönerken sayfa baştan kurulur.\
    /// Runs the work; if it stops with an unexpected error, gives the error instead of closing the app.
    /// It is used on the desktop and on the server. The values changed by the unfinished work may be
    /// half done; the page is built from the start when coming back from the error screen.
    ///
    /// # Errors
    ///
    /// İş yarıda kaldıysa.\
    /// If the work was left unfinished.
    ///
    /// ```
    /// use turevia_shell::Crash;
    ///
    /// assert_eq!(Crash::catch(|| 7), Ok(7));
    /// let crash = Crash::catch(|| -> u8 { panic!("no row") }).unwrap_err();
    /// assert_eq!(crash.text, "no row");
    /// ```
    pub fn catch<T>(work: impl FnOnce() -> T) -> Result<T, Self> {
        static READY: Once = Once::new();
        READY.call_once(|| {
            let before = panic::take_hook();
            panic::set_hook(Box::new(move |info| {
                if WATCHING.get() {
                    LAST.set(Some(Self::from_panic(info)));
                }
                before(info);
            }));
        });
        let outer = WATCHING.replace(true);
        let done = panic::catch_unwind(AssertUnwindSafe(work));
        WATCHING.set(outer);
        done.map_err(|_| LAST.take().unwrap_or_default())
    }
}
