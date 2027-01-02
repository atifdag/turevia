//! Girişin ikinci adımı.\
//! The second step of signing in.

#[cfg(any(feature = "codes", feature = "password"))]
use std::time::Duration;

use turevia_audit::{Event, Who};
#[cfg(any(feature = "authenticator", feature = "codes"))]
use turevia_db::Row;
use turevia_db::{Column, Error, Id, Index, Result, Stamp, Table};
use turevia_validation::Code;
#[cfg(feature = "authenticator")]
use turevia_validation::{AuthenticatorKey, Kind};

#[cfg(any(feature = "codes", feature = "password"))]
use crate::Limit;
use crate::account::ACCOUNTS;
use crate::{Accounts, tries};

const ID: Column<Id> = Column::new("id");
const ACCOUNT: Column<Id> = Column::new("account").links(&ACCOUNTS).person();
const WAY: Column<String> = Column::text("way", 20);
/// Doğrulama uygulamasının anahtarı veya telefon numarası.\
/// The key of the authenticator app or the phone number.
const HELD: Column<String> = Column::text("held", 200).sealed().personal();
/// Kabul edilen son kodun sıra numarası; aynı kod ikinci kez geçmez.\
/// The step number of the last accepted code; the same code does not pass a second time.
const LAST: Column<Option<i64>> = Column::new("last_step");
const READY: Column<bool> = Column::new("is_ready");
/// Telefon eklenirken gönderilen kodun özeti.\
/// The digest of the code sent while a phone is added.
const CODE: Column<Option<String>> = Column::text("code", 64).secret();
const CODE_ENDS: Column<Option<Stamp>> = Column::new("code_ends");
const ADDED: Column<Stamp> = Column::new("added");
pub(crate) const SECONDS: Table = Table::new(
    "turevia_second_steps",
    &[
        &ID, &ACCOUNT, &WAY, &HELD, &LAST, &READY, &CODE, &CODE_ENDS, &ADDED,
    ],
)
.indexes(&[Index::unique(&["account", "way"])]);

/// Gönderilen kodun ömrü.\
/// The life of a code that was sent.
#[cfg(feature = "codes")]
pub(crate) const CODE_LIFE: Duration = Duration::from_secs(5 * 60);

/// Bir hesaba art arda gönderilen kodların sınırı; yazılan kodların sınırı hesabınkiyle aynıdır.\
/// The limit on codes sent to an account one after another; the limit on codes written is that of the
/// account.
#[cfg(any(feature = "codes", feature = "password"))]
pub(crate) const SENDING: Limit = Limit {
    free: 3,
    first: Duration::from_secs(60),
    longest: Duration::from_secs(15 * 60),
    forget: Duration::from_secs(60 * 60),
};

/// İkinci adımın yolu.\
/// The way of the second step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Way {
    /// Telefondaki doğrulama uygulamasının kodu.\
    /// The code of the authenticator app on the phone.
    Authenticator,
    /// SMS ile gelen kod. Telefon numarası başkasına geçebilir; doğrulama uygulaması daha güvenlidir.\
    /// The code that comes by SMS. A phone number can pass to someone else; the authenticator app is safer.
    Sms,
    /// Hesabın e-postasına gelen kod. Yalnız iki adım zorunluyken ve kişinin başka yolu yokken sorulur.\
    /// The code that comes to the e-mail of the account. It is asked only if two steps are required and the
    /// person has no other way.
    Email,
}

impl Way {
    /// Kısa adı; ekran ile sunucu arasında bu gider.\
    /// Its short name; this goes between the screen and the server.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Authenticator => "authenticator",
            Self::Sms => "sms",
            Self::Email => "email",
        }
    }

    /// Kısa adın yolu.\
    /// The way of a short name.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        let all = [Self::Authenticator, Self::Sms, Self::Email];
        all.into_iter().find(|way| way.id() == id)
    }
}

/// Doğrulama uygulamasına eklenecek anahtar. Kişi yazıyı elle girer veya bağlantının karekodunu okutur.\
/// The key to be added to an authenticator app. The person types the text or scans the QR code of the link.
#[cfg(feature = "authenticator")]
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct NewAuthenticator {
    /// Elle yazılacak anahtar.\
    /// The key to be typed.
    pub text: turevia_config::Secret,
    /// Karekoda konacak bağlantı.\
    /// The link to be put into a QR code.
    pub link: turevia_config::Secret,
}

