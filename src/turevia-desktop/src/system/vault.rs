use std::fmt;

use keyring::Entry;

/// İşletim sisteminin şifreli kasası: Windows'ta Kimlik Bilgileri Yöneticisi, macOS'ta Anahtar Zinciri, Linux'ta
/// masaüstünün gizli bilgi hizmeti. Oturum anahtarları burada durur; [`FileStore`](crate::FileStore) şifrelemez ve
/// yalnız tercihler içindir.\
/// The encrypted vault of the operating system: Credential Manager on Windows, Keychain on macOS and the secret
/// service of the desktop on Linux. Session keys are kept here; [`FileStore`](crate::FileStore) does not encrypt
/// and is only for preferences.
///
/// Kasa kapalıysa veya bilgisayarda yoksa uygulama durmaz: `write` bunu söyler ve kişi sonraki açılışta yeniden
/// giriş yapar. Anahtarı onun yerine dosyaya yazmayın.\
/// If the vault is locked or the computer has none, the app does not stop: `write` tells it and the person signs in
/// again at the next start. Do not write the key to a file instead.
///
/// ```no_run
/// use turevia_desktop::Vault;
///
/// let vault = Vault::new("com.example.app");
/// vault.write("renewal", Some("…"));
/// assert!(vault.read("renewal").is_some());
///
/// // Çıkış yapılınca silinir.
/// // Deleted when the person signs out.
/// vault.write("renewal", None);
/// ```
#[derive(Clone, PartialEq, Eq)]
pub struct Vault {
    app: String,
}

impl fmt::Debug for Vault {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Vault").field(&self.app).finish()
    }
}

impl Vault {
    /// `app`, kayıtların kasada altında durduğu addır ve sonradan değişmemelidir.\
    /// `app` is the name the records stand under in the vault and must not change later.
    #[must_use]
    pub fn new(app: impl Into<String>) -> Self {
        Self { app: app.into() }
    }

    /// Kayıt yoksa veya kasaya ulaşılamazsa `None`.\
    /// `None` if there is no such record or the vault cannot be reached.
    #[must_use]
    pub fn read(&self, name: &str) -> Option<String> {
        Entry::new(&self.app, name).ok()?.get_password().ok()
    }

    /// Kaydı yazar, `None` verilirse siler. Yapılamazsa `false` verir. Windows'ta bir kayıt en çok 1.280 karakter
    /// tutar.\
    /// Writes the record, or deletes it if `None` is given. Gives `false` if it could not be done. On Windows a
    /// record holds at most 1,280 characters.
    pub fn write(&self, name: &str, text: Option<&str>) -> bool {
        let Ok(entry) = Entry::new(&self.app, name) else {
            return false;
        };
        let done = match text {
            Some(text) => entry.set_password(text),
            None => entry.delete_credential(),
        };
        matches!(done, Ok(()) | Err(keyring::Error::NoEntry))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Neyi: kaydın bilgisayarın gerçek kasasına yazılmasını. Niçin: her sistemin kasası ayrıdır ve taklidi bir şey
    /// göstermez. Nasıl: yazılır, ikinci bir `Vault` ile okunur ve silinir; kasaya dokunduğu için elle çalıştırılır.
    /// What: writing a record to the real vault of the computer. Why: every system has its own vault and an
    /// imitation shows nothing. How: it is written, read by a second `Vault` and deleted; it is run by hand because
    /// it touches the vault.
    #[test]
    #[ignore = "bilgisayarın kasasına yazar"]
    fn a_record_is_kept_in_the_vault_of_the_computer() {
        let app = format!("turevia-vault-{}", std::process::id());
        let (vault, again) = (Vault::new(&app), Vault::new(&app));
        assert_eq!(vault.read("renewal"), None);
        assert!(vault.write("renewal", Some("anahtar")));
        assert_eq!(again.read("renewal").as_deref(), Some("anahtar"));
        assert!(again.write("renewal", None));
        assert_eq!(vault.read("renewal"), None);
        assert!(vault.write("renewal", None));
    }
}
