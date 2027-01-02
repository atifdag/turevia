//! Uygulamaya girebilen kişiler ve giriş yolları.
//! The people who can enter the app and the sign-in routes.

use std::error::Error;

use axum::extract::FromRef;
use turevia_account::{About, Accounts, Message, NewAccount};
use turevia_audit::{Trail, Who};
use turevia_axum::Gate;
use turevia_db::Db;

use crate::App;

/// Örneğin ilk kişisi ve parolası. Gerçek uygulamada ilk kişi kurulum sırasında sorulur, ötekiler davet edilir.
/// The first person of the example and the password. In a real app the first person is asked for while
/// installing and the others are invited.
pub const FIRST: (&str, &str, &str) = ("ada@example.com", "Ada Brook", "mavi kedi dokuz tepe");

/// Yolların işlevleri kapıyı uygulamanın ortak bilgisinden alır.
/// The functions of the routes take the gate from what the app shares.
impl FromRef<App> for Gate {
    fn from_ref(app: &App) -> Self {
        app.gate.clone()
    }
}

/// Hesap tablolarını kurar, hiç hesap yoksa ilk kişiyi ekler.
/// Makes the tables of the accounts and adds the first person if there is no account.
pub async fn open(db: &Db, trail: &Trail) -> Result<Gate, Box<dyn Error>> {
    turevia_account::schema().upgrade(db).await?;
    let accounts = Accounts::new(db).trail(trail.clone()).sends(send);
    let (email, name, password) = FIRST;
    if accounts.find(email).await?.is_none() {
        let new = NewAccount::new(email, name).password(password);
        accounts.add(&Who::job("setup"), new).await?;
    }
    // Örnek yalnız bu bilgisayarda, şifresiz bağlantıyla açılır.
    // The example is opened only on this computer, over a connection without encryption.
    Ok(Gate::new(accounts).product("Turevia").plain())
}

/// Örnek gerçek ileti göndermez; parola yenileme bağlantısını terminale yazar.
/// The example sends no real message; it writes the password reset link to the terminal.
async fn send(message: Message) -> Result<(), Box<dyn Error + Send + Sync>> {
    if let About::Reset(key) = &message.about {
        println!("http://127.0.0.1:8091/#reset={}", key.reveal());
    }
    Ok(())
}