impl Accounts {
    /// Kişinin kurduğu ikinci adım yolları.\
    /// The ways of the second step the person has set up.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa.\
    /// If the database cannot be reached.
    pub async fn second_steps(&self, account: Id) -> Result<Vec<Way>> {
        let own = ACCOUNT.is(account).and(READY.is(true));
        // Şifreli değer okunmaz; anahtarı olmayan uygulama da sorabilir.
        // The sealed value is not read; an app without a keyring can ask too.
        let own = SECONDS.select().filter(own).up(&WAY).only(&[&WAY]);
        let rows = self.db.read(&own).await?;
        let ways = rows.iter().filter_map(|row| Way::from_id(&row.get(&WAY)));
        Ok(ways.collect())
    }

    #[cfg(any(feature = "authenticator", feature = "codes"))]
    async fn held(&self, account: Id, way: Way, ready: bool) -> Result<Option<Row>> {
        let one = ACCOUNT.is(account).and(WAY.is(way.id()));
        let one = SECONDS.select().filter(one.and(READY.is(ready)));
        self.db.first(&one).await
    }

    /// Onaylanmamış yolu yazar; öncekinin yerine geçer.\
    /// Writes a way that is not confirmed yet; it takes the place of the one before.
    #[cfg(any(feature = "authenticator", feature = "codes"))]
    async fn prepare(
        &self,
        account: Id,
        way: Way,
        held: &str,
        code: Option<(String, Stamp)>,
    ) -> Result<()> {
        let old = ACCOUNT.is(account).and(WAY.is(way.id()));
        let mut work = self.db.begin().await?;
        work.run(&SECONDS.delete_all(old.and(READY.is(false))))
            .await?;
        let (code, ends) = code.unzip();
        let add = SECONDS
            .insert()
            .set(&ID, Id::new())
            .set(&ACCOUNT, account)
            .set(&WAY, way.id())
            .set(&HELD, held)
            .set(&READY, false)
            .set(&CODE, code)
            .set(&CODE_ENDS, ends)
            .set(&ADDED, self.clock.now());
        // Hazır bir yol varsa iki kayıt aynı yeri alamaz; önce o kaldırılır.
        // If there is a ready way two records cannot take the same place; that one is removed first.
        work.run(&add).await?;
        work.commit().await
    }

    #[cfg(any(feature = "authenticator", feature = "codes"))]
    async fn confirmed(&self, who: &Who, account: Id, way: Way, last: Option<i64>) -> Result<()> {
        let one = ACCOUNT.is(account).and(WAY.is(way.id()));
        let ready = SECONDS.update_all(one.and(READY.is(false)));
        let ready = ready.set(&READY, true).set(&LAST, last);
        let ready = ready.set(&CODE, None).set(&CODE_ENDS, None);
        let mut work = self.trail.begin(&self.db, who).await?;
        if work.quiet().run(&ready).await? == 0 {
            return Err(wrong_code());
        }
        let event = Event::new("second_step_added");
        let event = event.about("turevia_accounts", account.to_string());
        work.note(event.with("way", way.id()));
        work.commit().await
    }

    /// Doğrulama uygulaması eklemeye başlar. Giriş yapmış kişide hesap
    /// [`Session::owner`](crate::Session::owner) ile alınır. Kişi uygulamadaki ilk kodu
    /// [`confirm_authenticator`](Self::confirm_authenticator) ile yazınca ikinci adım açılır. Veritabanına
    /// anahtarlık ([`Keyring`](turevia_db::Keyring)) verilmiş olmalıdır; anahtar şifreli durur.\
    /// Starts adding an authenticator app. For a signed-in person the account is taken from
    /// [`Session::owner`](crate::Session::owner). The second step opens when the person writes the first code of the
    /// app with [`confirm_authenticator`](Self::confirm_authenticator). The database must have been given a
    /// [`Keyring`](turevia_db::Keyring); the key stands encrypted.
    ///
    /// # Errors
    ///
    /// Zaten bir uygulama ekliyse “kayıt zaten var” hatası; hesap yoksa veya veritabanına ulaşılamazsa da
    /// hata.\
    /// An “already exists” error if an app is already added; also an error if there is no such account or the
    /// database cannot be reached.
    #[cfg(feature = "authenticator")]
    pub async fn add_authenticator(&self, account: Id, product: &str) -> Result<NewAuthenticator> {
        let email = self.account(account).await?.email;
        let key = AuthenticatorKey::new(&crate::key::random::<20>()?);
        let key = key.ok_or_else(|| Error::new(Kind::Unexpected, "the key is too short"))?;
        let text = key.text();
        self.prepare(account, Way::Authenticator, &text, None)
            .await?;
        Ok(NewAuthenticator {
            link: turevia_config::Secret::new(key.link(product, &email)),
            text: turevia_config::Secret::new(text),
        })
    }

    /// Yeni doğrulama uygulamasının ilk kodunu denetler ve ikinci adımı açar.\
    /// Checks the first code of the new authenticator app and opens the second step.
    ///
    /// # Errors
    ///
    /// Kod yanlışsa `code` alanının hatası; çok denendiyse veya veritabanına ulaşılamazsa da hata.\
    /// An error of the field `code` if the code is wrong; also an error if there were too many tries or the
    /// database cannot be reached.
    #[cfg(feature = "authenticator")]
    pub async fn confirm_authenticator(&self, who: &Who, account: Id, code: &str) -> Result<()> {
        let limit = self.take_code(account).await?;
        let row = self.held(account, Way::Authenticator, false).await?;
        let row = row.ok_or_else(wrong_code)?;
        let step = self.step(&row, code).ok_or_else(wrong_code)?;
        self.confirmed(who, account, Way::Authenticator, Some(step))
            .await?;
        tries::forget(&self.db, &limit).await
    }

    #[cfg(feature = "authenticator")]
    fn step(&self, row: &Row, code: &str) -> Option<i64> {
        let seconds = u64::try_from(self.clock.now().0 / 1000).ok()?;
        let last = row.get(&LAST).and_then(|last| u64::try_from(last).ok());
        let key = AuthenticatorKey::parse(&row.get(&HELD))?;
        let step = key.check(&digits(code), seconds, last)?;
        i64::try_from(step).ok()
    }

    /// Kodla girilen telefonu ekler ve numaraya ilk kodu gönderir. Kişi kodu
    /// [`confirm_phone`](Self::confirm_phone) ile yazar. Numara şifreli durur.\
    /// Adds the phone codes are sent to and sends the first code to the number. The person writes the code
    /// with [`confirm_phone`](Self::confirm_phone). The number stands encrypted.
    ///
    /// # Errors
    ///
    /// Zaten bir telefon ekliyse “kayıt zaten var” hatası; ileti gönderilemezse, çok kod istendiyse veya
    /// veritabanına ulaşılamazsa da hata.\
    /// An “already exists” error if a phone is already added; also an error if the message cannot be sent,
    /// too many codes were asked for or the database cannot be reached.
    #[cfg(feature = "codes")]
    pub async fn add_phone(&self, account: Id, phone: &str) -> Result<()> {
        let language = self.account(account).await?.language;
        self.take_sending(account).await?;
        let code = crate::key::code()?;
        let kept = phone_digest(account, code.reveal());
        let ends = self.clock.now().after(CODE_LIFE);
        self.prepare(account, Way::Sms, phone, Some((kept, ends)))
            .await?;
        let about = crate::About::Code(code);
        self.send(crate::By::Sms(phone.to_owned()), &language, about)
            .await
    }

    /// Yeni telefona gelen kodu denetler ve ikinci adımı açar.\
    /// Checks the code that came to the new phone and opens the second step.
    ///
    /// # Errors
    ///
    /// Kod yanlışsa veya süresi dolduysa `code` alanının hatası; çok denendiyse veya veritabanına
    /// ulaşılamazsa da hata.\
    /// An error of the field `code` if the code is wrong or its time is over; also an error if there were too
    /// many tries or the database cannot be reached.
    #[cfg(feature = "codes")]
    pub async fn confirm_phone(&self, who: &Who, account: Id, code: &str) -> Result<()> {
        let limit = self.take_code(account).await?;
        let row = self.held(account, Way::Sms, false).await?;
        let row = row.ok_or_else(wrong_code)?;
        let (kept, ends) = (row.get(&CODE), row.get(&CODE_ENDS));
        let own = phone_digest(account, &digits(code));
        let right = kept.is_some_and(|kept| crate::key::same(&kept, &own));
        if !right || ends.is_none_or(|ends| ends <= self.clock.now()) {
            return Err(wrong_code());
        }
        self.confirmed(who, account, Way::Sms, None).await?;
        tries::forget(&self.db, &limit).await
    }

    /// Bir ikinci adım yolunu kaldırır. Kişi kendisi kaldırıyorsa önce parolasını sorun; telefonunu kaybeden
    /// kişi için kurulumun yöneticisi kaldırır.\
    /// Removes a way of the second step. If the person removes it ask for the password first; for someone who
    /// lost the phone an administrator of the installation removes it.
    ///
    /// # Errors
    ///
    /// Veritabanına ulaşılamazsa. Böyle bir yol yoksa bir şey yapılmaz.\
    /// If the database cannot be reached. Nothing is done if there is no such way.
    pub async fn remove_second_step(&self, who: &Who, account: Id, way: Way) -> Result<()> {
        let one = ACCOUNT.is(account).and(WAY.is(way.id()));
        let mut work = self.trail.begin(&self.db, who).await?;
        if work.quiet().run(&SECONDS.delete_all(one)).await? > 0 {
            let event = Event::new("second_step_removed");
            let event = event.about("turevia_accounts", account.to_string());
            work.note(event.with("way", way.id()));
        }
        work.commit().await
    }

    /// Bir kod deneme hakkı alır.\
    /// Takes the right to try one code.
    pub(crate) async fn take_code(&self, account: Id) -> Result<String> {
        let key = tries::counted("code", &account.to_string());
        tries::take(&self.db, &self.clock, &key, self.by_account).await?;
        Ok(key)
    }

    #[cfg(feature = "codes")]
    pub(crate) async fn take_sending(&self, account: Id) -> Result<()> {
        let key = tries::counted("send", &account.to_string());
        tries::take(&self.db, &self.clock, &key, SENDING).await
    }

    /// Doğrulama uygulamasının kodu doğru mu? Doğruysa aynı kod bir daha geçmez; aynı anda gelen iki istekten
    /// yalnız biri kabul edilir.\
    /// Is the code of the authenticator app right? If so the same code does not pass again; of two requests at
    /// the same time only one is accepted.
    #[cfg(feature = "authenticator")]
    pub(crate) async fn is_app_code(&self, account: Id, code: &str) -> Result<bool> {
        let Some(row) = self.held(account, Way::Authenticator, true).await? else {
            return Ok(false);
        };
        let Some(step) = self.step(&row, code) else {
            return Ok(false);
        };
        let before = LAST.is_empty().or(LAST.less(step));
        let one = ID.is(row.get(&ID)).and(before);
        let used = SECONDS.update_all(one).set(&LAST, step);
        Ok(self.db.run(&used).await? == 1)
    }

    /// Kodun gideceği telefon.\
    /// The phone the code goes to.
    #[cfg(feature = "codes")]
    pub(crate) async fn phone(&self, account: Id) -> Result<Option<String>> {
        let row = self.held(account, Way::Sms, true).await?;
        Ok(row.map(|row| row.get(&HELD)))
    }
}

#[cfg(feature = "codes")]
fn phone_digest(account: Id, code: &str) -> String {
    crate::key::digest(&["phone", &account.to_string(), code])
}

/// Kodun rakamları; `081 804` gibi boşluklu yazılabilir.\
/// The digits of the code; it can be written with a space, such as `081 804`.
#[cfg(any(feature = "authenticator", feature = "codes"))]
pub(crate) fn digits(code: &str) -> String {
    code.chars()
        .filter_map(|one| one.to_digit(10))
        .filter_map(|one| char::from_digit(one, 10))
        .collect()
}

pub(crate) fn wrong_code() -> Error {
    let error = turevia_validation::Error::new(Code::InvalidOneTimeCode);
    Error::refused("code", error)
}
